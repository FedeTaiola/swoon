//! While the companion listens: the sea, the words as they come, and what ends it. The letters never change their size
//! and words that are there never move but upwards, under the foam.
use super::assist::{BUTTON, PAD, W};
use super::trova::due;
use crate::compagno::Cosa;
use crate::state::*;
use crate::ui::*;
use crate::voce::{a_chi, in_chiamata, rimedio, Ascolto, Fase, TASTIERA};
use smooth_compose::painter::{Align, Shared, TextStyle};
use smooth_core::{rect, Rect};
use std::time::Instant;

const SIZE: f32 = 17.0;
const RIGA: f32 = 24.0;
/// So many lines are seen while it listens, and so many beside a problem.
const RIGHE: usize = 5;
const POCHE: usize = 2;
/// Room to read it again: half a line tells that there is more.
const RILEGGE: f32 = 8.5 * RIGA;
/// Two lines: the title and what is below it need as much.
const TITOLO: f32 = 58.0;
const ARIA: f32 = 10.0;
/// So far the lines reach up under the sea, and there they fade.
pub const SOTTO: f32 = 8.0;

fn larga() -> f32 {
    W - 2.0 * PAD
}
fn righe(v: &Ascolto, sh: &Shared) -> (String, Vec<(usize, usize)>) {
    v.righe(larga(), |s| sh.measure(s, SIZE, 400, None).0)
}
/// How high the words are, and all of them.
fn testo_alto(v: &Ascolto, sh: &Shared) -> (f32, f32) {
    let tutte = righe(v, sh).1.len() as f32 * RIGA;
    let posto = match v.fase {
        Fase::Rilegge => RILEGGE,
        Fase::Guasto(_) => POCHE as f32 * RIGA,
        _ => RIGHE as f32 * RIGA,
    };
    (tutte.min(posto), tutte)
}
/// Below the sea, without the margin at the end.
pub fn alto(st: &State, sh: &Shared, v: &Ascolto) -> f32 {
    let t = testo_alto(v, sh).0;
    let t = match v.fase {
        Fase::Guasto(_) => TITOLO + if t > 0.0 { t + ARIA } else { 0.0 },
        _ => t.max(TITOLO - ARIA) + ARIA,
    };
    t + BUTTON + if st.look.animations || v.fase != Fase::Ascolta { 0.0 } else { LIVELLO }
}
/// Where the sea stands still, small bars tell that something is heard.
const LIVELLO: f32 = 24.0;

