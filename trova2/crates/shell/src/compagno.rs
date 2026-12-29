//! The companion at length: what it keeps in mind, what it is talking over with the user, and what it does about it.
//! It says one thing at a time, in the place of `views::idea`; there are no pages of its own.
use crate::acts::At;
use crate::app::{App, Tick};
use crate::jobs::Msg;
use crate::state::*;
use crate::ui::{bytes, g};
use crate::views::carta::Mezzo;
use crate::views::idea::{self, Idea};
use crate::views::{risposte, sapevi, topic, trova::due};
use serde::{Deserialize, Serialize};
use smooth_compose::sea::Mood;
use smooth_core::date::{minutes, Date};
use smooth_core::i18n::{capital, weekday};
use smooth_core::quando::{self, Memo, Quando};
use smooth_core::stash::StashKind;
use smooth_motion::{Animated, Spring};
use smooth_platform as os;
use smooth_platform::converti;
use smooth_platform::util;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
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
    pub memo: Vec<Memo>,
    /// The Wi-Fi at home, as the user has said, and those that are not.
    pub casa: Option<String>,
    pub altrove: Vec<String>,
    /// When it was last connected to that of home.
    pub casa_vista: i64,
    /// The hidden functions that were told, and the one of the day.
    pub sapute: BTreeSet<String>,
    pub sapevi: Option<(Date, String)>,
    pub lasciata: Option<Scena>,
    /// Which app was opened on which day at which hour, for five weeks.
    pub aperture: Vec<(Date, u8, String)>,
}
/// What the pill says of an idea that is worth it.
#[derive(Clone, Debug, PartialEq)]
pub struct Forte {
    pub id: String,
    pub glyph: char,
    pub title: String,
    pub sub: String,
    pub why: String,
}
/// Something to record with is open: which app (nothing: the camera is on), and since when.
#[derive(Clone, Debug, PartialEq)]
pub struct Regia {
    pub app: Option<String>,
    pub da: i64,
}
pub struct Ciak {
    pub inizio: Instant,
    /// The same in UTC, to find the film.
    pub at: i64,
    pub app: Option<String>,
    /// Who wrote meanwhile, and what is to be said afterwards.
    pub arrivate: Vec<String>,
    pub dopo: Vec<String>,
}

