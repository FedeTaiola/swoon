//! The companion beside the Windows button: a circle at rest, a pill while it has something to say, a page when opened.
//! At rest there are two states: night, and it has nothing; the sun has risen, and it has one thing. Whoever clicks gets
//! the page of what was seen before the click.
use super::bar::{percent, shot_place, spaced, volume_glyph, Flow, SHOT_ROUND};
use super::carta::{mezzo, mezzo_alto, Mezzo};
use super::idea::Idea;
use super::trova::due;
use crate::compagno::Cosa;
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_compose::sea::{self, Mood};
use smooth_core::color::Color;
use smooth_core::date::{countdown, minutes, Date};
use smooth_core::i18n::{capital, tr};
use smooth_core::tavolozza::*;
use smooth_core::{rect, Rect};

/// How wide it opens. With the tools at their narrowest this still fits beside the Windows button on a small laptop.
pub const W: f32 = 300.0;
pub const PAD: f32 = 16.0;
/// The sky and the sea over a page, and the air below them.
pub const SEA_H: f32 = 113.0;
const SOTTO: f32 = 4.0;
/// Every button of its pages, the second one beside the first, and the air above them.
pub const BUTTON: f32 = 36.0;
const NO: f32 = 86.0;
pub const TASTI: f32 = 16.0 + BUTTON;
/// The longest text while closed, and beside a second timer.
const TEXT: (f32, f32) = (216.0, 150.0);

/// How wide the mark is at rest: to the eye as large as the apps, which are square.
pub const REST: f32 = 29.0;
pub const SEA: &str = "sea:";

/// The mark of the app in a circle.
pub fn onda(ui: &Ui, r: Rect) {
    sea::marchio(ui.p, r);
}
/// The sea, which moves.
pub fn mark(ui: &mut Ui, r: Rect, mood: Mood) {
    ui.out.sprites.push(Sprite { key: SEA.into(), r, draw: Drawn::Sea(mood), magnify: false, tilt: 0.0 });
}
/// A sign on a round ground: blue, or orange when it is a warning.
fn sign(ui: &Ui, r: Rect, glyph: char, warn: bool) {
    let q = r.w / 2.0;
    if warn {
        ui.p.fill(r, q, ARANCIO);
    } else {
        ui.p.fill_slant(r, q, CELESTE, BLU);
    }
    let size = r.w * 0.54;
    // The loudspeaker stands to the left in its own box.
    let r = if g::VOLUME.contains(&glyph) { r.offset(size * 0.09, 0.0) } else { r };
    ui.p.icon(glyph, r, size, if warn { INCHIOSTRO } else { Color::WHITE });
}
/// Windows has no sign for an umbrella.
fn ombrello(ui: &Ui, r: Rect) {
    ui.p.fill_slant(r, r.w / 2.0, CELESTE, BLU);
    ui.p.vector("M5,12.2 C5,3.4 19,3.4 19,12.2 Z", (r.x, r.y), None, Color::WHITE);
    ui.p.vector("M12,12 L12,17 C12,19.4 8.6,19.4 8.6,17", (r.x, r.y), Some(1.8), Color::WHITE);
}
fn from_whom(ui: &Ui, n: &smooth_platform::notify::Note, r: Rect) {
    match Color::parse(&n.body) {
        _ if !n.aumid.is_empty() || n.face.is_some() => ui.sender(n, r),
        Some(picked) => ui.p.fill(r, r.w / 2.0, picked),
        None if n.app == smooth_core::APP => onda(ui, r),
        None => sign(ui, r, g::BELL, false),
    }
}
fn ring(ui: &Ui, r: Rect, t: &Timer) {
    ui.p.ring(r.cx(), r.cy(), r.w / 2.0 - 1.5, 3.0, t.left().as_secs_f32() / t.total.max(1) as f32, ui.c.accent, ui.c.track);
}
fn left(t: &Timer) -> String {
    countdown(t.left().as_secs_f32().ceil() as i64)
}
/// What a timer is doing.
fn word(t: &Timer) -> &'static str {
    match () {
        _ if t.paused.is_some() => tr("Paused"),
        _ if t.focus => tr("Focus"),
        _ => tr("Timer"),
    }
}

