//! The mark of the app: waves and a sun in a circle. They are always there; what happens is told by what the sun
//! does. The compositor moves it. Drawn on 240×240, as the icon is; wider than high it is the head of a panel.
use crate::gfx::{Gfx, Layer};
use crate::glass::{fade, go, scale, span};
use crate::painter::{Align, Painter, TextStyle};
use crate::parts::glide;
use smooth_motion::Spring;
use smooth_shapes::color::Color;
use smooth_shapes::tavolozza::*;
use smooth_shapes::{rect, Rect};
use std::rc::Rc;
use std::time::Duration;
use windows::core::*;
use windows::UI::Composition::*;
use windows_numerics::{Vector2, Vector3};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mood {
    #[default]
    Calm,
    /// Waves and sun dance.
    Music,
    /// The sun parts into two closed eyes.
    Happy,
    /// Somebody writes: the sun dives and jumps out.
    Hello,
    /// The sun shakes its head.
    No,
    /// It thinks, or listens: the waves go to and fro under a quiet sun.
    Pensa,
    /// So many minutes until something begins: they stand in a big sun.
    Soon(u8),
    /// It hears somebody speak: the sun comes up, and the waves go as high as the voice (`Sea::voce`).
    Ascolta,
    /// The same, but the time is nearly up: the sun goes down to the water.
    Cala,
    /// The microphone gives nothing at all: a flat sea.
    Piatta,
}
/// How long the sun goes down.
pub const CALA: Duration = Duration::from_secs(30);
/// Around which height each wave swells, in 240ths, and how high it is in silence and with a loud voice.
const SPECCHIO: [f32; 2] = [130.0, 170.0];
const ONDA: [(f32, f32); 2] = [(0.5, 1.6), (0.75, 1.3)];
const PIATTA: f32 = 0.3;
/// How far they reach down below what is seen, so that nothing shows under a flat sea.
const FONDO: f32 = 3.0 * OVER;
fn onda(i: usize, level: f32) -> f32 {
    ONDA[i].0 + (ONDA[i].1 - ONDA[i].0) * level.clamp(0.0, 1.0)
}
/// Up at once with the voice, down slowly in the silence.
fn verso(da: f32, a: f32) -> Spring {
    Spring::new(if a > da { 24.0 } else { 7.0 }, 1.0)
}

