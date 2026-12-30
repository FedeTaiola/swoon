//! What a page of the companion shows between its words and its buttons: the windows of last night, what is new, how a
//! trick is done, two bars, two hours, the words of somebody.
use super::idea::Idea;
use super::trova::{due, knob};
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_core::color::Color;
use smooth_core::i18n::percent;
use smooth_core::tavolozza::*;
use smooth_core::{rect, Rect};

/// How something is done.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Demo {
    /// The wheel over the loudspeaker.
    Rotella,
    /// Win + V, and what comes out.
    Copia,
    Tasti(&'static [&'static str]),
    /// The wheel of the mouse is pressed, or its right button.
    Mouse,
    Destro,
    /// Typed in Start, and what comes of it.
    Scrivi(&'static str, &'static str),
    /// A picture is dragged away.
    Trascina,
    Muto,
}
#[derive(Clone, Default)]
pub enum Mezzo {
    #[default]
    Niente,
    /// Windows on a screen, each in parts of it, with its name; the first is the one in front.
    Schermo(Vec<([f32; 4], String)>),
    /// What a version brings.
    Novita(Vec<(char, String)>),
    Trucco(Demo),
    /// How long one thing lasts and how long the other: the first is not enough.
    Due([(String, i64, String); 2]),
    /// What happens at which hour.
    Ore([(String, String); 2]),
    /// The words of a person, and those of a program.
    Bolla(String),
    Testo(String),
    Volume,
    /// The screenshot on offer.
    Schermata,
    /// How far the work is.
    Avanzo,
    /// An answer: its pictures, one below the other.
    Figure(Vec<super::figure::Figura>),
}

const W: f32 = super::assist::W - 2.0 * super::assist::PAD;
/// All pictures of a page are as high.
const FIGURA: f32 = 132.0;
const ARIA: f32 = 14.0;
const NOME: f32 = 62.0;
const VOCE: f32 = 32.0;
/// Of the words of somebody: more is read where they were written.
const MOLTO: f32 = 160.0;
const SCHERMATA: f32 = 168.0;

fn alto(sh: &Shared, t: &str, w: f32) -> f32 {
    sh.measure(t, 14.0, 400, Some(w)).1.ceil().min(MOLTO)
}
/// With the air above it.
pub fn mezzo_alto(st: &State, sh: &Shared, i: &Idea) -> f32 {
    match &i.mezzo {
        Mezzo::Niente => 0.0,
        Mezzo::Schermo(_) | Mezzo::Trucco(_) => ARIA + FIGURA,
        Mezzo::Novita(v) => ARIA + v.len() as f32 * 44.0 - 8.0,
        Mezzo::Due(_) => ARIA + 58.0,
        Mezzo::Ore(_) => 12.0 + 48.0,
        Mezzo::Bolla(t) => 12.0 + alto(sh, t, W - 40.0) + 18.0,
        Mezzo::Testo(t) => 12.0 + alto(sh, t, W),
        Mezzo::Volume => VOCE * (1 + st.sound.sessions.len().min(5)) as f32,
        Mezzo::Schermata => 12.0 + SCHERMATA,
        Mezzo::Avanzo => ARIA + 6.0,
        // `risposte::draw` lays them out.
        Mezzo::Figure(_) => 0.0,
    }
}