impl Flow<'_, '_, '_> {
    /// Two lines, as wide as they need and no wider than `most`. Where there is less room they give way.
    fn words(&mut self, title: &str, sub: &str, most: f32, col: Color) {
        let w = self.sh.measure(title, 12.5, 600, None).0.max(self.sh.measure(sub, 11.0, 400, None).0).ceil() + 2.0;
        let (w, dim) = ((w.min(most) + self.extra).max(20.0), self.c.dim);
        self.add(w, |ui, r| {
            ui.text(title, rect(r.x, 4.0, r.w, 18.0), 12.5, 600, col);
            ui.text(sub, rect(r.x, 21.0, r.w, 15.0), 11.0, 400, dim);
        });
    }
}

/// The pill while it is closed.
pub(super) fn pill(f: &mut Flow, st: &State) {
    let c = f.c;
    let now = st.pill();
    let second = st.second_timer();
    let most = if second.is_some() { TEXT.1 } else { TEXT.0 };
    if now == Pill::Idle {
        // In line with the pictures of the apps.
        let mood = if st.comp.sole { Mood::Sole } else { Mood::Calm };
        return f.add(REST, |ui, r| mark(ui, r.center(REST, REST).offset(0.0, -1.0), mood));
    }
    f.gap(8.0);
    const S: f32 = 24.0;
    match now {
        Pill::Idle => {}
        Pill::Volume => {
            let v = if st.sound.muted { 0.0 } else { st.sound.volume };
            f.add(S, |ui, r| sign(ui, r.center(S, S), volume_glyph(st), false));
            f.gap(11.0);
            let w = (112.0 + f.extra).max(20.0);
            f.add(w, |ui, r| {
                let b = rect(r.x, r.cy() - 3.0, r.w, 6.0);
                ui.p.fill(b, 3.0, c.track);
                ui.p.fill(rect(b.x, b.y, (b.w * v).max(if v > 0.0 { 6.0 } else { 0.0 }), b.h), 3.0, c.accent);
            });
            f.gap(11.0);
            f.sized(&percent(v), "100%", 12.5, 600, c.text);
        }
        Pill::Toast => {
            let Some(toast) = &st.toast else { return };
            let n = &toast.note;
            f.add(S, |ui, r| {
                let r = r.center(S, S);
                if toast.failed { sign(ui, r, g::INFO, true) } else { from_whom(ui, n, r) }
            });
            f.gap(10.0);
            let body = n.body.replace('\n', " · ");
            let title = if n.title.is_empty() { &n.app } else { &n.title };
            f.words(title, if body.is_empty() { &n.app } else { &body }, most, c.text);
        }
        Pill::Shot => {
            let Some((shot, item, place)) = st.shot.and_then(|s| Some((s, st.stash.get(s.id)?, shot_place(st)?))) else { return };
            f.add(place.w, |ui, r| {
                let r = r.center(place.w, place.h);
                match item.face().and_then(|p| st.icon(&format!("{}{p}", crate::icons::BIG))) {
                    Some(b) if !shot.away => {
                        ui.p.image(&b, r, SHOT_ROUND, 1.0);
                        ui.p.stroke(r, SHOT_ROUND, 1.0, c.line);
                    }
                    // Its place, until it is there.
                    _ => ui.p.fill(r, SHOT_ROUND, c.track),
                }
            });
            f.gap(10.0);
            f.words(tr("Screenshot"), tr("Drag it anywhere"), most, c.text);
        }
        Pill::Code => {
            let Some(k) = &st.code else { return };
            f.add(S, |ui, r| sign(ui, r.center(S, S), if k.copied { g::CHECK } else { g::KEY }, false));
            f.gap(10.0);
            if k.copied {
                f.text(due("Copiato", "Copied"), 14.0, 400, c.text);
            } else {
                f.text(&spaced(&k.digits), 16.0, 600, c.text);
                f.gap(10.0);
                f.icon(g::COPY, 14.0, c.dim);
            }
        }
        Pill::Timer => {
            let Some(t) = &st.timer else { return };
            f.add(S, |ui, r| {
                ring(ui, r.center(S, S), t);
                ui.p.icon(if t.focus { g::FOCUS } else { g::TIMER }, r, 11.0, c.dim);
            });
            f.gap(10.0);
            f.sized(&left(t), &countdown(t.total), 15.0, 600, c.text);
            f.gap(8.0);
            f.text(word(t), 12.0, 400, c.dim);
            f.gap(6.0);
            f.add(28.0, |ui, r| {
                let (gl, l) = if t.paused.is_some() { (g::PLAY, tr("Resume")) } else { (g::PAUSE, tr("Pause")) };
                ui.icon_button(r.center(28.0, 28.0), gl, l, Act::TimerPause);
            });
            return f.gap(6.0);
        }
        Pill::Next(start, title) => {
            let min = ((start - st.now + 59) / 60).clamp(0, 99) as u8;
            f.add(S, |ui, r| mark(ui, r.center(S, S), if min > 0 { Mood::Soon(min) } else { Mood::Sole }));
            f.gap(10.0);
            f.words(&title, &until(st, start), most, c.text);
        }
        Pill::Punto => {
            let Some(p) = &st.comp.forte else { return };
            f.add(S, |ui, r| match p.segno {
                Some(s) => sign(ui, r.center(S, S), s, false),
                None => ombrello(ui, r.center(S, S)),
            });
            f.gap(10.0);
            f.text(&p.title, 14.0, 400, c.text);
        }
    }
    if let Some(t) = second {
        f.gap(12.0);
        f.add(1.0, |ui, r| ui.p.fill(r.center(1.0, 20.0), 0.5, c.line));
        f.gap(9.0);
        f.add(16.0, |ui, r| ring(ui, r.center(16.0, 16.0), t));
        f.gap(6.0);
        f.sized(&left(t), &countdown(t.total), 11.0, 600, c.dim);
    }
    f.gap(15.0);
}
/// How long until it starts.
pub fn until(st: &State, start: i64) -> String {
    match (start - st.now + 59) / 60 {
        min if min > 0 => format!("{} · {}", tr("in {}").replace("{}", &format!("{min} {}", tr("min"))), st.clock(minutes(start))),
        _ => tr("now").into(),
    }
}
/// What a closed pill is called and what a click on it does.
pub fn click(st: &State) -> Option<(String, Act)> {
    let open = |s: String, a| Some((s, Act::Toggle(What::Assist(a))));
    match st.pill() {
        Pill::Idle => open(due("Assistente", "Assistant").into(), Assist::Rest),
        Pill::Volume => open(tr("Volume").into(), Assist::Volume),
        Pill::Timer => open(tr("Timer").into(), Assist::Timer),
        Pill::Next(_, title) => open(title, Assist::Next),
        Pill::Punto => open(st.comp.forte.as_ref()?.title.clone(), Assist::Punto),
        Pill::Toast => {
            let t = st.toast.as_ref()?;
            let name = format!("{}: {}. {}", t.note.app, t.note.title, t.note.body);
            match &t.to {
                To::Sender | To::Limits => open(name, Assist::Note),
                To::Update => Some((name, Act::Open(What::Update))),
            }
        }
        Pill::Shot => Some((tr("Screenshot").into(), Act::Open(What::Shot))),
        Pill::Code => Some((format!("{}: {}", tr("Copy"), st.code.as_ref()?.digits), Act::CopyCode)),
    }
}

