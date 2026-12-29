//! Talking to the companion: what was heard so far, how it ends, and where the words go.
//! One rule stands above all others: words that were said are never lost. Whatever comes in between leaves them in
//! the field `Field::Chiedi`.
use crate::app::{App, Tick};
use crate::compagno::{chiama, detto, Cosa, Novita};
use crate::jobs::Msg;
use crate::state::*;
use crate::ui::g;
use crate::views::carta::{Mezzo, Piede};
use crate::views::idea::Idea;
use crate::views::{topic, trova::due};
use smooth_compose::sea::{Mood, CALA};
use smooth_core::edit::TextBox;
use smooth_core::quando;
use smooth_motion::{Animated, Spring};
use smooth_platform as os;
use smooth_platform::audio::Sordo;
use smooth_platform::converti;
use smooth_platform::detta::{self, Detto, Intoppo};
use std::cell::RefCell;
use std::time::{Duration, Instant};

/// Up to so many words it is a question: it ends by itself and is asked at once. The same limit as in `chiedi::leggi`.
const CORTO: usize = 12;
/// So long a pause ends a question, and so long nobody is heard before that is said.
const PAUSA: Duration = Duration::from_secs(2);
const ZITTO: Duration = Duration::from_secs(8);
const MASSIMO: Duration = Duration::from_secs(300);
/// The engine that writes it down has gone. It may only just have started, and has the last sentence to read.
const PERSO: Duration = Duration::from_secs(25);
/// Win+C held so long, in milliseconds, is speaking and not only opening.
pub const TENUTA: u64 = 300;

/// Why there is nothing, or no more.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Guasto {
    /// Nobody was heard.
    Silenzio,
    Microfono(Sordo),
    /// Whoever writes it down does not answer.
    Motore,
    /// It has to be fetched first.
    Manca,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fase {
    Ascolta,
    /// Nothing more is heard, the last words are on their way: since when.
    Finisce(Instant),
    /// It is long: it waits to be read again.
    Rilegge,
    Guasto(Guasto),
}
/// What the engine reports, with the number of the turn (`Novita::Voce`).
#[derive(Clone, Debug, PartialEq)]
pub enum Voce {
    /// All words of this turn so far: those that will not change any more, and those that may. They may come one by one
    /// or a whole sentence at a time, all of it firm.
    Parole { ferme: String, incerte: String },
    /// The microphone is awake.
    Sente,
    /// Somebody speaks, or has stopped.
    Parla(bool),
    /// It is over, and this is all of it.
    Fine(String),
    Guasto(Guasto),
}
/// What time brings.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ora {
    Niente,
    Basta,
    Guasto(Guasto),
}

/// The lines a text is broken into. Those that are there stay as they are: only what comes after a change is laid anew.
#[derive(Default)]
pub struct Righe {
    testo: String,
    /// Where each begins and ends.
    v: Vec<(usize, usize)>,
}
impl Righe {
    /// `largo` measures a piece of a line.
    fn componi(&mut self, testo: &str, w: f32, largo: impl Fn(&str) -> f32) {
        if self.testo == testo && !self.v.is_empty() {
            return;
        }
        let uguali = uguali(&self.testo, testo);
        // A shorter first word may now fit in the line above.
        let dove = self.v.iter().rposition(|r| r.0 <= uguali).unwrap_or(0).saturating_sub(1);
        let mut da = self.v.get(dove).map_or(0, |r| r.0);
        self.v.truncate(dove);
        self.testo = testo.into();
        while da < testo.len() {
            let (mut fine, mut dopo) = (da, da);
            for parola in testo[da..].split_inclusive(' ') {
                let a = dopo + parola.trim_end().len();
                if largo(&testo[da..a]) > w {
                    break;
                }
                (fine, dopo) = (a, dopo + parola.len());
            }
            if dopo == da {
                // One word longer than a line, such as an address: it is broken where it has to be.
                for (i, c) in testo[da..].char_indices() {
                    let a = da + i + c.len_utf8();
                    if c == ' ' || i > 0 && largo(&testo[da..a]) > w {
                        break;
                    }
                    (fine, dopo) = (a, a);
                }
            }
            if dopo == da {
                break;
            }
            self.v.push((da, fine));
            da = dopo;
        }
    }
}
/// How many bytes two texts have in common at their beginning.
fn uguali(a: &str, b: &str) -> usize {
    a.char_indices().zip(b.chars()).find(|((_, x), y)| x != y).map_or(a.len().min(b.len()), |((i, _), _)| i)
}
fn unisci(pezzi: &[&str]) -> String {
    pezzi.iter().flat_map(|p| p.split_whitespace()).collect::<Vec<_>>().join(" ")
}
fn parole(s: &str) -> usize {
    s.split_whitespace().count()
}

