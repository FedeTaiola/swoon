//! The companion at length: what it keeps in mind, the conversation with the user, and what it does about it.
use crate::acts::At;
use crate::app::{App, Tick};
use crate::jobs::Msg;
use crate::state::*;
use crate::views::carta::Mezzo;
use crate::views::idea::{self, Idea};
use crate::views::{puntini, risposte, sapevi, topic, trova::due};
use serde::{Deserialize, Serialize};
use smooth_core::config::Chi;
use smooth_compose::sea::Mood;
use smooth_core::date::{minutes, Date};
use smooth_core::quando;
use smooth_motion::{Animated, Spring};
use smooth_platform as os;
use smooth_platform::turni;
use smooth_platform::util;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::rc::Rc;
use std::time::{Duration, Instant};

/// A window as it was left.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Finestra {
    pub app: String,
    pub nome: String,
    /// The document in it, if that could be told.
    pub doc: Option<String>,
    pub r: [i32; 4],
    pub max: bool,
}
/// The windows of one moment, the one in front first.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Scena {
    pub at: i64,
    /// All screens together.
    pub schermo: [i32; 4],
    pub finestre: Vec<Finestra>,
}
/// What outlives a restart. It stays on this computer.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Memoria {
    /// Of the charger: when, and before what.
    pub promemoria: Option<(i64, String)>,
    /// The hidden functions that were told, and the one of the day.
    pub sapute: BTreeSet<String>,
    pub sapevi: Option<(Date, String)>,
    pub lasciata: Option<Scena>,
}
pub struct Compagno {
    pub mem: Memoria,
    /// The answer that is open.
    pub carta: Option<Idea>,
    /// What was asked last, as long as its answer is there.
    pub domanda: Option<String>,
    /// All questions of this conversation with their answers, and which of them is open. It ends when the page closes.
    pub filo: Vec<(String, Idea)>,
    pub aperta: Option<usize>,
    /// What Claude was asked in it and has said, so that it understands the next question; and whether a copied text was
    /// among it. Nothing of what this computer has answered by itself.
    prima: Vec<(String, String)>,
    copiato: bool,
    /// The sun has risen: there is something to say, see `views::idea`.
    pub sole: bool,
    /// Two things put together, see `views::puntini`; and what the pill says of it, for a while.
    pub punto: Option<Idea>,
    pub forte: Option<Idea>,
    pub fino: Option<Instant>,
    /// What the pill has said already.
    visti: HashSet<String>,
    /// What happened today and how often, for `sapevi`.
    momenti: HashMap<&'static str, (Date, u32)>,
    ascolta: bool,
    /// Somebody is speaking to it, or was just now; it stands before everything else.
    pub voce: Option<crate::voce::Ascolto>,
    /// The turn before, whose last words may still come.
    pub tardi: Option<crate::voce::Tardi>,
    /// Since when something is being shown.
    pub mostra: Option<Instant>,
    /// How far the work is, 0–1.
    pub avanzo: Animated,
    /// The windows of the last look, and those that are to go somewhere when they come.
    finestre: Option<HashSet<isize>>,
    attese: Vec<(Finestra, Instant)>,
    /// The last look at them that was good.
    ora: Option<Scena>,
    /// Away from the screen, and when that ended.
    via: bool,
    pub rientro: i64,
}
impl Default for Compagno {
    fn default() -> Compagno {
        Compagno {
            mem: Memoria::default(),
            carta: None,
            domanda: None,
            filo: vec![],
            aperta: None,
            prima: vec![],
            copiato: false,
            sole: false,
            punto: None,
            forte: None,
            fino: None,
            visti: HashSet::new(),
            momenti: HashMap::new(),
            ascolta: false,
            voce: None,
            tardi: None,
            mostra: None,
            avanzo: Animated::new(0.0),
            finestre: None,
            attese: vec![],
            ora: None,
            via: false,
            rientro: util::local_now(),
        }
    }
}
impl Compagno {
    pub fn conta(&mut self, cosa: &'static str, day: Date) {
        let m = self.momenti.entry(cosa).or_insert((day, 0));
        *m = (day, if m.0 == day { m.1 + 1 } else { 1 });
    }
    pub fn volte(&self, cosa: &str, day: Date) -> u32 {
        self.momenti.get(cosa).filter(|m| m.0 == day).map_or(0, |m| m.1)
    }
    /// It was on show and will not come back. `id` as an idea has it.
    pub fn visto(&mut self, id: &str, day: Date) {
        if let Some(f) = id.strip_prefix(sapevi::ID) {
            self.mem.sapevi = Some((day, f.into()));
            self.mem.sapute.insert(f.into());
        }
    }
    /// How far what is being shown has come, for something that begins `dopo` seconds later. `None`: nothing is.
    pub fn passo(&self, animazioni: bool) -> Option<impl Fn(f32) -> f32> {
        let t = self.mostra?.elapsed().as_secs_f32();
        Some(move |dopo: f32| if animazioni { SCATTO.sample(0.0, 0.0, 1.0, t - dopo).0 } else { 1.0 })
    }
}
const SCATTO: Spring = Spring::new(7.0, 0.85);
/// By then all of it stands still.
const MOSTRA: Duration = Duration::from_millis(2600);
/// So long the pill says what it has put together.
const PUNTO: Duration = Duration::from_secs(60);