type Point = (f32, f32);
/// Where everything stands, in 240ths of the height.
struct Scene {
    /// Middle and radius: at rest, and with minutes in it.
    sun: (f32, f32, f32),
    big: (f32, f32, f32),
    /// The middles of the two eyes. Each is the arc `M88 88 Q120 48 152 88`, 16 thick, that Fede chose.
    eyes: [f32; 2],
    /// The blue wave and the white one: a start, then curves. They reach `OVER` further than what is seen.
    waves: [&'static [Point]; 2],
    /// Where the picture ends below, from left to right; without it, at its lower edge.
    shore: Option<&'static [Point]>,
}
const ROUND: Scene = Scene {
    sun: (146.0, 84.0, 34.0),
    big: (120.0, 84.0, 63.0),
    eyes: [64.0, 176.0],
    waves: [
        &[(-60.0, 200.0), (-30.0, 186.0), (-12.0, 186.0), (5.5, 156.0), (40.0, 88.0), (100.0, 110.0), (124.0, 142.0), (148.0, 174.0), (196.0, 168.0), (240.0, 120.0), (262.0, 98.0), (280.0, 100.0), (300.0, 90.0)],
        &[(-60.0, 210.0), (-30.0, 200.0), (-10.0, 192.0), (14.4, 177.0), (52.0, 152.0), (96.0, 168.0), (128.0, 188.0), (164.0, 210.0), (197.0, 205.0), (223.9, 180.0), (250.0, 160.0), (270.0, 160.0), (300.0, 150.0)],
    ],
    shore: None,
};
/// Good for up to three times as wide as high.
const WIDE: Scene = Scene {
    sun: (490.0, 90.0, 44.0),
    big: (490.0, 98.0, 74.0),
    eyes: [434.0, 546.0],
    waves: [
        &[(-64.0, 167.0), (43.0, 73.0), (150.0, 86.0), (257.0, 141.0), (364.0, 197.0), (471.0, 197.0), (800.0, 80.0)],
        &[(-64.0, 214.0), (64.0, 154.0), (171.0, 171.0), (279.0, 202.0), (386.0, 232.0), (514.0, 214.0), (800.0, 158.0)],
    ],
    // The white wave again, 24 further down: what is below it is the next wave.
    shore: Some(&[(-64.0, 238.0), (64.0, 178.0), (171.0, 195.0), (279.0, 226.0), (386.0, 256.0), (514.0, 238.0), (800.0, 182.0)]),
};
fn scene(w: f32, h: f32) -> &'static Scene {
    if w > h { &WIDE } else { &ROUND }
}
/// `M` and curves through these points.
fn line(d: &[Point], k: f32) -> String {
    let q = |(x, y): Point| format!("{:.2},{:.2}", x * k, y * k);
    let curves: String = d[1..].chunks(3).map(|c| format!(" C{} {} {}", q(c[0]), q(c[1]), q(c[2]))).collect();
    format!("M{}{curves}", q(d[0]))
}
/// All that is above the shore.
fn land(d: &[Point], k: f32) -> String {
    let (from, to) = (d[0].0 * k, d[d.len() - 1].0 * k);
    format!("{} L{to:.2},{:.2} L{from:.2},{:.2} Z", line(d, k), -OVER * k, -OVER * k)
}
/// Of the upper corners of the wide one: that of the glass of a panel.
const CORNER: f32 = 28.0;
/// How much the sun comes up when the pointer does.
const UP: f32 = 20.0;
/// Where the head of a panel is low, its sea begins above the glass: the sun comes down so far into what is seen, and is so small.
const GIU: f32 = 36.0;
const PICCOLO: f32 = 0.73;
/// First one sees the mark, then what it does.
const WAIT: Duration = Duration::from_millis(280);
/// How far the waves reach over the circle, for when they move.
const OVER: f32 = 60.0;

fn eyes(p: &Painter, s: &Scene, k: f32, at: Point) {
    for x in s.eyes {
        let q = |dx: f32, y: f32| format!("{:.2},{:.2}", (x + dx) * k, y * k);
        // The same curve as the quadratic one.
        let d = format!("M{} C{} {} {}", q(-32.0, 88.0), q(-32.0 / 3.0, 184.0 / 3.0), q(32.0 / 3.0, 184.0 / 3.0), q(32.0, 88.0));
        p.vector(&d, at, Some(16.0 * k), ARANCIO);
    }
}
fn minutes(p: &Painter, s: &Scene, k: f32, at: Point, n: u8) {
    let (x, y, q) = (at.0 + s.big.0 * k, at.1 + s.big.1 * k, s.big.2 * k);
    p.circle(x, y, q, ARANCIO);
    let size = if n > 9 { 84.0 } else { 108.0 } * q / ROUND.big.2;
    p.text(&n.to_string(), rect(x - 2.0 * q, y - q, 4.0 * q, 2.0 * q), TextStyle { size, weight: 600, align: Align::Center, color: INCHIOSTRO, wrap: false });
}
/// One wave with what is below it, wider than what is seen.
fn wave(p: &Painter, s: &Scene, k: f32, at: Point, white: bool) {
    let d = s.waves[white as usize];
    let (from, to, deep) = (d[0].0 * k, d[d.len() - 1].0 * k, (300.0 + FONDO) * k);
    p.vector(&format!("{} L{to:.2},{deep:.2} L{from:.2},{deep:.2} Z", line(d, k)), at, None, if white { Color::WHITE } else { AZZURRO });
}

