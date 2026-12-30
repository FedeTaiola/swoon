//! The companion: a circle in the bar, the head of a page, and the sea of a conversation. The circle has two states:
//! without the sun there is nothing, with it there is one thing to see. The compositor moves all of it.
use crate::gfx::{Gfx, Layer};
use crate::glass::{fade, go, scale, span, ui_color};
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
    /// Round: night, only the sea. Wide: the usual sky with its sun.
    #[default]
    Calm,
    /// Round: the sun has risen, there is one thing to see.
    Sole,
    /// So many minutes until something begins: they stand in the sun.
    Soon(u8),
    /// The usual sky without a sun: somebody else stands there.
    Vuoto,
    /// The skies of the three kinds of news: the windows of last night, a new version, a trick.
    Ieri,
    Novita,
    Sapevi,
    /// The sun of a timer: how many hundredths are left.
    Tempo(u8),
    /// The sea is as high as the volume, in hundredths.
    Volume(u8),
    /// A conversation: who has the word, and how high the sun stands.
    Voce(Voce, i16),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voce {
    Ascolta,
    Scrive,
    Chiede,
    /// The sun stands beside what it says.
    Fatto,
}
impl Voce {
    /// How large the sun is, and how high the lines go in silence.
    fn misura(self) -> (f32, f32) {
        match self {
            Voce::Ascolta => (86.0, 7.0),
            Voce::Scrive => (50.0, 5.0),
            Voce::Chiede => (40.0, 9.0),
            Voce::Fatto => (20.0, 0.0),
        }
    }
}

type Point = (f32, f32);
/// The mark of the program, on 240×240.
const MARCHIO: [&[Point]; 2] = [
    &[(-60.0, 200.0), (-30.0, 186.0), (-12.0, 186.0), (5.5, 156.0), (40.0, 88.0), (100.0, 110.0), (124.0, 142.0), (148.0, 174.0), (196.0, 168.0), (240.0, 120.0), (262.0, 98.0), (280.0, 100.0), (300.0, 90.0)],
    &[(-60.0, 210.0), (-30.0, 200.0), (-10.0, 192.0), (14.4, 177.0), (52.0, 152.0), (96.0, 168.0), (128.0, 188.0), (164.0, 210.0), (197.0, 205.0), (223.9, 180.0), (250.0, 160.0), (270.0, 160.0), (300.0, 150.0)],
];
/// The circle, on 28×28: the blue wave and the white one, wider than it for when they move.
const TONDO: [&[Point]; 2] = [
    &[(-10.0, 17.0), (-4.0, 11.0), (4.0, 12.0), (11.0, 16.5), (18.0, 21.0), (28.0, 21.0), (40.0, 13.0)],
    &[(-10.0, 22.5), (-4.0, 18.0), (4.0, 19.0), (11.0, 22.0), (18.0, 25.0), (28.0, 25.0), (40.0, 19.0)],
];
const LATO: f32 = 28.0;
/// Middle and radius of its sun, and how much lower that is while it is away; the sea too is lower then.
const SOLE: (f32, f32, f32) = (14.0, 9.5, 6.5);
const VIA: f32 = 27.0;
const BASSO: f32 = 2.5;
const GRANDE: (f32, f32, f32) = (14.0, 9.8, 7.35);
/// The head of a page, in 240ths of its height; good for up to three times as wide as high.
const LARGO: [&[Point]; 2] = [
    &[(-64.0, 167.0), (43.0, 73.0), (150.0, 86.0), (257.0, 141.0), (364.0, 197.0), (471.0, 197.0), (800.0, 80.0)],
    &[(-64.0, 214.0), (64.0, 154.0), (171.0, 171.0), (279.0, 202.0), (386.0, 232.0), (514.0, 214.0), (800.0, 158.0)],
];
/// Where it ends below: the white wave again, 24 further down.
const RIVA: &[Point] = &[(-64.0, 238.0), (64.0, 178.0), (171.0, 195.0), (279.0, 226.0), (386.0, 256.0), (514.0, 238.0), (800.0, 182.0)];
/// Its sky is drawn on 300×113.
const CIELO: f32 = 113.0;
/// How far the sun comes from when a page opens.
const SORGE: f32 = 62.0;
/// How far the picture reaches over what is seen, for when it moves: in 240ths.
const OVER: f32 = 60.0;
/// Of the upper corners of a page: that of its glass.
const CORNER: f32 = 28.0;
/// The conversation: its crest over the page, how much sea there is, how large the sun is painted, and its lines.
const CRESTA: f32 = 30.0;
/// White, light blue and blue, one before the other: the heights of the points of their curves.
const CRESTE: [[f32; 7]; 3] = [[14.0, -6.0, 2.0, 14.0, 26.0, 26.0, 8.0], [20.0, 0.0, 8.0, 20.0, 32.0, 32.0, 14.0], [26.0, 10.0, 16.0, 24.0, 32.0, 30.0, 22.0]];
const PROFONDO: f32 = 620.0;
const DISCO: f32 = 86.0;
/// Half of its picture; a unit more all around, or its edge would be cut.
const MEZZO: f32 = DISCO / 2.0 + 1.0;
const RIGA: f32 = 30.0;
const RIGHE: [Color; 3] = [FONDALE, AZZURRO, Color::WHITE];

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
/// One wave with what is below it.
fn wave(p: &Painter, d: &[Point], k: f32, at: Point, deep: f32, col: Color) {
    let (from, to) = (d[0].0 * k, d[d.len() - 1].0 * k);
    p.vector(&format!("{} L{to:.2},{deep:.2} L{from:.2},{deep:.2} Z", line(d, k)), at, None, col);
}
fn minutes(p: &Painter, x: f32, y: f32, q: f32, n: u8) {
    p.circle(x, y, q, ARANCIO);
    let size = if n > 9 { 1.2 } else { 1.5 } * q;
    p.text(&n.to_string(), rect(x - 2.0 * q, y - q, 4.0 * q, 2.0 * q), TextStyle { size, weight: 600, align: Align::Center, color: INCHIOSTRO, wrap: false });
}

