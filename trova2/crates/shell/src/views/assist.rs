//! The assistant beside the Windows button: a circle at rest, a pill while it has something to say, a panel when opened.
use super::bar::{doing, music_color, percent, shot_place, spaced, volume_glyph, Flow, SHOT_ROUND};
use super::trova::{due, knob};
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_compose::sea::{self, Mood};
use smooth_core::color::{Color, Palette};
use smooth_core::config::{Agents, Config};
use smooth_core::date::{countdown, minutes, Date};
use smooth_core::i18n::{plural, tr};
use smooth_core::tavolozza::*;
use smooth_core::{rect, Rect};
use std::rc::Rc;

/// How wide it opens. With the tools at their narrowest this still fits beside the Windows button on a small laptop.
pub const W: f32 = 300.0;
pub const PAD: f32 = 16.0;
const HEAD: f32 = 50.0;
/// The sea over the first page, and what is said below it.
pub const SEA_H: f32 = 112.0;
const SAID: f32 = 58.0;
/// More room where a number is the news.
const NUMBER: f32 = 22.0;
/// The thin line over what it noticed, and one of the two bars.
const EDGE: f32 = 24.0;
const BAR: f32 = 20.0;
const ROW: f32 = 36.0;
/// The name of a group, and a line of what was told.
const GROUP: f32 = 26.0;
const LINE: f32 = 34.0;
const EVENT: f32 = 40.0;
pub const BUTTON: f32 = 34.0;
/// Of the words of a notification.
const TALLEST: f32 = 130.0;
/// The longest text while closed, and beside a second timer.
const TEXT: (f32, f32) = (216.0, 150.0);

/// How wide the mark is at rest: to the eye as large as the apps, which are square.
pub const REST: f32 = 29.0;
pub const SEA: &str = "sea:";