/// The mark at rest in that mood. A wide one that begins above its glass is low (`Sea::basso`).
pub fn still(p: &Painter, r: Rect, mood: Mood) {
    if r.w > r.h {
        // Its lower corners are cut off, or they would be round too.
        let k = r.h / 240.0;
        let d: Vec<Point> = WIDE.shore.unwrap().iter().map(|(x, y)| (x + r.x / k, y + r.y / k)).collect();
        let shape = land(&d, k);
        p.inside_path(r, &shape, || picture(p, r, rect(r.x, r.y, r.w, r.h + CORNER), CORNER, mood));
    } else {
        picture(p, r, r, r.w / 2.0, mood);
    }
}
fn picture(p: &Painter, r: Rect, shape: Rect, q: f32, mood: Mood) {
    let (s, k, at) = (scene(r.w, r.h), r.h / 240.0, (r.x, r.y));
    let sotto = if mood == Mood::Cala { 37.0 } else { 0.0 };
    if mood == Mood::Happy {
        p.fill(shape, q, CELESTE);
    } else {
        p.fill_slant(shape, q, NOTTE.0, NOTTE.1);
    }
    p.inside(shape, q, || {
        match mood {
            Mood::Happy => eyes(p, s, k, at),
            Mood::Soon(_) => {}
            _ => {
                let (giu, q) = if r.y < 0.0 { (GIU, PICCOLO) } else { (0.0, 1.0) };
                p.circle(r.x + s.sun.0 * k, r.y + (s.sun.1 + sotto + giu) * k, s.sun.2 * q * k, ARANCIO)
            }
        }
        wave(p, s, k, at, false);
        wave(p, s, k, at, true);
        if let Mood::Soon(n) = mood {
            minutes(p, s, k, at, n);
        }
    });
}

/// The same, alive.
pub struct Sea {
    pub root: ContainerVisual,
    day: Layer,
    /// Suns and eyes; what they do they do in here.
    astri: ContainerVisual,
    low: bool,
    suns: [Layer; 2],
    eyes: Layer,
    waves: [Layer; 2],
    soon: Layer,
    scene: &'static Scene,
    /// How large it is, and how many pixels are one unit.
    size: (f32, f32, f32),
    mood: Mood,
    /// The pointer is there.
    up: bool,
    /// How loud the voice was, and how far it has carried the waves.
    level: f32,
    corsa: f32,
    moving: bool,
}