/// What the companion is told to do.
#[derive(Clone)]
pub enum Cosa {
    /// Enough of what is being talked over; what is still going on stops.
    Lascia,
    /// A trick is tried: it is known now.
    Prova(Rc<Act>),
    LoSo(&'static str),
    /// Remind me of the charger at that time, for the sake of this event.
    Presa(i64, String),
    /// The question, and a text that goes with it.
    Claude(String, Option<String>),
    /// It listens; what is written already stays before what is said.
    Parla,
    /// Fetch what it needs for that.
    Scarica,
    /// That was all.
    Fatto,
    /// The words go into the field: that is all, or to go on by hand.
    Annulla,
    Scrivi,
    /// Ask this, as if it had been written.
    Chiedi(String),
    /// The same question for another day.
    Giorno(smooth_core::chiedi::Domanda),
    /// An earlier question of this conversation.
    Riapri(usize),
    Rimetti,
}
/// What comes back from other threads. The number is that of `turni::nuovo_turno`.
pub enum Novita {
    /// What was asked and with which text, and the answer.
    Claude(u32, String, Option<String>, Option<String>),
    Voce(u32, crate::voce::Voce),
    /// The engine is there, or why not.
    Scaricata(u32, Result<(), os::detta::Intoppo>),
    Mic(Result<[f32; os::audio::BANDS], os::audio::Sordo>),
    Avanza(u32, f32),
}

/// The apps of a scene that are not open now.
fn manca<'a>(s: &'a Scena, aperte: &HashSet<&str>) -> Vec<&'a Finestra> {
    s.finestre.iter().filter(|f| !aperte.contains(f.app.as_str())).collect()
}
fn aperte(st: &State) -> HashSet<&str> {
    st.owner.values().map(String::as_str).collect()
}
/// Right after coming back, when something that was open is gone.
pub fn scena(st: &State) -> Option<Idea> {
    let s = st.comp.mem.lasciata.as_ref()?;
    let fa = st.now - s.at;
    if !(0..4 * 86400).contains(&fa) || st.now - st.comp.rientro > 30 * 60 || manca(s, &aperte(st)).is_empty() {
        return None;
    }
    // Who works past midnight is still in the day before.
    let giorno = |t: i64| Date::of(t - 5 * 3600);
    let sera = minutes(s.at) >= 18 * 60 || minutes(s.at) < 5 * 60;
    let quando = match giorno(st.now).days() - giorno(s.at).days() {
        0 => due("Poco fa", "A while ago"),
        1 if sera => due("Ieri sera", "Last night"),
        1 => due("Ieri", "Yesterday"),
        _ => due("L'ultima volta", "Last time"),
    };
    let [x, y, w, h] = s.schermo.map(|v| v as f32);
    let disegno = s.finestre.iter().map(|f| ([(f.r[0] as f32 - x) / w.max(1.0), (f.r[1] as f32 - y) / h.max(1.0), f.r[2] as f32 / w.max(1.0), f.r[3] as f32 / h.max(1.0)], f.nome.clone()));
    Some(Idea {
        id: format!("scena{}", s.at),
        sopra: quando,
        title: if s.finestre.len() == 1 { due("Rimetto la tua finestra?", "Shall I put your window back?") } else { due("Rimetto le tue finestre?", "Shall I put your windows back?") }.into(),
        yes: (due("Rimetti tutto", "Put it all back"), Act::Comp(Cosa::Rimetti)),
        mezzo: Mezzo::Schermo(disegno.collect()),
        mood: Mood::Ieri,
        ..Default::default()
    })
}
/// Programs a microphone is on for because of a call, browsers among them.
const CHIAMANO: [&str; 17] = ["chrome", "msedge", "firefox", "brave", "opera", "vivaldi", "arc", "teams", "zoom", "skype", "discord", "whatsapp", "telegram", "slack", "webex", "facetime", "signal"];
pub fn chiama(exe: &str) -> bool {
    let nome = exe.rsplit(['\\', '/']).next().unwrap_or(exe).to_lowercase();
    CHIAMANO.iter().any(|c| nome.starts_with(c))
}
pub fn detto(id: &str, title: &str, sub: &str) -> Idea {
    Idea { id: id.into(), title: title.into(), sub: sub.into(), no: Some(risposte::niente()), ..Default::default() }
}

/// What the pill has to say of two things put together: once, and not before the apps are known.
fn forte(st: &State) -> Option<Idea> {
    puntini::puntino(st).filter(|i| !st.apps.is_empty() && !st.comp.visti.contains(&i.id))
}