/// What there is to show of what was asked for: a timer may have ended while it was open.
pub fn topic(st: &State, t: Assist) -> Assist {
    match t {
        Assist::Timer if st.timer.is_none() => Assist::Rest,
        Assist::Note if st.reading.is_none() => Assist::Rest,
        Assist::Next if prossimo(st).is_none() => Assist::Rest,
        Assist::Punto if st.comp.punto.is_none() => Assist::Rest,
        t => t,
    }
}
/// What begins next today: when, and what.
fn prossimo(st: &State) -> Option<(i64, String)> {
    let e = st.agenda(st.today()).into_iter().find(|e| e.0 >= st.now - 300 && minutes(e.0) != 0)?;
    Some((e.0, e.2))
}
/// Somebody speaks to it or writes, or it answers: then the whole page is sea.
pub fn dialogo(st: &State) -> bool {
    st.comp.voce.is_some() || st.comp.carta.is_some() || super::risposte::scrive(st)
}

/// The page there is, whatever has led to it: all of them are laid out in the same way.
fn foglio(st: &State, t: Assist) -> Idea {
    let niente = || Some(("", Act::None));
    match t {
        Assist::Timer => {
            let Some(t) = &st.timer else { return Idea::default() };
            let ends = if t.paused.is_some() { due("In pausa", "Paused").into() } else { format!("{} {}", due("Finisce alle", "Ends at"), st.clock(minutes(st.now + t.left().as_secs() as i64))) };
            let resta = (t.left().as_secs_f32() / t.total.max(1) as f32 * 100.0).round().clamp(0.0, 100.0) as u8;
            Idea { sopra: word(t), title: left(t), sub: ends, number: true, no: niente(), mood: Mood::Tempo(resta), ..Default::default() }
        }
        Assist::Volume => {
            let v = if st.sound.muted { 0.0 } else { st.sound.volume };
            Idea { sopra: tr("Volume"), title: percent(v), number: true, no: niente(), mood: Mood::Volume((v * 100.0).round() as u8), mezzo: Mezzo::Volume, ..Default::default() }
        }
        Assist::Next => {
            let Some((start, title)) = prossimo(st) else { return Idea::default() };
            let min = ((start - st.now + 59) / 60).clamp(0, 99) as u8;
            Idea {
                id: format!("{PRESTO}{start}"),
                title,
                sub: capital(&until(st, start)),
                yes: (due("Apri calendario", "Open calendar"), Act::Open(What::Home)),
                mood: if min > 0 { Mood::Soon(min) } else { Mood::Calm },
                ..Default::default()
            }
        }
        Assist::Punto => st.comp.punto.clone().unwrap_or_default(),
        Assist::Note => {
            let Some(n) = &st.reading else { return Idea::default() };
            let title = if n.title.is_empty() { n.app.clone() } else { n.title.clone() };
            let sub = format!("{}, {}", n.app, quando(st, n.at));
            let testo = n.body.trim().to_string();
            let mezzo = match testo {
                t if t.is_empty() => Mezzo::Niente,
                t if n.face.is_some() => Mezzo::Bolla(t),
                t => Mezzo::Testo(t),
            };
            let via = Some((due("Non ora", "Not now"), Act::Close));
            let (yes, no) = match &n.link {
                // Something that starts is only shown where it is.
                Some(path) if n.aumid.is_empty() && smooth_core::downloads::starts_something(path) => ((due("Nella cartella", "Show in folder"), Act::Reveal(path.clone())), via),
                Some(path) if n.aumid.is_empty() => ((tr("Open"), Act::Url(path.clone())), Some((due("Cartella", "Folder"), Act::Reveal(path.clone())))),
                _ if n.aumid.is_empty() => ((due("Va bene", "All right"), Act::NoteDismiss(n.id)), niente()),
                _ => ((tr("Open"), Act::NoteOpen(n.id)), via),
            };
            Idea { title, sub, yes, no, mood: Mood::Vuoto, mezzo, ..Default::default() }
        }
        Assist::Rest => super::idea::idea(st).unwrap_or_else(|| Idea { title: due("Cosa vuoi sapere?", "What would you like to know?").into(), no: niente(), ..Default::default() }),
        Assist::Screen => Idea::default(),
    }
}
/// The page of a screenshot is one of them too.
fn schermata() -> Idea {
    Idea { sopra: due("Schermata", "Screenshot"), title: due("Trascinala dove vuoi", "Drag it anywhere").into(), no: Some(("", Act::None)), mezzo: Mezzo::Schermata, ..Default::default() }
}
/// An event that was put off is called so, with its beginning.
pub const PRESTO: &str = "soon";
/// `adesso`, `5 min fa`, or the hour.
fn quando(st: &State, at: i64) -> String {
    let fa = smooth_platform::util::now() - at;
    match fa / 60 {
        _ if at == 0 || fa < 60 => due("adesso", "now").into(),
        m if m < 60 => due("{} min fa", "{} min ago").replace("{}", &m.to_string()),
        _ => st.clock(minutes(st.now - fa)),
    }
}