/// Sky, water and foam of a page.
fn colori(m: Mood) -> ((Color, Color), Color, Color) {
    match m {
        Mood::Ieri => (IERI, NOTTE.0, SCHIUMA_NOTTE),
        Mood::Novita => (NOVITA, BLU, Color::WHITE),
        Mood::Sapevi => (SERA, ARANCIO, SCHIUMA_SERA),
        _ => (NOTTE, AZZURRO, Color::WHITE),
    }
}
/// What stands in its sky and does not move.
fn stelle(p: &Painter, k: f32, at: Point, m: Mood) {
    if m == Mood::Ieri {
        for (x, y, r) in [(118.0, 22.0, 1.3), (150.0, 46.0, 1.0), (176.0, 18.0, 1.6), (196.0, 54.0, 1.1), (272.0, 20.0, 1.2), (282.0, 46.0, 1.0), (92.0, 34.0, 0.9)] {
            p.circle(at.0 + x * k, at.1 + y * k, r * k, STELLE);
        }
    }
}
/// Its sun, or its moon.
fn astro(p: &Painter, k: f32, at: Point, m: Mood) {
    let sole = |y: f32, r: f32| p.circle(at.0 + 228.0 * k, at.1 + y * k, r * k, ARANCIO);
    match m {
        Mood::Vuoto => {}
        Mood::Soon(n) => minutes(p, at.0 + 228.0 * k, at.1 + 46.0 * k, 34.0 * k, n),
        Mood::Ieri => {
            let q = |x: f32, y: f32| format!("{:.2},{:.2}", x * k, y * k);
            p.vector(&format!("M{} A{} 0 1 0 {} A{} 0 0 1 {} Z", q(236.0, 26.0), q(21.0, 21.0), q(253.0, 59.0), q(17.5, 17.5), q(236.0, 26.0)), at, None, LUNA)
        }
        Mood::Novita => {
            sole(44.0, 19.0);
            for i in 0..8 {
                let (s, c) = (i as f32 * std::f32::consts::FRAC_PI_4).sin_cos();
                let q = |r: f32| format!("{:.2},{:.2}", (228.0 + r * s) * k, (44.0 - r * c) * k);
                p.vector(&format!("M{} L{}", q(27.0), q(34.0)), at, Some(3.0 * k), Color::WHITE);
            }
        }
        Mood::Tempo(_) => sole(40.0, 22.0),
        _ => sole(42.0, 20.0),
    }
}
/// How much lower than drawn the sun and the blue wave stand, on 300×113.
fn giu(m: Mood) -> (f32, f32) {
    match m {
        // At the end its rim touches the water.
        Mood::Tempo(n) => (60.0 * (1.0 - n.min(100) as f32 / 100.0), 0.0),
        Mood::Volume(n) => (0.0, (62.0 - n.min(100) as f32) * 0.5),
        _ => (0.0, 0.0),
    }
}