impl App {
    fn ricorda(&mut self) {
        self.unsaved.comp = true;
        self.after(Tick::Save, 2000);
    }
    pub fn carta(&mut self, c: Option<Idea>) {
        self.voce_tieni();
        let k = &mut self.st.comp;
        match (&c, &k.domanda) {
            (None, _) => (k.domanda, k.aperta) = (None, None),
            // What is still going on is not an answer.
            (Some(c), Some(d)) if ![risposte::PENSA, risposte::LAVORO].contains(&c.id.as_str()) => match k.aperta {
                Some(i) => k.filo[i].1 = c.clone(),
                None => {
                    k.filo.push((d.clone(), c.clone()));
                    k.aperta = Some(k.filo.len() - 1);
                }
            },
            _ => {}
        }
        k.carta = c;
        self.dirty |= topic::PILL;
        if self.st.comp.carta.is_some() {
            self.mostra();
        }
    }
    /// The answer to one of the questions of this conversation is there again.
    fn riapri(&mut self, i: usize) {
        let Some((d, c)) = self.st.comp.filo.get(i).cloned() else { return self.carta(None) };
        (self.st.comp.domanda, self.st.comp.aperta) = (Some(d), Some(i));
        self.carta(Some(c));
    }
    /// Is its first page on show?
    fn parla(&self) -> bool {
        self.panel() == Some(&What::Assist(Assist::Rest))
    }
    /// Before every painting: whether the sun has risen, what the pill has to say, and whether the microphone is of interest.
    pub fn comp_guarda(&mut self) {
        let sole = idea::idea(&self.st).is_some();
        let punto = puntini::puntino(&self.st);
        let forte = forte(&self.st);
        let ascolta = self.parla() && self.voce_ascolta();
        let c = &mut self.st.comp;
        let nome = |i: &Option<Idea>| i.as_ref().map(|i| i.id.clone());
        if c.sole != sole || nome(&c.forte) != nome(&forte) || nome(&c.punto) != nome(&punto) {
            if nome(&c.forte) != nome(&forte) {
                c.fino = forte.as_ref().map(|_| Instant::now() + PUNTO);
            }
            c.sole = sole;
            self.dirty |= topic::PILL;
        }
        (c.punto, c.forte) = (punto, forte);
        if c.ascolta != ascolta {
            c.ascolta = ascolta;
            if ascolta {
                let link = self.link.clone();
                os::audio::hear(link.post(|v| Msg::Comp(Novita::Mic(v))));
            } else {
                os::audio::stop_hearing();
            }
        }
    }
    /// The pill has said long enough what it has put together, or it was opened.
    pub fn comp_detto(&mut self) {
        if let Some(i) = self.st.comp.forte.take() {
            self.st.comp.visti.insert(i.id);
            self.st.comp.fino = None;
            self.dirty |= topic::PILL;
        }
    }
    /// Its first page opens.
    pub fn comp_apre(&mut self) {
        self.st.claude_there = crate::claude::there();
        self.st.claude = self.st.claude.take().or_else(crate::claude::last);
        let oggi = self.st.today();
        self.st.comp.mostra = None;
        if let Some(i) = idea::idea(&self.st) {
            if let Some(id) = i.id.strip_prefix(sapevi::ID) {
                self.st.comp.mem.sapevi = Some((oggi, id.into()));
                self.ricorda();
            }
            self.mostra();
        }
    }
    /// A panel closes: the conversation is over, and news that was seen is seen. `suo`: it was the first page.
    pub fn comp_chiude(&mut self, suo: bool) {
        self.voce_lascia(false);
        self.st.comp.mostra = None;
        // What is being fetched goes on behind it.
        if self.st.comp.carta.as_ref().is_some_and(|c| c.id == risposte::LAVORO) {
            return;
        }
        let c = &mut self.st.comp;
        let parlato = c.carta.take().is_some() || !c.filo.is_empty();
        (c.domanda, c.aperta, c.copiato) = (None, None, false);
        c.filo.clear();
        c.prima.clear();
        if parlato {
            turni::nuovo_turno();
        } else if let Some(i) = idea::idea(&self.st).filter(|_| suo) {
            self.vista(&i.id);
        }
    }
    pub fn non_ora(&mut self, id: String) {
        let oggi = self.st.today();
        self.set(|c| {
            c.alerts.not_now.retain(|_, d| *d == oggi);
            c.alerts.not_now.insert(id, oggi);
        });
        self.dirty |= topic::VIEW | topic::PILL;
    }
    /// The sun sets: not again today, and a trick never again.
    fn vista(&mut self, id: &str) {
        let oggi = self.st.today();
        self.st.comp.visto(id, oggi);
        self.ricorda();
        self.non_ora(id.into());
    }
    fn mostra(&mut self) {
        self.st.comp.mostra = Some(Instant::now());
        self.dirty |= topic::PILL;
        self.after(Tick::Comp, 0);
    }
    pub fn comp_tick(&mut self) {
        if self.st.comp.via && !matches!(chiusa().as_str(), "lockapp" | "logonui" | "") {
            self.st.comp.via = false;
        }
        let c = &self.st.comp;
        // The last picture of it is painted too.
        let muove = c.mostra.is_some_and(|t| t.elapsed() < MOSTRA) || !c.avanzo.settled(Instant::now()) || c.voce.as_ref().is_some_and(|v| !v.nate.settled(Instant::now()));
        if muove && self.panel().is_some() {
            self.after(Tick::Comp, 16);
        }
        self.dirty |= topic::PILL;
    }