/// What is at the bottom of a page.
enum Fondo {
    Niente,
    Uno,
    /// Speak or write, as wide as each other.
    Domanda,
    Timer,
    Schermata,
}
fn fondo(t: Option<Assist>, i: &Idea) -> Fondo {
    match t {
        None => Fondo::Schermata,
        Some(Assist::Timer) => Fondo::Timer,
        Some(Assist::Rest) if i.id.is_empty() => Fondo::Domanda,
        _ if i.yes.0.is_empty() => Fondo::Niente,
        _ => Fondo::Uno,
    }
}
fn titolo_alto(sh: &Shared, i: &Idea) -> f32 {
    if i.number { 42.0 } else { sh.measure(&i.title, 20.0, 400, Some(W - 2.0 * PAD)).1.ceil().clamp(26.0, 78.0) }
}
fn alto(st: &State, sh: &Shared, i: &Idea, f: &Fondo) -> f32 {
    let sub = if i.sub.is_empty() { 0.0 } else { 21.0 };
    SEA_H + SOTTO + titolo_alto(sh, i) + sub + mezzo_alto(st, sh, i) + if matches!(f, Fondo::Niente) { 0.0 } else { TASTI } + PAD
}
pub fn size(st: &State, sh: &Shared, t: Assist) -> (f32, f32) {
    let h = match topic(st, t) {
        Assist::Screen => super::giornata::height(st) + 2.0 * PAD,
        Assist::Rest if dialogo(st) => super::risposte::alta(st, sh),
        t => {
            let i = foglio(st, t);
            alto(st, sh, &i, &fondo(Some(t), &i))
        }
    };
    (W, h.ceil())
}
pub fn shot_size(st: &State, sh: &Shared) -> (f32, f32) {
    (W, alto(st, sh, &schermata(), &Fondo::Schermata))
}

