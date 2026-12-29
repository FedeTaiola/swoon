//! The pictures of the answers: one for each kind of thing that is asked. They grow once, when the answer comes.
use super::trova::due;
use crate::compagno::Cosa;
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::{Align, Shared};
use smooth_core::chiedi::Domanda;
use smooth_core::color::Color;
use smooth_core::date::Date;
use smooth_core::feeds::Sky;
use smooth_core::i18n::{capital, long_date, weekday, weekday_short};
use smooth_core::tavolozza::*;
use smooth_core::{rect, Rect};

/// Something in the calendar.
#[derive(Clone, Debug, PartialEq)]
pub struct Riga {
    pub ora: String,
    pub titolo: String,
    pub sotto: String,
    pub col: Color,
    /// Not what was asked for.
    pub spenta: bool,
    /// So many free hours before it.
    pub libere: i64,
}
#[derive(Clone)]
pub enum Figura {
    Giornata(Vec<Riga>),
    /// The next seven days; each asks the same again for that day.
    Giorni(Date, fn(Date, &Domanda) -> Domanda, Box<Domanda>),
    /// Hour and chance of rain.
    Pioggia(Vec<(u8, f32)>),
    /// Hour and degrees, and the sky to put beside the title.
    Gradi(Vec<(u8, f32)>, Sky),
    /// Seconds of each day: this week, and the one before behind it.
    Settimana([i64; 7], [i64; 7]),
    /// Name, what is written beside it, how much of the bar.
    Barre(Vec<(String, String, f32)>),
    /// How much of the disk is taken, and in words how much and of what.
    Vasca(f32, String, String),
    Carica(f32),
    /// What leaves the computer: its name and the text.
    Fogli(Vec<(String, String)>),
    /// The place of an answer that is still to come.
    Attesa,
    /// Longer than its place it scrolls. On a sheet of its own if it is to be used elsewhere.
    Prosa(String, bool),
    Campi(Vec<(String, String)>),
    Scelte(Vec<(String, Act)>),
    /// Sign, words, and whether it is what happens in the end.
    Filo(Vec<(char, String, bool)>),
}

const W: f32 = super::assist::W - 2.0 * super::assist::PAD;
const RIGA: f32 = 36.0;
const TRA: f32 = 9.0;
const LIBERE: f32 = 32.0;
const GIORNI: f32 = 52.0;
const SEGNI: f32 = 21.0;
const ORE: f32 = 62.0;
const COLONNE: f32 = 82.0;
const BARRA: f32 = 34.0;
const VASCA: f32 = 96.0;
const PILA: f32 = 34.0;
const SCELTA: f32 = 38.0;
const NODO: f32 = 30.0;
const PASSO: f32 = 22.0;
/// The size of words that are read, and the most of them that is seen at once.
const LEGGE: f32 = 13.5;
const LUNGO: f32 = 235.0;
/// So little of a long answer is not worth scrolling for.
const POCO: f32 = 30.0;

fn alto(sh: &Shared, t: &str, size: f32, w: f32) -> f32 {
    sh.measure(t, size, 400, Some(w)).1.ceil()
}
/// How wide it is written: beside it runs the thumb.
fn largo(su_foglio: bool) -> f32 {
    W - 8.0 - if su_foglio { 24.0 } else { 0.0 }
}
/// What is seen of it, and all of it.
fn prosa(sh: &Shared, t: &str, su_foglio: bool) -> (f32, f32) {
    let tutto = alto(sh, t, LEGGE, largo(su_foglio));
    (if tutto > LUNGO + POCO { LUNGO } else { tutto }, tutto)
}
fn nomi(sh: &Shared, v: &[(String, String)]) -> f32 {
    v.iter().map(|c| sh.measure(&c.0, LEGGE, 400, None).0).fold(0.0, f32::max).ceil().min(100.0) + 2.0
}
/// Of a text that leaves four lines are shown; the name on its sheet says how long it is.
fn foglio(sh: &Shared, nome: &str, t: &str) -> f32 {
    let h = alto(sh, t, 13.0, W - 24.0);
    if nome.is_empty() { h } else { h.min(4.0 * alto(sh, "x", 13.0, W)) }
}