    /// The charger is in: no word about it any more.
    pub fn comp_presa(&mut self) {
        if self.st.comp.mem.promemoria.take().is_some() {
            self.ricorda();
        }
    }
    /// The screen goes dark or is locked, or somebody is back.
    pub fn comp_schermo(&mut self, acceso: bool) {
        if !acceso {
            self.st.comp.via = true;
            self.voce_lascia(false);
            self.guarda_finestre();
            self.lascia_scena();
        } else if self.st.comp.via {
            self.st.comp.rientro = util::local_now();
            // Whether it is still locked is known in a moment.
            self.after(Tick::Comp, 1200);
        }
    }
    pub fn comp_minuto(&mut self) {
        let ora = self.st.now;
        // One from before a restart, or with the charger in by now, is no use to anybody.
        let presa = self.st.battery.is_none_or(|b| b.plugged);
        if let Some((t, evento)) = self.st.comp.mem.promemoria.take_if(|m| presa || m.0 <= ora) {
            self.ricorda();
            if !presa && ora - t < 1800 {
                self.say(due("Attacca il caricatore", "Plug in the charger"), &evento);
            }
        }
        if !self.st.comp.via {
            self.guarda_finestre();
        } else if self.visible {
            // The lock screen was slow to go.
            self.after(Tick::Comp, 0);
        }
    }
    // Windows.

    /// The list of windows is new.
    pub fn comp_finestre(&mut self) {
        let st = &mut self.st;
        let ora: HashSet<isize> = st.wins.iter().map(|w| w.hwnd).collect();
        let Some(prima) = st.comp.finestre.replace(ora.clone()) else { return };
        if prima == ora {
            return;
        }
        let nuove: Vec<os::wins::Win> = st.wins.iter().filter(|w| !prima.contains(&w.hwnd)).cloned().collect();
        let mut app_nuove: Vec<String> = vec![];
        for w in &nuove {
            let Some(id) = st.owner.get(&w.hwnd) else { continue };
            // Of an app that had none before.
            if !app_nuove.contains(id) && !st.owner.iter().any(|(h, o)| o == id && prima.contains(h)) {
                app_nuove.push(id.clone());
            }
            let c = &mut st.comp;
            c.attese.retain(|a| a.1 > Instant::now());
            let suo = |f: &Finestra| f.app == *id;
            let nel_titolo = |f: &Finestra| f.doc.as_ref().is_some_and(|d| w.title.contains(&util::file_stem(d)));
            if let Some(i) = c.attese.iter().position(|a| suo(&a.0) && nel_titolo(&a.0)).or_else(|| c.attese.iter().position(|a| suo(&a.0))) {
                let (f, h) = (c.attese.remove(i).0, w.hwnd);
                util::thread("place", move || {
                    // It finishes opening first, and many programs look for a place of their own then.
                    std::thread::sleep(Duration::from_millis(700));
                    os::wins::put(h, f.r, f.max);
                });
            }
        }
        let oggi = st.today();
        for id in &app_nuove {
            let w = nuove.iter().find(|w| st.owner.get(&w.hwnd) == Some(id)).unwrap();
            for (parte, cosa) in [("windowscalculator", "calcolatrice"), ("windowsalarms", "orologio")] {
                if w.aumid.to_lowercase().contains(parte) {
                    st.comp.conta(cosa, oggi);
                }
            }
        }
        self.dirty |= topic::PILL;
    }
    /// How the windows stand now, for later.
    fn guarda_finestre(&mut self) {
        let st = &self.st;
        let mut v = vec![];
        for w in st.wins.iter().filter(|w| !w.minimized && !self.ours(w.hwnd)) {
            let Some(app) = st.owner.get(&w.hwnd) else { continue };
            // A program opens a document under its name, with or without what follows the dot.
            let doc = st.recent.iter().find(|r| w.title.contains(&r.0) || util::file_stem(&r.0).chars().count() > 4 && w.title.contains(&util::file_stem(&r.0)));
            // A folder has no program to open it again.
            if app == ESPLORA || v.len() == 8 {
                continue;
            }
            if let Some((r, max)) = os::wins::place(w.hwnd) {
                v.push(Finestra { app: app.clone(), nome: st.app_name(app), doc: doc.map(|d| d.1.clone()), r, max });
            }
        }
        if v.is_empty() {
            return;
        }
        let m = util::monitors();
        let (x, y) = (m.iter().map(|m| m.x).min().unwrap_or(0), m.iter().map(|m| m.y).min().unwrap_or(0));
        let (dx, dy) = (m.iter().map(|m| m.x + m.w).max().unwrap_or(1), m.iter().map(|m| m.y + m.h).max().unwrap_or(1));
        self.st.comp.ora = Some(Scena { at: util::local_now(), schermo: [x, y, dx - x, dy - y], finestre: v });
    }
    /// The last look at the windows is what somebody comes back to. Also when Windows or Swoon ends: many windows are gone by then.
    pub fn lascia_scena(&mut self) {
        let poco = self.st.streak < 600;
        let c = &mut self.st.comp;
        let Some(s) = c.ora.take() else { return };
        // A short look at the computer does not make the work of yesterday forgotten.
        if poco && c.mem.lasciata.as_ref().is_some_and(|l| l.finestre.len() > s.finestre.len()) {
            return;
        }
        c.mem.lasciata = Some(s);
        self.ricorda();
    }
    fn rimetti(&mut self) {
        let Some(s) = self.st.comp.mem.lasciata.take() else { return };
        self.ricorda();
        let v: Vec<Finestra> = manca(&s, &aperte(&self.st)).into_iter().cloned().collect();
        let fino = Instant::now() + Duration::from_secs(60);
        self.st.comp.attese = v.iter().map(|f| (f.clone(), fino)).collect();
        // Once each: a browser brings its other windows by itself.
        let mut app: Vec<&str> = vec![];
        let mut da_aprire = vec![];
        for f in &v {
            match &f.doc {
                Some(d) => da_aprire.push((true, d.clone())),
                None if !app.contains(&f.app.as_str()) => {
                    app.push(&f.app);
                    da_aprire.push((false, f.app.clone()));
                }
                None => {}
            }
        }
        self.apri(da_aprire);
    }
    /// Documents and apps, one after the other.
    fn apri(&mut self, v: Vec<(bool, String)>) {
        self.expect();
        self.close(false);
        util::thread("open", move || {
            for (doc, cosa) in v {
                if !doc {
                    os::apps::launch(&cosa, false);
                } else if Path::new(&cosa).is_file() {
                    util::open(&cosa);
                }
            }
        });
    }

