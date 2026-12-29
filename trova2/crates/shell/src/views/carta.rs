//! What a proposal of the companion shows besides its words and its button: the reason, a small screen, a list, a sum of
//! work done. And the field in which it is asked something.
use super::idea::Idea;
use super::trova::due;
use crate::compagno::Cosa;
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_core::color::Color;
use smooth_core::i18n::span;
use smooth_core::tavolozza::*;
use smooth_core::{rect, Rect};

/// Shown when somebody wants to see how it is done.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Demo {
    /// The wheel over the loudspeaker.
    Rotella,
    Tasti(&'static [&'static str]),
    /// The wheel of the mouse is pressed, or its right button.
    Mouse,
    Destro,
    /// A file falls into the sea.
    Cade,
}
/// Between the words and the buttons.
#[derive(Clone)]
pub enum Mezzo {
    Niente,
    Testo(String, Option<Demo>),
    /// Windows on a screen, each in parts of it, with its name; the first is the one in front.
    Schermo(Vec<([f32; 4], String)>),
    /// What has to be right before something is recorded.
    Controlli,
    /// Things to do: word, what comes of it, action.
    Azioni(Vec<(&'static str, String, Act)>),
    /// How far the work is.
    Avanzo,
    /// An answer: its pictures, one below the other.
    Figure(Vec<super::figure::Figura>),
}
/// Below the buttons.
#[derive(Clone)]
pub enum Piede {
    Niente,
    /// Two things that were put together.
    Perche([(char, &'static str); 2]),
    Fonte(String),
    /// Claude has said it. What «Copy» gives, unless a button does that already.
    Claude(Option<String>),
}

const W: f32 = super::assist::W - 32.0;
const AIR: f32 = 10.0;
/// The tallest an answer can be; all of it is in the clipboard with «Copy».
const LUNGO: f32 = 210.0;
const SCHERMO: f32 = 124.0;
const DEMO: f32 = 48.0;
const RIGA: f32 = 30.0;
const AZIONE: f32 = 38.0;
pub const CAMPO: f32 = 44.0;

fn testo_alto(sh: &Shared, t: &str) -> f32 {
    sh.measure(t, 12.5, 400, Some(W)).1.ceil().min(LUNGO)
}
pub fn mezzo_alto(_st: &State, sh: &Shared, i: &Idea) -> f32 {
    match &i.mezzo {
        Mezzo::Niente => 0.0,
        Mezzo::Testo(t, demo) => testo_alto(sh, t) + AIR + demo.map_or(0.0, |_| DEMO + AIR),
        Mezzo::Schermo(_) => SCHERMO + AIR,
        Mezzo::Controlli => 4.0 * RIGA + AIR,
        Mezzo::Azioni(v) => v.len() as f32 * (AZIONE + 6.0) + 4.0,
        Mezzo::Avanzo => 6.0 + 2.0 * AIR,
        // `risposte::draw` lays them out.
        Mezzo::Figure(_) => 0.0,
    }
}
pub fn piede_alto(i: &Idea) -> f32 {
    if matches!(i.piede, Piede::Niente) { 0.0 } else { 26.0 }
}

pub fn mezzo(ui: &mut Ui, mut a: Rect, i: &Idea) {
    let c = ui.c;
    match &i.mezzo {
        Mezzo::Niente | Mezzo::Figure(_) => {}
        Mezzo::Testo(t, demo) => {
            let r = a.cut_top(testo_alto(ui.p.shared(), t));
            ui.p.clip(r);
            ui.para(t, r, 12.5, c.text);
            ui.p.unclip();
            a.cut_top(AIR);
            if let Some(d) = demo {
                mostra(ui, a.cut_top(DEMO), *d);
            }
        }
        Mezzo::Schermo(v) => schermo(ui, a.cut_top(SCHERMO), v),
        Mezzo::Controlli => controlli(ui, a),
        Mezzo::Azioni(v) => {
            for (nome, dopo, act) in v {
                let r = a.cut_top(AZIONE);
                a.cut_top(6.0);
                ui.p.fill(r, 8.0, c.track);
                let mut q = r.inset(12.0, 0.0);
                let w = ui.p.measure(dopo, 11.0, 400).ceil() + 2.0;
                ui.right(dopo, q.cut_right(w.min(130.0)), 11.0, 400, c.dim);
                ui.text(nome, q, 12.5, 400, c.text);
                ui.spot(r, nome, 8.0, act.clone()).detail = dopo.clone();
            }
        }
        Mezzo::Avanzo => {
            a.cut_top(AIR / 2.0);
            let r = a.cut_top(6.0);
            ui.p.fill(r, 3.0, c.track);
            let v = ui.st.comp.avanzo.value(std::time::Instant::now()).clamp(0.0, 1.0);
            ui.p.fill_gradient(rect(r.x, r.y, (r.w * v).max(6.0), 6.0), 3.0, &[(0.0, CELESTE), (1.0, BLU)], true);
        }
    }
}
pub fn piede(ui: &mut Ui, a: Rect, i: &Idea) {
    let c = ui.c;
    match &i.piede {
        Piede::Niente | Piede::Claude(_) => {}
        Piede::Fonte(t) => ui.text(t, rect(a.x, a.y, a.w, 18.0), 11.0, 400, c.dim),
        Piede::Perche(due) => {
            let mut r = rect(a.x, a.y, a.w, 18.0);
            for (n, (glyph, nome)) in due.iter().enumerate() {
                if n == 1 {
                    // The thread between the two.
                    let f = r.cut_left(44.0);
                    ui.p.fill_gradient(f.center(28.0, 2.0), 1.0, &[(0.0, CELESTE), (1.0, ARANCIO)], true);
                }
                ui.p.icon(*glyph, r.cut_left(16.0), 13.0, c.dim);
                r.cut_left(5.0);
                let w = ui.p.measure(nome, 11.0, 400).ceil() + 2.0;
                ui.text(nome, r.cut_left(w), 11.0, 400, c.dim);
            }
        }
    }
}
/// At the bottom of the first page: first one speaks, then one writes. At rest «Speak» is wide; as soon as somebody writes
/// the field is, and the microphone stays beside it.
pub fn campo(ui: &mut Ui, mut a: Rect) {
    a.cut_top(8.0);
    let mut r = a;
    let (c, on) = (ui.c, ui.st.field == Some(Field::Chiedi));
    let scritto = !ui.st.draft(Field::Chiedi).trim().is_empty();
    let parla = due("Parla", "Speak");
    if !on && !scritto {
        let q = r.cut_right(r.h);
        r.cut_right(8.0);
        ui.p.fill(r, 8.0, c.accent.alpha(0.14));
        let w = ui.p.measure(parla, 13.0, 400) + 23.0;
        let mut m = r.center(w, r.h);
        ui.p.icon(g::MIC, m.cut_left(16.0), 14.0, c.accent);
        m.cut_left(6.0);
        ui.text(parla, m, 13.0, 400, c.accent);
        ui.spot(r, parla, 8.0, Act::Comp(Cosa::Parla));
        ui.p.fill(q, 8.0, c.well);
        ui.p.icon(g::KEYBOARD, q, 15.0, c.dim);
        ui.spot(q, due("Scrivi", "Write"), 8.0, Act::Field(Field::Chiedi));
        return;
    }
    ui.p.fill(r, 8.0, if on { c.raised } else { c.well });
    if scritto {
        let q = r.cut_right(34.0);
        ui.icon_button(q.center(28.0, 28.0), g::CHECK, due("Chiedi", "Ask"), Act::Submit(Field::Chiedi));
    }
    let q = r.cut_right(if scritto { 28.0 } else { 34.0 });
    ui.icon_button(q.center(28.0, 28.0), g::MIC, parla, Act::Comp(Cosa::Parla));
    let s = ui.spot(r, due("Chiedi all'assistente", "Ask the assistant"), 8.0, Act::Field(Field::Chiedi));
    s.role = Role::Field;
    s.glow = None;
    r.cut_left(12.0);
    ui.edit(r, Field::Chiedi, due("Scrivi qui", "Write here"), 12.5);
}

/// The little screen with its windows. When they are being put back they come in from its edges.
fn schermo(ui: &mut Ui, r: Rect, v: &[([f32; 4], String)]) {
    let c = ui.c;
    // As wide as screens are.
    let s = r.center((r.h * 16.0 / 9.0).min(r.w), r.h);
    ui.p.fill_slant(s, 8.0, NOTTE.0, NOTTE.1);
    ui.p.clip(s);
    let dentro = s.inset(4.0, 4.0);
    let place = |[x, y, w, h]: [f32; 4]| rect(dentro.x + dentro.w * x, dentro.y + dentro.h * y, (dentro.w * w).max(18.0), (dentro.h * h).max(14.0));
    let front = v.first().map(|f| place(f.0));
    let passo = ui.st.comp.passo(ui.st.look.animations);
    for (n, (parts, nome)) in v.iter().enumerate().rev() {
        let q = place(*parts);
        // Behind the one in front a name begins where it can be seen.
        let from = front.filter(|f| n > 0 && f.y < q.y + 17.0 && f.bottom() > q.y && f.x <= q.x + 6.0).map_or(0.0, |f| (f.right() - q.x).max(0.0));
        // The first comes last, on top.
        let t = passo.as_ref().map_or(0.0, |p| 1.0 - p(0.12 * (v.len() - 1 - n) as f32));
        let q = q.offset(if n % 2 == 0 { -1.0 } else { 1.0 } * t * s.w * 0.7, t * 10.0);
        ui.p.fill(q, 4.0, if n == 0 { Color::WHITE } else { CELESTE.mix(BLU, 0.25 * n.min(3) as f32) });
        ui.p.stroke(q.inset(0.5, 0.5), 3.5, 1.0, NOTTE.1.alpha(0.35));
        ui.p.clip(q);
        ui.text(nome, rect(q.x + from + 6.0, q.y + 2.0, (q.w - from - 8.0).max(1.0), 15.0), 9.5, 400, if n == 0 { INCHIOSTRO } else { Color::WHITE });
        ui.p.unclip();
    }
    ui.p.unclip();
    ui.p.stroke(s.inset(0.5, 0.5), 7.5, 1.0, c.line);
}

/// How much is recorded in a second: a good film in Full HD, sound included.
const AL_SECONDO: u64 = 2_500_000;
pub fn minuti_di_video(liberi: u64) -> i64 {
    (liberi / AL_SECONDO / 60) as i64
}
fn controlli(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let disco = st.disk.map(|d| minuti_di_video(d.0));
    let batteria = match st.battery {
        None => (due("a corrente", "on the mains").to_string(), false),
        Some(b) if b.plugged => (due("con la presa", "plugged in").into(), false),
        Some(b) => (format!("{}%{}", b.percent, b.minutes.map_or(String::new(), |m| format!(", {}", span(m as i64 * 60)))), b.percent < 30),
    };
    let mic = match (st.comp.mic, st.comp.sentito) {
        (Some(false), _) => (due("Nessun microfono", "No microphone"), String::new(), true),
        (_, true) => (due("Il microfono si sente", "The microphone works"), String::new(), false),
        _ => (due("Di' qualcosa al microfono", "Say something"), String::new(), false),
    };
    let righe = [
        (g::MIC, mic.0, mic.1, mic.2),
        (g::DISK, due("Spazio sul disco", "Room on the disk"), disco.map_or(String::new(), |m| due("circa {} di video", "about {} of film").replace("{}", &span(m * 60))), disco.is_some_and(|m| m < 20)),
        (g::BATTERY[8], due("Batteria", "Battery"), batteria.0, batteria.1),
        (g::BELL, due("Notifiche", "Notifications"), due("le zittisco io", "I keep them quiet").into(), false),
    ];
    for (n, (glyph, nome, valore, male)) in righe.into_iter().enumerate() {
        let mut r = a.cut_top(RIGA);
        ui.p.icon(glyph, r.cut_left(20.0), 14.0, if male { c.warn } else { c.accent });
        r.cut_left(10.0);
        if n == 0 && st.comp.mic != Some(false) {
            ui.out.wave = Some((r.cut_right(26.0).offset(-2.0, 0.0).center(24.0, 18.0), c.accent));
        }
        let w = ui.p.measure(&valore, 11.5, 400).ceil() + 2.0;
        ui.right(&valore, r.cut_right(w), 11.5, 400, if male { c.warn } else { c.dim });
        ui.text(nome, r, 12.5, 400, c.text);
    }
}

/// How something is done, played once.
fn mostra(ui: &mut Ui, r: Rect, d: Demo) {
    let (st, c) = (ui.st, ui.c);
    let passo = st.comp.passo(st.look.animations);
    let t = |dopo: f32| passo.as_ref().map_or(1.0, |p| p(dopo));
    ui.p.fill(r, 8.0, c.well);
    let topo = |ui: &Ui, q: Rect, rotella: f32, destro: bool| {
        // A mouse is a round box with a wheel; the part that is used is orange.
        ui.p.stroke(q, q.w / 2.0, 1.5, c.dim);
        if destro {
            ui.p.fill(rect(q.cx() + 2.0, q.y + 4.0, q.w / 2.0 - 6.0, 9.0), 3.0, ARANCIO.alpha(t(0.3).clamp(0.0, 1.0)));
        }
        let col = if destro { c.dim } else { ARANCIO };
        ui.p.fill(rect(q.cx() - 1.5, q.y + 6.0 + rotella, 3.0, 7.0), 1.5, col);
    };
    match d {
        Demo::Rotella => {
            let v = 0.3 + 0.4 * t(0.2);
            let mut q = r.inset(12.0, 0.0);
            let m = q.cut_right(22.0).center(20.0, 30.0);
            q.cut_right(14.0);
            ui.p.icon(g::VOLUME[2], q.cut_left(20.0), 16.0, c.accent);
            q.cut_left(10.0);
            ui.right(&smooth_core::i18n::percent((v * 100.0).round() as i64), q.cut_right(38.0), 12.0, 400, c.text);
            q.cut_right(8.0);
            let b = rect(q.x, q.cy() - 3.0, q.w, 6.0);
            ui.p.fill(b, 3.0, c.track);
            ui.p.fill(rect(b.x, b.y, b.w * v, 6.0), 3.0, c.accent);
            // It turns three times on the way.
            topo(ui, m, 5.0 * (1.0 - (t(0.2) * 3.0).fract()) * (1.0 - t(0.2)).clamp(0.0, 1.0), false);
        }
        Demo::Tasti(v) => {
            let larghi: Vec<f32> = v.iter().map(|k| (ui.p.measure(k, 13.0, 400) + 22.0).max(32.0)).collect();
            let mut x = r.cx() - (larghi.iter().sum::<f32>() + 10.0 * (v.len() - 1) as f32) / 2.0;
            for (n, (k, w)) in v.iter().zip(larghi).enumerate() {
                let p = t(0.25 + 0.4 * n as f32).clamp(0.0, 1.0);
                let q = rect(x, r.cy() - 16.0 + 3.0 * p, w, 28.0);
                ui.p.fill(rect(x, r.cy() - 12.0, w, 30.0), 7.0, c.line);
                ui.p.fill(q, 7.0, c.raised);
                ui.p.fill(q, 7.0, c.accent.alpha(p));
                ui.center(k, q, 13.0, 400, if p > 0.5 { c.on_accent } else { c.text });
                x += w + 10.0;
            }
        }
        Demo::Mouse | Demo::Destro => {
            let q = r.center(24.0, 36.0);
            topo(ui, q, if d == Demo::Mouse { 2.0 * t(0.3) } else { 0.0 }, d == Demo::Destro);
        }
        Demo::Cade => {
            let p = t(0.3);
            ui.p.clip(r);
            ui.p.icon(g::FILE, rect(r.cx() - 12.0, r.y - 20.0 + 36.0 * p, 24.0, 24.0), 20.0, c.accent);
            ui.p.fill(rect(r.x, r.bottom() - 13.0, r.w, 13.0), 6.0, AZZURRO);
            ui.p.unclip();
        }
    }
}