pub fn altezza(sh: &Shared, f: &Figura) -> f32 {
    match f {
        Figura::Giornata(v) => v.iter().enumerate().map(|(i, r)| RIGA + if i == 0 { 0.0 } else if r.libere > 0 { LIBERE } else { TRA }).sum(),
        Figura::Giorni(..) => GIORNI,
        Figura::Pioggia(_) | Figura::Gradi(..) => ORE + SEGNI,
        Figura::Settimana(..) => COLONNE + SEGNI,
        Figura::Barre(v) => v.len() as f32 * BARRA - 8.0,
        Figura::Vasca(..) => VASCA,
        Figura::Carica(_) => PILA,
        Figura::Fogli(v) => v.iter().map(|(n, t)| foglio(sh, n, t) + 20.0 + if n.is_empty() { 0.0 } else { 18.0 } + 6.0).sum::<f32>() - 6.0,
        Figura::Attesa => 54.0,
        Figura::Prosa(t, su) => prosa(sh, t, *su).0 + if *su { 20.0 } else { 0.0 },
        Figura::Campi(v) => {
            let w = W - nomi(sh, v) - 14.0;
            v.iter().map(|c| alto(sh, &c.1, LEGGE, w) + 7.0).sum::<f32>() - 7.0
        }
        Figura::Scelte(v) => v.len() as f32 * (SCELTA + 6.0) - 6.0,
        Figura::Filo(v) => v.len() as f32 * (NODO + PASSO) - PASSO,
    }
}

/// Names of hours under a picture, as many as have room.
fn segni(ui: &Ui, r: Rect, ore: &[u8], passo: f32, in_mezzo: bool) {
    // As on a clock: every third hour, or the sixth.
    let ogni = [1, 2, 3, 6].into_iter().find(|n| ore.len().div_ceil(*n) <= 4).unwrap_or(6) as u8;
    for (i, h) in ore.iter().enumerate().filter(|(_, h)| *h % ogni == 0) {
        let x = r.x + i as f32 * passo;
        let q = if in_mezzo { rect(x + passo / 2.0 - 20.0, r.y, 40.0, 16.0) } else { rect(x, r.y, 40.0, 16.0) };
        let (t, c) = (h.to_string(), ui.c.dim);
        // The first and the last stay inside.
        if q.x < r.x || !in_mezzo && i == 0 {
            ui.text(&t, rect(r.x, q.y, 40.0, 16.0), 11.5, 400, c);
        } else {
            ui.center(&t, q.offset(if in_mezzo { 0.0 } else { -20.0 }, 0.0), 11.5, 400, c);
        }
    }
}
/// Round above, flat on its line.
fn colonna(ui: &mut Ui, r: Rect, col: Option<Color>) {
    if r.h < 0.5 {
        return;
    }
    ui.p.clip(r);
    let q = rect(r.x, r.y, r.w, r.h + 8.0);
    match col {
        Some(c) => ui.p.fill(q, 3.0, c),
        None => ui.p.fill_gradient(q, 3.0, &[(0.0, AZZURRO), (1.0, BLU)], false),
    }
    ui.p.unclip();
}
fn barra(ui: &Ui, r: Rect, v: f32, q: f32) {
    ui.p.fill(r, q, ui.c.track);
    if v > 0.0 {
        ui.p.fill_gradient(rect(r.x, r.y, (r.w * v).clamp(r.h.min(8.0), r.w), r.h), q, &[(0.0, AZZURRO), (1.0, BLU)], true);
    }
}