/// The mark of the app in a circle.
pub fn onda(ui: &Ui, r: Rect) {
    sea::still(ui.p, r, Mood::Calm);
}
/// The same in a mood. It moves.
fn mark(ui: &mut Ui, r: Rect, mood: Mood) {
    ui.out.sprites.push(Sprite { key: SEA.into(), r, draw: Drawn::Sea(mood), magnify: false, tilt: 0.0 });
}
/// What it is like while there is nothing to say.
fn at_ease(st: &State) -> Mood {
    if st.track.as_ref().is_some_and(|t| t.playing) {
        Mood::Music
    } else {
        Mood::Calm
    }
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
        return f.add(REST, |ui, r| mark(ui, r.center(REST, REST).offset(0.0, -1.0), at_ease(st)));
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
                match toast.mood() {
                    Some(m) => mark(ui, r, m),
                    None => from_whom(ui, n, r),
                }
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
            f.add(S, |ui, r| {
                let r = r.center(S, S);
                if k.copied {
                    mark(ui, r, Mood::Happy)
                } else {
                    sign(ui, r, g::KEY, false)
                }
            });
            f.gap(10.0);
            f.text(&spaced(&k.digits), 16.0, 600, c.text);
            f.gap(10.0);
            f.icon(if k.copied { g::CHECK } else { g::COPY }, 14.0, if k.copied { c.good } else { c.dim });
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
            f.add(S, |ui, r| mark(ui, r.center(S, S), if min > 0 { Mood::Soon(min) } else { Mood::Calm }));
            f.gap(10.0);
            f.words(&title, &until(st, start), most, c.text);
        }
        Pill::Punto => {
            let Some(p) = &st.comp.forte else { return };
            f.add(S, |ui, r| sign(ui, r.center(S, S), p.glyph, false));
            f.gap(10.0);
            f.words(&p.title, &p.sub, most, c.text);
        }
        Pill::Ciak => {
            let Some(k) = &st.comp.ciak else { return };
            let t = countdown(k.inizio.elapsed().as_secs() as i64);
            f.add(S, |ui, r| ui.p.circle(r.cx(), r.cy(), 6.0, ARANCIO));
            f.gap(8.0);
            f.sized(&t, if t.len() > 5 { "0:00:00" } else { "00:00" }, 15.0, 400, c.text);
            f.gap(8.0);
            f.text(due("notifiche zitte", "all quiet"), 12.0, 400, c.dim);
        }
        Pill::Disk => {
            f.add(S, |ui, r| sign(ui, r.center(S, S), g::DISK, true));
            f.gap(10.0);
            let free = st.disk.map_or(0, |d| d.0);
            f.words(due("Disco quasi pieno", "Disk nearly full"), &tr("{} free").replace("{}", &bytes(free)), most, c.text);
        }
        Pill::Agents => {
            let list = st.busy_agents();
            let Some(a) = list.first() else { return };
            let col = if a.phase.waits() { c.warn } else { c.text };
            f.add(S, |ui, r| match st.t3() {
                Some(a) => ui.picture(&IconRef::App(a.id.clone()), r.center(S, S)),
                None => sign(ui, r.center(S, S), g::CODE, false),
            });
            f.gap(10.0);
            let n = list.len() as u64;
            match n {
                1 => f.words(&a.title, doing(a.phase), most, col),
                _ if a.phase.waits() => f.words(&plural(n, "agent waits for you", "agents wait for you"), "T3 Code", most, col),
                _ => f.words(&plural(n, "agent at work", "agents at work"), "T3 Code", most, col),
            }
        }
        Pill::Media => {
            let Some(t) = &st.track else { return };
            f.add(S, |ui, r| match &st.cover {
                Some(k) => ui.p.image(&k.1, r.center(S, S), S / 2.0, 1.0),
                None => ui.picture(&IconRef::App(t.app.clone()), r.center(S, S)),
            });
            f.gap(10.0);
            f.words(&t.title, &t.artist, most, c.text);
            f.gap(10.0);
            f.add(24.0, |ui, r| ui.out.wave = Some((r.center(24.0, 18.0), music_color(st))));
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
        Pill::Punto => open(st.comp.forte.as_ref().map_or(String::new(), |p| format!("{} {}", p.title, p.sub)), Assist::Rest),
        Pill::Ciak => open(due("Stai registrando", "You are recording").into(), Assist::Rest),
        Pill::Disk => open(due("Disco quasi pieno", "Disk nearly full").into(), Assist::Disk),
        Pill::Toast => {
            let t = st.toast.as_ref()?;
            let name = format!("{}: {}. {}", t.note.app, t.note.title, t.note.body);
            match &t.to {
                To::Sender | To::Limits => open(name, Assist::Note),
                To::Thread(id) => Some((name, Act::Agent(id.clone()))),
                To::Update => Some((name, Act::Open(What::Update))),
            }
        }
        Pill::Shot => Some((tr("Screenshot").into(), Act::Open(What::Shot))),
        Pill::Code => Some((format!("{}: {}", tr("Copy"), st.code.as_ref()?.digits), Act::CopyCode)),
        Pill::Agents => Some(match st.busy_agents()[..] {
            [a] => (format!("{}: {}", a.title, doing(a.phase)), Act::Agent(a.id.clone())),
            _ => ("T3 Code".into(), st.t3().map_or(Act::None, |a| Act::App(a.id.clone()))),
        }),
        Pill::Media => st.track.as_ref().map(|t| (format!("{} – {}", t.title, t.artist), Act::Toggle(What::Quick(Quick::Music)))),
    }
}

/// What there is to show of what was asked for: a timer may have ended while it was open.
pub fn topic(st: &State, t: Assist) -> Assist {
    match t {
        Assist::Timer if st.timer.is_none() => Assist::Rest,
        Assist::Note if st.reading.is_none() => Assist::Rest,
        Assist::Disk if st.disk.is_none() => Assist::Rest,
        t => t,
    }
}
/// What is still to come today: when, what and where.
pub fn ahead(st: &State) -> Vec<(i64, String, String)> {
    let now = st.now;
    st.agenda(st.today()).into_iter().filter(|e| e.1 > now || e.0 >= now - 300).map(|e| (e.0, e.2, e.3)).take(4).collect()
}
fn words_height(sh: &Shared, body: &str) -> f32 {
    if body.is_empty() {
        return 0.0;
    }
    sh.measure(body, 12.5, 400, Some(W - 2.0 * PAD)).1.min(TALLEST).ceil() + 14.0
}