pub fn draw(ui: &mut Ui, mut a: Rect, v: &Ascolto) {
    let (st, c, now) = (ui.st, ui.c, Instant::now());
    let (t, tutte) = testo_alto(v, ui.p.shared());
    let titolo = |ui: &Ui, a: Rect, big: &str, sub: &str| {
        let size = (20.0 * a.w / (ui.p.measure(big, 20.0, 400) + 2.0)).clamp(12.5, 20.0);
        ui.text(big, rect(a.x, a.y - 1.0, a.w, 32.0), size, 400, c.text);
        ui.text(sub, rect(a.x, a.y + 28.0, a.w, 18.0), 12.5, 400, c.dim);
    };
    let problema = matches!(v.fase, Fase::Guasto(_));
    if let Fase::Guasto(g) = v.fase {
        let (big, sub, ..) = rimedio(g);
        titolo(ui, a.cut_top(TITOLO), big, sub);
    }
    if problema {
        // Only its end, to see that it is still there.
        parole(ui, a.cut_top(t), v, POCHE);
        a.cut_top(if t > 0.0 { ARIA } else { 0.0 });
    } else if t > 0.0 {
        let r = a.cut_top(t.max(TITOLO - ARIA));
        ui.out.body = Some((rect(r.x, r.y - SOTTO, r.w, t + SOTTO), tutte + SOTTO));
        ui.out.tail = v.fase != Fase::Rilegge;
        a.cut_top(ARIA);
    } else {
        let r = a.cut_top(TITOLO);
        match v.fase {
            Fase::Finisce(_) => titolo(ui, r, due("Finisco di scrivere", "Writing it down"), due("Un momento", "One moment")),
            Fase::Ascolta if !v.aperto => titolo(ui, r, due("Un attimo", "One moment"), due("Si sveglia il microfono", "The microphone wakes up")),
            _ => titolo(ui, r, due("Ti ascolto", "I am listening"), if in_chiamata(st) { due("In chiamata ti sentono", "Those on the call hear you") } else { due("Di' pure", "Go ahead") }),
        }
    }
    if v.fase == Fase::Ascolta && !st.look.animations {
        ui.out.wave = Some((a.cut_top(LIVELLO).center(24.0, 16.0), c.accent));
    }
    let mut r = a.cut_top(BUTTON);
    let lascia = due("Annulla", "Cancel");
    let destra = |ui: &mut Ui, r: &mut Rect| {
        let q = r.cut_right(ui.p.measure(lascia, 13.0, 400).ceil() + 30.0);
        r.cut_right(8.0);
        tasto(ui, q, lascia, Kind::Quiet, Act::Comp(Cosa::Annulla));
    };
    match v.fase {
        Fase::Ascolta => {
            destra(ui, &mut r);
            let fatto = due("Fatto", "Done");
            let word = v.resta(now).map_or(fatto.into(), |s| format!("{fatto} · {s}"));
            tasto(ui, r, &word, Kind::Primary, Act::Comp(Cosa::Fatto));
        }
        Fase::Finisce(_) => {
            destra(ui, &mut r);
            if t > 0.0 {
                ui.text(due("Finisco di scrivere", "Writing it down"), r, 12.5, 400, c.dim);
            }
        }
        Fase::Rilegge => {
            destra(ui, &mut r);
            tasto(ui, r, a_chi(st, &v.testo()), Kind::Primary, Act::Comp(Cosa::Manda));
        }
        Fase::Guasto(g) => {
            let q = r.cut_right(BUTTON);
            r.cut_right(8.0);
            ui.p.fill(q, 8.0, c.track);
            ui.p.icon(TASTIERA, q, 15.0, c.text);
            ui.spot(q, due("Scrivi", "Write"), 8.0, Act::Comp(Cosa::Scrivi));
            let (_, _, word, act) = rimedio(g);
            ui.slim(r, None, word, Kind::Primary, act);
        }
    }
}
/// A button that goes along when the lines above it get more, on the same spring as the glass.
fn tasto(ui: &mut Ui, r: Rect, label: &str, kind: Kind, act: Act) {
    ui.out.sprites.push(Sprite { key: format!("tasto{}", if kind == Kind::Primary { "si" } else { "no" }), r, draw: Drawn::Button(label.into(), kind), magnify: false, tilt: 0.0 });
    ui.spot(r, label, 8.0, act);
}

/// The last of the lines, so many of them, down to the end of `a`.
fn parole(ui: &Ui, a: Rect, v: &Ascolto, quante: usize) {
    let c = ui.c;
    let (t, righe) = righe(v, ui.p.shared());
    let righe = &righe[righe.len().saturating_sub(quante)..];
    let su = a.h - righe.len() as f32 * RIGA;
    let nate = v.nate.value(Instant::now()).clamp(0.0, 1.0);
    let (fermo, viste) = (v.fermo(), v.viste());
    // New lines appear one after the other.
    let prima = righe.iter().position(|r| r.1 > viste).unwrap_or(righe.len());
    let nuove = (righe.len() - prima) as f32;
    for (i, &(da, fine)) in righe.iter().enumerate() {
        let r = rect(a.x, a.y + su + i as f32 * RIGA, a.w, RIGA);
        if !ui.p.sees(r) {
            continue;
        }
        let nata = (nate * nuove - i.saturating_sub(prima) as f32).clamp(0.0, 1.0);
        // Firm words, those that may still change, and of both those that are just coming.
        let mut tagli = [da, fermo.clamp(da, fine), viste.clamp(da, fine), fine];
        tagli.sort_unstable();
        for p in tagli.windows(2).filter(|p| p[0] < p[1]) {
            let x = ui.p.measure(&t[da..p[0]], SIZE, 400);
            let col = if p[0] < fermo { c.text } else { c.dim };
            let col = if p[0] < viste { col } else { col.alpha(col.a * nata) };
            ui.p.text(&t[p[0]..p[1]], rect(r.x + x, r.y, r.w, r.h), TextStyle { size: SIZE, weight: 400, align: Align::Left, color: col, wrap: false });
        }
    }
}
/// All the words, scrolled.
pub fn body(ui: &mut Ui) {
    let (st, a) = (ui.st, ui.p.area());
    let Some(v) = &st.comp.voce else { return };
    parole(ui, a, v, usize::MAX);
    if v.fase == Fase::Rilegge {
        let s = ui.spot(a, due("Correggi", "Correct it"), 8.0, Act::Comp(Cosa::Scrivi));
        s.role = Role::Field;
        s.glow = None;
    }
}