impl Sea {
    /// `w` by `h` units at `scale`; calm to begin with.
    pub fn new(gfx: &Rc<Gfx>, w: f32, h: f32, scale: f32) -> Result<Sea> {
        let c = &gfx.compositor;
        let s = scene(w, h);
        let (k, size) = (h / 240.0, Vector2 { X: w * scale, Y: h * scale });
        let root = c.CreateContainerVisual()?;
        root.SetSize(size)?;
        // The wide one is cut to shape by the glass it is in. That swings a little past its size, so there is more
        // of it at the sides and above.
        let over = if w > h { OVER * k } else { 0.0 };
        if w <= h {
            let half = Vector2 { X: size.X / 2.0, Y: size.Y / 2.0 };
            let round = c.CreateEllipseGeometry()?;
            round.SetCenter(half)?;
            round.SetRadius(half)?;
            root.SetClip(&c.CreateGeometricClipWithGeometry(&round)?)?;
        }
        if let Some(d) = s.shore {
            // Otherwise a free shape is cut in steps.
            root.SetBorderMode(CompositionBorderMode::Soft)?;
            root.SetClip(&c.CreateGeometricClipWithGeometry(&c.CreatePathGeometryWithPath(&gfx.shape(&land(d, k * scale))?)?)?)?;
        }
        let layer = |w: f32, h: f32, draw: &dyn Fn(&mut Painter)| -> Result<Layer> {
            let l = gfx.layer()?;
            l.paint(w, h, scale, draw)?;
            root.Children()?.InsertAtTop(&l.visual)?;
            Ok(l)
        };
        let sky = layer(w + 2.0 * over, h + over, &|p| p.fill_slant(p.area(), 0.0, NOTTE.0, NOTTE.1))?;
        let day = layer(w + 2.0 * over, h + over, &|p| p.fill(p.area(), 0.0, CELESTE))?;
        for l in [&sky, &day] {
            glide(&l.visual, -over * scale, -over * scale, None)?;
        }
        // A pixel more all around, or its edge would be cut.
        let half = s.sun.2 * k + 1.0;
        let sun = || layer(2.0 * half, 2.0 * half, &|p| p.circle(half, half, s.sun.2 * k, ARANCIO));
        let suns = [sun()?, sun()?];
        let eyes = layer(w, h, &|p| eyes(p, s, k, (0.0, 0.0)))?;
        let sea = |white| -> Result<Layer> {
            let l = layer(w + 2.0 * OVER * k, h + (OVER + FONDO) * k, &|p| wave(p, s, k, (OVER * k, OVER * k), white))?;
            glide(&l.visual, -OVER * k * scale, -OVER * k * scale, None)?;
            Ok(l)
        };
        let astri = c.CreateContainerVisual()?;
        astri.SetCenterPoint(Vector3 { X: s.sun.0 * k * scale, Y: s.sun.1 * k * scale, Z: 0.0 })?;
        for l in suns.iter().chain([&eyes]) {
            root.Children()?.Remove(&l.visual)?;
            astri.Children()?.InsertAtTop(&l.visual)?;
        }
        root.Children()?.InsertAtTop(&astri)?;
        let waves = [sea(false)?, sea(true)?];
        for (l, y) in waves.iter().zip(SPECCHIO) {
            l.visual.SetCenterPoint(Vector3 { X: 0.0, Y: (OVER + y) * k * scale, Z: 0.0 })?;
        }
        let soon = layer(w, h, &|_| {})?;
        for l in &suns {
            glide(&l.visual, (s.sun.0 * k - half) * scale, (s.sun.1 * k - half) * scale, None)?;
            l.visual.SetCenterPoint(Vector3 { X: half * scale, Y: half * scale, Z: 0.0 })?;
        }
        soon.visual.SetCenterPoint(Vector3 { X: s.big.0 * k * scale, Y: s.big.1 * k * scale, Z: 0.0 })?;
        for l in [&day, &eyes, &soon] {
            l.visual.SetOpacity(0.0)?;
        }
        let root = if w > h {
            // The waves reach further down than the head of the panel does.
            let (window, all) = (c.CreateContainerVisual()?, c.CreateContainerVisual()?);
            window.SetSize(Vector2 { X: size.X + 2.0 * over * scale, Y: size.Y + over * scale })?;
            window.SetOffset(Vector3 { X: -over * scale, Y: -over * scale, Z: 0.0 })?;
            window.SetClip(&c.CreateInsetClip()?)?;
            root.SetOffset(Vector3 { X: over * scale, Y: over * scale, Z: 0.0 })?;
            window.Children()?.InsertAtTop(&root)?;
            all.Children()?.InsertAtTop(&window)?;
            all
        } else {
            root
        };
        Ok(Sea { root, day, astri, low: false, suns, eyes, waves, soon, scene: s, size: (w, h, scale), mood: Mood::Calm, up: false, level: 0.0, corsa: 0.0, moving: false })
    }