pub fn size(st: &State, sh: &Shared, t: Assist) -> (f32, f32) {
    let h = match topic(st, t) {
        Assist::Rest if st.comp.voce.is_some() => SEA_H - PAD + super::voce::alto(st, sh, st.comp.voce.as_ref().unwrap()),
        // Its answer is all there is.
        Assist::Rest if st.comp.carta.is_some() => super::risposte::alta(st, sh, st.comp.carta.as_ref().unwrap()),
        Assist::Rest => {
            let idea = super::idea::current(st);
            let told = if st.told.is_empty() { 0.0 } else { GROUP + LINE * st.told.len() as f32 };
            let buttons = idea.as_ref().map_or(0.0, |i| {
                let two = if i.yes.0.is_empty() && i.no.is_none() { 0.0 } else { BUTTON + 10.0 };
                two + super::carta::mezzo_alto(st, sh, i) + super::carta::piede_alto(i) + super::carta::CAMPO + if st.comp.mem.memo.is_empty() { 0.0 } else { LINE }
            });
            let buttons = if idea.is_some() { buttons } else { super::carta::CAMPO + if st.comp.mem.memo.is_empty() { 0.0 } else { LINE } };
            let timer = if st.timer.is_some() { ROW } else { 0.0 };
            let noticed = super::idea::noticed(st, idea.as_ref()).map_or(0.0, |n| EDGE + if n.bars.is_some() { 2.0 * BAR } else { LINE - 8.0 });
            let number = if idea.as_ref().is_some_and(|i| i.number) { NUMBER } else { 0.0 };
            // It begins at the very top, without a margin.
            SEA_H - PAD + SAID + number + buttons + timer + noticed + told + st.why.and_then(|i| st.told.get(i)).map_or(0.0, |t| why_height(sh, t))
        }
        Assist::Timer => HEAD + 42.0 + 8.0 + 16.0 + BUTTON,
        Assist::Volume => HEAD + 27.0 + 40.0 * st.sound.sessions.len().min(5) as f32 + if st.sound.sessions.is_empty() { 0.0 } else { 10.0 },
        Assist::Next => HEAD + EVENT * ahead(st).len().max(1) as f32 + 12.0 + BUTTON,
        Assist::Note => {
            let n = st.reading.as_ref().unwrap();
            HEAD + words_height(sh, &n.body) + BUTTON + if n.aumid.is_empty() { 0.0 } else { 8.0 + 28.0 }
        }
        Assist::Disk => HEAD + 8.0 + 16.0 + BUTTON,
        Assist::Screen => super::giornata::height(st),
    };
    (W, h + 2.0 * PAD)
}

