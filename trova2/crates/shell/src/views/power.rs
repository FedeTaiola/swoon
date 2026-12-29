//! Under what takes the most memory: the last minute of processor and memory, the disks, and what can be pulled out.
use crate::state::{Act, State};
use crate::ui::Ui;
use crate::views::trova::{due, pill};
use smooth_core::{rect, Rect};
use smooth_platform::stats::Disk;
use std::collections::VecDeque;
use std::time::{Duration, Instant};

const MINUTE: Duration = Duration::from_secs(60);
const CHART: f32 = 74.0;
const TITLE: f32 = 22.0;
const DISK: f32 = 34.0;
const STICK: f32 = 42.0;

/// Add a measure and drop what is older than a minute. After a break it starts over.
pub fn keep(minute: &mut VecDeque<(Instant, f32, f32)>, now: Instant, cpu: f32, ram: f32) {
    if minute.back().is_some_and(|l| now - l.0 > Duration::from_secs(6)) {
        minute.clear();
    }
    minute.push_back((now, cpu, ram));
    while minute.front().is_some_and(|f| now - f.0 > MINUTE) {
        minute.pop_front();
    }
}
/// Built-in disks; those that can be pulled out have their own line.
fn inside(st: &State) -> impl Iterator<Item = &Disk> {
    st.stats.disks.iter().filter(|d| !st.drives.iter().any(|x| x.disks.iter().any(|y| y.letter == d.letter)))
}
/// A drive that has let go is still listed for a moment, and one that has no letter left is gone.
pub fn height(st: &State) -> f32 {
    CHART + TITLE + inside(st).count() as f32 * DISK + st.drives.len() as f32 * STICK
}
fn name(d: &Disk) -> String {
    let label = if d.label.is_empty() { due("Disco", "Disk") } else { &d.label };
    format!("{label} ({}:)", d.letter)
}
fn gb(n: u64) -> u64 {
    n >> 30
}
fn free(free: u64, total: u64) -> String {
    format!("{} GB {} {}", gb(free), due("liberi su", "free of"), gb(total))
}

pub fn draw(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut chart = a.cut_top(CHART);
    let head = chart.cut_top(TITLE);
    ui.text(due("Ultimo minuto", "Last minute"), head, 11.0, 400, c.dim);
    let last = st.minute.back().copied();
    // Only the names: how much it is now stands at the top of the card.
    let wide = ui.p.measure("RAM", 11.0, 400) + 2.0;
    let mut right = head;
    ui.right("RAM", right.cut_right(wide), 11.0, 400, c.dim);
    right.cut_right(10.0);
    ui.right("CPU", right, 11.0, 400, c.accent);
    let box_ = chart.inset(0.0, 4.0);
    ui.p.fill(box_, 8.0, c.well);
    if let Some((now, ..)) = last {
        // Each where its time is, the newest at the right edge.
        let x = |t: Instant| box_.right() - (now - t).as_secs_f32() / MINUTE.as_secs_f32() * box_.w;
        for (second, col) in [(true, c.dim), (false, c.accent)] {
            let points: Vec<(f32, f32)> = st.minute.iter().map(|m| (x(m.0), box_.bottom() - 4.0 - if second { m.2 } else { m.1 }.clamp(0.0, 1.0) * (box_.h - 8.0))).collect();
            if points.len() > 1 {
                let path: String = points.iter().enumerate().map(|(i, p)| format!("{} {:.1} {:.1} ", if i == 0 { "M" } else { "L" }, p.0, p.1)).collect();
                ui.p.vector(&path, (0.0, 0.0), Some(1.5), col);
            }
        }
    }
    ui.text(due("Dischi", "Disks"), a.cut_top(TITLE), 11.0, 400, c.dim);
    for d in inside(st) {
        let mut r = a.cut_top(DISK);
        let line = r.cut_top(18.0);
        ui.text(&name(d), line, 12.0, 400, c.text);
        ui.right(&free(d.free, d.total), line, 11.0, 400, c.dim);
        let bar = rect(r.x, r.y + 4.0, r.w, 4.0);
        ui.p.fill(bar, 2.0, c.track);
        let used = 1.0 - d.free as f32 / d.total.max(1) as f32;
        ui.p.fill(rect(bar.x, bar.y, bar.w * used.clamp(0.0, 1.0), bar.h), 2.0, if used > 0.9 { c.warn } else { c.accent });
    }
    for d in &st.drives {
        let mut r = a.cut_top(STICK).inset(0.0, 3.0);
        let asked = st.ejected.iter().find(|(n, _)| *n == d.number).and_then(|(_, done)| (*done != Some(false)).then_some(*done));
        match asked {
            Some(Some(_)) => {
                ui.text(due("Fatto, puoi togliere la chiavetta", "Done, you can pull it out"), r, 12.0, 400, c.text);
                continue;
            }
            Some(None) => {
                let w = r.cut_right(90.0);
                ui.right(due("Espello…", "Ejecting…"), w, 11.0, 400, c.dim);
            }
            None => {
                let out = r.cut_right(68.0);
                pill(ui, out, due("Espelli", "Eject"), false, Act::Eject(d.number));
                r.cut_right(6.0);
                let open = r.cut_right(56.0);
                let path = format!("{}:\\", d.disks.first().map_or('C', |d| d.letter));
                pill(ui, open, due("Apri", "Open"), false, Act::Url(path));
                r.cut_right(8.0);
            }
        }
        let failed = st.ejected.contains(&(d.number, Some(false)));
        let total: u64 = d.disks.iter().map(|d| d.total).sum();
        let how = match d.free() {
            _ if failed => due("In uso, non si stacca", "In use, not ejected").into(),
            Some(f) => free(f, total),
            None => due("Bloccata", "Locked").into(),
        };
        let names = d.disks.iter().map(name).collect::<Vec<_>>().join(", ");
        ui.text(&names, rect(r.x, r.cy() - 16.0, r.w, 17.0), 12.0, 400, c.text);
        ui.text(&how, rect(r.x, r.cy() + 1.0, r.w, 15.0), 10.5, 400, c.dim);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_the_last_minute_without_holes() {
        let (mut m, t) = (VecDeque::new(), Instant::now());
        for s in (0..=80).step_by(2) {
            keep(&mut m, t + Duration::from_secs(s), 0.5, 0.5);
        }
        assert_eq!(m.len(), 31);
        keep(&mut m, t + Duration::from_secs(200), 0.1, 0.1);
        assert_eq!(m.len(), 1);
    }
}