/// The mark of the program: it stands still.
pub fn marchio(p: &Painter, r: Rect) {
    let k = r.h / 240.0;
    p.fill_slant(r, r.w / 2.0, NOTTE.0, NOTTE.1);
    p.inside(r, r.w / 2.0, || {
        p.circle(r.x + 146.0 * k, r.y + 84.0 * k, 34.0 * k, ARANCIO);
        for (d, col) in MARCHIO.iter().zip([AZZURRO, Color::WHITE]) {
            wave(p, d, k, (r.x, r.y), 300.0 * k, col);
        }
    });
}
/// The companion as it looks when nothing moves.
pub fn still(p: &Painter, r: Rect, mood: Mood) {
    let at = (r.x, r.y);
    if let Mood::Voce(v, y) = mood {
        p.fill(r, 0.0, BLU);
        let (d, amp) = v.misura();
        let amp = if v == Voce::Ascolta { 20.0 } else { amp };
        let y = r.y + y as f32;
        if v != Voce::Fatto {
            for (i, col) in RIGHE.iter().enumerate() {
                p.vector(&onda(i, r.w, amp / RIGA), (r.x, y), Some(3.0), *col);
            }
        }
        return p.circle(if v == Voce::Fatto { r.x + 27.0 } else { r.cx() }, y, d / 2.0, ARANCIO);
    }
    if r.w > r.h {
        // Its lower corners are cut off, or they would be round too.
        let (k, u) = (r.h / 240.0, r.h / CIELO);
        let d: Vec<Point> = RIVA.iter().map(|(x, y)| (x + r.x / k, y + r.y / k)).collect();
        let (cielo, acqua, schiuma) = colori(mood);
        let (sole, mare) = giu(mood);
        return p.inside_path(r, &land(&d, k), || {
            let shape = rect(r.x, r.y, r.w, r.h + CORNER);
            p.fill_slant(shape, CORNER, cielo.0, cielo.1);
            p.inside(shape, CORNER, || {
                stelle(p, u, at, mood);
                astro(p, u, (at.0, at.1 + sole * u), mood);
                wave(p, LARGO[0], k, (at.0, at.1 + mare * u), 400.0 * k, acqua);
                wave(p, LARGO[1], k, at, 400.0 * k, schiuma);
            });
        });
    }
    let k = r.h / LATO;
    p.fill(r, r.w / 2.0, if mood == Mood::Sole { SVEGLIO } else { RIPOSO });
    p.inside(r, r.w / 2.0, || {
        let basso = if mood == Mood::Calm { BASSO * k } else { 0.0 };
        if mood == Mood::Sole {
            p.circle(r.x + SOLE.0 * k, r.y + SOLE.1 * k, SOLE.2 * k, ARANCIO);
        }
        for (d, col) in TONDO.iter().zip([AZZURRO, Color::WHITE]) {
            wave(p, d, k, (at.0, at.1 + basso), 44.0 * k, col);
        }
        if let Mood::Soon(n) = mood {
            minutes(p, r.x + GRANDE.0 * k, r.y + GRANDE.1 * k, GRANDE.2 * k, n);
        }
    });
}
/// How long one of the lines of a conversation is before it repeats.
fn passo(i: usize) -> f32 {
    std::f32::consts::TAU * (46.0 - 7.0 * i as f32)
}
/// Line `i` over `w`, `alta` times as high as `RIGA`, around 0.
fn onda(i: usize, w: f32, alta: f32) -> String {
    let (q, amp) = (46.0 - 7.0 * i as f32, RIGA * alta * (1.0 - i as f32 * 0.22));
    let at = |x: f32| format!("{x:.1},{:.2}", amp * (x / q + i as f32 * 1.4).sin());
    let rest: String = (1..=(w / 6.0).ceil() as usize).map(|n| format!(" L{}", at(n as f32 * 6.0))).collect();
    format!("M{}{rest}", at(0.0))
}