pub struct Ascolto {
    /// Messages of another turn are not for this one.
    pub turno: u32,
    /// What was in the field already; the voice goes on from there.
    prima: String,
    ferme: String,
    incerte: String,
    pub fase: Fase,
    da: Instant,
    /// When a word came last, and when somebody was heard last.
    parola: Option<Instant>,
    rumore: Option<Instant>,
    parla: bool,
    /// Win+C is held: only letting go ends it.
    pub tenuta: bool,
    /// The microphone gives something. Before that a word would be lost, and nobody is asked for one.
    pub aperto: bool,
    /// Up to here the text was there before the last change; the rest appears.
    viste: usize,
    pub nate: Animated,
    /// It was the user who said that this was all.
    premuto: bool,
    righe: RefCell<Righe>,
}
impl Ascolto {
    fn new(turno: u32, prima: &str, now: Instant) -> Ascolto {
        let prima = unisci(&[prima]);
        let viste = prima.len();
        Ascolto { turno, prima, ferme: String::new(), incerte: String::new(), fase: Fase::Ascolta, da: now, parola: None, rumore: None, parla: false, tenuta: false, aperto: false, viste, nate: Animated::new(1.0), premuto: false, righe: Default::default() }
    }
    pub fn testo(&self) -> String {
        unisci(&[&self.prima, &self.ferme, &self.incerte])
    }
    /// Up to where the text stays as it is.
    pub fn fermo(&self) -> usize {
        unisci(&[&self.prima, &self.ferme]).len()
    }
    pub fn viste(&self) -> usize {
        self.viste
    }
    pub fn mood(&self, now: Instant) -> Mood {
        match self.fase {
            Fase::Ascolta if !self.aperto => Mood::Calm,
            Fase::Ascolta if self.resta(now).is_some() => Mood::Cala,
            Fase::Ascolta => Mood::Ascolta,
            Fase::Finisce(_) | Fase::Rilegge => Mood::Calm,
            Fase::Guasto(Guasto::Microfono(Sordo::Muto)) => Mood::Piatta,
            Fase::Guasto(_) => Mood::No,
        }
    }
    /// The seconds that are left, at the very end.
    pub fn resta(&self, now: Instant) -> Option<u64> {
        let r = MASSIMO.saturating_sub(now.saturating_duration_since(self.da));
        (self.fase == Fase::Ascolta && r <= CALA).then(|| r.as_secs_f32().ceil() as u64)
    }
    /// The lines of it on that width, each from where to where.
    pub fn righe(&self, w: f32, largo: impl Fn(&str) -> f32) -> (String, Vec<(usize, usize)>) {
        let t = self.testo();
        let mut r = self.righe.borrow_mut();
        r.componi(&t, w, largo);
        (t, r.v.clone())
    }
    fn scrivi(&mut self, ferme: &str, incerte: &str, now: Instant, spring: Option<Spring>) -> bool {
        let era = self.testo();
        (self.ferme, self.incerte) = (unisci(&[ferme]), unisci(&[incerte]));
        let ora = self.testo();
        if era == ora {
            return false;
        }
        self.parola = Some(now);
        self.viste = uguali(&era, &ora);
        // The more there is, the longer it takes: one line after the other.
        let righe = 1.0 + (ora.len() - self.viste) as f32 / 26.0;
        self.nate = Animated::new(if spring.is_some() { 0.0 } else { 1.0 });
        self.nate.go(now, 1.0, spring.map(|s| Spring::new(s.omega / righe.sqrt(), 1.0)));
        true
    }
    fn sente(&mut self, parla: bool, now: Instant) {
        self.parla = parla;
        // That somebody has stopped is told only after a pause.
        let fa = if parla { Duration::ZERO } else { Duration::from_secs_f32(detta::PAUSA) };
        self.rumore = now.checked_sub(fa).or(self.rumore);
    }
    fn ora(&self, now: Instant) -> Ora {
        let da = |t: Instant| now.saturating_duration_since(t);
        match self.fase {
            Fase::Finisce(t) if da(self.parola.map_or(t, |p| p.max(t))) >= PERSO => return Ora::Guasto(Guasto::Motore),
            Fase::Ascolta => {}
            _ => return Ora::Niente,
        }
        if da(self.da) >= MASSIMO {
            return Ora::Basta;
        }
        if self.tenuta || self.parla {
            return Ora::Niente;
        }
        match self.rumore {
            None if da(self.da) >= ZITTO => Ora::Guasto(Guasto::Silenzio),
            // Without a word the engine has only just started, or it was a cough. The end tells.
            Some(t) if self.parola.is_none() => if da(t) >= ZITTO { Ora::Basta } else { Ora::Niente },
            // Thinking for a moment in the middle of a long speech does not end it.
            Some(t) if da(t) >= PAUSA && parole(&self.testo()) <= CORTO => Ora::Basta,
            _ => Ora::Niente,
        }
    }
}

