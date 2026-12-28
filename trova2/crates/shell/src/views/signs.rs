//! Trova's own signs on the bar: one family, 20 high, lines of 1.1. What is on is in the accent colour, orange is only for trouble.
use crate::state::State;
use crate::ui::*;
use smooth_core::color::{rgb, Color, Palette};
use smooth_core::{rect, Rect};
use smooth_platform::power::Battery;
use smooth_platform::probe::Reach;

const LINE: Option<f32> = Some(1.1);

pub fn alarm(c: &Palette) -> Color {
    rgb(if c.dark { 0xff9a4d } else { 0xc8501a })
}

/// What the network does, in a word, and whether that is trouble. Being switched off is not.
pub fn net_word(st: &State) -> (&'static str, bool) {
    let n = &st.net;
    match () {
        // What has just answered counts for more than what Windows says.
        _ if !n.name.is_empty() && st.reach == Reach::No => ("No internet", true),
        _ if !n.name.is_empty() && st.reach == Reach::Slow => ("Slow", true),
        _ if n.online && n.wireless && n.bars == 1 => ("Weak", true),
        _ if n.online || !n.name.is_empty() && st.reach == Reach::Good => ("Online", false),
        _ if !n.name.is_empty() => ("No internet", true),
        _ if n.wifi == Some(false) && n.bluetooth != Some(true) => ("Airplane mode", false),
        _ if n.wifi == Some(false) => ("Wi-Fi off", false),
        _ => ("No network", false),
    }
}

pub fn net(ui: &mut Ui, r: Rect) {
    let (n, c) = (&ui.st.net, ui.c);
    let (word, bad) = net_word(ui.st);
    let at = (r.x, r.cy() - 10.0);
    let line = |d: &str, col: Color| ui.p.vector(d, at, LINE, col);
    let on = if bad { alarm(&c) } else { c.accent };
    if word == "Airplane mode" {
        line("M16.9,4.1 C17.6,4.7 17.0,5.8 16.2,6.7 L13.8,9.1 L15.5,16.5 L14.3,17.8 L10.9,11.9 L8.4,14.5 L8.7,17.0 L7.7,18.0 L6.0,15.0 L3.0,13.3 L4.0,12.3 L6.5,12.6 L9.1,10.1 L3.2,6.7 L4.5,5.5 L11.9,7.2 L14.3,4.8 C15.2,4.0 16.3,3.4 16.9,4.1 Z", c.accent);
    } else if !n.name.is_empty() && !n.wireless {
        line("M4.5,4 L17.5,4 L17.5,13 L14.5,13 L14.5,16 L7.5,16 L7.5,13 L4.5,13 Z M8,4 L8,7 M11,4 L11,7 M14,4 L14,7", if n.online { on } else { c.text.alpha(0.25) });
    } else {
        let bars = if n.online { n.bars.max(1) } else { 0 };
        let rest = c.text.alpha(if word == "No network" { 0.4 } else { 0.25 });
        ui.p.circle(at.0 + 11.0, at.1 + 15.8, 1.2, if bars > 0 { on } else { rest });
        for (i, d) in ["M7.6,12.6 A4.8,4.8 0 0 1 14.4,12.6", "M4.8,9.6 A8.8,8.8 0 0 1 17.2,9.6", "M2,6.6 A12.8,12.8 0 0 1 20,6.6"].into_iter().enumerate() {
            line(d, if bars as usize > i + 1 { on } else { rest });
        }
        if word == "No network" {
            line("M15.8,12.8 L19.8,16.8 M19.8,12.8 L15.8,16.8", c.text);
        }
    }
    if word == "No internet" {
        ui.p.vector("M4,2.5 L18,17.5", at, Some(1.4), on);
    }
}

/// Three levels and no more; silence is something else: the cross.
pub fn volume(ui: &mut Ui, r: Rect) {
    let (s, c) = (&ui.st.sound, ui.c);
    let at = (r.x, r.cy() - 10.0);
    let line = |d: &str, col: Color| ui.p.vector(d, at, LINE, col);
    line("M2,7.2 L5.2,7.2 L10,3 L10,17 L5.2,12.8 L2,12.8 Z", c.text);
    let level = match (s.volume * 100.0).round() as u32 {
        _ if s.muted => 0,
        0 => 0,
        1..=33 => 1,
        34..=66 => 2,
        _ => 3,
    };
    if level == 0 {
        return line("M14.5,7.2 L20,12.8 M20,7.2 L14.5,12.8", c.text);
    }
    for (i, d) in ["M13.4,7.4 A3.8,3.8 0 0 1 13.4,12.6", "M16.4,4.8 A7.6,7.6 0 0 1 16.4,15.2", "M19.4,2.2 A11.4,11.4 0 0 1 19.4,17.8"].into_iter().enumerate() {
        line(d, if i < level { c.accent } else { c.text.alpha(0.2) });
    }
}