    /// The sea has gone up, and part of its sky is no longer seen.
    pub fn basso(&mut self, si: bool, on: Option<Spring>) -> Result<()> {
        if std::mem::replace(&mut self.low, si) == si {
            return Ok(());
        }
        let (y, q) = if si { (GIU * self.k(), PICCOLO) } else { (0.0, 1.0) };
        go(&self.astri, h!("Offset.Y"), None, y, on, Duration::ZERO)?;
        scale(&self.astri, None, q, on, Duration::ZERO)
    }
    /// `moving`: otherwise it is there at once, and does not dance.
    pub fn mood(&mut self, to: Mood, moving: bool) -> Result<()> {
        self.moving = moving;
        let was = std::mem::replace(&mut self.mood, to);
        if was == to {
            return Ok(());
        }
        let (w, h, zoom) = self.size;
        let (unit, k) = (h / 240.0, self.k());
        let (sun, big) = (self.scene.sun, self.scene.big);
        if let Mood::Soon(n) = to {
            self.soon.paint(w, h, zoom, |p| minutes(p, self.scene, unit, (0.0, 0.0), n))?;
            if matches!(was, Mood::Soon(_)) {
                return Ok(());
            }
        }
        let on = moving.then_some(Spring::new(16.0, 0.72));
        let ms = |n: u64| if moving { Duration::from_millis(n) } else { Duration::ZERO };
        let wait = if moving { WAIT } else { Duration::ZERO };
        let (happy, soon) = (to == Mood::Happy, matches!(to, Mood::Soon(_)));
        let base = |half: f32, at: f32| (at * unit - half) * zoom;
        let half = sun.2 * unit + 1.0;
        for (s, x) in self.suns.iter().zip(self.scene.eyes) {
            let (x, y) = if happy { (x, 74.0) } else if soon { (big.0, big.1) } else { (sun.0, self.sun()) };
            go(&s.visual, h!("Offset.X"), None, base(half, x), on, wait)?;
            go(&s.visual, h!("Offset.Y"), None, base(half, y), on, wait)?;
            scale(&s.visual, None, if soon { big.2 / sun.2 } else { 1.0 }, on, wait)?;
            fade(&s.visual, None, if happy { 0.0 } else { 1.0 }, ms(120), if happy { wait + ms(160) } else { Duration::ZERO })?;
        }
        fade(&self.eyes.visual, None, if happy { 1.0 } else { 0.0 }, ms(160), if happy { wait + ms(160) } else { Duration::ZERO })?;
        fade(&self.day.visual, None, if happy { 1.0 } else { 0.0 }, ms(400), if happy { wait } else { Duration::ZERO })?;
        fade(&self.soon.visual, None, if soon { 1.0 } else { 0.0 }, ms(160), if soon { wait + ms(120) } else { Duration::ZERO })?;
        let sente = matches!(to, Mood::Ascolta | Mood::Cala);
        for (i, l) in self.waves.iter().enumerate() {
            if !(sente && matches!(was, Mood::Ascolta | Mood::Cala)) {
                go(&l.visual, h!("Offset.X"), None, -OVER * k, on, Duration::ZERO)?;
            }
            go(&l.visual, h!("Offset.Y"), None, -OVER * k, on, Duration::ZERO)?;
            let alta = if sente && moving { onda(i, self.level) } else if to == Mood::Piatta { PIATTA } else { 1.0 };
            go(&l.visual, h!("Scale.Y"), None, alta, moving.then_some(Spring::new(7.0, 1.0)), Duration::ZERO)?;
        }
        if !moving {
            return Ok(());
        }
        let (x, y) = (base(half, sun.0), base(half, sun.1));
        match to {
            Mood::Music => {
                for (l, (dx, dy)) in self.waves.iter().zip([(26.0, 14.0), (-26.0, -8.0)]) {
                    self.sway(&l.visual, h!("Offset.X"), -OVER * k, dx * k)?;
                    self.sway(&l.visual, h!("Offset.Y"), -OVER * k, dy * k)?;
                }
                for s in &self.suns {
                    self.sway(&s.visual, h!("Offset.Y"), y - 6.0 * k, 16.0 * k)?;
                }
            }
            Mood::Pensa => {
                for (l, dx) in self.waves.iter().zip([34.0, -34.0]) {
                    self.sway(&l.visual, h!("Offset.X"), -OVER * k, dx * k)?;
                }
            }
            Mood::Ascolta => {
                for s in &self.suns {
                    self.through(&s.visual, h!("Offset.Y"), &[(0.3, y + 90.0 * k), (1.0, y)], Duration::from_millis(1100), Duration::ZERO)?;
                }
            }
            Mood::Cala => {
                for s in &self.suns {
                    self.through(&s.visual, h!("Offset.Y"), &[(1.0, y + 74.0 * k)], CALA, Duration::ZERO)?;
                }
            }
            Mood::Hello => {
                let t = Duration::from_millis(1200);
                for s in &self.suns {
                    self.through(&s.visual, h!("Offset.Y"), &[(0.2, y + 100.0 * k), (0.45, y - 26.0 * k), (0.62, y + 8.0 * k), (0.76, y - 8.0 * k), (1.0, y)], t, WAIT)?;
                    self.through(&s.visual, h!("Offset.X"), &[(0.2, x), (0.45, x - 26.0 * k), (0.76, x - 26.0 * k), (1.0, x)], t, WAIT)?;
                    for side in [h!("Scale.X"), h!("Scale.Y")] {
                        self.through(&s.visual, side, &[(0.2, 1.0), (0.45, 1.5), (0.76, 1.5), (1.0, 1.0)], t, WAIT)?;
                    }
                }
            }
            Mood::No => {
                for s in &self.suns {
                    let far = [(0.2, -80.0), (0.45, 34.0), (0.7, -56.0), (0.85, 16.0), (1.0, 0.0)].map(|(t, d)| (t, x + d * k));
                    self.through(&s.visual, h!("Offset.X"), &far, Duration::from_millis(800), WAIT)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
    /// How loud somebody speaks just now, from 0 to 1. Nothing moves by itself: in silence the sea lies down.
    pub fn voce(&mut self, level: f32) -> Result<()> {
        if !self.moving || !matches!(self.mood, Mood::Ascolta | Mood::Cala) {
            return Ok(());
        }
        let was = std::mem::replace(&mut self.level, level);
        if was == 0.0 && level == 0.0 {
            return Ok(());
        }
        self.corsa += 0.22 * level;
        let (k, on) = (self.k(), Some(verso(was, level)));
        for (i, l) in self.waves.iter().enumerate() {
            let x = 34.0 * self.corsa.sin() * if i == 0 { 1.0 } else { -1.0 };
            go(&l.visual, h!("Offset.X"), None, (x - OVER) * k, on, Duration::ZERO)?;
            go(&l.visual, h!("Scale.Y"), None, onda(i, level), on, Duration::ZERO)?;
        }
        Ok(())
    }
    /// How many pixels one of the 240 is.
    fn k(&self) -> f32 {
        self.size.1 / 240.0 * self.size.2
    }
    /// How high the sun stands at rest.
    fn sun(&self) -> f32 {
        let y = self.scene.sun.1;
        if self.up && self.mood == Mood::Calm { y - UP } else { y }
    }
    /// The pointer comes: the sun rises a little and the waves rock once. It sinks when that leaves.
    /// Whoever is telling something, or dancing, is not disturbed.
    pub fn rise(&mut self, on: bool, moving: bool) -> Result<()> {
        if std::mem::replace(&mut self.up, on) == on || self.mood != Mood::Calm {
            return Ok(());
        }
        let k = self.k();
        for s in &self.suns {
            go(&s.visual, h!("Offset.Y"), None, (self.sun() - self.scene.sun.2) * k - self.size.2, moving.then_some(Spring::new(16.0, 0.55)), Duration::ZERO)?;
        }
        if on && moving {
            for (l, (dx, dy)) in self.waves.iter().zip([(22.0, -6.0), (-22.0, 5.0)]) {
                for (side, d) in [(h!("Offset.X"), dx), (h!("Offset.Y"), dy)] {
                    let keys = [(0.33, d), (0.67, -d * 0.55), (1.0, 0.0)].map(|(t, d)| (t, (d - OVER) * k));
                    self.through(&l.visual, side, &keys, Duration::from_millis(900), Duration::ZERO)?;
                }
            }
        }
        Ok(())
    }
    /// The window opens: the sun dives and jumps out again. Only a calm one.
    pub fn dive(&self) -> Result<()> {
        if self.mood != Mood::Calm {
            return Ok(());
        }
        let k = self.k();
        let (time, after) = (Duration::from_millis(720), Duration::from_millis(120));
        for s in &self.suns {
            let keys = [(0.32, 110.0), (0.66, -34.0), (0.84, 6.0), (1.0, 0.0)].map(|(t, d)| (t, (self.sun() + d - self.scene.sun.2) * k - self.size.2));
            self.through(&s.visual, h!("Offset.Y"), &keys, time, after)?;
        }
        let keys = [(0.36, 14.0), (0.6, -8.0), (1.0, 0.0)].map(|(t, d)| (t, (d - OVER) * k));
        self.through(&self.waves[1].visual, h!("Offset.Y"), &keys, time, after)
    }
    /// The panel comes out of the round mark, or goes back into it: the sun is small and in the middle there.
    pub fn unfold(&self, open: bool, on: Option<Spring>) -> Result<()> {
        let small = matches!(self.mood, Mood::Calm | Mood::Music);
        // With minutes in it, it first comes as it always looks, and stands right above its place.
        if on.is_none() || !(small || open && matches!(self.mood, Mood::Soon(_))) {
            return Ok(());
        }
        const SMALL: f32 = 0.35;
        let (k, sun) = (self.k(), self.scene.sun);
        let (there, middle) = ((sun.0 - sun.2) * k - self.size.2, self.size.0 * self.size.2 / 2.0 - sun.2 * k - self.size.2);
        for s in &self.suns {
            go(&s.visual, h!("Offset.X"), open.then_some(middle), if open { there } else { middle }, on, Duration::ZERO)?;
            if small {
                scale(&s.visual, open.then_some(SMALL), if open { 1.0 } else { SMALL }, on, Duration::ZERO)?;
            }
        }
        Ok(())
    }
    fn through(&self, v: &SpriteVisual, name: &HSTRING, keys: &[(f32, f32)], time: Duration, after: Duration) -> Result<()> {
        let c = v.Compositor()?;
        let e = c.CreateCubicBezierEasingFunction(Vector2 { X: 0.42, Y: 0.0 }, Vector2 { X: 0.58, Y: 1.0 })?;
        let a = c.CreateScalarKeyFrameAnimation()?;
        for (t, x) in keys {
            a.InsertKeyFrameWithEasingFunction(*t, *x, &e)?;
        }
        a.SetDuration(span(time))?;
        a.SetDelayTime(span(after))?;
        v.StartAnimation(name, &a)
    }
    /// To and fro around `mid` until something else is asked of it.
    fn sway(&self, v: &SpriteVisual, name: &HSTRING, mid: f32, by: f32) -> Result<()> {
        let c = v.Compositor()?;
        let e = c.CreateCubicBezierEasingFunction(Vector2 { X: 0.42, Y: 0.0 }, Vector2 { X: 0.58, Y: 1.0 })?;
        let a = c.CreateScalarKeyFrameAnimation()?;
        for (t, x) in [(0.25, mid + by), (0.75, mid - by)] {
            a.InsertKeyFrameWithEasingFunction(t, x, &e)?;
        }
        a.InsertKeyFrameWithEasingFunction(0.0, mid, &e)?;
        a.InsertKeyFrameWithEasingFunction(1.0, mid, &e)?;
        a.SetDuration(span(Duration::from_millis(1100)))?;
        a.SetIterationBehavior(AnimationIterationBehavior::Forever)?;
        v.StartAnimation(name, &a)
    }
}
