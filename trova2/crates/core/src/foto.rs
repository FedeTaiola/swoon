//! The photo in Start: how it is cut, how large it is and where it stands. All measures are in units
//! from the upper right corner of the card, so Start and the settings show exactly the same.
use crate::{rect, Rect};
use serde::{Deserialize, Serialize};

/// How high the card is, and how far a cut-out person reaches out above it.
pub const CARD_H: f32 = 184.0;
pub const ABOVE: f32 = 12.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Taglio {
    Tondo,
    Riquadro,
    /// The whole picture, standing on the lower edge: for those without a background.
    #[default]
    Sagoma,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Foto {
    pub taglio: Taglio,
    /// 1 is as it comes: the window just filled, or the person standing on the edge.
    pub zoom: f32,
    /// Moved by hand from where it comes.
    pub x: f32,
    pub y: f32,
}
impl Default for Foto {
    fn default() -> Self {
        Foto { taglio: Taglio::Sagoma, zoom: 1.0, x: 0.0, y: 0.0 }
    }
}

impl Taglio {
    /// What of the picture is seen, and the radius of its corners.
    pub fn window(self) -> (Rect, f32) {
        const SIDE: f32 = 156.0;
        let r = rect(-110.0 - SIDE / 2.0, (CARD_H - SIDE) / 2.0, SIDE, SIDE);
        match self {
            Taglio::Tondo => (r, SIDE / 2.0),
            Taglio::Riquadro => (r, 22.0),
            Taglio::Sagoma => (rect(-688.0, -ABOVE, 688.0, CARD_H + ABOVE), 0.0),
        }
    }
    /// A window is never left partly empty, so there the least is 1.
    fn range(self) -> (f32, f32) {
        if self == Taglio::Sagoma { (0.5, 3.0) } else { (1.0, 4.0) }
    }
    /// What stays in place when the size changes and no pointer says otherwise.
    pub fn middle(self) -> (f32, f32) {
        if self == Taglio::Sagoma { (-140.0, 70.0) } else { self.window().0.center_point() }
    }
}

impl Foto {
    /// As it comes, but this large.
    fn natural(&self, (pw, ph): (f32, f32)) -> Rect {
        let win = self.taglio.window().0;
        let r = if self.taglio == Taglio::Sagoma {
            // Closer than it would fit: what is below the edge is cut off.
            let h = (win.h * 1.85).min(280.0 * ph / pw);
            let w = pw * h / ph;
            rect(-w - 16.0, (-ABOVE).max(CARD_H - h), w, h)
        } else {
            let k = (win.w / pw).max(win.h / ph);
            win.center(pw * k, ph * k)
        };
        r.center(r.w * self.zoom, r.h * self.zoom)
    }
    /// Where the picture goes. It never leaves a gap in its window, and a person never floats.
    pub fn place(&self, size: (f32, f32)) -> Rect {
        let r = self.natural(size);
        let (x, y) = (r.x + self.x, r.y + self.y);
        let win = self.taglio.window().0;
        let (x, y) = if self.taglio == Taglio::Sagoma {
            (x.clamp(-330.0 - r.w / 2.0, -20.0 - r.w / 2.0), y.min(CARD_H * 0.6).max(CARD_H - r.h))
        } else {
            (x.min(win.x).max(win.right() - r.w), y.min(win.y).max(win.bottom() - r.h))
        };
        rect(x, y, r.w, r.h)
    }
    /// The same without what `place` does not grant, so that dragging back answers at once.
    fn held(self, size: (f32, f32)) -> Foto {
        let (n, p) = (self.natural(size), self.place(size));
        Foto { x: p.x - n.x, y: p.y - n.y, ..self }
    }
    pub fn moved(self, size: (f32, f32), dx: f32, dy: f32) -> Foto {
        Foto { x: self.x + dx, y: self.y + dy, ..self }.held(size)
    }
    /// Larger or smaller, while what is at `at` stays there.
    pub fn zoomed(self, size: (f32, f32), zoom: f32, at: (f32, f32)) -> Foto {
        let (min, max) = self.taglio.range();
        let was = self.place(size);
        let to = Foto { zoom: zoom.clamp(min, max), ..self };
        let n = to.natural(size);
        let (u, v) = ((at.0 - was.x) / was.w, (at.1 - was.y) / was.h);
        Foto { x: at.0 - u * n.w - n.x, y: at.1 - v * n.h - n.y, ..to }.held(size)
    }
    /// The size as a slider has it: the same way always enlarges as much.
    pub fn level(&self) -> f32 {
        let (min, max) = self.taglio.range();
        ((self.zoom / min).ln() / (max / min).ln()).clamp(0.0, 1.0)
    }
    pub fn zoom_at(&self, level: f32) -> f32 {
        let (min, max) = self.taglio.range();
        min * (max / min).powf(level)
    }
    /// After reading it from a file that anyone may have written to.
    pub fn repair(&mut self) {
        let (min, max) = self.taglio.range();
        self.zoom = if self.zoom.is_finite() { self.zoom.clamp(min, max) } else { 1.0 };
        for v in [&mut self.x, &mut self.y] {
            *v = if v.is_finite() { v.clamp(-5000.0, 5000.0) } else { 0.0 };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SIZES: [(f32, f32); 4] = [(1024.0, 683.0), (600.0, 1024.0), (512.0, 512.0), (1024.0, 90.0)];
    const ALL: [Taglio; 3] = [Taglio::Tondo, Taglio::Riquadro, Taglio::Sagoma];

    #[test]
    fn wherever_it_is_dragged_there_is_no_gap() {
        for (size, taglio) in SIZES.iter().flat_map(|s| ALL.map(|t| (*s, t))) {
            for (dx, dy) in [(9000.0, 9000.0), (-9000.0, -9000.0), (0.0, 0.0)] {
                for zoom in [0.1, 1.0, 9.0] {
                    let f = Foto { taglio, ..Default::default() }.zoomed(size, zoom, (-100.0, 50.0)).moved(size, dx, dy);
                    let (r, w) = (f.place(size), taglio.window().0);
                    assert!(r.bottom() >= CARD_H - 14.1, "{f:?} {r:?}");
                    if taglio != Taglio::Sagoma {
                        assert!(r.x <= w.x + 0.01 && r.y <= w.y + 0.01 && r.right() >= w.right() - 0.01 && r.bottom() >= w.bottom() - 0.01, "{f:?} {r:?}");
                    }
                }
            }
        }
    }
    #[test]
    fn what_is_under_the_pointer_stays_there() {
        let (size, at) = (SIZES[0], (-100.0, 80.0));
        let f = Foto { taglio: Taglio::Tondo, ..Default::default() }.zoomed(size, 2.0, at);
        let under = |f: &Foto| { let r = f.place(size); ((at.0 - r.x) / r.w, (at.1 - r.y) / r.h) };
        let (a, g) = (under(&f), f.zoomed(size, 2.6, at));
        let b = under(&g);
        assert!((a.0 - b.0).abs() < 1e-3 && (a.1 - b.1).abs() < 1e-3);
        assert!((g.zoom_at(g.level()) - 2.6).abs() < 1e-3);
    }
    /// The photo of whoever had one before there was an editor.
    #[test]
    fn untouched_it_stands_as_it_always_did() {
        let r = Foto::default().place((640.0, 640.0));
        assert_eq!((r.right(), r.y, r.w), (-16.0, -ABOVE, 280.0));
    }
    #[test]
    fn a_broken_file_is_mended() {
        let mut f = Foto { taglio: Taglio::Tondo, zoom: f32::NAN, x: f32::INFINITY, y: 3.0 };
        f.repair();
        assert_eq!((f.zoom, f.x, f.y), (1.0, 0.0, 3.0));
    }
}