/// The reason a line opens on, with its button.
fn why_height(sh: &Shared, t: &Told) -> f32 {
    16.0 + sh.measure(&t.why, 12.0, 400, Some(W - 2.0 * PAD - 20.0)).1.ceil() + if t.stop.is_some() { 32.0 } else { 0.0 } + 4.0
}
/// What the pill is saying right now, and why. Volume and timer come from the user: they are not news.
pub fn told(st: &State) -> Option<Told> {
    let secs = |n| due("Resta {} secondi.", "It stays for {} seconds.").replace("{}", &format!("{n}"));
    let set = |f: fn(&mut Config)| Act::Set(Rc::new(f));
    let (id, glyph, title, why, stop) = match st.pill() {
        Pill::Shot => (
            format!("shot{}", st.shot?.id),
            g::CAMERA,
            tr("Screenshot").to_string(),
            format!("{} {}", due("Hai fatto una schermata.", "You took a screenshot."), secs(st.cfg.alerts.seconds)),
            Some((due("Non offrirmi le schermate", "Do not offer screenshots").to_string(), set(|c| c.alerts.shots = false))),
        ),
        Pill::Code => {
            let k = st.code.as_ref()?;
            (
                format!("code{}", k.digits),
                g::KEY,
                format!("{} {}", tr("Code"), spaced(&k.digits)),
                format!("{} {}", due("Una notifica conteneva un codice.", "There was a code in a notification."), secs(45)),
                Some((due("Non mostrare i codici", "Do not show codes").to_string(), set(|c| c.alerts.codes = false))),
            )
        }
        Pill::Next(start, title) => (
            format!("next{start}{title}"),
            g::CALENDAR,
            title,
            due("È nel calendario e iniziava entro 15 minuti.", "It is in the calendar and was to begin within 15 minutes.").into(),
            Some((due("Non avvisarmi degli eventi", "Do not tell me about events").to_string(), set(|c| c.alerts.events = false))),
        ),
        Pill::Punto => {
            let p = st.comp.forte.as_ref()?;
            (format!("punto{}", p.id), p.glyph, format!("{} {}", p.title, p.sub), p.why.clone(), None)
        }
        Pill::Disk => {
            let day = st.today();
            (
                format!("disk{}", day.key()),
                g::DISK,
                due("Disco quasi pieno", "Disk nearly full").into(),
                due("Resta libero meno del 10% del disco.", "Less than 10% of the disk is free.").into(),
                Some((due("Non dirmelo per una settimana", "Not again for a week").to_string(), Act::Set(Rc::new(move |c| c.alerts.disk_seen = Some(day))))),
            )
        }
        Pill::Toast => {
            let t = st.toast.as_ref()?;
            let n = &t.note;
            let (why, stop) = match &t.to {
                To::Limits => (due("Un limite AI è cambiato.", "An AI limit has changed.").into(), Some((due("Non avvisarmi dei limiti", "Do not tell me about limits").to_string(), set(|c| c.ai.warn = false)))),
                To::Thread(_) => (due("Un agente di T3 Code si è fermato o ha finito.", "An agent of T3 Code has stopped or is done.").into(), Some((due("Non parlarmi degli agenti", "Do not tell me about agents").to_string(), set(|c| c.alerts.agents = Agents::Off)))),
                To::Update => (due("Riguarda la versione di Swoon.", "It is about the version of Swoon.").into(), None),
                To::Sender if n.aumid.is_empty() && n.link.is_some() => (
                    due("Uno scaricamento è finito.", "A download is complete.").to_string(),
                    Some((due("Non dirmi dei file scaricati", "Do not tell me about downloads").to_string(), set(|c| c.alerts.downloads = false))),
                ),
                To::Sender if n.aumid.is_empty() => (due("È la risposta a qualcosa che hai fatto o avviato.", "It is the answer to something you did or started.").to_string(), None),
                To::Sender => (
                    due("{} è tra le app che possono parlare.", "{} is one of the apps that may speak.").replace("{}", &n.app),
                    Some((format!("{} {}", due("Zittisci", "Mute"), n.app), Act::Hush(n.aumid.clone()))),
                ),
            };
            (format!("note{}{}{}", n.id, n.at, n.title), g::BELL, if n.title.is_empty() { n.app.clone() } else { n.title.clone() }, why, stop)
        }
        _ => return None,
    };
    Some(Told { id, glyph, title, at: st.now, why, stop })
}
fn group(ui: &Ui, a: &mut Rect, name: &str) {
    ui.text(name, rect(a.x, a.y + 6.0, a.w, 16.0), 11.0, 400, ui.c.dim);
    a.cut_top(GROUP);
}