    // Questions.

    /// What was written in its field.
    pub fn comp_chiede(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        self.st.comp.tardi = None;
        if self.apre_da_solo(text) {
            return;
        }
        use smooth_core::chiedi::{leggi, Domanda};
        (self.st.comp.domanda, self.st.comp.aperta) = (Some(text.into()), None);
        self.set_field(None);
        let domanda = leggi(text, self.st.today());
        if domanda == Some(Domanda::Claude) && self.st.claude_there && !self.st.asking_claude {
            self.st.asking_claude = true;
            crate::jobs::claude(&self.link);
        }
        let c = match domanda.as_ref().and_then(|d| risposte::risposta(&self.st, d)) {
            Some(c) => Some(c),
            None if self.st.asking_claude && domanda == Some(Domanda::Claude) => Some(risposte::guarda()),
            None => self.dal_pc(text).or_else(|| self.altrimenti(text)),
        };
        if c.is_some() {
            self.carta(c);
        }
    }
    /// «Apri Word» opens it, and a timer starts: there is nothing to answer.
    fn apre_da_solo(&mut self, text: &str) -> bool {
        use smooth_core::{domande, finder};
        let Some(nome) = domande::apri(text) else { return false };
        let hit = crate::search::look(&self.st, &nome).0.into_iter().find(|h| matches!(h.group, finder::APPS | finder::SETTINGS) && h.score >= 70);
        let Some(h) = hit else { return false };
        self.st.drafts.remove(&Field::Chiedi);
        let at = self.keyboard();
        self.act(h.act, at);
        true
    }
    /// Sums, timers, and what is found by its name: with the search of Start.
    fn dal_pc(&mut self, text: &str) -> Option<Idea> {
        use smooth_core::{calc, domande, finder, quickadd};
        if let Some(x) = calc::eval(&domande::conto(text), util::decimal_comma()) {
            return Some(risposte::conto(&calc::show(x)));
        }
        if let Some(s) = domande::timer(text).and_then(|t| quickadd::duration(&t)) {
            self.timer(s, false);
            return Some(detto("timer", due("Timer partito", "The timer is running"), &smooth_core::i18n::exact(s)));
        }
        // A question of many words is not the name of something.
        if text.split_whitespace().count() > 3 || text.contains('?') {
            return None;
        }
        let mut seen = HashSet::new();
        let v: Vec<_> = crate::search::look(&self.st, text).0.into_iter().filter(|h| matches!(h.group, finder::APPS | finder::SETTINGS) && h.score >= 80 && seen.insert(h.title.clone())).take(3).map(|h| (h.title, h.act)).collect();
        (!v.is_empty()).then(|| risposte::intendi(v))
    }
    fn a_claude(&mut self, domanda: String, testo: Option<String>) -> Idea {
        if self.run.hands_off {
            return risposte::claude_tace(domanda, testo);
        }
        let (turno, link) = (turni::nuovo_turno(), self.link.clone());
        let c = &mut self.st.comp;
        let (prima, chiuso) = (c.prima.clone(), c.copiato);
        c.copiato |= testo.is_some();
        util::thread("claude", move || {
            let r = crate::claude::chiedi(&domanda, testo.as_deref(), &prima, chiuso, || turni::vale(turno));
            link.send(Msg::Comp(Novita::Claude(turno, domanda, testo, r)));
        });
        risposte::pensa()
    }
    /// What this computer cannot answer: Claude Code does it here, the others in the browser.
    fn altrimenti(&mut self, text: &str) -> Option<Idea> {
        let chi = Chi::scelto(self.st.cfg.ai.ask, self.st.claude_there);
        let nomina = ["copiato", "copiata", "copiati", "appunti", "copied", "clipboard"];
        let testo = if quando::piano(text).split(' ').any(|w| nomina.contains(&w)) {
            let Some(os::clipboard::Clip::Text(t)) = os::clipboard::read(0) else { return Some(risposte::niente_testo(text)) };
            Some(t.chars().take(MOLTO).collect::<String>())
        } else {
            None
        };
        if chi == Chi::ClaudeCode {
            return Some(self.a_claude(text.into(), testo));
        }
        let incolla = testo.is_some() || chi.pagina(text).1;
        if let Some(t) = testo {
            // Never in an address.
            self.copy(&format!("{text}\n\n{t}"));
            let at = self.keyboard();
            self.act(Act::Url(chi.pagina("").0), at);
        } else {
            let at = self.keyboard();
            self.act(Act::Chiedi(chi, text.into()), at);
        }
        // The browser is in front now, and there the page is of no use.
        (self.panel().is_some()).then(|| risposte::altrove(chi, incolla))
    }