/// A turn that was left: what was said last may still be written down, and belongs into the field.
pub struct Tardi {
    turno: u32,
    prima: String,
    lasciato: String,
}
impl Tardi {
    /// The field with all of it, if nobody has changed what was left there.
    fn aggiungi(&mut self, campo: &str, detto: &str) -> Option<String> {
        let dopo = campo.strip_prefix(self.lasciato.as_str())?.to_string();
        let tutto = unisci(&[&self.prima, detto]);
        if tutto.len() <= self.lasciato.len() {
            return None;
        }
        let campo = if self.lasciato.is_empty() && !dopo.is_empty() { format!("{tutto} {dopo}") } else { format!("{tutto}{dopo}") };
        self.lasciato = tutto;
        Some(campo)
    }
}

impl App {
    /// The microphone is to be on.
    pub fn voce_ascolta(&self) -> bool {
        self.st.comp.voce.as_ref().is_some_and(|v| v.fase == Fase::Ascolta)
    }
    /// «Speak»: also after something went wrong, and with something written already. It goes on from there.
    pub fn voce_parla(&mut self) {
        self.voce_tieni();
        let prima = self.st.drafts.remove(&Field::Chiedi).map_or(String::new(), |t| t.text);
        let turno = converti::nuovo_turno();
        self.set_field(None);
        self.carta(None);
        self.st.comp.voce = Some(Ascolto::new(turno, &prima, Instant::now()));
        if !detta::pronta() {
            return self.voce_guasta(Guasto::Manca);
        }
        self.later(Tick::Voce, 250);
        // The engine starts here. It reports with `Novita::Voce(turno, …)`.
        let link = self.link.clone();
        let risparmia = self.st.battery.as_ref().is_some_and(|b| b.saver);
        detta::ascolta(turno, risparmia, std::sync::Arc::new(move |(t, d)| {
            let v = match d {
                Detto::Sente => Voce::Sente,
                Detto::Parla(si) => Voce::Parla(si),
                Detto::Parole { ferme, incerte } => Voce::Parole { ferme, incerte },
                Detto::Fine(t) => Voce::Fine(t),
                Detto::Rotto => Voce::Guasto(Guasto::Motore),
            };
            link.send(Msg::Comp(Novita::Voce(t, v)));
        }));
    }
    /// Win+C is still held.
    pub fn voce_tenuta(&mut self) {
        if self.voce_ascolta() {
            return;
        }
        if self.panel() != Some(&What::Assist(Assist::Rest)) {
            self.open(What::Assist(Assist::Rest), Some(self.here()), None);
        }
        if self.panel() == Some(&What::Assist(Assist::Rest)) {
            self.voce_parla();
            if let Some(v) = &mut self.st.comp.voce {
                v.tenuta = true;
            }
        }
    }
    pub fn voce_lasciata(&mut self) {
        if self.st.comp.voce.as_ref().is_some_and(|v| v.tenuta) {
            self.voce_finisce(true);
        }
    }
    /// Fetch the engine. It goes on when the page is closed.
    pub fn voce_scarica(&mut self) {
        self.voce_tieni();
        let turno = converti::nuovo_turno();
        self.st.comp.avanzo = Animated::new(0.0);
        self.carta(Some(Idea {
            id: "lavoro".into(),
            title: due("Scarico la voce", "Fetching the voice").into(),
            sub: due("Una volta sola, poi resta sul PC", "Only once, then it stays on the PC").into(),
            no: Some((due("Ferma", "Stop"), Act::Comp(Cosa::Lascia))),
            mood: Mood::Pensa,
            mezzo: Mezzo::Avanzo,
            piede: Piede::Fonte(due("Parakeet di NVIDIA, CC BY 4.0", "Parakeet by NVIDIA, CC BY 4.0").into()),
            ..Default::default()
        }));
        let link = self.link.clone();
        os::util::thread("fetch voice", move || {
            let (up, detto) = (link.clone(), std::cell::Cell::new(-1.0f32));
            let r = detta::scarica(|| converti::vale(turno), move |v| {
                if v - detto.get() >= 0.005 {
                    detto.set(v);
                    up.send(Msg::Comp(Novita::Avanza(turno, v)));
                }
            });
            link.send(Msg::Comp(Novita::Scaricata(turno, r)));
        });
    }
    pub fn voce_scaricata(&mut self, r: Result<(), Intoppo>) {
        let ancora = (due("Riprova", "Try again"), Act::Comp(Cosa::Scarica));
        let no = |title, sub| Idea { mood: Mood::No, yes: ancora.clone(), ..detto("voce no", title, sub) };
        let c = match r {
            Ok(()) => Idea { mood: Mood::Hello, yes: (due("Parla", "Speak"), Act::Comp(Cosa::Parla)), ..detto("voce", due("Ora ti sento", "Now I can hear you"), due("Anche senza Internet", "Even without Internet")) },
            Err(Intoppo::Fermato) => return,
            Err(Intoppo::Posto) => no(due("Non c'è spazio", "There is no room"), due("Servono 1,3 GB liberi", "It needs 1.3 GB")),
            Err(Intoppo::Rete) => no(due("Internet si è fermato", "The Internet has stopped"), due("Riparto da dove ero", "I go on from where I was")),
            Err(Intoppo::Rovinato) => no(due("È arrivato rovinato", "It arrived damaged"), due("Lo riscarico da capo", "I will fetch it again")),
        };
        self.risultato(c);
    }
    /// Nothing more is heard; what was said is written down to its end.
    pub fn voce_finisce(&mut self, premuto: bool) {
        if let Some(v) = self.st.comp.voce.as_mut().filter(|v| v.fase == Fase::Ascolta) {
            // It still writes down what it has heard, and reports it with the number of its turn.
            detta::basta();
            (v.fase, v.premuto) = (Fase::Finisce(Instant::now()), premuto);
            self.dirty |= topic::PILL;
        }
    }
    /// The words go into the field, and it is over.
    pub fn voce_tieni(&mut self) {
        let Some(v) = self.st.comp.voce.take() else { return };
        self.cancel(Tick::Voce);
        detta::basta();
        let t = v.testo();
        if !t.is_empty() {
            self.st.drafts.insert(Field::Chiedi, TextBox::new(&t));
        }
        self.st.comp.tardi = Some(Tardi { turno: v.turno, prima: v.prima, lasciato: t });
        self.dirty |= topic::PILL | topic::EDIT;
    }
    /// The same; what is still on its way goes into the field too. `scrivi`: go on by hand.
    pub fn voce_lascia(&mut self, scrivi: bool) {
        if self.st.comp.voce.is_none() {
            return;
        }
        converti::nuovo_turno();
        self.voce_tieni();
        if scrivi || !self.st.draft(Field::Chiedi).is_empty() {
            self.set_field(Some(Field::Chiedi));
        }
    }
    /// What Enter does.
    pub fn voce_invio(&mut self) {
        let at = self.keyboard();
        match self.st.comp.voce.as_ref().map(|v| v.fase) {
            Some(Fase::Ascolta) => self.voce_finisce(true),
            Some(Fase::Rilegge) => self.voce_manda(),
            Some(Fase::Guasto(g)) => self.act(rimedio(g).3, at),
            _ => {}
        }
    }
    /// Read again and found good.
    pub fn voce_manda(&mut self) {
        let Some(v) = self.st.comp.voce.take() else { return };
        self.comp_chiede(&v.testo());
        // It has just been read, and the button said to whom it goes. Only what is copied is shown before it leaves.
        if let Some(c @ Cosa::Claude(_, None)) = self.st.comp.carta.as_ref().and_then(|c| if let Act::Comp(c) = &c.yes.1 { Some(c.clone()) } else { None }) {
            let at = self.keyboard();
            self.comp(c, at);
        }
    }
    /// The question above an answer was pressed: a short one is corrected, a long one is read.
    pub fn voce_domanda(&mut self) {
        let Some(t) = self.st.comp.domanda.clone() else { return };
        if parole(&t) <= CORTO {
            self.st.drafts.insert(Field::Chiedi, TextBox::new(&t));
            self.set_field(Some(Field::Chiedi));
            self.dirty |= topic::EDIT;
        } else {
            let mut v = Ascolto::new(converti::nuovo_turno(), &t, Instant::now());
            v.fase = Fase::Rilegge;
            self.set_field(None);
            self.st.comp.voce = Some(v);
            self.dirty |= topic::PILL;
        }
    }
    fn voce_guasta(&mut self, g: Guasto) {
        let Some(v) = &mut self.st.comp.voce else { return };
        converti::nuovo_turno();
        detta::basta();
        let niente = v.premuto && v.testo().is_empty();
        v.fase = Fase::Guasto(g);
        self.dirty |= topic::PILL;
        if niente && g != Guasto::Motore {
            // «Speak» and at once «Done»: as if nothing had been.
            return self.voce_tieni();
        }
        crate::uia::announce(self, rimedio(g).0);
    }
    pub fn voce_msg(&mut self, turno: u32, m: Voce) {
        let now = Instant::now();
        let spring = self.motion.follow();
        let Some(v) = self.st.comp.voce.as_mut().filter(|v| v.turno == turno) else { return self.voce_tardi(turno, m) };
        if matches!(v.fase, Fase::Guasto(_) | Fase::Rilegge) {
            // What was said before the microphone went is still coming.
            let detto = match &m {
                Voce::Parole { ferme, incerte } => unisci(&[ferme, incerte]),
                Voce::Fine(t) => t.clone(),
                Voce::Guasto(_) | Voce::Parla(_) | Voce::Sente => return,
            };
            if v.fase != Fase::Rilegge && detto.len() > v.testo().len() - v.prima.len() {
                v.scrivi(&detto, "", now, None);
                self.dirty |= topic::PILL;
            }
            return;
        }
        match m {
            Voce::Parole { ferme, incerte } => {
                if v.scrivi(&ferme, &incerte, now, spring) {
                    self.after(Tick::Comp, 0);
                }
            }
            Voce::Sente => {
                (v.aperto, v.da) = (true, now);
                self.dirty |= topic::PILL;
                crate::uia::announce(self, due("Ti ascolto", "I am listening"));
            }
            Voce::Parla(si) => v.sente(si, now),
            Voce::Guasto(g) => self.voce_guasta(g),
            Voce::Fine(t) => {
                let detto = t.trim();
                // The full stop of a short question would only be in the way.
                let detto = if parole(detto) <= CORTO { detto.trim_end_matches('.') } else { detto };
                if detto.is_empty() {
                    return self.voce_guasta(Guasto::Silenzio);
                }
                if v.scrivi(detto, "", now, spring) {
                    self.after(Tick::Comp, 0);
                }
                let Some(v) = &self.st.comp.voce else { return };
                let t = v.testo();
                crate::uia::announce(self, &t);
                if parole(&t) <= CORTO {
                    self.st.comp.voce = None;
                    let t = nomi(&t, self.st.apps.iter().map(|a| a.name.as_str()));
                    self.comp_chiede(&t);
                } else if let Some(v) = &mut self.st.comp.voce {
                    v.fase = Fase::Rilegge;
                }
                self.dirty |= topic::PILL;
            }
        }
    }
    fn voce_tardi(&mut self, turno: u32, m: Voce) {
        let detto = match m {
            Voce::Parole { ferme, incerte } => unisci(&[&ferme, &incerte]),
            Voce::Fine(t) => t,
            Voce::Guasto(_) | Voce::Parla(_) | Voce::Sente => return,
        };
        // The one who speaks again has them before his new words.
        let campo = self.st.comp.voce.as_ref().map_or_else(|| self.st.draft(Field::Chiedi).to_string(), |v| v.prima.clone());
        let Some(t) = self.st.comp.tardi.as_mut().filter(|t| t.turno == turno).and_then(|t| t.aggiungi(&campo, &detto)) else { return };
        if let Some(v) = &mut self.st.comp.voce {
            v.prima = t;
            v.viste = v.testo().len();
            self.dirty |= topic::PILL;
        } else {
            self.st.drafts.insert(Field::Chiedi, TextBox::new(&t));
            self.dirty |= topic::PILL | topic::EDIT;
        }
    }
    /// The microphone, about 30 times a second while somebody speaks.
    pub fn voce_mic(&mut self, r: Result<[f32; os::audio::BANDS], Sordo>) {
        let Some(v) = self.st.comp.voce.as_mut().filter(|v| v.fase == Fase::Ascolta) else { return };
        match r {
            Ok(_) => {}
            Err(Sordo::Assente) if v.aperto => self.voce_guasta(Guasto::Microfono(Sordo::Staccato)),
            Err(s) => self.voce_guasta(Guasto::Microfono(s)),
        }
    }
    pub fn voce_tick(&mut self) {
        let now = Instant::now();
        let Some(v) = self.st.comp.voce.as_ref().filter(|v| matches!(v.fase, Fase::Ascolta | Fase::Finisce(_))) else { return };
        if v.resta(now).is_some() {
            self.dirty |= topic::PILL;
        }
        match v.ora(now) {
            Ora::Niente => {}
            Ora::Basta => self.voce_finisce(false),
            Ora::Guasto(g) => self.voce_guasta(g),
        }
        self.later(Tick::Voce, 250);
    }
}