pub fn mezzo(ui: &mut Ui, mut a: Rect, i: &Idea) {
    let (st, c) = (ui.st, ui.c);
    match &i.mezzo {
        Mezzo::Niente | Mezzo::Figure(_) => {}
        Mezzo::Schermo(v) => schermo(ui, a.cut_bottom(FIGURA), v),
        Mezzo::Trucco(d) => trucco(ui, a.cut_bottom(FIGURA), *d),
        Mezzo::Novita(v) => {
            a.cut_top(ARIA);
            for (glyph, testo) in v {
                let mut r = a.cut_top(36.0);
                a.cut_top(8.0);
                let q = r.cut_left(36.0);
                ui.p.fill(q, 8.0, AZZURRO.alpha(0.18));
                ui.p.icon(*glyph, q, 18.0, c.accent);
                r.cut_left(12.0);
                ui.text(testo, r, 14.0, 400, c.text);
            }
        }
        Mezzo::Due(due) => {
            a.cut_top(ARIA);
            let passo = st.comp.passo(st.look.animations);
            let most = due.iter().map(|d| d.1).max().unwrap_or(1).max(1) as f32;
            for (n, (nome, quanto, detto)) in due.iter().enumerate() {
                let mut r = a.cut_top(24.0);
                a.cut_top(10.0);
                ui.text(nome, r.cut_left(NOME), 13.0, 400, c.text);
                r.cut_left(8.0);
                let largo = ui.p.measure(detto, 12.0, 400).ceil() + 16.0;
                let t = passo.as_ref().map_or(1.0, |p| p(0.15 * n as f32)).clamp(0.0, 1.0);
                r.w = largo + (r.w * *quanto as f32 / most - largo).max(0.0) * t;
                ui.p.fill(r, 6.0, if n == 0 { ARANCIO } else { AZZURRO });
                ui.right(detto, r.inset(8.0, 0.0), 12.0, 400, INCHIOSTRO);
            }
        }
        Mezzo::Ore(due) => {
            a.cut_top(12.0);
            for (ora, cosa) in due {
                let mut r = a.cut_top(20.0);
                a.cut_top(8.0);
                ui.text(ora, r.cut_left(60.0), 14.0, 400, c.accent);
                ui.text(cosa, r, 14.0, 400, c.text);
            }
        }
        Mezzo::Bolla(t) => {
            a.cut_top(12.0);
            let sh = ui.p.shared();
            let w = sh.measure(t, 14.0, 400, Some(W - 40.0)).0.ceil() + 28.0;
            a.w = w.clamp(48.0, W - 12.0);
            bolla(ui, a, BOLLA, false);
            let r = a.inset(13.0, 9.0);
            ui.p.clip(r);
            ui.para(t, rect(r.x, r.y, r.w + 2.0, r.h + 2.0), 14.0, Color::WHITE);
            ui.p.unclip();
        }
        Mezzo::Testo(t) => {
            a.cut_top(12.0);
            ui.p.clip(a);
            ui.para(t, a, 14.0, c.text);
            ui.p.unclip();
        }
        Mezzo::Volume => {
            let v = if st.sound.muted { 0.0 } else { st.sound.volume };
            riga(ui, a.cut_top(VOCE), due("Tutto", "All of it"), v, st.sound.muted, Act::Mute, Slide::Volume);
            for s in st.sound.sessions.iter().take(5) {
                let nome = if s.exe.is_empty() { "Windows".to_string() } else { st.app_name(&s.exe) };
                riga(ui, a.cut_top(VOCE), &nome, if s.muted { 0.0 } else { s.volume }, s.muted, Act::MuteApp(s.exe.clone(), !s.muted), Slide::App(s.exe.clone()));
            }
        }
        Mezzo::Schermata => super::clips::shot(ui, a.cut_bottom(SCHERMATA)),
        Mezzo::Avanzo => {
            let r = a.cut_bottom(6.0);
            ui.p.fill(r, 3.0, c.track);
            let v = st.comp.avanzo.value(std::time::Instant::now()).clamp(0.0, 1.0);
            ui.p.fill(rect(r.x, r.y, (r.w * v).max(6.0), 6.0), 3.0, c.accent);
        }
    }
}
/// The name turns it off and on, the rest sets how loud it is.
fn riga(ui: &mut Ui, r: Rect, nome: &str, v: f32, muto: bool, spegni: Act, slide: Slide) {
    use smooth_core::i18n::tr;
    let mut r = r.center(r.w, 24.0);
    let q = r.cut_left(NOME);
    r.cut_left(10.0);
    ui.text(nome, q, 13.0, 400, if muto { ui.c.faint } else { ui.c.text });
    ui.spot(q.inset(-4.0, 0.0), &format!("{} {nome}", if muto { tr("Unmute") } else { tr("Mute") }), 6.0, spegni).role = Role::Toggle(muto);
    knob(ui, r.center(r.w, 20.0), v, nome, slide);
}
/// The round box of what somebody says, with its small corner at the bottom: on the right for the user.
pub fn bolla(ui: &Ui, r: Rect, col: Color, mia: bool) {
    let q = (r.h / 2.0).min(17.0);
    ui.p.fill(r, q, col);
    let x = if mia { r.right() - q } else { r.x };
    ui.p.fill(rect(x, r.bottom() - q, q, q), 4.0, col);
}