    /// Something on the page was pressed.
    pub fn comp(&mut self, c: Cosa, at: At) {
        match c {
            Cosa::Lascia => {
                turni::nuovo_turno();
                // Back to what was said before, if anything was.
                match self.st.comp.filo.len() {
                    0 => self.carta(None),
                    n => self.riapri(n - 1),
                }
            }
            Cosa::Riapri(i) => self.riapri(i),
            Cosa::Prova(a) => {
                if let Some(i) = idea::idea(&self.st) {
                    self.vista(&i.id);
                }
                self.close(true);
                self.act((*a).clone(), at)
            }
            Cosa::LoSo(id) => {
                self.vista(&format!("{}{id}", sapevi::ID));
                self.close(true);
            }
            Cosa::Presa(t, evento) => {
                self.st.comp.mem.promemoria = Some((t, evento));
                self.ricorda();
                if let Some(i) = self.st.comp.punto.clone() {
                    self.act(Act::NotNow(i.id), at);
                }
            }
            Cosa::Claude(domanda, testo) => {
                let c = self.a_claude(domanda, testo);
                self.carta(Some(c));
            }
            Cosa::Parla => self.voce_parla(),
            Cosa::Scarica => self.voce_scarica(),
            Cosa::Fatto => self.voce_finisce(true),
            Cosa::Annulla => self.voce_lascia(false),
            Cosa::Scrivi => self.voce_lascia(true),
            Cosa::Chiedi(t) => self.comp_chiede(&t),
            Cosa::Giorno(d) => {
                if let Some(c) = risposte::risposta(&self.st, &d) {
                    self.carta(Some(c));
                }
            }
            Cosa::Rimetti => self.rimetti(),
        }
    }
    pub fn comp_msg(&mut self, n: Novita) {
        let vale = turni::vale;
        match n {
            Novita::Claude(t, domanda, testo, r) if vale(t) => {
                let c = match r {
                    Some(r) => {
                        let v = &mut self.st.comp.prima;
                        v.push((domanda, r.clone()));
                        // Enough to understand the next question.
                        v.drain(..v.len().saturating_sub(3));
                        risposte::di_claude(&r)
                    }
                    None => risposte::claude_tace(domanda, testo),
                };
                self.carta(Some(c));
            }
            Novita::Voce(t, v) => self.voce_msg(t, v),
            Novita::Scaricata(t, r) if vale(t) => self.voce_scaricata(r),
            Novita::Mic(v) => {
                let c = &mut self.st.comp;
                if !c.ascolta {
                    return;
                }
                let livelli = v.unwrap_or_default();
                if c.voce.is_some() {
                    self.voce_mic(v);
                }
                for s in &mut self.screens {
                    s.sente(&livelli, Duration::from_millis(60));
                }
            }
            Novita::Avanza(t, v) if vale(t) => {
                self.st.comp.avanzo.go(Instant::now(), v, self.motion.follow());
                self.after(Tick::Comp, 0);
            }
            _ => {}
        }
    }
    /// On the page if that is open, or else in the pill.
    pub fn risultato(&mut self, c: Idea) {
        if self.parla() {
            self.carta(Some(c));
        } else {
            self.say(&c.title, &c.sub);
            self.st.comp.carta = None;
        }
    }
    /// The answer about Claude's limits has come in after the question.
    pub fn comp_uso(&mut self) {
        let c = &self.st.comp;
        let sua = c.carta.as_ref().is_some_and(|c| c.id == risposte::PENSA) && c.domanda.as_ref().is_some_and(|t| smooth_core::chiedi::leggi(t, self.st.today()) == Some(smooth_core::chiedi::Domanda::Claude));
        if sua {
            let c = risposte::risposta(&self.st, &smooth_core::chiedi::Domanda::Claude).unwrap_or_else(|| detto("risposta", due("Non riesco a saperlo", "I cannot find out"), due("Claude Code non risponde", "Claude Code does not answer")));
            self.carta(Some(c));
        }
    }
    /// What was done, as far as a hidden function would have helped with it.
    pub fn comp_momento(&mut self, a: &Act, slot: crate::overlay::Slot) {
        use crate::overlay::Slot;
        let cosa = match a {
            Act::App(_) if matches!(slot, Slot::Bar(_)) => "barra",
            Act::NewWindow(_) if slot == Slot::Menu => "nuova finestra",
            Act::NoteDismiss(_) => "ignorate",
            Act::Open(What::Settings(_)) => "impostazioni",
            Act::Result(_) => "ricerche",
            Act::Toggle(What::Assist(Assist::Rest)) => "companion",
            _ => return,
        };
        let oggi = self.st.today();
        self.st.comp.conta(cosa, oggi);
    }
}
/// Of a copied text no more than this goes to anybody, in letters.
const MOLTO: usize = 60_000;
const ESPLORA: &str = "Microsoft.Windows.Explorer";

