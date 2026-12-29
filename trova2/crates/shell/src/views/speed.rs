//! The box under the networks: the traffic as it is, and the speed test with its dial.
use crate::speed::{Phase, Reading};
use crate::state::Act;
use crate::ui::Ui;
use crate::views::quick::seen;
use crate::views::trova::{due, pill};
use smooth_core::color::Color;
use smooth_compose::painter::Align;
use smooth_core::{rect, Rect};

pub const REST: f32 = 112.0;
pub const FULL: f32 = 330.0;
/// The marks of the dial: fine where connections usually are, up to a gigabit.
const MARKS: [f32; 9] = [0.0, 5.0, 10.0, 20.0, 50.0, 100.0, 250.0, 500.0, 1000.0];

/// Where a speed stands on the dial, 0–1.
pub fn dial(mbps: f32) -> f32 {
    let v = mbps.clamp(0.0, MARKS[8]);
    let i = (0..8).rfind(|i| v >= MARKS[*i]).unwrap_or(0);
    (i as f32 + (v - MARKS[i]) / (MARKS[i + 1] - MARKS[i])) / 8.0
}
/// Mbit/s with one figure after the comma, in the manner of the language.
fn number(v: f32) -> String {
    let s = if v >= 100.0 { format!("{v:.0}") } else { format!("{v:.1}") };
    if smooth_core::i18n::language_code() == "it" {
        s.replace('.', ",")
    } else {
        s
    }
}
/// Bytes a second as Mbit/s.
fn mbit(bytes: f32) -> f32 {
    bytes * 8.0 / 1e6
}
fn both(down: f32, up: f32) -> String {
    format!("↓ {}   ↑ {} Mbps", number(down), number(up))
}

pub fn draw(ui: &mut Ui, r: Rect) {
    let c = ui.c;
    ui.p.fill(r, 8.0, c.well);
    // One gives way to the other as the box grows or shuts: the traffic first, then the dial.
    let open = ((ui.st.speed.height - REST) / (FULL - REST)).clamp(0.0, 1.0);
    let runs = ui.st.speed.reading.is_some();
    let inner = r.inset(10.0, 8.0);
    ui.p.clip(r);
    let reading = ui.st.speed.reading.or(ui.st.speed.last);
    if let Some(reading) = reading {
        seen(ui, ((open - 0.35) / 0.45).clamp(0.0, 1.0), |ui| measuring(ui, inner, reading));
    }
    let rest = if reading.is_some() { (1.0 - open / 0.35).clamp(0.0, 1.0) } else { 1.0 };
    seen(ui, rest, |ui| resting(ui, inner));
    // One button in one place, whatever is written on it.
    let button = rect(inner.x, inner.bottom() - 32.0, inner.w, 32.0);
    pill(ui, button, if runs { due("Ferma", "Stop") } else { due("Prova velocità", "Test the speed") }, false, Act::Speed(!runs));
    ui.p.unclip();
}

fn resting(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let result = st.speed.result.as_ref().filter(|(net, _)| *net == st.net.name);
    let now = st.traffic.back().copied().unwrap_or_default();
    let (title, value) = match result {
        Some((_, r)) => (due("Ultima prova", "Last test"), both(r.down, r.up)),
        None if st.speed.failed => (due("Prova non riuscita", "The test failed"), both(mbit(now.0), mbit(now.1))),
        None => (due("Adesso", "Right now"), both(mbit(now.0), mbit(now.1))),
    };
    let head = a.cut_top(18.0);
    ui.text(title, head, 11.0, 400, c.dim);
    ui.right(&value, head, 12.0, 400, c.text);
    a.cut_bottom(32.0);
    let lines = a.inset(0.0, 6.0);
    // Both lines against the same top, so the upload does not look like the download.
    let peak = st.traffic.iter().flat_map(|t| [t.0, t.1]).fold(64.0 * 1024.0, f32::max);
    for (up, col) in [(true, c.faint), (false, c.accent)] {
        let mut v: Vec<f32> = st.traffic.iter().map(|t| if up { t.1 } else { t.0 } / peak).collect();
        v.splice(0..0, std::iter::repeat_n(0.0, 60usize.saturating_sub(v.len())));
        ui.p.chart(lines, &v, 1.5, col, !up);
    }
}

fn measuring(ui: &mut Ui, mut a: Rect, r: Reading) {
    let c = ui.c;
    a.cut_bottom(32.0 + 6.0);
    let values = a.cut_bottom(36.0);
    let radius = ((a.h - 14.0) / 1.78).min(a.w / 2.0 - 16.0).max(1.0);
    let (x, y) = (a.cx(), a.y + radius + 8.0);
    // Three quarters of a turn, open at the bottom.
    let (from, sweep) = (0.625, 0.75);
    let at = dial(ui.st.speed.needle);
    let col: Color = if r.phase == Phase::Up { c.fire.1 } else { c.accent };
    ui.p.arc(x, y, radius, 9.0, from, from + sweep, c.track);
    ui.p.arc(x, y, radius, 9.0, from, from + sweep * at, col);
    for (i, mark) in MARKS.iter().enumerate() {
        let (s, k) = ((from + sweep * i as f32 / 8.0) * std::f32::consts::TAU).sin_cos();
        let q = radius - 18.0;
        ui.center(&format!("{mark:.0}"), rect(x + q * s - 18.0, y - q * k - 7.0, 36.0, 14.0), 9.0, 400, c.dim);
    }
    let (s, k) = ((from + sweep * at) * std::f32::consts::TAU).sin_cos();
    let tip = radius - 30.0;
    ui.p.vector(&format!("M {x} {y} L {} {}", x + tip * s, y - tip * k), (0.0, 0.0), Some(2.5), c.text);
    ui.p.circle(x, y, 4.0, c.text);
    let (big, what) = match r.phase {
        Phase::Ping => ("…".to_string(), due("Sto misurando il ping", "Measuring the ping")),
        Phase::Up => (number(ui.st.speed.needle), due("Mbps in upload", "Mbps up")),
        _ => (number(ui.st.speed.needle), due("Mbps in download", "Mbps down")),
    };
    ui.p.text(&big, rect(x - 80.0, y + radius * 0.22, 160.0, 34.0), Ui::style(28.0, 400, c.text, Align::Center));
    ui.center(what, rect(x - 90.0, y + radius * 0.22 + 34.0, 180.0, 14.0), 10.5, 400, c.dim);
    let v = |on: bool, v: f32| if on { number(v) } else { "–".into() };
    let cells = [
        ("Ping", if r.ping > 0 { format!("{} ms", r.ping) } else { "–".into() }),
        ("Download", v(r.down > 0.0, r.down)),
        ("Upload", v(r.up > 0.0, r.up)),
    ];
    for (i, (name, value)) in cells.iter().enumerate() {
        let w = values.w / 3.0;
        let q = rect(values.x + w * i as f32, values.y, w, values.h);
        ui.center(name, rect(q.x, q.y + 2.0, q.w, 14.0), 10.0, 400, c.dim);
        ui.center(value, rect(q.x, q.y + 17.0, q.w, 17.0), 13.0, 400, c.text);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_dial_goes_from_nothing_to_a_gigabit() {
        assert_eq!((dial(0.0), dial(5.0), dial(1000.0), dial(5000.0)), (0.0, 0.125, 1.0, 1.0));
        assert_eq!(dial(75.0), 4.5 / 8.0);
    }
}