/// The little screen with its windows. When they are being put back they come in from its edges.
fn schermo(ui: &mut Ui, r: Rect, v: &[([f32; 4], String)]) {
    ui.p.fill_slant(r, 8.0, NOTTE.0, NOTTE.1);
    let dentro = r.inset(14.0, 12.0);
    let place = |[x, y, w, h]: [f32; 4]| rect(dentro.x + dentro.w * x, dentro.y + dentro.h * y, (dentro.w * w).max(24.0), (dentro.h * h).max(20.0));
    let front = v.first().map(|f| place(f.0));
    let passo = ui.st.comp.passo(ui.st.look.animations);
    ui.p.clip(r);
    for (n, (parts, nome)) in v.iter().enumerate().rev() {
        let q = place(*parts);
        // Behind the one in front a name begins where it can be seen.
        let from = front.filter(|f| n > 0 && f.y < q.y + 19.0 && f.bottom() > q.y && f.x <= q.x + 6.0).map_or(0.0, |f| (f.right() - q.x).max(0.0));
        // The first comes last, on top.
        let t = passo.as_ref().map_or(0.0, |p| 1.0 - p(0.15 * (v.len() - 1 - n) as f32));
        let q = q.offset(if n % 2 == 0 { -1.0 } else { 1.0 } * t * r.w * 0.7, t * 20.0);
        ui.p.fill(q.offset(0.0, 1.5), 5.0, Color::BLACK.alpha(0.3));
        ui.p.fill(q, 5.0, [Color::WHITE, CELESTE, BLU][n.min(2)]);
        ui.p.clip(q);
        ui.text(nome, rect(q.x + from + 7.0, q.y + 4.0, (q.w - from - 9.0).max(1.0), 15.0), 11.0, 400, if n == 0 { INCHIOSTRO } else { Color::WHITE });
        ui.p.unclip();
    }
    ui.p.unclip();
}