pub fn figura(ui: &mut Ui, mut a: Rect, f: &Figura) {
    let (st, c) = (ui.st, ui.c);
    let passo = st.comp.passo(st.look.animations);
    // Up to a little more than all of it: what grows swings.
    let t = |dopo: f32| passo.as_ref().map_or(1.0, |p| p(dopo)).clamp(0.0, 1.06);
    match f {
        Figura::Giornata(v) => {
            for (i, r) in v.iter().enumerate() {
                if i > 0 {
                    let q = a.cut_top(if r.libere > 0 { LIBERE } else { TRA });
                    if r.libere > 0 {
                        for n in 0..4 {
                            ui.p.circle(q.x + 51.5, q.y + 6.5 + 6.3 * n as f32, 1.2, c.faint);
                        }
                        let t = if r.libere == 1 { due("un'ora libera", "an hour free").into() } else { due("{} ore libere", "{} hours free").replace("{}", &r.libere.to_string()) };
                        ui.text(&t, rect(q.x + 63.0, q.y, q.w - 63.0, q.h), 11.5, 400, c.dim);
                    }
                }
                let q = a.cut_top(RIGA);
                let k = if r.spenta { 0.5 } else { 1.0 };
                let sfuma = |x: Color| x.alpha(x.a * k);
                ui.right(&r.ora, rect(q.x, q.y, 40.0, 19.0), 12.5, 400, sfuma(c.text));
                let h = RIGA * t(0.05 * i as f32).min(1.0);
                ui.p.fill(rect(q.x + 50.0, q.y, 3.0, h), 1.5, sfuma(r.col));
                ui.text(&r.titolo, rect(q.x + 63.0, q.y, q.w - 63.0, 19.0), 13.5, 400, sfuma(c.text));
                ui.text(&r.sotto, rect(q.x + 63.0, q.y + 19.0, q.w - 63.0, 16.0), 11.5, 400, sfuma(c.dim));
            }
        }
        Figura::Giorni(scelto, cambia, domanda) => {
            let oggi = st.today();
            let meteo = matches!(**domanda, Domanda::Meteo(..));
            // It reaches out a little, so that the days stand in line with the text.
            let w = (a.w + 12.0) / 7.0;
            for i in 0..7 {
                let d = oggi.add(i);
                let r = rect(a.x - 6.0 + i as f32 * w, a.y, w, a.h).inset(1.0, 0.0);
                let su = d == *scelto;
                if su {
                    ui.p.fill(r, 8.0, c.accent.alpha(0.16));
                }
                ui.center(weekday_short(d.weekday()), rect(r.x, r.y + 4.0, r.w, 15.0), 11.5, 400, if su { c.accent } else { c.dim });
                let col = if su { c.accent } else { c.text };
                if meteo {
                    if let Some((_, _, high, sky)) = st.weather.as_ref().and_then(|w| w.days.iter().find(|x| x.0 == d)) {
                        ui.center(super::bar::sky_glyph(*sky, true), rect(r.x, r.y + 18.0, r.w, 17.0), 12.0, 400, c.text);
                        ui.center(&format!("{}°", high.round() as i64), rect(r.x + 2.0, r.y + 34.0, r.w, 15.0), 12.0, 400, col);
                    }
                } else {
                    ui.center(&d.d.to_string(), rect(r.x, r.y + 19.0, r.w, 17.0), 12.5, 400, col);
                    if !st.agenda(d).is_empty() {
                        ui.p.circle(r.cx(), r.y + 42.0, 2.0, c.accent);
                    }
                }
                ui.spot(r, &long_date(d), 8.0, Act::Comp(Cosa::Giorno(cambia(d, domanda)))).role = Role::Radio(su);
            }
        }
        Figura::Pioggia(v) => {
            let r = a.cut_top(ORE);
            let w = (r.w + 3.0) / v.len().max(1) as f32;
            for (i, (_, p)) in v.iter().enumerate() {
                let h = ((r.h - 2.0) * p / 100.0).max(3.0) * t(0.02 * i as f32);
                let q = rect(r.x + i as f32 * w, r.bottom() - h, w - 3.0, h);
                colonna(ui, q, (*p < super::risposte::PIOVE).then(|| c.accent.alpha(0.26)));
            }
            ui.p.fill(rect(r.x, r.bottom(), r.w, 1.0), 0.0, c.line);
            a.cut_top(5.0);
            segni(ui, a, &v.iter().map(|x| x.0).collect::<Vec<_>>(), w, true);
        }
        Figura::Gradi(v, _) => {
            let r = a.cut_top(ORE);
            let (lo, hi) = v.iter().fold((f32::MAX, f32::MIN), |m, h| (m.0.min(h.1), m.1.max(h.1)));
            let k = t(0.0);
            let y: Vec<f32> = v.iter().map(|h| 0.14 + 0.72 * k * (h.1 - lo) / (hi - lo).max(4.0)).collect();
            ui.p.chart(r, &y, 2.0, c.accent, true);
            // The sun stands at the present.
            let ora = (smooth_core::date::minutes(st.now) / 60) as u8;
            if let Some(y) = y.first().filter(|_| v[0].0 == ora) {
                ui.p.circle(r.x, r.bottom() - r.h * y, 4.0, ARANCIO);
            }
            a.cut_top(5.0);
            let w = a.w / (v.len().max(2) - 1) as f32;
            segni(ui, a, &v.iter().map(|x| x.0).collect::<Vec<_>>(), w, false);
        }
        Figura::Settimana(ora, prima) => {
            let r = a.cut_top(COLONNE);
            let most = ora.iter().chain(prima).copied().max().unwrap_or(0).max(600) as f32;
            let w = (r.w + 6.0) / 7.0;
            for i in 0..7 {
                let q = rect(r.x + i as f32 * w, r.y, w - 6.0, r.h);
                let h = |s: i64, k: f32| r.h / 1.06 * s as f32 / most * k;
                let (dietro, davanti) = (h(prima[i], 1.0), h(ora[i], t(0.04 * i as f32)));
                colonna(ui, rect(q.x, q.bottom() - dietro, q.w, dietro), Some(c.track));
                colonna(ui, rect(q.x + 7.0, q.bottom() - davanti, q.w - 14.0, davanti), None);
                ui.p.fill(rect(q.x, q.bottom(), q.w, 1.0), 0.0, c.line);
                let lettera: String = capital(weekday(i)).chars().take(1).collect();
                ui.center(&lettera, rect(q.x, q.bottom() + 5.0, q.w, 16.0), 11.5, 400, c.dim);
            }
        }
        Figura::Barre(v) => {
            for (i, (nome, valore, k)) in v.iter().enumerate() {
                let mut r = a.cut_top(BARRA);
                let b = rect(r.x, r.y + 20.0, r.w, 6.0);
                r.h = 17.0;
                let w = ui.p.measure(valore, 12.5, 400).ceil() + 2.0;
                ui.right(valore, r.cut_right(w), 12.5, 400, c.dim);
                r.cut_right(8.0);
                ui.text(nome, r, 12.5, 400, c.text);
                barra(ui, b, k * t(0.05 * i as f32), 3.0);
            }
        }
        Figura::Vasca(pieno, a_parole, tutto) => {
            let poco = *pieno > 0.9;
            ui.p.fill(a, 8.0, c.track);
            let su = a.bottom() - a.h * pieno.clamp(0.0, 1.0) * t(0.0).min(1.0);
            let onda = |y: f32| {
                let (x, w) = (a.x, a.w / 4.0);
                let q = |i: f32, dy: f32| format!("{:.1},{:.1}", x + w * i, y + dy);
                format!("M{} C{} {} {} C{} {} {} L{} L{} Z", q(0.0, 0.0), q(0.6, -7.0), q(1.2, 7.0), q(2.0, 0.0), q(2.8, -7.0), q(3.4, -6.0), q(4.0, 2.0), q(4.0, 200.0), q(0.0, 200.0))
            };
            ui.p.inside(a, 8.0, || {
                ui.p.vector(&onda(su), (0.0, 0.0), None, if poco { ARANCIO } else { AZZURRO });
                ui.p.vector(&onda(su + 9.0), (0.0, 0.0), None, BLU);
            });
            let r = rect(a.x + 12.0, a.bottom() - 28.0, a.w - 24.0, 18.0);
            // An empty disk is a low sea: the words stand above it.
            let col = if *pieno > 0.45 { Color::WHITE } else { c.text };
            ui.text(a_parole, r, 12.5, 400, col);
            ui.right(tutto, r, 12.5, 400, col);
        }
        Figura::Carica(v) => {
            let punta = a.cut_right(4.0);
            ui.p.fill(punta.center(4.0, 14.0), 2.0, c.track);
            a.cut_right(4.0);
            barra(ui, a, v * t(0.0), 8.0);
        }
        Figura::Fogli(v) => {
            for (nome, testo) in v {
                let h = foglio(ui.p.shared(), nome, testo);
                let r = a.cut_top(h + 20.0 + if nome.is_empty() { 0.0 } else { 18.0 });
                a.cut_top(6.0);
                ui.p.fill(r, 8.0, c.track);
                let mut q = r.inset(12.0, 10.0);
                if !nome.is_empty() {
                    ui.text(nome, q.cut_top(18.0).offset(0.0, -2.0), 11.5, 400, c.dim);
                }
                ui.p.clip(q);
                ui.para(testo, q, 13.0, c.text);
                ui.p.unclip();
            }
        }
        Figura::Attesa => {
            // A light goes over them, one after the other.
            let t = st.comp.mostra.filter(|_| st.look.animations).map(|t| t.elapsed().as_secs_f32());
            for (i, k) in [1.0, 0.92, 0.58].into_iter().enumerate() {
                let r = a.cut_top(20.0);
                let q = rect(r.x, r.y + 3.0, r.w * k, 9.0);
                ui.p.fill(q, 4.5, c.track);
                if let Some(t) = t {
                    let luce = 0.5 - 0.5 * (t * 3.2 - 0.8 * i as f32).cos();
                    ui.p.fill(q, 4.5, c.accent.alpha(0.3 * luce));
                }
            }
        }
        Figura::Prosa(testo, su) => {
            let (h, tutto) = prosa(ui.p.shared(), testo, *su);
            if *su {
                ui.p.fill(a, 8.0, c.track);
                a = rect(a.x + 12.0, a.y + 10.0, a.w - 16.0, h);
            }
            if tutto > h {
                ui.out.body = Some((a, tutto));
            } else {
                ui.para(testo, rect(a.x, a.y, largo(*su), a.h + 4.0), LEGGE, c.text);
            }
        }
        Figura::Campi(v) => {
            let n = nomi(ui.p.shared(), v);
            for (nome, valore) in v {
                let mut r = a.cut_top(alto(ui.p.shared(), valore, LEGGE, W - n - 14.0));
                a.cut_top(7.0);
                let q = r.cut_left(n);
                ui.text(nome, rect(q.x, q.y, q.w, 20.0), LEGGE, 400, c.dim);
                r.cut_left(14.0);
                ui.para(valore, r, LEGGE, c.text);
            }
        }
        Figura::Scelte(v) => {
            for (nome, act) in v {
                let r = a.cut_top(SCELTA);
                a.cut_top(6.0);
                ui.p.fill(r, 8.0, c.track);
                ui.text(nome, r.inset(12.0, 0.0), 13.0, 400, c.text);
                ui.spot(r, nome, 8.0, act.clone());
            }
        }
        Figura::Filo(v) => {
            for (i, (glyph, testo, fine)) in v.iter().enumerate() {
                if i > 0 {
                    let q = a.cut_top(PASSO);
                    let h = (PASSO - 6.0) * t(0.15).min(1.0);
                    ui.p.fill_gradient(rect(q.x + NODO / 2.0 - 1.0, q.y + 3.0, 2.0, h), 1.0, &[(0.0, CELESTE), (1.0, ARANCIO)], false);
                }
                let mut r = a.cut_top(NODO);
                let n = r.cut_left(NODO);
                if *fine {
                    ui.p.fill(n, NODO / 2.0, ARANCIO);
                } else {
                    ui.p.fill_slant(n, NODO / 2.0, CELESTE, BLU);
                }
                ui.p.icon(*glyph, n, 14.0, if *fine { INCHIOSTRO } else { Color::WHITE });
                r.cut_left(12.0);
                ui.text(testo, r, 13.5, 400, c.text);
            }
        }
    }
}
/// The long answer, scrolled.
pub fn body(ui: &mut Ui) {
    let (st, a) = (ui.st, ui.p.area());
    let Some(super::carta::Mezzo::Figure(v)) = st.comp.carta.as_ref().map(|c| &c.mezzo) else { return };
    if let Some(Figura::Prosa(t, su)) = v.iter().find(|f| matches!(f, Figura::Prosa(..))) {
        ui.p.text(t, rect(a.x, a.y, largo(*su), a.h + 4.0), smooth_compose::painter::TextStyle { size: LEGGE, weight: 400, align: Align::Left, color: ui.c.text, wrap: true });
    }
}