/// A button of a page. Light runs along the first one.
pub fn tasto(ui: &mut Ui, r: Rect, glyph: Option<char>, label: &str, kind: Kind, act: Act) {
    let c = ui.c;
    let fg = match kind {
        Kind::Primary => {
            ui.p.fill_slant(r, 8.0, CELESTE.mix(BLU, 0.25), BLU);
            Color::WHITE
        }
        Kind::Normal => {
            ui.p.fill(r, 8.0, c.track);
            c.text
        }
        Kind::Mare => {
            ui.p.fill(r, 8.0, FONDALE);
            Color::WHITE
        }
        Kind::Quiet => c.dim,
    };
    let w = ui.p.measure(label, 14.0, 400).ceil() + 2.0;
    let mut q = r.center((w + glyph.map_or(0.0, |_| 24.0)).min(r.w - 4.0), r.h);
    if let Some(g) = glyph {
        ui.p.icon(g, q.cut_left(17.0), 16.0, fg);
        q.cut_left(7.0);
    }
    ui.text(label, q, 14.0, 400, fg);
    ui.spot(r, label, 8.0, act);
}
/// Speak and write, each half.
pub fn parla_scrivi(ui: &mut Ui, r: Rect, mare: bool) {
    for ((glyph, nome, act), q) in [(g::MIC, due("Parla", "Speak"), Act::Comp(Cosa::Parla)), (g::KEYBOARD, due("Scrivi", "Write"), Act::Field(Field::Chiedi))].into_iter().zip(r.columns(2, 8.0)) {
        if mare {
            tasto(ui, q, Some(glyph), nome, Kind::Mare, act);
        } else {
            ui.p.fill(q, 8.0, ui.c.accent.alpha(0.16));
            let c = std::mem::replace(&mut ui.c.dim, ui.c.accent);
            tasto(ui, q, Some(glyph), nome, Kind::Quiet, act);
            ui.c.dim = c;
        }
    }
}
/// Who is there instead of the sun: a face with the program it writes with, or the picture of the program.
fn capo(ui: &mut Ui, n: &smooth_platform::notify::Note) {
    let (st, app) = (ui.st, IconRef::App(ui.st.sender(n)));
    let face = n.face.as_ref().and_then(|f| st.icon(&format!("{}{}", crate::icons::FACE, f.path)));
    if let Some(b) = face {
        let r = rect(198.0, 15.0, 60.0, 60.0);
        ui.p.image(&b, r, 30.0, 1.0);
        ui.p.circle(251.0, 66.0, 13.5, Color::WHITE);
        return ui.picture(&app, rect(241.0, 56.0, 20.0, 20.0));
    }
    let r = rect(198.0, 15.0, 60.0, 60.0);
    if n.aumid.is_empty() && n.link.is_none() {
        return onda(ui, r);
    }
    ui.p.fill(r, 14.0, Color::WHITE);
    match &n.link {
        Some(path) if n.aumid.is_empty() => ui.picture(&IconRef::File(path.clone()), r.center(40.0, 40.0)),
        _ => ui.picture(&app, r.center(42.0, 42.0)),
    }
}