/// The same, alive.
pub struct Sea {
    pub root: ContainerVisual,
    forma: Forma,
    /// How large it is, and how many pixels are one unit.
    size: (f32, f32, f32),
    mood: Mood,
    /// The pointer is there.
    up: bool,
    level: f32,
    moving: bool,
}
enum Forma {
    /// Night is below, day above it.
    Tondo { day: Layer, sole: Layer, waves: [Layer; 2], soon: Layer },
    Largo { sky: Layer, astro: Layer, waves: [Layer; 2] },
    /// All of it, its sun and its lines.
    Mare { tutto: ContainerVisual, sole: Layer, righe: ShapeVisual, linee: Vec<CompositionSpriteShape> },
}
fn molla() -> Spring {
    Spring::new(10.0, 0.62)
}
const MAI: Duration = Duration::ZERO;

impl Sea {
    /// `w` by `h` units at `scale`.
    pub fn new(gfx: &Rc<Gfx>, w: f32, h: f32, scale: f32, mood: Mood) -> Result<Sea> {
        let c = &gfx.compositor;
        let (root, size) = (c.CreateContainerVisual()?, Vector2 { X: w * scale, Y: h * scale });
        root.SetSize(size)?;
        let layer = |host: &ContainerVisual, x: f32, y: f32| -> Result<Layer> {
            let l = gfx.layer()?;
            host.Children()?.InsertAtTop(&l.visual)?;
            glide(&l.visual, x * scale, y * scale, None)?;
            Ok(l)
        };
        let (out, forma) = if let Mood::Voce(..) = mood {
            let tutto = c.CreateContainerVisual()?;
            root.Children()?.InsertAtTop(&tutto)?;
            // The glass swings a little past its size.
            let mare = layer(&tutto, -OVER / 2.0, -CRESTA)?;
            mare.paint(w + OVER, CRESTA + PROFONDO, scale, |p| {
                for (y, col) in CRESTE.iter().zip([Color::WHITE, AZZURRO, BLU]) {
                    let d: Vec<Point> = y.iter().enumerate().map(|(i, y)| (i as f32 * (w + OVER) / 6.0, *y)).collect();
                    wave(p, &d, 1.0, (0.0, 0.0), CRESTA + PROFONDO, col);
                }
            })?;
            let righe = c.CreateShapeVisual()?;
            righe.SetSize(Vector2 { X: size.X, Y: 4.0 * RIGA * scale })?;
            tutto.Children()?.InsertAtTop(&righe)?;
            let mut linee = vec![];
            for (i, col) in RIGHE.iter().enumerate() {
                let path = scaled(&onda(i, w + passo(i), 1.0), scale);
                let one = c.CreateSpriteShapeWithGeometry(&c.CreatePathGeometryWithPath(&gfx.shape(&path)?)?)?;
                one.SetStrokeBrush(&c.CreateColorBrushWithColor(ui_color(*col))?)?;
                one.SetStrokeThickness(3.0 * scale)?;
                // Low waves are not thin ones.
                one.SetIsStrokeNonScaling(true)?;
                one.SetOffset(Vector2 { X: 0.0, Y: 2.0 * RIGA * scale })?;
                righe.Shapes()?.Append(&one)?;
                linee.push(one);
            }
            let sole = layer(&tutto, 0.0, 0.0)?;
            sole.paint(2.0 * MEZZO, 2.0 * MEZZO, scale, |p| p.circle(MEZZO, MEZZO, DISCO / 2.0, ARANCIO))?;
            sole.visual.SetCenterPoint(Vector3 { X: MEZZO * scale, Y: MEZZO * scale, Z: 0.0 })?;
            (root, Forma::Mare { tutto, sole, righe, linee })
        } else if w > h {
            let k = h / 240.0;
            let over = OVER * k;
            // Otherwise a free shape is cut in steps.
            root.SetBorderMode(CompositionBorderMode::Soft)?;
            root.SetClip(&c.CreateGeometricClipWithGeometry(&c.CreatePathGeometryWithPath(&gfx.shape(&land(RIVA, k * scale))?)?)?)?;
            let forma = Forma::Largo { sky: layer(&root, -over, -over)?, astro: layer(&root, 0.0, 0.0)?, waves: [layer(&root, -over, -over)?, layer(&root, -over, -over)?] };
            // The waves reach further down than the head of the page does.
            let (window, all) = (c.CreateContainerVisual()?, c.CreateContainerVisual()?);
            window.SetSize(Vector2 { X: size.X + 2.0 * over * scale, Y: size.Y + over * scale })?;
            window.SetOffset(Vector3 { X: -over * scale, Y: -over * scale, Z: 0.0 })?;
            window.SetClip(&c.CreateInsetClip()?)?;
            root.SetOffset(Vector3 { X: over * scale, Y: over * scale, Z: 0.0 })?;
            window.Children()?.InsertAtTop(&root)?;
            all.Children()?.InsertAtTop(&window)?;
            (all, forma)
        } else {
            let k = h / LATO;
            let half = Vector2 { X: size.X / 2.0, Y: size.Y / 2.0 };
            let round = c.CreateEllipseGeometry()?;
            round.SetCenter(half)?;
            round.SetRadius(half)?;
            root.SetClip(&c.CreateGeometricClipWithGeometry(&round)?)?;
            let night = layer(&root, 0.0, 0.0)?;
            night.paint(w, h, scale, |p| p.fill(p.area(), 0.0, RIPOSO))?;
            let day = layer(&root, 0.0, 0.0)?;
            day.paint(w, h, scale, |p| p.fill(p.area(), 0.0, SVEGLIO))?;
            let sole = layer(&root, 0.0, VIA * k)?;
            sole.paint(w, h, scale, |p| p.circle(SOLE.0 * k, SOLE.1 * k, SOLE.2 * k, ARANCIO))?;
            let sea = |i: usize| -> Result<Layer> {
                let l = layer(&root, -10.0 * k, BASSO * k)?;
                l.paint(50.0 * k, 44.0 * k, scale, |p| wave(p, TONDO[i], k, (10.0 * k, 0.0), 44.0 * k, [AZZURRO, Color::WHITE][i]))?;
                Ok(l)
            };
            let waves = [sea(0)?, sea(1)?];
            let soon = layer(&root, 0.0, VIA * k)?;
            for l in [&day, &soon] {
                l.visual.SetOpacity(0.0)?;
            }
            (root, Forma::Tondo { day, sole, waves, soon })
        };
        let mut sea = Sea { root: out, forma, size: (w, h, scale), mood, up: false, level: 0.0, moving: false };
        sea.vesti(None, false)?;
        Ok(sea)
    }

