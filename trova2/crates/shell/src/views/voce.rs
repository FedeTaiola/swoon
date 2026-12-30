//! While the companion listens: its sun with the lines of the voice, and the words as they come in the bubble of whoever
//! speaks. Words that are there never move but upwards.
use super::assist::{PAD, W};
use super::carta::Mezzo;
use super::idea::Idea;
use super::risposte::{detto, in_fondo, sole};
use super::trova::due;
use crate::compagno::Cosa;
use crate::state::*;
use crate::ui::*;
use crate::voce::{in_chiamata, rimedio, Ascolto, Fase};
use smooth_compose::painter::{Align, TextStyle};
use smooth_compose::sea::Voce;
use smooth_core::color::Color;
use smooth_core::rect;
use smooth_core::tavolozza::*;
use std::time::Instant;

pub const ALTA: f32 = 320.0;
const SIZE: f32 = 14.0;
const RIGA: f32 = 20.0;
/// How wide the words may get, and how many lines of them are seen.
const LARGA: f32 = 210.0;
const RIGHE: usize = 4;

/// What went wrong, as an answer.
pub fn guasto(v: &Ascolto) -> Option<Idea> {
    let Fase::Guasto(g) = v.fase else { return None };
    let (title, sub, word, act) = rimedio(g);
    Some(Idea { id: "voce no".into(), title: title.into(), sub: sub.into(), yes: (word, act), mezzo: Mezzo::Niente, ..Default::default() })
}
pub fn draw(ui: &mut Ui, v: &Ascolto) {
    let (st, now) = (ui.st, Instant::now());
    sole(ui, Voce::Ascolta, 82.0);
    let chiamata = v.fase == Fase::Ascolta && in_chiamata(st);
    detto(ui, 142.0, match v.fase {
        Fase::Finisce(_) => due("Finisco di scrivere", "Writing it down"),
        _ if !v.aperto => due("Un attimo", "One moment"),
        _ => due("Ti ascolto", "I am listening"),
    });
    if chiamata {
        ui.center(due("In chiamata ti sentono", "Those on the call hear you"), rect(PAD, 156.0, W - 2.0 * PAD, 18.0), 13.0, 400, ui.c.dim);
    }
    parole(ui, ALTA - PAD - super::assist::BUTTON - 10.0, v, if chiamata { RIGHE - 1 } else { RIGHE });
    if v.fase == Fase::Ascolta {
        if !st.look.animations {
            // Where the sea stands still, small bars tell that something is heard.
            ui.out.wave = Some((rect(W / 2.0 + 56.0, 74.0, 24.0, 16.0), Color::WHITE));
        }
        let fatto = due("Fatto", "Done");
        in_fondo(ui, &v.resta(now).map_or(fatto.into(), |s| format!("{fatto} · {s}")), Act::Comp(Cosa::Fatto));
    } else {
        in_fondo(ui, due("Annulla", "Cancel"), Act::Comp(Cosa::Annulla));
    }
}
/// The bubble with the last lines in it; it stands on `giu` and grows with the words.
fn parole(ui: &mut Ui, giu: f32, v: &Ascolto, quante: usize) {
    let sh = ui.p.shared();
    let largo = |s: &str| sh.measure(s, SIZE, 400, None).0;
    let (t, righe) = v.righe(LARGA, largo);
    if righe.is_empty() {
        return;
    }
    let w = righe.iter().map(|r| largo(&t[r.0..r.1])).fold(0.0, f32::max).ceil() + 26.0;
    let nate = v.nate.value(Instant::now()).clamp(0.0, 1.0);
    let (w, tutte) = v.bolla(w, righe.len() as f32 * RIGA, nate);
    let h = tutte.min(quante as f32 * RIGA) + 14.0;
    let r = rect(W - PAD - w, giu - h, w, h);
    super::carta::bolla(ui, r, Color::WHITE, true);
    ui.p.clip(r.inset(0.0, 7.0));
    let (fermo, viste) = (v.fermo(), v.viste());
    // New lines appear one after the other.
    let prima = righe.iter().position(|r| r.1 > viste).unwrap_or(righe.len());
    let nuove = (righe.len() - prima) as f32;
    for (i, &(da, fine)) in righe.iter().enumerate() {
        let q = rect(r.x + 13.0, r.bottom() - 7.0 - tutte + i as f32 * RIGA, LARGA + 4.0, RIGA);
        if q.bottom() < r.y || q.y > r.bottom() {
            continue;
        }
        let nata = (nate * nuove - i.saturating_sub(prima) as f32).clamp(0.0, 1.0);
        // Firm words, those that may still change, and of both those that are just coming.
        let mut tagli = [da, fermo.clamp(da, fine), viste.clamp(da, fine), fine];
        tagli.sort_unstable();
        for p in tagli.windows(2).filter(|p| p[0] < p[1]) {
            let k = if p[0] < fermo { 1.0 } else { 0.6 } * if p[0] < viste { 1.0 } else { nata };
            ui.p.text(&t[p[0]..p[1]], rect(q.x + largo(&t[da..p[0]]), q.y, q.w, q.h), TextStyle { size: SIZE, weight: 400, align: Align::Left, color: PAROLE.alpha(k), wrap: false });
        }
    }
    ui.p.unclip();
}