pub fn draw(ui: &mut Ui, t: Assist) {
    let st = ui.st;
    match topic(st, t) {
        Assist::Screen => {
            let a = ui.p.area().inset(PAD, PAD);
            super::giornata::draw(ui, a)
        }
        Assist::Rest if dialogo(st) => super::risposte::draw(ui),
        t => {
            let i = foglio(st, t);
            pagina(ui, &i, fondo(Some(t), &i));
            if let (Assist::Note, Some(n)) = (t, &st.reading) {
                capo(ui, n);
            }
        }
    }
}
pub fn shot(ui: &mut Ui) {
    if ui.st.shot.is_some() {
        pagina(ui, &schermata(), Fondo::Schermata);
    }
}
fn pagina(ui: &mut Ui, i: &Idea, f: Fondo) {
    let (st, c) = (ui.st, ui.c);
    mark(ui, rect(0.0, 0.0, W, SEA_H), i.mood);
    if !i.sopra.is_empty() {
        ui.text(i.sopra, rect(PAD, 10.0, 160.0, 22.0), 14.0, 400, if i.mood == Mood::Novita { INCHIOSTRO } else { Color::WHITE });
    }
    let mut a = ui.p.area().inset(PAD, PAD);
    a.cut_top(SEA_H + SOTTO - PAD);
    let r = a.cut_top(titolo_alto(ui.p.shared(), i));
    if i.number {
        ui.text(&i.title, r, 36.0, 400, c.text);
    } else {
        ui.p.clip(rect(r.x, r.y, r.w, r.h + 4.0));
        ui.para(&i.title, rect(r.x, r.y, r.w, r.h + 4.0), 20.0, c.text);
        ui.p.unclip();
    }
    if !i.sub.is_empty() {
        ui.text(&i.sub, a.cut_top(21.0).offset(0.0, 1.0), 13.0, 400, c.dim);
    }
    let h = mezzo_alto(st, ui.p.shared(), i);
    mezzo(ui, a.cut_top(h), i);
    a.cut_top(TASTI - BUTTON);
    let mut r = a.cut_top(BUTTON);
    match f {
        Fondo::Niente => {}
        Fondo::Domanda => parla_scrivi(ui, r, false),
        Fondo::Uno => {
            let (no, less) = i.no.clone().unwrap_or((due("Non ora", "Not now"), Act::NotNow(i.id.clone())));
            if !no.is_empty() {
                let q = r.cut_right(NO);
                r.cut_right(8.0);
                tasto(ui, q, None, no, Kind::Quiet, less);
            }
            tasto(ui, r, None, i.yes.0, Kind::Primary, i.yes.1.clone());
        }
        Fondo::Timer => {
            let ferma = st.timer.as_ref().is_some_and(|t| t.paused.is_some());
            for ((label, kind, act), r) in [(if ferma { tr("Resume") } else { tr("Pause") }, Kind::Primary, Act::TimerPause), ("+5 min", Kind::Normal, Act::TimerMore(300)), (due("Ferma", "Stop"), Kind::Normal, Act::TimerStop)].into_iter().zip(r.columns(3, 8.0)) {
                tasto(ui, r, None, label, kind, act);
            }
        }
        Fondo::Schermata => {
            let Some((id, path)) = st.shot.and_then(|s| Some((s.id, st.stash.get(s.id)?.face()?.to_string()))) else { return };
            for (glyph, nome, act) in [(g::DELETE, tr("Delete"), Act::StashDelete(id)), (g::FOLDER, tr("Show in folder"), Act::Reveal(path.clone()))] {
                let q = r.cut_right(40.0);
                r.cut_right(8.0);
                ui.p.fill(q, 8.0, c.track);
                ui.p.icon(glyph, q, 17.0, c.text);
                ui.spot(q, nome, 8.0, act);
            }
            tasto(ui, r, None, due("Modifica", "Draw on it"), Kind::Primary, Act::Edit(path));
        }
    }
}

/// Who cannot see it hears this about the pill at rest.
pub fn at_rest(st: &State) -> String {
    let c_e = if st.comp.sole { due("ha una cosa per te", "there is something for you") } else { due("tutto tranquillo", "all is quiet") };
    format!("{}, {c_e}", smooth_core::i18n::long_date(Date::of(st.now)))
}