pub struct Compagno {
    pub mem: Memoria,
    /// What is being talked over; it stands before any idea.
    pub carta: Option<Idea>,
    pub forte: Option<Forte>,
    /// Ideas that were on show; the pill does not repeat them.
    visti: HashSet<String>,
    /// What happened today and how often, for `sapevi`.
    momenti: HashMap<&'static str, (Date, u32)>,
    /// Windows waits to start again.
    pub riavvio: bool,
    pub regia: Option<Regia>,
    pub ciak: Option<Ciak>,
    /// Whether there is a microphone, once that is known, and whether it was heard.
    pub mic: Option<bool>,
    pub sentito: bool,
    ascolta: bool,
    /// Somebody is speaking to it, or was just now; it stands before everything else.
    pub voce: Option<crate::voce::Ascolto>,
    /// The turn before, whose last words may still come.
    pub tardi: Option<crate::voce::Tardi>,
    /// What was asked last, as long as its answer is there.
    pub domanda: Option<String>,
    /// The pointer or the keyboard is on its page.
    pub vicino: bool,
    /// Since when something is being shown.
    pub mostra: Option<Instant>,
    /// How far the work is, 0–1.
    pub avanzo: Animated,
    /// The files that were dropped.
    file: Vec<String>,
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
            forte: None,
            visti: HashSet::new(),
            momenti: HashMap::new(),
            riavvio: false,
            regia: None,
            ciak: None,
            mic: None,
            sentito: false,
            ascolta: false,
            voce: None,
            tardi: None,
            domanda: None,
            vicino: false,
            mostra: None,
            avanzo: Animated::new(0.0),
            file: vec![],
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

/// What can be done with a file.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Azione {
    Leggero,
    Audio,
    Jpg,
    Rimpicciolisci,
    Riassumi,
    Testo,
    Appunti,
}
/// What the companion is told to do.
#[derive(Clone)]
pub enum Cosa {
    /// Enough of what is being talked over; what is still going on stops.
    Lascia,
    Mostra,
    /// A function that was just explained; it is known now.
    Prova(Rc<Act>),
    LoSo(&'static str),
    /// Remind me of the charger at that time, for the sake of this event.
    Presa(i64, String),
    /// All reminders go; first it asks.
    Togli(bool),
    /// Whether this Wi-Fi is that of home.
    Casa(bool),
    /// The question, and a text that goes with it.
    Claude(String, Option<String>),
    /// It listens; what is written already stays before what is said.
    Parla,
    /// Fetch what it needs for that.
    Scarica,
    /// That was all.
    Fatto,
    /// Read again and found good.
    Manda,
    /// The words go into the field: that is all, or to go on by hand.
    Annulla,
    Scrivi,
    /// The question above the answer.
    Ridomanda,
    /// Ask this, as if it had been written.
    Chiedi(String),
    /// The same question for another day.
    Giorno(smooth_core::chiedi::Domanda),
    /// The moment that was missing, and what for.
    Ricorda(Quando, String),
    /// Not that one after all.
    Dimentica(Memo),
    File(Azione),
    Ciak,
    Fine,
    Rimetti,
    Apri(Vec<String>),
}
/// What comes back from other threads. The number is that of `converti::nuovo_turno`.
pub enum Novita {
    Riavvio(bool),
    /// The answer, or the question again.
    Claude(u32, Result<String, (String, Option<String>)>),
    Voce(u32, crate::voce::Voce),
    /// The engine is there, or why not.
    Scaricata(u32, Result<(), os::detta::Intoppo>),
    Mic(Result<[f32; os::audio::BANDS], os::audio::Sordo>),
    /// So heavy are the files, and so heavy would the light film be.
    Stima(u32, u64, Option<u64>),
    Avanza(u32, f32),
    Fatto(u32, Result<Vec<PathBuf>, &'static str>),
    Testo(u32, bool, Option<String>),
    Video(String),
}

fn file_name(p: &str) -> String {
    Path::new(p).file_name().map_or(p.into(), |n| n.to_string_lossy().into_owned())
}

// Proposals. Those of the battery, the weather and Windows are in `views::puntini`.

/// While something is being recorded.
pub fn ciak(st: &State) -> Option<Idea> {
    st.comp.ciak.as_ref()?;
    Some(Idea {
        id: "ciak".into(),
        title: due("Silenzio, si gira", "Quiet, we are rolling").into(),
        sub: due("Non ti disturbo finché non finisci", "I will not disturb you until you are done").into(),
        yes: (due("Ho finito", "I am done"), Act::Comp(Cosa::Fine)),
        no: Some(("", Act::None)),
        ..Default::default()
    })
}
pub fn regia(st: &State) -> Option<Idea> {
    let r = st.comp.regia.as_ref()?;
    let chi = r.app.as_ref().map_or(due("La fotocamera", "The camera").to_string(), |a| st.app_name(a));
    Some(Idea {
        id: format!("regia{}", r.da),
        title: due("Stai per registrare?", "About to record?").into(),
        sub: due("Ho controllato io", "I have checked everything").into(),
        yes: (due("Ciak", "Action"), Act::Comp(Cosa::Ciak)),
        mezzo: Mezzo::Controlli,
        // The Snipping Tool is mostly for pictures: there it only speaks when asked.
        forte: r.app.as_ref().is_none_or(|a| !["snipping", "screensketch"].iter().any(|s| a.to_lowercase().contains(s))).then(|| (g::CAMERA, due("{}: serve a registrare.", "{}: made for recording.").replace("{}", &chi))),
        ..Default::default()
    })
}
/// There is something to say at home, and nobody has said yet where that is.
pub fn casa(st: &State) -> Option<Idea> {
    let m = &st.comp.mem;
    let serve = m.casa.is_none() && m.memo.iter().any(|m| m.quando == Quando::Casa);
    if !serve || !st.net.online || !st.net.wireless || st.net.name.is_empty() || m.altrove.contains(&st.net.name) {
        return None;
    }
    Some(Idea {
        id: format!("casa{}", st.net.name),
        title: due("Questa è casa?", "Is this home?").into(),
        sub: due("Sei sul Wi-Fi {}", "You are on the Wi-Fi {}").replace("{}", &st.net.name),
        yes: (due("Sì, è casa", "Yes, it is"), Act::Comp(Cosa::Casa(true))),
        no: Some((due("No", "No"), Act::Comp(Cosa::Casa(false)))),
        ..Default::default()
    })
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
        0 => due("Poco fa", "A while ago").to_string(),
        1 if sera => due("Ieri sera", "Last night").into(),
        1 => due("Ieri", "Yesterday").into(),
        _ => capital(weekday(giorno(s.at).weekday())),
    };
    let n = s.finestre.len();
    let quante = if n == 1 { due("una finestra", "one window").to_string() } else { due("{} finestre", "{} windows").replace("{}", &n.to_string()) };
    let [x, y, w, h] = s.schermo.map(|v| v as f32);
    let disegno = s.finestre.iter().map(|f| ([(f.r[0] as f32 - x) / w.max(1.0), (f.r[1] as f32 - y) / h.max(1.0), f.r[2] as f32 / w.max(1.0), f.r[3] as f32 / h.max(1.0)], f.nome.clone()));
    let prima = &s.finestre[0];
    Some(Idea {
        id: format!("scena{}", s.at),
        title: due("Eri su {}", "You were on {}").replace("{}", &prima.doc.as_deref().map_or(prima.nome.clone(), file_name)),
        sub: format!("{quando}, {quante}"),
        yes: (due("Rimetti tutto", "Put it all back"), Act::Comp(Cosa::Rimetti)),
        mezzo: Mezzo::Schermo(disegno.collect()),
        forte: Some((g::WINDOW, due("C'erano finestre aperte che ora mancano.", "Windows that were open are gone.").into())),
        ..Default::default()
    })
}
/// The apps opened at about this hour on this weekday, three weeks in a row.
fn solite(aperture: &[(Date, u8, String)], day: Date, ora: u8) -> Vec<String> {
    let allora = |app: &str, sett: i64| aperture.iter().any(|a| a.2 == app && a.0 == day.add(-7 * sett) && a.1.abs_diff(ora) <= 1);
    let mut v: Vec<String> = vec![];
    for (_, _, app) in aperture.iter().filter(|a| a.0 == day.add(-7)) {
        if !v.contains(app) && (1..=3).all(|s| allora(app, s)) {
            v.push(app.clone());
        }
    }
    v
}
pub fn abitudine(st: &State) -> Option<Idea> {
    let (oggi, su) = (st.today(), aperte(st));
    let ora = (minutes(st.now) / 60) as u8;
    let v: Vec<String> = solite(&st.comp.mem.aperture, oggi, ora).into_iter().filter(|a| !su.contains(a.as_str())).take(4).collect();
    // One app alone is quicker on the bar.
    if v.len() < 2 {
        return None;
    }
    let nomi: Vec<String> = v.iter().map(|a| st.app_name(a)).collect();
    let (ultimo, primi) = nomi.split_last()?;
    Some(Idea {
        id: "abitudine".into(),
        title: due("{}, il solito?", "{}, the usual?").replace("{}", &capital(weekday(oggi.weekday()))),
        sub: format!("{} {} {ultimo}", primi.join(", "), due("e", "and")),
        yes: (due("Aprili", "Open them"), Act::Comp(Cosa::Apri(v))),
        ..Default::default()
    })
}

/// With what people record. One place for all of them: a part of the name of the program or of the id of the app.
const REGISTRANO: [&str; 14] = ["obs64", "obs32", "obsproject", "windowscamera", "snippingtool", "screensketch", "clipchamp", "camtasia", "streamlabs", "bandicam", "capcut", "sharex", "screenrec", "audacity"];
/// Programs the camera is on for because of a call, browsers among them.
const CHIAMANO: [&str; 17] = ["chrome", "msedge", "firefox", "brave", "opera", "vivaldi", "arc", "teams", "zoom", "skype", "discord", "whatsapp", "telegram", "slack", "webex", "facetime", "signal"];
pub fn chiama(exe: &str) -> bool {
    let nome = exe.rsplit(['\\', '/']).next().unwrap_or(exe).to_lowercase();
    CHIAMANO.iter().any(|c| nome.starts_with(c))
}
fn registra(w: &os::wins::Win) -> bool {
    let nome = format!("{} {}", util::file_stem(&w.exe), w.aumid).to_lowercase();
    REGISTRANO.iter().any(|r| nome.contains(r))
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Genere {
    Video,
    Foto,
    Documento,
    Altro,
}
fn genere(p: &str) -> Genere {
    let e = Path::new(p).extension().unwrap_or_default().to_string_lossy().to_lowercase();
    match e.as_str() {
        "mp4" | "mov" | "mkv" | "avi" | "wmv" | "m4v" | "webm" | "mts" => Genere::Video,
        "jpg" | "jpeg" | "png" | "heic" | "heif" | "bmp" | "tif" | "tiff" | "webp" | "avif" => Genere::Foto,
        "pdf" | "docx" | "doc" | "txt" | "md" | "pptx" | "rtf" | "odt" | "csv" | "tex" => Genere::Documento,
        _ => Genere::Altro,
    }
}
/// What makes sense for these files. `stima`: how heavy the light film would be, `peso`: how heavy they are.
fn azioni(file: &[String], peso: u64, stima: Option<u64>, claude: bool) -> Vec<(&'static str, String, Act)> {
    let tipo = file.first().map(|f| genere(f)).filter(|t| file.iter().all(|f| genere(f) == *t)).unwrap_or(Genere::Altro);
    let uno = file.len() == 1;
    let mut v = vec![];
    let mut metti = |nome, dopo: String, a| v.push((nome, dopo, Act::Comp(Cosa::File(a))));
    match tipo {
        Genere::Video => {
            // Only where it helps.
            if stima.is_none_or(|s| s < peso / 10 * 9) {
                metti(due("Rendilo leggero", "Make it light"), stima.map_or(String::new(), |s| format!("{} {}", due("circa", "about"), bytes(s))), Azione::Leggero);
            }
            metti(due("Tieni solo l'audio", "Keep only the sound"), String::new(), Azione::Audio);
        }
        Genere::Foto => {
            if !file.iter().all(|f| ["jpg", "jpeg"].iter().any(|e| f.to_lowercase().ends_with(e))) {
                metti(due("Trasforma in JPG", "Make it a JPG"), due("si apre ovunque", "opens everywhere").into(), Azione::Jpg);
            }
            metti(due("Rendila leggera", "Make it light"), String::new(), Azione::Rimpicciolisci);
        }
        Genere::Documento if uno => {
            if claude {
                metti(due("Riassumi", "Sum it up"), due("con Claude", "with Claude").into(), Azione::Riassumi);
            }
            metti(due("Copia il testo", "Copy the text"), String::new(), Azione::Testo);
        }
        _ => {}
    }
    metti(if uno { due("Mettilo negli Appunti", "Keep it in the clipboard") } else { due("Mettili negli Appunti", "Keep them in the clipboard") }, String::new(), Azione::Appunti);
    v
}
fn peso(file: &[String]) -> u64 {
    file.iter().filter_map(|f| std::fs::metadata(f).ok()).filter(|m| m.is_file()).map(|m| m.len()).sum()
}
/// `Clip.mov`, or `3 file`, with what can be done.
fn carta_file(file: &[String], peso: u64, stima: Option<u64>, claude: bool) -> Idea {
    Idea {
        id: format!("file{}", file.first().map_or("", |f| f.as_str())),
        title: if let [uno] = file { file_name(uno) } else { due("{} file", "{} files").replace("{}", &file.len().to_string()) },
        sub: if peso > 0 { bytes(peso) } else { due("Cosa ne faccio?", "What shall I do?").into() },
        mood: Mood::Hello,
        mezzo: Mezzo::Azioni(azioni(file, peso, stima, claude)),
        ..Default::default()
    }
}
/// While a file is held over it.
fn qui() -> Idea {
    Idea { id: "qui".into(), title: due("Lascialo cadere qui", "Drop it here").into(), sub: due("Video, foto o documenti", "Films, pictures or documents").into(), ..Default::default() }
}
pub fn detto(id: &str, title: &str, sub: &str) -> Idea {
    Idea { id: id.into(), title: title.into(), sub: sub.into(), no: Some(risposte::niente()), ..Default::default() }
}

/// What the pill has to say: once, until it was seen.
pub fn forte(st: &State) -> Option<Forte> {
    // Until the apps are known nobody can say what is missing.
    let i = idea::current(st).filter(|i| !st.apps.is_empty() && !st.comp.visti.contains(&i.id))?;
    let (glyph, why) = i.forte?;
    Some(Forte { id: i.id, glyph, title: i.title, sub: i.sub, why })
}

impl App {
    /// A file is being made lighter.
    pub fn lavora(&self) -> bool {
        self.st.comp.carta.as_ref().is_some_and(|c| c.id == "lavoro")
    }
    fn ricorda(&mut self) {
        self.unsaved.comp = true;
        self.after(Tick::Save, 2000);
    }
    pub fn carta(&mut self, c: Option<Idea>) {
        if c.is_none() {
            self.st.comp.domanda = None;
        }
        // Something else is to be seen, such as a file that was dropped.
        self.voce_tieni();
        self.st.comp.carta = c;
        self.dirty |= topic::PILL;
        if self.st.comp.carta.is_some() {
            self.mostra();
        }
    }
    /// The signs in the sky of an answer are there while somebody is near.
    pub fn comp_vicino(&mut self) {
        use crate::overlay::Slot;
        let qui = self.st.comp.carta.is_some() && self.parla() && (matches!(self.hover, Some((_, Slot::Sheet, _))) || matches!(self.focus, Some((_, Slot::Sheet, _))));
        if self.st.comp.vicino != qui {
            self.st.comp.vicino = qui;
            self.dirty |= topic::PILL;
        }
    }
    /// Is its first page on show?
    fn parla(&self) -> bool {
        self.panel() == Some(&What::Assist(Assist::Rest))
    }
    /// Before every painting: what the pill has to say, and whether the microphone is of interest.
    pub fn comp_guarda(&mut self) {
        self.comp_vicino();
        let idea = idea::current(&self.st);
        let visto = self.parla();
        let c = &mut self.st.comp;
        if let Some(i) = idea.as_ref().filter(|_| visto) {
            c.visti.insert(i.id.clone());
        }
        let forte = forte(&self.st);
        if self.st.comp.forte != forte {
            self.st.comp.forte = forte;
            self.dirty |= topic::PILL;
        }
        let voce = self.voce_ascolta();
        let ascolta = visto && (voce || self.st.comp.voce.is_none() && idea.is_some_and(|i| matches!(i.mezzo, Mezzo::Controlli)));
        if self.st.comp.ascolta != ascolta {
            self.st.comp.ascolta = ascolta;
            if ascolta {
                (self.st.comp.mic, self.st.comp.sentito) = (None, false);
                let link = self.link.clone();
                os::audio::hear(link.post(|v| Msg::Comp(Novita::Mic(v))));
            } else {
                os::audio::stop_hearing();
            }
        }
    }
    /// Its first page opens.
    pub fn comp_apre(&mut self) {
        self.st.claude_there = crate::claude::there();
        self.st.claude = self.st.claude.take().or_else(crate::claude::last);
        self.st.comp.mostra = None;
        let oggi = self.st.today();
        match idea::current(&self.st) {
            Some(i) if matches!(i.mezzo, Mezzo::Schermo(_)) => self.mostra(),
            Some(i) => {
                if let Some(id) = i.id.strip_prefix(sapevi::ID) {
                    self.st.comp.mem.sapevi = Some((oggi, id.into()));
                    self.ricorda();
                }
            }
            None => {}
        }
    }
    /// A panel closes: what was said there is said.
    pub fn comp_chiude(&mut self) {
        self.voce_lascia(false);
        self.st.comp.domanda = None;
        if !self.lavora() {
            if self.st.comp.carta.take().is_some() {
                converti::nuovo_turno();
            } else if let Some(i) = idea::idea(&self.st).filter(|i| i.id.starts_with(sapevi::ID)) {
                let oggi = self.st.today();
                self.st.comp.visto(&i.id, oggi);
                self.ricorda();
            }
        }
        self.st.comp.mostra = None;
    }
    fn mostra(&mut self) {
        self.st.comp.mostra = Some(Instant::now());
        self.dirty |= topic::PILL;
        self.after(Tick::Comp, 0);
    }
    pub fn comp_tick(&mut self) {
        let c = &mut self.st.comp;
        if c.via && !matches!(chiusa().as_str(), "lockapp" | "logonui" | "") {
            c.via = false;
            self.momento_giunto(|q| *q == Quando::Torno);
        }
        let c = &self.st.comp;
        // The last picture of it is painted too.
        let muove = c.mostra.is_some_and(|t| t.elapsed() < MOSTRA) || !c.avanzo.settled(Instant::now()) || c.voce.as_ref().is_some_and(|v| !v.nate.settled(Instant::now())) || self.st.look.animations && c.carta.as_ref().is_some_and(|c| c.attende());
        if muove && self.panel().is_some() {
            self.after(Tick::Comp, 16);
        }
        self.dirty |= topic::PILL;
    }

    // Reminders of moments.

    /// Something has happened that somebody may have waited for.
    fn momento_giunto(&mut self, e: impl Fn(&Quando) -> bool) {
        let (ora, dopo): (Vec<Memo>, Vec<Memo>) = std::mem::take(&mut self.st.comp.mem.memo).into_iter().partition(|m| e(&m.quando));
        self.st.comp.mem.memo = dopo;
        if ora.is_empty() {
            return;
        }
        self.ricorda();
        let cosa = ora.into_iter().map(|m| m.cosa).collect::<Vec<_>>().join(" · ");
        match &mut self.st.comp.ciak {
            Some(k) => k.dopo.push(cosa),
            None => self.ricordato(&cosa),
        }
    }
    fn ricordato(&mut self, cosa: &str) {
        self.say(cosa, due("Me l'hai chiesto tu", "You asked me to"));
        if let Some(t) = &mut self.st.toast {
            // Not to be missed, as it will not come again.
            t.until = Instant::now() + Duration::from_secs(45);
        }
    }
    fn a_casa(&self) -> bool {
        self.st.net.online && self.st.net.wireless && self.st.comp.mem.casa.as_ref() == Some(&self.st.net.name)
    }
    /// The network has changed. shortcut: a night of sleep at home looks like a day away, as the PC notices nothing meanwhile.
    pub fn comp_rete(&mut self) {
        if self.a_casa() {
            let ora = util::local_now();
            if ora - std::mem::replace(&mut self.st.comp.mem.casa_vista, ora) > 20 * 60 {
                self.momento_giunto(|q| *q == Quando::Casa);
            }
        }
        self.dirty |= topic::PILL;
    }
    pub fn comp_presa(&mut self) {
        // And no word about the charger any more.
        self.st.comp.mem.memo.retain(|m| !matches!(m.quando, Quando::Alle(_)));
        self.momento_giunto(|q| *q == Quando::Caricatore);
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
        if self.a_casa() {
            self.st.comp.mem.casa_vista = ora;
        }
        // One from before a restart, or with the charger in by now, is no use to anybody.
        let presa = self.st.battery.is_none_or(|b| b.plugged);
        self.st.comp.mem.memo.retain(|m| !matches!(m.quando, Quando::Alle(t) if presa || t < ora - 1800));
        self.momento_giunto(|q| matches!(q, Quando::Alle(t) if *t <= ora));
        if !self.st.comp.via {
            self.guarda_finestre();
        } else if self.visible {
            // The lock screen was slow to go.
            self.after(Tick::Comp, 0);
        }
        let link = self.link.clone();
        util::thread("restart", move || link.send(Msg::Comp(Novita::Riavvio(os::power::wants_restart()))));
    }
    /// The camera went on or off.
    pub fn comp_camera(&mut self, accesa: bool) {
        let c = &mut self.st.comp;
        if accesa && c.regia.is_none() && c.ciak.is_none() {
            c.regia = Some(Regia { app: None, da: util::now() });
        } else if !accesa {
            c.regia.take_if(|r| r.app.is_none());
            if c.ciak.as_ref().is_some_and(|k| k.app.is_none()) {
                self.fine();
            }
        }
        self.dirty |= topic::PILL;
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
        let (oggi, ore) = (st.today(), (minutes(st.now) / 60) as u8);
        for id in &app_nuove {
            let w = nuove.iter().find(|w| st.owner.get(&w.hwnd) == Some(id)).unwrap();
            for (parte, cosa) in [("windowscalculator", "calcolatrice"), ("windowsalarms", "orologio")] {
                if w.aumid.to_lowercase().contains(parte) {
                    st.comp.conta(cosa, oggi);
                }
            }
            if registra(w) && st.comp.ciak.is_none() {
                st.comp.regia = Some(Regia { app: Some(id.clone()), da: util::now() });
            }
            if id != ESPLORA {
                st.comp.mem.aperture.push((oggi, ore, id.clone()));
            }
        }
        let limite = oggi.add(-35);
        st.comp.mem.aperture.retain(|a| a.0 >= limite);
        let chiusa = |a: &Option<String>| a.as_ref().is_some_and(|a| !st.owner.values().any(|o| o == a));
        let (regia, finito) = (st.comp.regia.as_ref().is_some_and(|r| chiusa(&r.app)), st.comp.ciak.as_ref().is_some_and(|k| chiusa(&k.app)));
        if regia {
            st.comp.regia = None;
        }
        if !app_nuove.is_empty() {
            let nomi: Vec<String> = app_nuove.iter().map(|a| self.st.app_name(a)).collect();
            self.momento_giunto(|q| matches!(q, Quando::Apro(x) if nomi.iter().any(|n| quando::intende(x, n))));
            self.ricorda();
        }
        if finito {
            self.fine();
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

    // Recording.

    fn fine(&mut self) {
        let Some(k) = self.st.comp.ciak.take() else { return };
        self.st.comp.regia = None;
        let c = Idea {
            id: "buona".into(),
            title: due("Buona la prima", "That is a wrap").into(),
            sub: risposte::arrivate(&k.arrivate),
            no: Some((due("Chiudi", "Close"), Act::Comp(Cosa::Lascia))),
            mood: Mood::Hello,
            ..Default::default()
        };
        let mut c = c;
        if self.to.notes.is_none() || self.st.notes_denied {
            // Nobody counted them.
            c.sub = due("Le notifiche tornano come prima", "Notifications are back as before").into();
        }
        let detto = k.dopo.join(" · ");
        if self.parla() {
            self.carta(Some(c));
        } else if detto.is_empty() {
            self.say(&c.title, &c.sub);
        }
        if !detto.is_empty() {
            self.ricordato(&detto);
        }
        self.dirty |= topic::PILL | topic::TIMER;
        let link = self.link.clone();
        util::thread("film", move || {
            // Its file is closed a moment later.
            std::thread::sleep(Duration::from_millis(1500));
            if let Some(v) = ultimo_video(k.at) {
                link.send(Msg::Comp(Novita::Video(v)));
            }
        });
    }

    // Files.

    /// They were dropped into the sea.
    pub fn comp_cade(&mut self, file: Vec<String>) {
        let turno = converti::nuovo_turno();
        let c = carta_file(&file, 0, None, self.st.claude_there);
        let (link, v) = (self.link.clone(), file.clone());
        util::thread("film", move || {
            let peso = peso(&v);
            link.send(Msg::Comp(Novita::Stima(turno, peso, None)));
            if let Some((_, b)) = v.first().filter(|f| v.len() == 1 && genere(f) == Genere::Video).and_then(|f| converti::stima(Path::new(f))) {
                link.send(Msg::Comp(Novita::Stima(turno, peso, Some(b))));
            }
        });
        self.st.comp.file = file;
        self.st.comp.domanda = None;
        self.carta(Some(c));
    }
    pub fn comp_sopra(&mut self) {
        self.st.claude_there = crate::claude::there();
        self.st.comp.domanda = None;
        self.carta(Some(qui()));
    }
    fn su_file(&mut self, a: Azione) {
        let file = self.st.comp.file.clone();
        let Some(primo) = file.first().cloned() else { return };
        if a == Azione::Appunti {
            converti::nuovo_turno();
            self.keep(StashKind::Files(file));
            return self.carta(Some(detto("tenuto", due("È negli Appunti", "It is in the clipboard"), due("Lo ritrovi con Win + V", "Win + V brings it back"))));
        }
        let turno = converti::nuovo_turno();
        let link = self.link.clone();
        self.st.comp.avanzo = Animated::new(0.0);
        let mezzo = if matches!(a, Azione::Riassumi | Azione::Testo) { Mezzo::Niente } else { Mezzo::Avanzo };
        self.carta(Some(Idea {
            id: "lavoro".into(),
            title: due("Ci lavoro", "Working on it").into(),
            sub: file_name(&primo),
            no: Some((due("Ferma", "Stop"), Act::Comp(Cosa::Lascia))),
            mood: Mood::Pensa,
            mezzo,
            ..Default::default()
        }));
        util::thread("files", move || {
            if matches!(a, Azione::Riassumi | Azione::Testo) {
                let t = os::parole::testo(Path::new(&primo)).ok();
                return link.send(Msg::Comp(Novita::Testo(turno, a == Azione::Riassumi, t)));
            }
            let quanti = file.len() as f32;
            let mut fatti = vec![];
            for (n, f) in file.iter().enumerate() {
                let da = Path::new(f);
                let nome = |piu, est| converti::nome_libero(da, piu, est);
                let up = link.clone();
                let avanza = move |v: f32| up.send(Msg::Comp(Novita::Avanza(turno, (n as f32 + v) / quanti)));
                let leggero = due(" leggero", " light");
                let (a, fatto) = match a {
                    Azione::Leggero => (nome(leggero, "mp4"), 0),
                    Azione::Audio => (nome("", "m4a"), 1),
                    Azione::Jpg => (nome("", "jpg"), 2),
                    _ => (nome(due(" leggera", " light"), "jpg"), 3),
                };
                let fatto = match fatto {
                    0 | 1 => converti::video(da, &a, fatto == 1, turno, avanza),
                    2 => converti::jpg(da, &a, 0, 0.92),
                    _ => converti::jpg(da, &a, 2048, 0.8),
                };
                if !converti::vale(turno) {
                    return;
                }
                let peso = |p: &Path| p.metadata().map_or(0, |m| m.len());
                if fatto.is_err() {
                    return link.send(Msg::Comp(Novita::Fatto(turno, Err(due("Windows non riesce ad aprirlo", "Windows cannot open it")))));
                }
                if a.to_string_lossy().contains(due(" leggera", " light")) && peso(&a) >= peso(da) {
                    // The new one is ours and no better than what was there.
                    let _ = std::fs::remove_file(&a);
                    return link.send(Msg::Comp(Novita::Fatto(turno, Err(due("È già leggera così", "It is light already")))));
                }
                link.send(Msg::Comp(Novita::Avanza(turno, (n + 1) as f32 / quanti)));
                fatti.push(a);
            }
            link.send(Msg::Comp(Novita::Fatto(turno, Ok(fatti))));
        });
    }

    // Questions.

    /// What was written in its field.
    pub fn comp_chiede(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        self.st.comp.tardi = None;
        let c = if quando::chiede(text) {
            match quando::leggi(text) {
                Some(m) => {
                    self.tieni_a_mente(m)
                }
                None if quando::senza_momento(text).is_some() => risposte::che_momento(&quando::senza_momento(text).unwrap()),
                None => Idea {
                    mezzo: Mezzo::Testo(due("Per esempio:\nquando apro Word, …\nquando torno a casa, …\nquando attacco il caricatore, …\nquando torno al PC, …", "For example:\nwhen I open Word, …\nwhen I get home, …\nwhen I plug in the charger, …\nwhen I am back at the PC, …").into(), None),
                    ..detto("quando?", due("Quando te lo dico?", "When shall I say so?"), due("Mi serve un momento del PC", "I need a moment of this PC"))
                },
            }
        } else {
            let domanda = smooth_core::chiedi::leggi(text, self.st.today());
            if domanda == Some(smooth_core::chiedi::Domanda::Claude) && self.st.claude_there && !self.st.asking_claude {
                self.st.asking_claude = true;
                crate::jobs::claude(&self.link);
            }
            match domanda.as_ref().and_then(|d| risposte::risposta(&self.st, d)) {
                Some(c) => c,
                None if self.st.asking_claude && domanda == Some(smooth_core::chiedi::Domanda::Claude) => risposte::guarda(),
                None => self.altrimenti(text),
            }
        };
        self.carta(Some(c));
        self.st.comp.domanda = Some(text.into());
        // Whoever goes on writing gets it back with the first letter.
        self.set_field(None);
    }
    /// It is remembered from now on. Returns what there is to say about it.
    fn tieni_a_mente(&mut self, m: Memo) -> Idea {
        let c = risposte::promemoria(&self.st, &m);
        if m.quando == Quando::Casa {
            // Being at home now is no arrival.
            self.st.comp.mem.casa_vista = util::local_now();
        }
        self.st.comp.mem.memo.push(m);
        self.ricorda();
        casa(&self.st).unwrap_or(c)
    }
    /// What this computer cannot answer.
    fn altrimenti(&self, text: &str) -> Idea {
        if !self.st.claude_there {
            return risposte::non_so();
        }
        let nomina = ["copiato", "copiata", "copiati", "appunti", "copied", "clipboard"];
        if !quando::piano(text).split(' ').any(|w| nomina.contains(&w)) {
            return risposte::chiede_claude(text, None);
        }
        match os::clipboard::read(0) {
            Some(os::clipboard::Clip::Text(t)) => risposte::chiede_claude(text, Some(t.chars().take(os::parole::MOLTO).collect())),
            _ => risposte::niente_testo(text),
        }
    }

    /// Something on the page was pressed.
    pub fn comp(&mut self, c: Cosa, at: At) {
        match c {
            Cosa::Lascia => {
                converti::nuovo_turno();
                self.carta(None);
            }
            Cosa::Mostra => self.mostra(),
            Cosa::Prova(a) => self.act((*a).clone(), at),
            Cosa::LoSo(id) => {
                let oggi = self.st.today();
                self.st.comp.visto(&format!("{}{id}", sapevi::ID), oggi);
                self.ricorda();
                self.dirty |= topic::PILL;
            }
            Cosa::Presa(t, evento) => {
                let quale = idea::idea(&self.st).map(|i| i.id);
                let c = self.tieni_a_mente(Memo { quando: Quando::Alle(t), cosa: due("Attacca il caricatore: {}", "Plug in the charger: {}").replace("{}", &evento) });
                if let Some(id) = quale {
                    self.act(Act::NotNow(id), at);
                }
                self.carta(Some(c));
            }
            Cosa::Togli(true) => {
                self.st.comp.mem.memo.clear();
                self.ricorda();
                self.carta(None);
            }
            Cosa::Togli(false) => {
                let v = &self.st.comp.mem.memo;
                let Some(m) = v.first() else { return };
                let (title, sub) = match v.len() {
                    1 => (due("Lo tolgo?", "Remove it?").to_string(), format!("{}: {}", quando_detto(&m.quando), m.cosa)),
                    n => (due("Li tolgo tutti e {}?", "Remove all {}?").replace("{}", &n.to_string()), due("Non te li ricorderò più", "I will not mention them again").into()),
                };
                self.carta(Some(Idea {
                    id: "togli".into(),
                    title,
                    sub,
                    yes: (due("Togli", "Remove"), Act::Comp(Cosa::Togli(true))),
                    no: Some((due("Tieni", "Keep"), Act::Comp(Cosa::Lascia))),
                    ..Default::default()
                }));
            }
            Cosa::Casa(si) => {
                let nome = self.st.net.name.clone();
                if si {
                    self.st.comp.mem.casa = Some(nome);
                    self.st.comp.mem.casa_vista = util::local_now();
                } else {
                    self.st.comp.mem.altrove.push(nome);
                }
                self.ricorda();
                let memo = self.st.comp.mem.memo.iter().rfind(|m| m.quando == Quando::Casa).filter(|_| si);
                let c = memo.map_or_else(|| detto("tengo a mente", due("Va bene", "All right"), due("Te lo richiedo su un altro Wi-Fi", "I will ask again on another Wi-Fi")), |m| risposte::promemoria(&self.st, m));
                self.carta(Some(Idea { mood: Mood::Hello, ..c }));
            }
            Cosa::Claude(domanda, testo) => {
                let turno = converti::nuovo_turno();
                self.carta(Some(risposte::pensa()));
                let link = self.link.clone();
                util::thread("claude", move || {
                    let r = crate::claude::chiedi(&domanda, testo.as_deref(), || converti::vale(turno));
                    link.send(Msg::Comp(Novita::Claude(turno, r.ok_or((domanda, testo)))));
                });
            }
            Cosa::Parla => self.voce_parla(),
            Cosa::Scarica => self.voce_scarica(),
            Cosa::Fatto => self.voce_finisce(true),
            Cosa::Manda => self.voce_manda(),
            Cosa::Annulla => self.voce_lascia(false),
            Cosa::Scrivi => self.voce_lascia(true),
            Cosa::Ridomanda => self.voce_domanda(),
            Cosa::Chiedi(t) => self.comp_chiede(&t),
            Cosa::Giorno(d) => {
                if let Some(c) = risposte::risposta(&self.st, &d) {
                    self.carta(Some(c));
                }
            }
            Cosa::Ricorda(quando, cosa) => {
                let c = self.tieni_a_mente(Memo { quando, cosa });
                self.carta(Some(c));
            }
            Cosa::Dimentica(m) => {
                let v = &mut self.st.comp.mem.memo;
                if let Some(i) = v.iter().rposition(|x| *x == m) {
                    v.remove(i);
                    self.ricorda();
                }
                self.carta(None);
            }
            Cosa::File(a) => self.su_file(a),
            Cosa::Ciak => {
                let c = &mut self.st.comp;
                let app = c.regia.take().and_then(|r| r.app);
                c.ciak = Some(Ciak { inizio: Instant::now(), at: util::now(), app, arrivate: vec![], dopo: vec![] });
                self.st.toast = None;
                self.dirty |= topic::PILL | topic::TIMER;
            }
            Cosa::Fine => self.fine(),
            Cosa::Rimetti => self.rimetti(),
            Cosa::Apri(v) => self.apri(v.into_iter().map(|a| (false, a)).collect()),
        }
    }
    pub fn comp_msg(&mut self, n: Novita) {
        let vale = converti::vale;
        match n {
            Novita::Riavvio(si) => {
                if self.st.comp.riavvio != si {
                    self.st.comp.riavvio = si;
                    self.dirty |= topic::PILL;
                }
            }
            Novita::Claude(t, r) if vale(t) => {
                let c = r.map_or_else(|(d, t)| risposte::claude_tace(d, t), |r| risposte::di_claude(&r));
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
                } else if v != Err(os::audio::Sordo::Muto) {
                    let (mic, sentito) = (Some(v.is_ok()), c.sentito || livelli.iter().any(|b| *b > 0.3));
                    if (c.mic, c.sentito) != (mic, sentito) {
                        (c.mic, c.sentito) = (mic, sentito);
                        self.dirty |= topic::PILL;
                    }
                }
                for s in &mut self.screens {
                    s.sente(&livelli, Duration::from_millis(60));
                }
            }
            Novita::Stima(t, peso, b) if vale(t) => {
                let c = carta_file(&self.st.comp.file, peso, b, self.st.claude_there);
                self.carta(Some(c));
            }
            Novita::Avanza(t, v) if vale(t) => {
                self.st.comp.avanzo.go(Instant::now(), v, self.motion.follow());
                self.after(Tick::Comp, 0);
            }
            Novita::Fatto(t, r) if vale(t) => {
                let c = match r {
                    Ok(v) => Idea {
                        id: "fatto".into(),
                        title: due("Fatto", "Done").into(),
                        sub: due("L'originale resta dov'è", "The original stays where it is").into(),
                        yes: v.first().map_or(("", Act::None), |p| (due("Mostra", "Show"), Act::Reveal(p.to_string_lossy().into()))),
                        no: Some((due("Chiudi", "Close"), Act::Comp(Cosa::Lascia))),
                        mood: Mood::Hello,
                        ..Default::default()
                    },
                    Err(e) => Idea { mood: Mood::No, no: Some((due("Chiudi", "Close"), Act::Comp(Cosa::Lascia))), ..detto("fatto no", due("Non ci sono riuscito", "That did not work"), e) },
                };
                self.risultato(c);
            }
            Novita::Testo(t, riassumi, r) if vale(t) => match r {
                Some(testo) if riassumi => {
                    let c = risposte::chiede_claude(due("Riassumi questo documento", "Sum up this document"), Some(testo));
                    self.risultato(c);
                }
                Some(testo) => {
                    self.copy(&testo);
                    self.risultato(detto("copiato", due("Testo copiato", "Text copied"), due("{} parole", "{} words").replace("{}", &testo.split_whitespace().count().to_string()).as_str()));
                }
                None => self.risultato(Idea { mood: Mood::No, ..detto("vuoto", due("Non trovo testo", "There is no text"), due("Forse è una scansione", "It may be a scan")) }),
            },
            Novita::Video(v) => {
                if let Some(c) = self.st.comp.carta.as_mut().filter(|c| c.id == "buona") {
                    c.yes = (due("Apri il video", "Open the film"), Act::Url(v));
                    self.dirty |= topic::PILL;
                }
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
            // A question waits for the next time.
            self.carta((c.id == "claude?").then_some(c));
        }
    }
    /// The answer about Claude's limits has come in after the question.
    pub fn comp_uso(&mut self) {
        let c = &self.st.comp;
        let sua = c.carta.as_ref().is_some_and(|c| c.id == "risposta") && c.domanda.as_ref().is_some_and(|t| smooth_core::chiedi::leggi(t, self.st.today()) == Some(smooth_core::chiedi::Domanda::Claude));
        if sua {
            let c = risposte::risposta(&self.st, &smooth_core::chiedi::Domanda::Claude).unwrap_or_else(|| Idea { mood: Mood::No, ..detto("risposta", due("Non riesco a saperlo", "I cannot find out"), due("Claude Code non risponde", "Claude Code does not answer")) });
            // It is the same page, with its numbers.
            self.st.comp.carta = Some(c);
            self.mostra();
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
impl Idea {
    /// It waits for somebody else.
    fn attende(&self) -> bool {
        matches!(&self.mezzo, Mezzo::Figure(v) if matches!(v[..], [crate::views::figure::Figura::Attesa]))
    }
}
const ESPLORA: &str = "Microsoft.Windows.Explorer";

/// The program in front, in small letters.
fn chiusa() -> String {
    let h = os::wins::foreground();
    util::process_path(os::wins::pid(util::hwnd(h))).map_or(String::new(), |p| util::file_stem(&p).to_lowercase())
}
pub fn quando_detto(q: &Quando) -> String {
    match q {
        Quando::Apro(a) => due("Quando apri {}", "When you open {}").replace("{}", &capital(a)),
        Quando::Casa => due("Quando torni a casa", "When you get home").into(),
        Quando::Caricatore => due("Quando attacchi il caricatore", "When you plug in the charger").into(),
        Quando::Torno => due("Quando torni al PC", "When you are back").into(),
        Quando::Alle(_) => due("Tra poco", "Soon").into(),
    }
}
/// The newest film among the user's own that was written since then, in the folder of films or one below it.
/// shortcut: a folder that was moved elsewhere is not looked for; then the button simply is not there.
fn ultimo_video(da: i64) -> Option<String> {
    let casa = PathBuf::from(std::env::var_os("USERPROFILE")?).join("Videos");
    let leggi = |d: &Path| std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path()).collect::<Vec<_>>();
    let mut v = leggi(&casa);
    v.extend(v.iter().filter(|p| p.is_dir()).flat_map(|p| leggi(p)).collect::<Vec<_>>());
    let quando = |p: &PathBuf| Some(p.metadata().ok()?.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs() as i64);
    v.into_iter().filter(|p| genere(&p.to_string_lossy()) == Genere::Video).filter_map(|p| Some((quando(&p)?, p))).filter(|x| x.0 >= da).max().map(|x| x.1.to_string_lossy().into_owned())
}

/// For the pictures of `--render`.
pub fn finta(st: &mut State, quale: &str) -> Option<()> {
    let fin = |app: &str, nome: &str, r| Finestra { app: app.into(), nome: nome.into(), doc: None, r, max: false };
    let video = vec![r"C:\Finta\Vacanza.mp4".to_string()];
    let ora = st.now;
    if matches!(quale, "scena" | "sapevi" | "ciak") {
        (st.events, st.own) = (vec![], vec![]);
    }
    // `--render "assist-chiedi piove sabato?"`: whatever is asked, from made-up data.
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
        let d = smooth_core::chiedi::leggi(testo, oggi)?;
        st.comp.carta = Some(risposte::risposta(st, &d)?);
        st.comp.domanda = Some(testo.into());
        return Some(());
    }
    let carta = match quale {
        "puntini" | "pioggia" | "riavvio" => {
            let e = |tra: i64, dura: i64, title: &str, place: &str| vec![smooth_core::ics::Event { title: title.into(), place: place.into(), start: ora + tra * 60, end: ora + (tra + dura) * 60, ..Default::default() }];
            st.own.clear();
            match quale {
                "puntini" => (st.events, st.battery) = (e(80, 120, "Lezione", ""), Some(os::power::Battery { percent: 24, charging: false, plugged: false, saver: false, minutes: Some(50) })),
                "riavvio" => (st.events, st.comp.riavvio) = (e(70, 60, "Riunione", ""), true),
                _ => {
                    st.events = e(91, 60, "concerto", "Teatro");
                    let w = st.weather.as_mut()?;
                    w.hours.iter_mut().for_each(|h| (h.2, h.3) = (smooth_core::feeds::Sky::Cloudy, 5.0));
                    w.hours[0].0 = (minutes(ora) / 60) as u8;
                    w.hours.iter_mut().skip(1).take(2).for_each(|h| h.3 = 80.0);
                }
            }
            return Some(());
        }
        "scena" => {
            st.comp.rientro = ora;
            let finestre = vec![fin("a", "Montaggio", [60, 60, 1100, 760]), fin("b", "Clip", [1100, 120, 760, 460]), fin("c", "Note", [980, 620, 700, 380])];
            st.comp.mem.lasciata = Some(Scena { at: ora - 20 * 3600, schermo: [0, 0, 1920, 1080], finestre });
            return Some(());
        }
        "sapevi" => {
            (0..6).for_each(|_| st.comp.conta("volume", st.today()));
            st.comp.mostra = Instant::now().checked_sub(MOSTRA);
            return Some(());
        }
        "ciak" => {
            (st.comp.regia, st.comp.mic, st.comp.sentito) = (Some(Regia { app: None, da: 0 }), Some(true), true);
            return Some(());
        }
        "gira" => {
            st.comp.ciak = Some(Ciak { inizio: Instant::now().checked_sub(Duration::from_secs(72))?, at: 0, app: None, arrivate: vec![], dopo: vec![] });
            return Some(());
        }
        "promemoria" => {
            st.comp.mem.memo = vec![Memo { quando: Quando::Casa, cosa: "Chiama Olek".into() }];
            risposte::promemoria(st, &st.comp.mem.memo[0])
        }
        "casa" => {
            st.comp.mem.memo = vec![Memo { quando: Quando::Casa, cosa: "Chiama Olek".into() }];
            casa(st)?
        }
        "risposta" => {
            st.own = vec![smooth_core::store::OwnEvent { title: "Lezione".into(), start: st.today().add(1).at(510) }, smooth_core::store::OwnEvent { title: "Concerto".into(), start: st.today().add(1).at(1080) }];
            risposte::risposta(st, &smooth_core::chiedi::Domanda::Impegni(st.today().add(1), None))?
        }
        "claude" => risposte::chiede_claude("Riassumi quello che ho copiato", Some("Ciao, la riunione di mercoledì passa a giovedì alle 17, stessa aula. Porta le stampe.".into())),
        "detto" => {
            st.comp.domanda = Some("Come funzionano i computer quantistici?".into());
            risposte::di_claude("Provano molte strade insieme.\n\nI computer quantistici usano i qubit, che possono tenere più stati alla volta. Per alcuni problemi, come simulare molecole, questo fa provare molte strade insieme.\n\nPer il lavoro di ogni giorno non sono più veloci di un PC, e oggi sbagliano ancora spesso.")
        }
        "lunga" => risposte::di_claude(&format!("La fotosintesi trasforma la luce in zucchero.\n\n{}", "Le foglie prendono la luce con la clorofilla, l'acqua dalle radici e l'anidride carbonica dall'aria. Ne fanno zucchero e ossigeno.\n\n".repeat(5))),
        "campi" => {
            st.comp.domanda = Some("Riassumi quello che ho copiato".into());
            risposte::di_claude("La riunione passa a giovedì.\n\nQuando: giovedì alle 17\nDove: stessa aula\nPorta: le stampe")
        }
        "foglio" => {
            st.comp.domanda = Some("Rispondi che arrivo tardi".into());
            risposte::di_claude("Ecco una risposta gentile.\n\n<foglio>Ciao, grazie dell'avviso. Giovedì arrivo dieci minuti dopo le 17, porto io le stampe.</foglio>")
        }
        "lettera" => risposte::di_claude(&format!("Ecco la lettera.\n\n<foglio>Gentile professore,\n\n{}\n\nCordiali saluti</foglio>", "le scrivo per chiedere un rinvio della consegna di fisica, perché il laboratorio è rimasto chiuso. ".repeat(4))),
        "pensa" => {
            (st.comp.domanda, st.comp.mostra) = (Some("Perché il cielo è blu?".into()), Some(Instant::now()));
            risposte::pensa()
        }
        "tace" => {
            st.comp.domanda = Some("Perché il cielo è blu?".into());
            risposte::claude_tace(String::new(), None)
        }
        "vuoto" => {
            st.comp.domanda = Some("Riassumi quello che ho copiato".into());
            risposte::niente_testo("")
        }
        "nonso" => {
            st.comp.domanda = Some("Perché il cielo è blu?".into());
            risposte::non_so()
        }
        "momento" => {
            st.comp.domanda = Some("Ricordami di chiamare Marco".into());
            risposte::che_momento("Chiamare Marco")
        }
        "vicino" => {
            (st.comp.vicino, st.comp.domanda) = (true, Some("Quanto spazio ho?".into()));
            risposte::risposta(st, &smooth_core::chiedi::Domanda::Spazio(false))?
        }
        "file" => carta_file(&video, 440_000_000, Some(62_000_000), true),
        "lavoro" => {
            st.comp.avanzo = Animated::new(0.62);
            Idea { id: "lavoro".into(), title: due("Ci lavoro", "Working on it").into(), sub: "Vacanza.mp4".into(), no: Some((due("Ferma", "Stop"), Act::None)), mezzo: Mezzo::Avanzo, ..Default::default() }
        }
        _ => return None,
    };
    st.comp.carta = Some(carta);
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
        let titolo = |st: &State| scena(st).map(|i| (i.title, i.sub));
        assert_eq!(titolo(&st), None);
        st.comp.mem.lasciata = Some(Scena { at: st.now - 12 * 3600, schermo: [0, 0, 1920, 1080], finestre: vec![f("a"), f("b")] });
        assert_eq!(titolo(&st), Some(("You were on A".into(), "Last night, 2 windows".into())));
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
    fn impara_dopo_tre_settimane() {
        let day = Date::new(2026, 12, 29);
        let mut v = vec![];
        for sett in 1..=3 {
            for (app, ora) in [("obs", 9), ("notes", 10), ("game", 21)] {
                v.push((day.add(-7 * sett), ora, app.to_string()));
            }
        }
        assert_eq!(solite(&v, day, 9), ["obs", "notes"]);
        assert_eq!(solite(&v, day.add(1), 9), Vec::<String>::new());
        v.retain(|a| a.0 != day.add(-14) || a.2 != "obs");
        assert_eq!(solite(&v, day, 9), ["notes"]);
    }
    #[test]
    fn a_ogni_file_le_sue_azioni() {
        let nomi = |f: &[&str], stima| azioni(&f.iter().map(|s| s.to_string()).collect::<Vec<_>>(), 100, stima, true).into_iter().map(|a| a.0).collect::<Vec<_>>().join("|");
        assert_eq!(nomi(&["a.MP4"], None), "Make it light|Keep only the sound|Keep it in the clipboard");
        assert_eq!(nomi(&["a.mp4"], Some(95)), "Keep only the sound|Keep it in the clipboard", "no lighter than it is");
        assert_eq!(nomi(&["a.heic"], None), "Make it a JPG|Make it light|Keep it in the clipboard");
        assert_eq!(nomi(&["a.jpg"], None), "Make it light|Keep it in the clipboard");
        assert_eq!(nomi(&["a.pdf"], None), "Sum it up|Copy the text|Keep it in the clipboard");
        assert_eq!(nomi(&["a.pdf", "b.mp4"], None), "Keep them in the clipboard");
        assert_eq!(nomi(&["cartella"], None), "Keep it in the clipboard");
    }
    #[test]
    fn riconosce_chi_registra() {
        assert!(chiama(r"C:\Program Files\Google\Chrome\Application\chrome.exe") && chiama("Zoom.exe") && !chiama(r"C:\zoom\WindowsCamera.exe"));
        let w = |exe: &str, aumid: &str| os::wins::Win { hwnd: 1, title: String::new(), aumid: aumid.into(), exe: exe.into(), pid: 1, minimized: false, monitor: 1 };
        assert!(registra(&w(r"C:\Program Files\obs-studio\bin\64bit\obs64.exe", "")) && registra(&w("", "Clipchamp.Clipchamp_yxz26nhyzhsrt!App")));
        assert!(!registra(&w(r"C:\Windows\notepad.exe", "")));
    }
    #[test]
    fn la_memoria_vecchia_si_legge_ancora() {
        let m: Memoria = serde_json::from_slice(b"{}").unwrap();
        assert!(m.memo.is_empty() && m.lasciata.is_none());
        let m = Memoria { memo: vec![Memo { quando: Quando::Apro("word".into()), cosa: "Salva".into() }], ..Default::default() };
        let n: Memoria = serde_json::from_str(&serde_json::to_string(&m).unwrap()).unwrap();
        assert_eq!(n.memo, m.memo);
    }
}