    /// `moving`: otherwise it is there at once.
    pub fn mood(&mut self, to: Mood, moving: bool) -> Result<()> {
        let was = std::mem::replace(&mut self.mood, to);
        if was == to && self.moving == moving {
            return Ok(());
        }
        self.moving = moving;
        self.vesti(Some(was), moving)
    }
    /// Look like the mood it is in.
    fn vesti(&mut self, was: Option<Mood>, moving: bool) -> Result<()> {
        let (w, h, zoom) = self.size;
        let (to, on) = (self.mood, moving.then(molla));
        match &self.forma {
            Forma::Tondo { day, sole, waves, soon } => {
                let k = h / LATO;
                let su = to == Mood::Sole;
                let conta = matches!(to, Mood::Soon(_));
                if let Mood::Soon(n) = to {
                    soon.paint(w, h, zoom, |p| minutes(p, GRANDE.0 * k, GRANDE.1 * k, GRANDE.2 * k, n))?;
                }
                let ms = Duration::from_millis(if moving { 600 } else { 0 });
                fade(&day.visual, None, if su { 1.0 } else { 0.0 }, ms, MAI)?;
                go(&sole.visual, h!("Offset.Y"), None, if su { 0.0 } else { VIA * k * zoom }, on, MAI)?;
                fade(&soon.visual, None, if conta { 1.0 } else { 0.0 }, ms / 3, MAI)?;
                go(&soon.visual, h!("Offset.Y"), None, if conta { 0.0 } else { VIA * k * zoom }, on, MAI)?;
                for l in waves {
                    go(&l.visual, h!("Offset.Y"), None, if to == Mood::Calm { BASSO * k * zoom } else { 0.0 }, on, MAI)?;
                }
            }
            Forma::Largo { sky, astro: sole, waves } => {
                let (k, u) = (h / 240.0, h / CIELO);
                let over = OVER * k;
                // Only the height changes from one hundredth to the next.
                let stesso = |a: Mood, b: Mood| matches!((a, b), (Mood::Tempo(_), Mood::Tempo(_)) | (Mood::Volume(_), Mood::Volume(_)));
                if !was.is_some_and(|x| stesso(x, to)) {
                    let (cielo, acqua, schiuma) = colori(to);
                    sky.paint(w + 2.0 * over, h + over, zoom, |p| {
                        p.fill_slant(p.area(), 0.0, cielo.0, cielo.1);
                        stelle(p, u, (over, over), to);
                    })?;
                    sole.paint(w, h, zoom, |p| astro(p, u, (0.0, 0.0), to))?;
                    for ((l, d), col) in waves.iter().zip(LARGO).zip([acqua, schiuma]) {
                        l.paint(w + 2.0 * over, h + 3.0 * over, zoom, |p| wave(p, d, k, (over, over), h + 3.0 * over, col))?;
                    }
                }
                let (y, mare) = giu(to);
                go(&sole.visual, h!("Offset.Y"), None, y * u * zoom, on, MAI)?;
                go(&waves[0].visual, h!("Offset.Y"), None, (mare * u - over) * zoom, on, MAI)?;
            }
            Forma::Mare { sole, righe, linee, .. } => {
                let Mood::Voce(v, y) = to else { return Ok(()) };
                let (y, mezzo) = (y as f32 * zoom, MEZZO * zoom);
                let (d, _) = v.misura();
                let x = if v == Voce::Fatto { 27.0 } else { w / 2.0 } * zoom - mezzo;
                go(&sole.visual, h!("Offset.Y"), None, y - mezzo, on, MAI)?;
                scale(&sole.visual, None, d / DISCO, on, MAI)?;
                if v == Voce::Chiede && moving {
                    sway(&sole.visual, h!("Offset.X"), x, 96.0 * zoom, Duration::from_millis(4200))?;
                } else {
                    go(&sole.visual, h!("Offset.X"), None, x, on, MAI)?;
                }
                go(righe, h!("Offset.Y"), None, y - 2.0 * RIGA * zoom, on, MAI)?;
                let parla = v != Voce::Fatto;
                fade(righe, None, if parla { 1.0 } else { 0.0 }, Duration::from_millis(if moving { 200 } else { 0 }), MAI)?;
                for (i, l) in linee.iter().enumerate() {
                    go(l, h!("Scale.Y"), None, self.alta(v) / RIGA, on, MAI)?;
                    let da = matches!(was, Some(Mood::Voce(x, _)) if x != Voce::Fatto);
                    if parla && moving && !da {
                        run(l, -passo(i) * zoom, Duration::from_secs_f32(std::f32::consts::TAU / (1.6 + 0.5 * i as f32)))?;
                    } else if !parla || !moving {
                        go(l, h!("Offset.X"), None, 0.0, None, MAI)?;
                    }
                }
            }
        }
        Ok(())
    }
    fn alta(&self, v: Voce) -> f32 {
        let (_, silenzio) = v.misura();
        if v == Voce::Ascolta { silenzio + (RIGA - silenzio) * self.level.clamp(0.0, 1.0) } else { silenzio.max(0.3) }
    }
    /// How loud somebody speaks just now, from 0 to 1.
    pub fn voce(&mut self, level: f32) -> Result<()> {
        let was = std::mem::replace(&mut self.level, level);
        let (Forma::Mare { linee, .. }, Mood::Voce(Voce::Ascolta, _)) = (&self.forma, self.mood) else { return Ok(()) };
        if !self.moving || was == 0.0 && level == 0.0 {
            return Ok(());
        }
        // Up at once with the voice, down slowly in the silence.
        let on = Some(Spring::new(if level > was { 24.0 } else { 7.0 }, 1.0));
        linee.iter().try_for_each(|l| go(l, h!("Scale.Y"), None, self.alta(Voce::Ascolta) / RIGA, on, MAI))
    }
    /// The pointer comes: the waves of the circle rise and rock once.
    pub fn rise(&mut self, on: bool, moving: bool) -> Result<()> {
        if std::mem::replace(&mut self.up, on) == on || !on || !moving {
            return Ok(());
        }
        let Forma::Tondo { waves, .. } = &self.forma else { return Ok(()) };
        let k = self.size.1 / LATO * self.size.2;
        let y = if self.mood == Mood::Calm { BASSO } else { 0.0 };
        for l in waves {
            through(&l.visual, h!("Offset.X"), &[(0.3, -16.0 * k), (0.7, -5.0 * k), (1.0, -10.0 * k)], Duration::from_millis(1000))?;
            through(&l.visual, h!("Offset.Y"), &[(0.3, (y - 3.5) * k), (0.7, (y - 1.4) * k), (1.0, y * k)], Duration::from_millis(1000))?;
        }
        Ok(())
    }
    /// The page opens: the sun rises over the sea, or the sea of a conversation over the page. `h`: how high that is.
    pub fn sorge(&self, h: f32) -> Result<()> {
        if !self.moving {
            return Ok(());
        }
        let zoom = self.size.2;
        match &self.forma {
            Forma::Largo { astro, .. } => {
                let (u, y) = (self.size.1 / CIELO, giu(self.mood).0);
                go(&astro.visual, h!("Offset.Y"), Some((y + SORGE) * u * zoom), y * u * zoom, Some(molla()), MAI)
            }
            Forma::Mare { tutto, .. } => go(tutto, h!("Offset.Y"), Some((h + CRESTA) * zoom), 0.0, Some(Spring::new(9.0, 1.0)), MAI),
            _ => Ok(()),
        }
    }
    /// It goes on where another one of the same conversation was; `false` when that was none.
    pub fn segue(&mut self, old: &Sea) -> Result<bool> {
        if !matches!((&self.forma, &old.forma), (Forma::Mare { .. }, Forma::Mare { .. })) {
            return Ok(false);
        }
        let (to, moving) = (self.mood, self.moving);
        self.level = old.level;
        self.mood = old.mood;
        self.vesti(None, false)?;
        self.mood = to;
        self.vesti(None, moving)?;
        Ok(true)
    }
}
/// The same drawing in pixels.
fn scaled(path: &str, k: f32) -> String {
    path.split(' ')
        .map(|w| {
            let (cmd, xy) = w.split_at(1);
            let xy: Vec<String> = xy.split(',').map(|n| format!("{:.2}", n.parse::<f32>().unwrap_or(0.0) * k)).collect();
            format!("{cmd}{}", xy.join(","))
        })
        .collect::<Vec<_>>()
        .join(" ")
}
fn through(v: &impl Interface, name: &HSTRING, keys: &[(f32, f32)], time: Duration) -> Result<()> {
    let o: CompositionObject = v.cast()?;
    let c = o.Compositor()?;
    let e = c.CreateCubicBezierEasingFunction(Vector2 { X: 0.42, Y: 0.0 }, Vector2 { X: 0.58, Y: 1.0 })?;
    let a = c.CreateScalarKeyFrameAnimation()?;
    for (t, x) in keys {
        a.InsertKeyFrameWithEasingFunction(*t, *x, &e)?;
    }
    a.SetDuration(span(time))?;
    o.StartAnimation(name, &a)
}
/// To and fro around `mid` until something else is asked of it.
fn sway(v: &impl Interface, name: &HSTRING, mid: f32, by: f32, time: Duration) -> Result<()> {
    let o: CompositionObject = v.cast()?;
    let c = o.Compositor()?;
    let a = c.CreateScalarKeyFrameAnimation()?;
    // A sine: fast through the middle, slow at the ends.
    for (i, (t, x)) in [(0.25, by), (0.5, 0.0), (0.75, -by), (1.0, 0.0)].into_iter().enumerate() {
        let e = if i % 2 == 0 { (Vector2 { X: 0.36, Y: 0.57 }, Vector2 { X: 0.64, Y: 1.0 }) } else { (Vector2 { X: 0.36, Y: 0.0 }, Vector2 { X: 0.64, Y: 0.43 }) };
        a.InsertKeyFrameWithEasingFunction(t, mid + x, &c.CreateCubicBezierEasingFunction(e.0, e.1)?)?;
    }
    a.SetDuration(span(time))?;
    a.SetIterationBehavior(AnimationIterationBehavior::Forever)?;
    o.StartAnimation(name, &a)
}
/// Along by `by`, again and again: a wave that has moved by its own length looks the same.
fn run(v: &impl Interface, by: f32, time: Duration) -> Result<()> {
    let o: CompositionObject = v.cast()?;
    let c = o.Compositor()?;
    let a = c.CreateScalarKeyFrameAnimation()?;
    let e = c.CreateLinearEasingFunction()?;
    a.InsertKeyFrame(0.0, 0.0)?;
    a.InsertKeyFrameWithEasingFunction(1.0, by, &e)?;
    a.SetDuration(span(time))?;
    a.SetIterationBehavior(AnimationIterationBehavior::Forever)?;
    o.StartAnimation(h!("Offset.X"), &a)
}