/// The program in front, in small letters.
fn chiusa() -> String {
    let h = os::wins::foreground();
    util::process_path(os::wins::pid(util::hwnd(h))).map_or(String::new(), |p| util::file_stem(&p).to_lowercase())
}
/// For the pictures of `--render`.
pub fn finta(st: &mut State, quale: &str) -> Option<()> {
    let ora = st.now;
    let detto = |st: &mut State, d: &str, c: Idea| {
        st.comp.filo.push((d.into(), c.clone()));
        (st.comp.domanda, st.comp.carta, st.comp.aperta) = (Some(d.into()), Some(c), Some(st.comp.filo.len() - 1));
    };
    // `--render "assist-chiedi piove sabato?"`: whatever is asked, from made-up data; with `/` between them one after the other.
    if let Some(testo) = quale.strip_prefix("chiedi ") {
        let oggi = st.today();
        let e = |g: i64, da: i64, a: i64, title: &str, place: &str| smooth_core::ics::Event { title: title.into(), place: place.into(), start: oggi.add(g).at(da as _), end: oggi.add(g).at(a as _), ..Default::default() };
        st.own.clear();
        st.events = vec![e(1, 510, 630, "Analisi 2", "Aula B2"), e(1, 660, 780, "Fisica", "Aula N1"), e(1, 1080, 1170, "Palestra", ""), e(1, 1230, 1380, "Cena con Marco", "Centro"), e(2, 600, 660, "Dentista", "")];
        st.battery = Some(os::power::Battery { percent: 64, charging: false, plugged: false, saver: false, minutes: Some(190) });
        st.disk.get_or_insert((88 << 30, 476 << 30));
        st.names.insert("dv".into(), "DaVinci Resolve".into());
        for (g, s) in [(0, 5400), (-1, 9000), (-2, 3600), (-7, 3600), (-8, 5400), (-9, 1800)] {
            st.screen.add(oggi.add(g), "dv", s);
        }
        for t in testo.split('/') {
            let c = match smooth_core::chiedi::leggi(t, oggi) {
                Some(d) => risposte::risposta(st, &d)?,
                None => risposte::di_claude("Perché l'aria sparpaglia il blu.\n\nLa luce del sole contiene tutti i colori. L'aria devia il blu molto più del rosso, e così lo vedi arrivare da ogni parte del cielo."),
            };
            detto(st, t, c);
        }
        return Some(());
    }
    if let Some(id) = quale.strip_prefix("sapevi-") {
        st.comp.mem.sapevi = Some((st.today(), id.into()));
        return Some(());
    }
    match quale {
        "puntini" | "pioggia" => {
            let e = |tra: i64, dura: i64, title: &str, place: &str| vec![smooth_core::ics::Event { title: title.into(), place: place.into(), start: ora + tra * 60, end: ora + (tra + dura) * 60, ..Default::default() }];
            st.own.clear();
            if quale == "puntini" {
                (st.events, st.battery) = (e(80, 120, "Lezione", ""), Some(os::power::Battery { percent: 24, charging: false, plugged: false, saver: false, minutes: Some(50) }));
            } else {
                st.events = e(91, 60, "Concerto", "Teatro");
                let w = st.weather.as_mut()?;
                w.hours.iter_mut().for_each(|h| (h.2, h.3) = (smooth_core::feeds::Sky::Cloudy, 5.0));
                w.hours[0].0 = (minutes(ora) / 60) as u8;
                w.hours.iter_mut().skip(1).take(2).for_each(|h| h.3 = 80.0);
            }
            st.comp.punto = puntini::puntino(st);
            st.comp.forte = st.comp.punto.clone();
        }
        "scena" => {
            let fin = |app: &str, nome: &str, r| Finestra { app: app.into(), nome: nome.into(), doc: None, r, max: false };
            st.comp.rientro = ora;
            let finestre = vec![fin("a", "Montaggio", [60, 60, 1000, 800]), fin("b", "Clip", [1000, 110, 800, 430]), fin("c", "Note", [860, 480, 700, 400])];
            st.comp.mem.lasciata = Some(Scena { at: ora - 20 * 3600, schermo: [0, 0, 1920, 1080], finestre });
        }
        "versione" => st.update = crate::render::new_version(true),
        "detto" => detto(st, "Come funzionano i computer quantistici?", risposte::di_claude("Provano molte strade insieme.\n\nI computer quantistici usano i qubit, che possono tenere più stati alla volta. Per alcuni problemi, come simulare molecole, questo fa provare molte strade insieme.\n\nPer il lavoro di ogni giorno non sono più veloci di un PC, e oggi sbagliano ancora spesso.")),
        "lunga" => detto(st, "Spiegami la fotosintesi nei dettagli", risposte::di_claude(&format!("La fotosintesi trasforma la luce in zucchero.\n\n{}", "Le foglie prendono la luce con la clorofilla, l'acqua dalle radici e l'anidride carbonica dall'aria. Ne fanno zucchero e ossigeno.\n\n".repeat(5)))),
        "campi" => detto(st, "Riassumi quello che ho copiato", risposte::di_claude("La riunione passa a giovedì.\n\nQuando: giovedì alle 17\nDove: stessa aula\nPorta: le stampe")),
        "foglio" => detto(st, "Rispondi che arrivo tardi", risposte::di_claude("Ecco una risposta gentile.\n\n<foglio>Ciao, grazie dell'avviso. Giovedì arrivo dieci minuti dopo le 17, porto io le stampe.</foglio>")),
        "lettera" => detto(st, "Scrivi una lettera al professore", risposte::di_claude(&format!("Ecco la lettera.\n\n<foglio>Gentile professore,\n\n{}\n\nCordiali saluti</foglio>", "le scrivo per chiedere un rinvio della consegna di fisica, perché il laboratorio è rimasto chiuso. ".repeat(4)))),
        "pensa" => (st.comp.domanda, st.comp.carta, st.comp.aperta) = (Some("Perché il cielo è blu?".into()), Some(risposte::pensa()), None),
        "tace" => detto(st, "Perché il cielo è blu?", risposte::claude_tace(String::new(), None)),
        "vuoto" => detto(st, "Riassumi quello che ho copiato", risposte::niente_testo("")),
        "conto" => detto(st, "Quanto fa 12 per 8?", risposte::conto("96")),
        "intendi" => detto(st, "Sfondo", risposte::intendi(vec![("Sfondo".into(), Act::None), ("Colori e tema".into(), Act::None)])),
        "lavoro" => {
            st.comp.avanzo = Animated::new(0.62);
            st.comp.carta = Some(crate::voce::scarico());
        }
        _ => return None,
    }
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::views::puntini::tests::alle;

    #[test]
    fn rimette_solo_quello_che_manca() {
        let mut st = alle(9, 0);
        st.comp.rientro = st.now;
        let f = |app: &str| Finestra { app: app.into(), nome: app.to_uppercase(), doc: None, r: [0, 0, 960, 540], max: false };
        let titolo = |st: &State| scena(st).map(|i| (i.sopra, i.title));
        assert_eq!(titolo(&st), None);
        st.comp.mem.lasciata = Some(Scena { at: st.now - 12 * 3600, schermo: [0, 0, 1920, 1080], finestre: vec![f("a"), f("b")] });
        assert_eq!(titolo(&st), Some(("Last night", "Shall I put your windows back?".into())));
        assert!(matches!(&scena(&st).unwrap().mezzo, Mezzo::Schermo(v) if v[0].0 == [0.0, 0.0, 0.5, 0.5]));
        st.owner.insert(1, "a".into());
        let s = st.comp.mem.lasciata.clone().unwrap();
        assert_eq!(manca(&s, &aperte(&st)).len(), 1, "what is open is left where it is");
        st.owner.insert(2, "b".into());
        assert_eq!(titolo(&st), None);
        st.owner.clear();
        st.comp.rientro = st.now - 3600;
        assert_eq!(titolo(&st), None, "at work for an hour already");
        st.comp.rientro = st.now;
        st.comp.mem.lasciata.as_mut().unwrap().at -= 5 * 86400;
        assert_eq!(titolo(&st), None, "too long ago");
    }
    #[test]
    fn riconosce_una_chiamata() {
        assert!(chiama(r"C:\Program Files\Google\Chrome\Application\chrome.exe") && chiama("Zoom.exe") && !chiama(r"C:\zoom\WindowsCamera.exe"));
    }
    #[test]
    fn la_memoria_vecchia_si_legge_ancora() {
        // That of 1.4, with reminders and proposals, which are gone.
        let m: Memoria = serde_json::from_str(r#"{"memo":[{"quando":"Casa","cosa":"x"}],"casa":"wifi","altrove":[],"casa_vista":5,"sapute":["rotella"],"domande":{},"proposta":null,"aperture":[]}"#).unwrap();
        assert!(m.sapute.contains("rotella") && m.promemoria.is_none() && m.lasciata.is_none());
        let m = Memoria { promemoria: Some((5, "Lezione".into())), ..Default::default() };
        let n: Memoria = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
        assert_eq!(n.promemoria, m.promemoria);
    }
}