/// The way back to the first page, on all the others.
pub fn back(ui: &mut Ui, r: Rect) {
    ui.icon_button(r.center(30.0, 30.0), g::BACK, tr("Back"), Act::Open(What::Assist(Assist::Rest)));
}
/// The way back, a sign and two lines. Returns where the sign is.
fn page(ui: &mut Ui, a: &mut Rect, title: &str, sub: &str) -> Rect {
    let mut r = a.cut_top(HEAD);
    back(ui, rect(r.x - 6.0, r.y, 30.0, 38.0));
    r.cut_left(30.0);
    head(ui, &mut r, title, sub)
}
/// A sign and two lines. Returns where the sign is.
fn head(ui: &mut Ui, a: &mut Rect, title: &str, sub: &str) -> Rect {
    let mut r = a.cut_top(HEAD);
    r.h = 38.0;
    let s = r.cut_left(38.0);
    r.cut_left(11.0);
    // Rather a little smaller than cut off.
    let size = (15.0 * r.w / (ui.p.measure(title, 15.0, 400) + 2.0)).clamp(11.5, 15.0);
    ui.text(title, rect(r.x, r.y, r.w, 21.0), size, 400, ui.c.text);
    ui.text(sub, rect(r.x, r.y + 20.0, r.w, 17.0), 11.5, 400, ui.c.dim);
    s
}
fn row(ui: &mut Ui, r: Rect, glyph: char, name: &str, value: &str, warn: bool, act: Act) {
    let c = ui.c;
    let mut a = r;
    ui.p.icon(glyph, a.cut_left(20.0), 14.0, if warn { c.warn } else { c.accent });
    a.cut_left(10.0);
    let w = ui.p.measure(value, 11.5, 400).min(120.0) + 2.0;
    ui.right(value, a.cut_right(w), 11.5, 400, if warn { c.warn } else { c.dim });
    a.cut_right(8.0);
    ui.text(name, a, 12.5, 400, c.text);
    ui.spot(r.inset(-6.0, 1.0), name, 10.0, act).detail = value.into();
}
fn bar(ui: &Ui, r: Rect, v: f32, warn: bool, c: &Palette) {
    ui.p.fill(r, r.h / 2.0, c.track);
    let f = rect(r.x, r.y, (r.w * v.clamp(0.0, 1.0)).max(r.h), r.h);
    if warn {
        ui.p.fill(f, r.h / 2.0, ARANCIO);
    } else {
        ui.p.fill_gradient(f, r.h / 2.0, &[(0.0, CELESTE), (1.0, BLU)], true);
    }
}