/// The arrow of the mouse, its tip at (x, y).
fn freccia(ui: &Ui, x: f32, y: f32) {
    const D: &str = "M0,0 L0,21 L5.5,16 L9.5,25 L14,23 L10,14 L17.5,13.5 Z";
    ui.p.vector(D, (x, y), None, Color::WHITE);
    ui.p.vector(D, (x, y), Some(1.2), INCHIOSTRO);
}
/// How something is done, played once.
fn trucco(ui: &mut Ui, a: Rect, d: Demo) {
    let st = ui.st;
    let passo = st.comp.passo(st.look.animations);
    let t = |dopo: f32| passo.as_ref().map_or(1.0, |p| p(dopo)).clamp(0.0, 1.06);
    ui.p.fill(a, 8.0, Color::WHITE.alpha(0.08));
    // It is drawn on 268×132.
    let at = |x: f32, y: f32, w: f32, h: f32| rect(a.x + x, a.y + y, w, h);
    let scuro = |ui: &Ui, r: Rect| ui.p.fill(r, 8.0, NOTTE.1.mix(NOTTE.0, 0.25));
    // A mouse seen from above; what is used on it is orange.
    let topo = |ui: &Ui, r: Rect, rotella: bool, destro: bool, giro: f32| {
        if destro {
            let q = rect(r.cx(), r.y, r.w / 2.0, r.h * 0.42);
            ui.p.inside(r, r.w / 2.0, || ui.p.fill(q, 0.0, ARANCIO.alpha(t(0.3).min(1.0))));
        }
        ui.p.stroke(r, r.w / 2.0, 2.5, Color::WHITE);
        ui.p.fill(rect(r.cx() - 1.0, r.y, 2.0, 14.0), 0.0, Color::WHITE);
        let w = rect(r.cx() - 5.0, r.y + 16.0, 10.0, 24.0);
        ui.p.fill(w, 5.0, if rotella { ARANCIO } else { Color::WHITE });
        if rotella {
            ui.p.inside(w, 5.0, || {
                for n in 0..4 {
                    ui.p.fill(rect(w.x + 1.5, w.y - 6.0 + 8.0 * (n as f32 + giro), 7.0, 2.0), 1.0, INCHIOSTRO.alpha(0.75));
                }
            });
        }
    };
    let tasto = |ui: &Ui, r: Rect, nome: &str, giu: f32| {
        ui.p.fill(r.offset(0.0, 4.0), 8.0, Color::BLACK.alpha(0.3));
        let r = r.offset(0.0, 3.0 * giu.min(1.0));
        ui.p.fill(r, 8.0, Color::WHITE.mix(AZZURRO, giu.min(1.0)));
        if nome == "Win" {
            for n in 0..4 {
                ui.p.fill(rect(r.cx() - 10.0 + 11.0 * (n % 2) as f32, r.cy() - 10.0 + 11.0 * (n / 2) as f32, 9.0, 9.0), 1.0, BLU);
            }
        } else {
            ui.center(nome, r, if nome.chars().count() > 2 { 15.0 } else { 20.0 }, 600, INCHIOSTRO);
        }
    };
    match d {
        Demo::Rotella => {
            let v = 0.25 + 0.5 * t(0.25);
            scuro(ui, at(16.0, 20.0, 164.0, 44.0));
            ui.p.icon(g::VOLUME[2], at(28.0, 30.0, 24.0, 24.0), 20.0, AZZURRO);
            let b = at(66.0, 39.0, 70.0, 6.0);
            ui.p.fill(b, 3.0, Color::WHITE.alpha(0.18));
            ui.p.fill(rect(b.x, b.y, b.w * v, b.h), 3.0, AZZURRO);
            ui.right(&percent((v * 100.0).round() as i64), at(132.0, 32.0, 42.0, 20.0), 12.0, 400, Color::WHITE);
            freccia(ui, a.x + 46.0, a.y + 50.0);
            topo(ui, at(204.0, 24.0, 48.0, 80.0), true, false, 1.0 - (t(0.25) * 3.0).fract());
        }
        Demo::Copia => {
            for n in 0..3 {
                let p = t(0.35 + 0.12 * n as f32);
                let r = at(22.0 + 78.0 * n as f32, 12.0 + 40.0 * (1.0 - p), 68.0, 46.0);
                let k = p.min(1.0);
                match n {
                    0 => {
                        ui.p.fill(r, 6.0, Color::WHITE.alpha(k));
                        for (i, w) in [46.0, 38.0, 42.0].into_iter().enumerate() {
                            ui.p.fill(rect(r.x + 10.0, r.y + 12.0 + 9.0 * i as f32, w, 3.0), 1.5, INCHIOSTRO.alpha(0.5 * k));
                        }
                    }
                    1 => {
                        ui.p.fill(r, 6.0, AZZURRO.alpha(k));
                        ui.p.vector("M6,40 L24,18 L36,31 L44,23 L62,40 Z", (r.x, r.y), None, BLU.alpha(k));
                        ui.p.circle(r.x + 50.0, r.y + 13.0, 5.0, ARANCIO.alpha(k));
                    }
                    _ => {
                        ui.p.fill(r, 6.0, CELESTE.alpha(k));
                        ui.p.icon(g::LINK, r, 20.0, Color::WHITE.alpha(k));
                    }
                }
            }
            tasto(ui, at(66.0, 74.0, 58.0, 42.0), "Win", t(0.0));
            tasto(ui, at(146.0, 74.0, 58.0, 42.0), "V", t(0.15));
            ui.center("+", at(124.0, 74.0, 22.0, 42.0), 16.0, 400, Color::WHITE);
        }
        Demo::Tasti(v) => {
            let largo = |k: &str| if k == "Win" { 58.0 } else { (ui.p.measure(k, 20.0, 600) + 28.0).max(52.0) };
            let tutto = v.iter().map(|k| largo(k)).sum::<f32>() + 24.0 * (v.len() - 1) as f32;
            let mut x = a.cx() - tutto / 2.0;
            for (n, k) in v.iter().enumerate() {
                if n > 0 {
                    ui.center("+", rect(x, a.cy() - 23.0, 24.0, 46.0), 16.0, 400, Color::WHITE);
                    x += 24.0;
                }
                tasto(ui, rect(x, a.cy() - 23.0, largo(k), 46.0), k, t(0.25 + 0.3 * n as f32));
                x += largo(k);
            }
        }
        Demo::Mouse => {
            scuro(ui, at(16.0, 20.0, 164.0, 44.0));
            for n in 0..2 {
                let k = if n == 0 { 1.0 } else { t(0.5).min(1.0) };
                ui.p.fill(at(28.0 + 40.0 * n as f32, 28.0, 28.0, 28.0), 7.0, [AZZURRO, CELESTE][n].alpha(k));
            }
            freccia(ui, a.x + 42.0, a.y + 44.0);
            topo(ui, at(204.0, 24.0, 48.0, 80.0), true, false, 0.0);
        }
        Demo::Destro => {
            scuro(ui, at(16.0, 76.0, 164.0, 36.0));
            ui.right(&st.clock(smooth_core::date::minutes(st.now)), at(100.0, 76.0, 68.0, 36.0), 14.0, 400, Color::WHITE);
            let p = t(0.4).min(1.0);
            let m = at(74.0, 14.0 + 10.0 * (1.0 - p), 94.0, 56.0);
            ui.p.fill(m, 7.0, Color::WHITE.alpha(p));
            for n in 0..3 {
                ui.p.fill(rect(m.x + 10.0, m.y + 12.0 + 14.0 * n as f32, [58.0, 70.0, 46.0][n], 4.0), 2.0, INCHIOSTRO.alpha(0.55 * p));
            }
            freccia(ui, a.x + 142.0, a.y + 92.0);
            topo(ui, at(204.0, 24.0, 48.0, 80.0), false, true, 0.0);
        }
        Demo::Scrivi(testo, esce) => {
            let r = at(16.0, 20.0, 236.0, 40.0);
            scuro(ui, r);
            ui.p.icon(g::SEARCH, at(28.0, 20.0, 20.0, 40.0), 15.0, AZZURRO);
            let n = (testo.chars().count() as f32 * t(0.1).min(1.0)).round() as usize;
            let visto: String = testo.chars().take(n).collect();
            ui.text(&visto, at(58.0, 20.0, 180.0, 40.0), 17.0, 400, Color::WHITE);
            ui.p.fill(rect(a.x + 60.0 + ui.p.measure(&visto, 17.0, 400), r.cy() - 9.0, 1.5, 18.0), 0.0, AZZURRO);
            let p = t(0.7).min(1.0);
            let q = at(16.0, 68.0 + 8.0 * (1.0 - p), 236.0, 46.0);
            ui.p.fill(q, 8.0, Color::WHITE.alpha(p));
            ui.text(esce, q.inset(16.0, 0.0), 22.0, 400, INCHIOSTRO.alpha(p));
        }
        Demo::Trascina => {
            ui.p.stroke(at(160.0, 22.0, 92.0, 88.0), 8.0, 2.0, Color::WHITE.alpha(0.5));
            let p = t(0.3);
            let r = at(18.0 + 152.0 * p, 38.0, 72.0, 50.0);
            ui.p.fill(r, 6.0, AZZURRO);
            ui.p.vector("M6,44 L26,20 L38,34 L48,24 L66,44 Z", (r.x, r.y), None, BLU);
            ui.p.circle(r.x + 54.0, r.y + 14.0, 5.0, ARANCIO);
            freccia(ui, r.cx() + 8.0, r.cy() + 6.0);
        }
        Demo::Muto => {
            let r = a.center(64.0, 64.0);
            ui.p.fill_slant(r, 32.0, CELESTE, BLU);
            ui.p.icon(g::BELL, r, 30.0, Color::WHITE);
            let k = t(0.3).min(1.0);
            ui.p.vector(&format!("M16,16 L{0:.1},{0:.1}", 16.0 + 32.0 * k), (r.x, r.y), Some(5.0), ARANCIO);
        }
    }
}