/// What is said about it, more of it, and what helps: its word and what it does.
pub fn rimedio(g: Guasto) -> (&'static str, &'static str, &'static str, Act) {
    let ancora = |w| (w, Act::Comp(Cosa::Parla));
    let (title, sub, (word, act)) = match g {
        Guasto::Silenzio => (due("Non ti sento", "I cannot hear you"), due("Avvicinati al microfono e riprova", "Come closer to the microphone and try again"), ancora(due("Riprova", "Try again"))),
        Guasto::Manca => (due("Mi serve la voce", "I need the voice"), due("497 MB, una volta sola", "497 MB, only once"), (due("Scarica", "Fetch it"), Act::Comp(Cosa::Scarica))),
        Guasto::Motore => (due("Non ho capito", "I did not get that"), due("Quello che c'era scritto resta", "What was written stays"), ancora(due("Riprova", "Try again"))),
        Guasto::Microfono(Sordo::Muto) => (due("Il microfono è muto", "The microphone is muted"), due("Guarda se c'è un tasto sul PC o sulle cuffie", "Look for a key on the PC or the headset"), ancora(due("Riprova", "Try again"))),
        Guasto::Microfono(Sordo::Staccato) => (due("Il microfono non c'è più", "The microphone is gone"), due("Quello che hai detto è salvo", "What you said is safe"), ancora(due("Continua", "Go on"))),
        Guasto::Microfono(Sordo::Assente) => (due("Nessun microfono", "No microphone"), due("Collegane uno, oppure scrivi", "Connect one, or write"), (due("Impostazioni audio", "Sound settings"), Act::Url("ms-settings:sound".into()))),
        Guasto::Microfono(Sordo::Vietato) => (due("Windows non mi fa ascoltare", "Windows does not let me listen"), due("Il permesso per il microfono è spento", "Microphone access is off"), (due("Apri le impostazioni", "Open the settings"), Act::Url("ms-settings:privacy-microphone".into()))),
    };
    (title, sub, word, act)
}
/// How a word sounds, more or less, however it is spelled: «crom» is «Chrome».
fn suono(w: &str) -> String {
    let mut w = quando::piano(w);
    for (a, z) in [("ph", "f"), ("ch", "c"), ("ck", "c"), ("k", "c"), ("q", "c"), ("ee", "i"), ("ea", "i"), ("oo", "u"), ("y", "i"), ("w", "u"), ("j", "g"), ("h", "")] {
        w = w.replace(a, z);
    }
    let mut v: Vec<char> = w.chars().filter(|c| c.is_alphanumeric()).collect();
    v.dedup();
    if v.len() > 3 && v.last() == Some(&'e') {
        v.pop();
    }
    v.into_iter().collect()
}
/// The names of apps in a question, written as they are. shortcut: names of one word that sound the same; those that
/// were heard as something else stay so.
fn nomi<'a>(t: &str, apps: impl Iterator<Item = &'a str>) -> String {
    let apps: Vec<(&str, String)> = apps.flat_map(|a| a.split(' ')).filter(|a| a.chars().count() > 3 && a.starts_with(char::is_uppercase)).map(|a| (a, suono(a))).collect();
    t.split(' ').map(|w| {
        let nudo = w.trim_matches(|c: char| !c.is_alphanumeric());
        let gia = apps.iter().any(|a| a.0.eq_ignore_ascii_case(nudo));
        let s = suono(nudo);
        match apps.iter().find(|a| !gia && nudo.chars().count() > 3 && a.1 == s) {
            Some(a) => w.replace(nudo, a.0),
            None => w.to_string(),
        }
    }).collect::<Vec<_>>().join(" ")
}
/// Somebody else hears it too.
pub fn in_chiamata(st: &State) -> bool {
    st.in_use.microphone.iter().any(|p| chiama(p))
}
/// To whom a long text goes.
pub fn a_chi(st: &State, t: &str) -> &'static str {
    if st.claude_there && !quando::chiede(t) { due("Chiedi a Claude", "Ask Claude") } else { due("Chiedi", "Ask") }
}
/// The sign on the button that only writes.
pub const TASTIERA: char = g::KEYBOARD;