/// A day over the usual one: how long each is, and how much.
fn compare(ui: &mut Ui, r: Rect, two: &[(&'static str, i64); 2], n: &super::idea::Noticed, act: Act) {
    let c = ui.c;
    let wide = |f: &dyn Fn(&(&'static str, i64)) -> f32| f(&two[0]).max(f(&two[1])).ceil() + 2.0;
    let name = wide(&|b| ui.p.measure(b.0, 12.0, 400));
    let time = wide(&|b| ui.p.measure(&smooth_core::i18n::span(b.1), 12.0, 400));
    let most = two[0].1.max(two[1].1).max(1) as f32;
    let mut a = r;
    for (i, (what, secs)) in two.iter().enumerate() {
        let mut l = a.cut_top(BAR);
        let col = if i == 0 { c.text } else { c.dim };
        ui.text(what, l.cut_left(name), 12.0, 400, col);
        ui.right(&smooth_core::i18n::span(*secs), l.cut_right(time), 12.0, 400, col);
        let l = l.inset(12.0, 0.0);
        ui.p.fill(rect(l.x, l.cy() - 2.0, (l.w * *secs as f32 / most).max(4.0), 4.0), 2.0, if i == 0 { c.accent } else { c.faint });
    }
    ui.spot(r.inset(-6.0, -3.0), &n.words, 8.0, act).detail = n.value.clone();
}

pub fn draw(ui: &mut Ui, t: Assist) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    match topic(st, t) {
        Assist::Rest if st.comp.voce.is_some() => {
            let v = st.comp.voce.as_ref().unwrap();
            mark(ui, rect(0.0, 0.0, W, SEA_H), v.mood(std::time::Instant::now()));
            a.cut_top(SEA_H - PAD);
            super::voce::draw(ui, a, v);
        }
        Assist::Rest if st.comp.carta.is_some() => {
            let i = st.comp.carta.as_ref().unwrap();
            // The sea goes up a little: the words are what counts.
            mark(ui, rect(0.0, -super::risposte::SU, W, SEA_H), if i.mood == Mood::Calm { at_ease(st) } else { i.mood });
            super::risposte::draw(ui, i);
        }
        Assist::Rest => {
            let idea = super::idea::current(st);
            mark(ui, rect(0.0, 0.0, W, SEA_H), idea.as_ref().map(|i| i.mood).filter(|m| *m != Mood::Calm).unwrap_or(at_ease(st)));
            a.cut_top(SEA_H - PAD);
            let number = idea.as_ref().is_some_and(|i| i.number);
            let (big, line) = if number { (40.0, 46.0) } else { (20.0, 26.0) };
            let top = a.cut_top(SAID + if number { NUMBER } else { 0.0 });
            // In the sky, away from the words. The sea lies over everything that is painted here.
            let gear = rect(W - 39.0, 7.0, 32.0, 32.0);
            ui.out.sprites.push(Sprite { key: Sprite::IN_THE_SKY.into(), r: gear.center(16.0, 16.0), draw: Drawn::Sign(g::SETTINGS, Color::WHITE.alpha(0.8)), magnify: false, tilt: 0.0 });
            ui.spot(gear, due("Impostazioni di Swoon", "Settings of Swoon"), 16.0, Act::Open(What::Settings(Page::General)));
            let (title, sub) = match &idea {
                Some(i) => (i.title.clone(), i.sub.clone()),
                None => {
                    let next = ahead(st).into_iter().find(|e| e.0 > st.now);
                    let sub = next.map_or(due("Tutto tranquillo", "All is quiet").into(), |e| format!("{} · {}", st.clock(minutes(e.0)), e.1));
                    (super::saluti::greet(st, st.name(), st.disk_full()), sub)
                }
            };
            // Rather a little smaller than cut off.
            let size = (big * top.w / (ui.p.measure(&title, big, 400) + 2.0)).clamp(12.5, big);
            // Room for the tails of its letters.
            ui.text(&title, rect(top.x, top.y - 1.0, top.w, line + 6.0), size, 400, c.text);
            ui.text(&sub, rect(top.x, top.y + 2.0 + line, top.w, 18.0), 12.5, 400, c.dim);
            if let Some(i) = &idea {
                let h = super::carta::mezzo_alto(st, ui.p.shared(), i);
                super::carta::mezzo(ui, a.cut_top(h), i);
                let (no, less) = i.no.clone().unwrap_or((due("Non ora", "Not now"), Act::NotNow(i.id.clone())));
                match (i.yes.0, no) {
                    // The user is asked for nothing.
                    ("", _) if i.no.is_none() => {}
                    (yes, no) => {
                        let mut r = a.cut_top(BUTTON);
                        if yes.is_empty() {
                            ui.slim(r, None, no, Kind::Normal, less);
                        } else {
                            if !no.is_empty() {
                                let q = r.cut_right(ui.p.measure(no, 13.0, 400).ceil() + 30.0);
                                r.cut_right(8.0);
                                ui.slim(q, None, no, Kind::Quiet, less);
                            }
                            ui.slim(r, None, yes, Kind::Primary, i.yes.1.clone());
                        }
                        a.cut_top(10.0);
                    }
                }
                super::carta::piede(ui, a.cut_top(super::carta::piede_alto(i)), i);
            }
            if let Some(t) = &st.timer {
                row(ui, a.cut_top(ROW), g::TIMER, word(t), &left(t), false, Act::Open(What::Assist(Assist::Timer)));
            }
            if let Some(n) = super::idea::noticed(st, idea.as_ref()) {
                let edge = a.cut_top(EDGE);
                ui.p.fill(rect(edge.x, edge.y + 8.0, edge.w, 1.0), 0.0, c.line);
                let act = Act::Open(What::Assist(Assist::Screen));
                match &n.bars {
                    Some(two) => compare(ui, a.cut_top(2.0 * BAR), two, &n, act),
                    // It has air of its own.
                    None => row(ui, a.cut_top(LINE - 8.0).offset(0.0, -4.0), g::SCREEN, &n.words, &n.value, false, act),
                }
            }
            if !st.told.is_empty() {
                group(ui, &mut a, due("Ultime cose che ti ho detto", "The last things I told you"));
            }
            for (i, t) in st.told.iter().enumerate() {
                let at = Date::of(t.at);
                let when = match st.today().days() - at.days() {
                    0 => st.clock(minutes(t.at)),
                    1 => due("ieri", "yesterday").into(),
                    _ => smooth_core::i18n::weekday_short(at.weekday()).to_string(),
                };
                row(ui, a.cut_top(LINE), t.glyph, &t.title, &when, false, Act::Why(i));
                if st.why != Some(i) {
                    continue;
                }
                let mut r = a.cut_top(why_height(ui.p.shared(), t));
                r.h -= 4.0;
                ui.p.fill(r, 10.0, c.well);
                let mut r = r.inset(10.0, 8.0);
                if let Some((label, _)) = &t.stop {
                    let b = r.cut_bottom(28.0);
                    ui.text(label, b, 12.0, 400, c.accent);
                    ui.spot(b.inset(-4.0, 0.0), label, 8.0, Act::Quiet(i));
                }
                ui.para(&t.why, r, 12.0, c.text);
            }
            if !st.comp.mem.memo.is_empty() {
                let n = st.comp.mem.memo.len();
                let words = if n == 1 { due("Un promemoria aspetta", "One reminder waits").into() } else { due("{} promemoria aspettano", "{} reminders wait").replace("{}", &n.to_string()) };
                row(ui, a.cut_top(LINE), g::BELL, &words, due("Togli", "Remove"), false, Act::Comp(crate::compagno::Cosa::Togli(false)));
            }
            super::carta::campo(ui, a.cut_top(super::carta::CAMPO));
        }
        Assist::Timer => {
            let Some(t) = &st.timer else { return };
            let end = st.clock(minutes(st.now + t.left().as_secs() as i64));
            let ends = if t.paused.is_some() { String::new() } else { format!("{} {end}", due("Finisce alle", "Ends at")) };
            let s = page(ui, &mut a, word(t), &ends);
            sign(ui, s, if t.focus { g::FOCUS } else { g::TIMER }, false);
            ui.text(&left(t), a.cut_top(42.0), 32.0, 400, c.text);
            bar(ui, a.cut_top(8.0), t.left().as_secs_f32() / t.total.max(1) as f32, false, &c);
            a.cut_top(16.0);
            let (gl, l) = if t.paused.is_some() { (g::PLAY, tr("Resume")) } else { (g::PAUSE, tr("Pause")) };
            for ((glyph, label, kind, act), r) in
                [(Some(gl), l, Kind::Primary, Act::TimerPause), (None, "+5 min", Kind::Normal, Act::TimerMore(300)), (None, due("Ferma", "Stop"), Kind::Normal, Act::TimerStop)].into_iter().zip(a.cut_top(BUTTON).columns(3, 8.0))
            {
                ui.slim(r, glyph, label, kind, act);
            }
        }
        Assist::Volume => {
            let out = st.sound.devices.iter().find(|d| d.id == st.sound.device).map_or("", |d| d.name.as_str());
            let s = page(ui, &mut a, tr("Volume"), out);
            sign(ui, s, volume_glyph(st), false);
            ui.spot(s, if st.sound.muted { tr("Unmute") } else { tr("Mute") }, 19.0, Act::Mute).role = Role::Toggle(st.sound.muted);
            knob(ui, a.cut_top(27.0), if st.sound.muted { 0.0 } else { st.sound.volume }, tr("Volume"), Slide::Volume);
            a.cut_top(10.0);
            for s in st.sound.sessions.iter().take(5) {
                let mut r = a.cut_top(40.0);
                let name = if s.exe.is_empty() { "Windows".to_string() } else { st.app_name(&s.exe) };
                let i = r.cut_left(24.0).center(24.0, 24.0);
                if s.exe.is_empty() {
                    ui.p.icon(g::SPEAKER, i, 16.0, c.dim);
                } else {
                    ui.picture(&IconRef::App(s.exe.clone()), i);
                }
                ui.spot(i.inset(-3.0, -3.0), &format!("{} {name}", if s.muted { tr("Unmute") } else { tr("Mute") }), 9.0, Act::MuteApp(s.exe.clone(), !s.muted)).role = Role::Toggle(s.muted);
                r.cut_left(10.0);
                ui.text(&name, r.cut_left(82.0), 12.0, 400, if s.muted { c.faint } else { c.text });
                r.cut_left(8.0);
                knob(ui, rect(r.x, r.cy() - 13.5, r.w, 27.0), if s.muted { 0.0 } else { s.volume }, &name, Slide::App(s.exe.clone()));
            }
        }
        Assist::Next => {
            let s = page(ui, &mut a, tr("Today"), &smooth_core::i18n::long_date(st.today()));
            sign(ui, s, g::CALENDAR, false);
            let list = ahead(st);
            if list.is_empty() {
                ui.text(due("Niente altro per oggi", "Nothing else today"), a.cut_top(EVENT), 12.5, 400, c.dim);
            }
            let first = list.iter().position(|e| e.0 >= st.now - 300);
            for (i, (start, title, place)) in list.into_iter().enumerate() {
                let mut r = a.cut_top(EVENT);
                let on = first == Some(i);
                let when = if start <= st.today().at(0) { due("oggi", "today").into() } else { st.clock(minutes(start)) };
                ui.text(&when, r.cut_left(52.0), 12.5, 600, if on { c.accent } else { c.dim });
                let sub = if on && start - st.now <= 3600 { until(st, start) } else { place };
                if sub.is_empty() {
                    ui.text(&title, r, 12.5, if on { 600 } else { 400 }, c.text);
                } else {
                    ui.text(&title, rect(r.x, r.y + 3.0, r.w, 18.0), 12.5, if on { 600 } else { 400 }, c.text);
                    ui.text(&sub, rect(r.x, r.y + 20.0, r.w, 16.0), 11.0, 400, c.dim);
                }
            }
            a.cut_top(12.0);
            ui.slim(a.cut_top(BUTTON), None, due("Apri calendario", "Open calendar"), Kind::Primary, Act::Open(What::Home));
        }
        Assist::Note => {
            let Some(n) = &st.reading else { return };
            let s = page(ui, &mut a, if n.title.is_empty() { &n.app } else { &n.title }, &n.app);
            from_whom(ui, n, s);
            let h = words_height(ui.p.shared(), &n.body);
            if h > 0.0 {
                let r = a.cut_top(h);
                ui.p.clip(rect(r.x, r.y, r.w, r.h - 14.0));
                ui.para(&n.body, r, 12.5, c.text);
                ui.p.unclip();
            }
            let two = a.cut_top(BUTTON).columns(2, 8.0);
            // A downloaded file: what starts something is only shown where it is.
            if let Some(path) = n.link.as_ref().filter(|_| n.aumid.is_empty()) {
                if smooth_core::downloads::starts_something(path) {
                    ui.slim(two[0], None, tr("Close"), Kind::Normal, Act::NoteDismiss(n.id));
                } else {
                    ui.slim(two[0], None, tr("Open"), Kind::Primary, Act::Url(path.clone()));
                }
                ui.slim(two[1], None, due("Nella cartella", "Show in folder"), Kind::Normal, Act::Reveal(path.clone()));
                return;
            }
            if n.aumid.is_empty() {
                ui.slim(two[0].inset(0.0, 0.0), None, tr("Close"), Kind::Normal, Act::NoteDismiss(n.id));
                return;
            }
            ui.slim(two[0], None, tr("Open"), Kind::Primary, Act::NoteOpen(n.id));
            ui.slim(two[1], None, due("Ignora", "Ignore"), Kind::Normal, Act::NoteDismiss(n.id));
            a.cut_top(8.0);
            let hush = format!("{} {}", due("Zittisci", "Mute"), n.app);
            ui.slim(a.cut_top(28.0), None, &hush, Kind::Quiet, Act::Hush(n.aumid.clone()));
        }
        Assist::Disk => {
            let Some((free, total)) = st.disk else { return };
            let full = st.disk_full();
            let title = if full { due("Disco quasi pieno", "Disk nearly full") } else { due("Disco", "Disk") };
            let s = page(ui, &mut a, title, &format!("{} / {}", tr("{} free").replace("{}", &bytes(free)), bytes(total)));
            sign(ui, s, g::DISK, full);
            bar(ui, a.cut_top(8.0), 1.0 - free as f32 / total.max(1) as f32, full, &c);
            a.cut_top(16.0);
            ui.slim(a.cut_top(BUTTON), None, tr("Free up space"), Kind::Primary, Act::Url("ms-settings:storagesense".into()));
        }
        Assist::Screen => super::giornata::draw(ui, a),
    }
}

/// Who cannot see it hears this about the pill at rest.
pub fn at_rest(st: &State) -> String {
    format!("{}, {}", smooth_core::i18n::long_date(Date::of(st.now)), due("tutto tranquillo", "all is quiet"))
}