/// Yellow with the leaf is the saver, the accent with the bolt is the mains, orange is little left.
pub fn battery(ui: &mut Ui, r: Rect, b: &Battery) {
    let c = ui.c;
    let at = (r.x, r.cy() - 10.0);
    let shell = if b.saver { rgb(if c.dark { 0xffd21f } else { 0xb98000 }) } else { c.text };
    ui.p.stroke(rect(at.0 + 0.8, at.1 + 3.0, 25.0, 14.0), 4.2, 1.1, shell);
    ui.p.vector("M27.8,8 L27.8,12", at, LINE, shell);
    let fill = match () {
        _ if b.saver => rgb(if c.dark { 0xffd21f } else { 0xf5b800 }),
        _ if b.plugged => c.accent,
        _ if b.percent <= 20 => alarm(&c),
        _ => c.text,
    };
    let w = 19.8 * b.percent.clamp(8, 100) as f32 / 100.0;
    let full = rect(at.0 + 3.4, at.1 + 5.6, w, 8.8);
    ui.p.fill(full, 2.0, fill);
    // The sign changes its colour where the charge ends.
    let mut sign = |under: Color, over: Color, draw: &dyn Fn(&Ui, Color)| {
        draw(ui, under);
        ui.p.clip(rect(at.0, at.1, 3.4 + w, 20.0));
        draw(ui, over);
        ui.p.unclip();
    };
    if b.plugged {
        sign(c.text, c.on_accent, &|ui, col| ui.p.vector("M14.2,5.9 L9.6,10.7 L12.8,10.7 L12.2,14.1 L16.8,9.3 L13.6,9.3 Z", at, None, col));
    } else if b.saver {
        sign(shell, smooth_core::tavolozza::INCHIOSTRO, &|ui, col| ui.p.vector("M13.3,5.9 C16.6,7.6 16.6,11 13.3,12.3 C10,11 10,7.6 13.3,5.9 Z M13.3,9.2 L13.3,14.2", at, LINE, col));
    }
}

pub fn clock(ui: &mut Ui, r: Rect) {
    let c = ui.c;
    let at = (r.x, r.cy() - 10.0);
    let m = ui.st.now.rem_euclid(86400) as f32 / 60.0;
    ui.p.stroke(rect(at.0 + 0.85, at.1 + 0.85, 18.3, 18.3), 9.15, 1.1, c.text);
    let hand = |turn: f32, len: f32, col: Color| {
        let (s, k) = (turn * std::f32::consts::TAU).sin_cos();
        ui.p.vector(&format!("M10,10 L{:.2},{:.2}", 10.0 + s * len, 10.0 - k * len), at, LINE, col);
    };
    hand(m / 720.0, 4.0, c.text);
    hand(m.floor() / 60.0, 6.0, c.accent);
}

/// The bell, and how many notifications wait.
pub fn bell(ui: &mut Ui, r: Rect) {
    let c = ui.c;
    let at = (r.x, r.cy() - 10.0);
    ui.p.vector("M10,2.4 A5.6,5.6 0 0 0 4.4,8 L4.4,11.2 L2.8,14.4 L17.2,14.4 L15.6,11.2 L15.6,8 A5.6,5.6 0 0 0 10,2.4 Z M8,17 A2.2,2.2 0 0 0 12,17", at, LINE, c.text);
    let n = ui.st.notes.len();
    if n > 0 {
        let s = if n > 9 { "9+".to_string() } else { n.to_string() };
        let w = if n > 9 { 19.0 } else { 14.0 };
        let b = rect(r.right() - w, r.cy() - 13.0, w, 14.0);
        ui.p.fill(b, 7.0, c.accent);
        ui.center(&s, b, 9.5, 600, c.on_accent);
    }
}