/// For the pictures of `--render assist-voce-…`.
pub fn finta(st: &mut State, quale: &str) -> Option<()> {
    const BREVE: &str = "Che impegni ho domani";
    const MEDIO: &str = "Domani mattina devo consegnare la relazione di fisica e poi passare in segreteria per";
    const PEZZO: &str = "Allora, ti racconto come è andata oggi in laboratorio: abbiamo montato il circuito nuovo, ma la prima misura non tornava e abbiamo rifatto tutto da capo due volte. ";
    let now = Instant::now();
    let fa = |s: u64| now.checked_sub(Duration::from_secs(s)).unwrap_or(now);
    let mut v = Ascolto::new(0, "", now);
    let lungo = PEZZO.repeat(5);
    v.aperto = quale != "apre";
    match quale {
        "attesa" | "apre" => {}
        "chiamata" => st.in_use.microphone = vec!["Zoom.exe".into()],
        "breve" => _ = v.scrivi(BREVE, "pomeriggio", now, None),
        "media" => _ = v.scrivi(MEDIO, "il modulo", now, None),
        "lunga" => _ = v.scrivi(&lungo, "e alla fine", now, None),
        "indirizzo" => _ = v.scrivi("Apri https://www.esempio.it/una/pagina/con-un-indirizzo-davvero-lunghissimo-che-non-finisce-mai", "per favore", now, None),
        "scade" => _ = (v.scrivi(&lungo, "", now, None), v.da = fa(278)),
        "finisce" => _ = (v.scrivi(MEDIO, "il modulo", now, None), v.fase = Fase::Finisce(now)),
        "rilettura" => _ = (v.scrivi(&format!("{MEDIO} il modulo della borsa di studio"), "", now, None), v.fase = Fase::Rilegge),
        "rilunga" => _ = (v.scrivi(&lungo, "", now, None), v.fase = Fase::Rilegge),
        "silenzio" => v.fase = Fase::Guasto(Guasto::Silenzio),
        "manca" => v.fase = Fase::Guasto(Guasto::Manca),
        "motore" => _ = (v.scrivi(MEDIO, "", now, None), v.fase = Fase::Guasto(Guasto::Motore)),
        "assente" => v.fase = Fase::Guasto(Guasto::Microfono(Sordo::Assente)),
        "vietato" => v.fase = Fase::Guasto(Guasto::Microfono(Sordo::Vietato)),
        "muto" => v.fase = Fase::Guasto(Guasto::Microfono(Sordo::Muto)),
        "staccato" => _ = (v.scrivi(&lungo, "", now, None), v.fase = Fase::Guasto(Guasto::Microfono(Sordo::Staccato))),
        "scrivi" | "scritto" => {
            st.field = Some(Field::Chiedi);
            st.drafts.insert(Field::Chiedi, TextBox::new(if quale == "scritto" { &lungo } else { "" }));
            return Some(());
        }
        "domanda" | "domandona" => {
            crate::compagno::finta(st, "risposta")?;
            st.comp.domanda = Some(if quale == "domanda" { "Che impegni ho domani?".into() } else { lungo });
            return Some(());
        }
        _ => return None,
    }
    st.comp.voce = Some(v);
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Every letter is ten wide: 26 of them are a line.
    fn righe(r: &mut Righe, t: &str) -> Vec<String> {
        r.componi(t, 268.0, |s| s.chars().count() as f32 * 10.0);
        r.v.iter().map(|(a, b)| t[*a..*b].to_string()).collect()
    }
    #[test]
    fn le_righe_scritte_non_si_muovono() {
        let t = "uno due tre quattro cinque sei sette otto nove dieci undici dodici è già lunghissimo perché tredici quattordici";
        let mut r = Righe::default();
        let mut prima: Vec<String> = vec![];
        for (i, _) in t.match_indices(' ').chain([(t.len(), "")]) {
            let ora = righe(&mut r, &t[..i]);
            assert!(prima.is_empty() || ora[..prima.len() - 1] == prima[..prima.len() - 1], "a new word moved an old line");
            assert_eq!(ora, righe(&mut Righe::default(), &t[..i]), "the short way gives the same");
            prima = ora;
        }
        assert_eq!(prima.join(" "), t);
        // A word is corrected: what is before it stays, and nothing is lost.
        for altro in [t.replace("nove", "novecentonovantanove"), t.replace("quattro ", "4 "), t.replace("uno", "x"), "uno".into(), String::new()] {
            let ora = righe(&mut r, &altro);
            assert_eq!(ora, righe(&mut Righe::default(), &altro));
            assert_eq!(ora.join(" "), altro);
        }
    }
    #[test]
    fn un_indirizzo_va_a_capo_da_solo() {
        let v = righe(&mut Righe::default(), &format!("apri {} ora", "è".repeat(60)));
        assert_eq!(v.iter().map(|r| r.chars().count()).collect::<Vec<_>>(), [4, 26, 26, 12]);
        assert!(v[3].ends_with(" ora"));
    }
    #[test]
    fn quando_finisce() {
        let t0 = Instant::now();
        let s = |n: f32| t0 + Duration::from_secs_f32(n);
        let mut a = Ascolto::new(1, "", t0);
        assert_eq!(a.mood(s(0.5)), Mood::Calm, "nobody is asked to speak before it hears");
        a.aperto = true;
        assert_eq!((a.ora(s(7.9)), a.ora(s(8.0))), (Ora::Niente, Ora::Guasto(Guasto::Silenzio)));
        a.sente(true, s(7.5));
        assert_eq!(a.ora(s(60.0)), Ora::Niente, "somebody is speaking");
        a.sente(false, s(9.7));
        assert_eq!((a.ora(s(16.9)), a.ora(s(17.1))), (Ora::Niente, Ora::Basta), "somebody was speaking just now: his words may still come");
        a.scrivi("che ore", "sono", s(10.5), None);
        assert_eq!((a.ora(s(10.9)), a.ora(s(11.1))), (Ora::Niente, Ora::Basta), "two seconds after the last sound, not after the words");
        a.tenuta = true;
        assert_eq!((a.ora(s(100.0)), a.ora(s(300.0))), (Ora::Niente, Ora::Basta), "held: only letting go ends it");
        a.tenuta = false;
        a.scrivi(&"parola ".repeat(13), "", s(10.0), None);
        assert_eq!((a.ora(s(200.0)), a.ora(s(300.0))), (Ora::Niente, Ora::Basta), "a long one is not cut by a pause");
        assert_eq!((a.resta(s(269.0)), a.resta(s(271.0)), a.mood(s(271.0))), (None, Some(29), Mood::Cala));
        a.fase = Fase::Finisce(s(300.0));
        assert_eq!((a.ora(s(301.0)), a.ora(s(325.0))), (Ora::Niente, Ora::Guasto(Guasto::Motore)));
    }
    #[test]
    fn i_nomi_delle_app_si_riconoscono_dal_suono() {
        let t = |s: &str| nomi(s, ["Google Chrome", "Word", "Microsoft Teams", "Mail", "Claude", "Foto"].into_iter());
        assert_eq!(t("Quanto crom questa settimana?"), "Quanto Chrome questa settimana?");
        assert_eq!(t("quanto tims, oggi"), "quanto Teams, oggi");
        for s in ["Quanto claude mi resta", "Che impegni ho domani", "quando apro word salva una copia", "le foto della mamma", "Piove sabato?"] {
            assert_eq!(t(s), s);
        }
    }
    #[test]
    fn la_voce_si_aggiunge_e_solo_il_nuovo_appare() {
        let mut a = Ascolto::new(1, " ricordami  di ", Instant::now());
        assert!(a.scrivi("comprare", "il lato", Instant::now(), None));
        assert_eq!((a.testo().as_str(), &a.testo()[..a.fermo()], a.viste()), ("ricordami di comprare il lato", "ricordami di comprare", 12));
        assert!(a.scrivi("comprare il", "latte", Instant::now(), None));
        assert_eq!(&a.testo()[a.viste()..], "te");
        assert!(!a.scrivi("comprare il latte", "", Instant::now(), None), "firm now, but nothing to see");
        assert_eq!(a.fermo(), a.testo().len());
    }
    #[test]
    fn le_parole_in_ritardo_finiscono_nel_campo() {
        let mut t = Tardi { turno: 1, prima: "ricordami".into(), lasciato: "ricordami".into() };
        assert_eq!(t.aggiungi("ricordami", "di comprare il latte").as_deref(), Some("ricordami di comprare il latte"));
        assert_eq!(t.aggiungi("ricordami di comprare il latte e il pane", "di comprare il latte fresco").as_deref(), Some("ricordami di comprare il latte fresco e il pane"), "somebody went on by hand");
        assert_eq!(t.aggiungi("ricordami di comprare il latte fresco e il pane", "di comprare"), None, "never fewer words");
        assert_eq!(t.aggiungi("altro", "di comprare il latte fresco e tutto"), None, "it was changed or sent");
    }
}
