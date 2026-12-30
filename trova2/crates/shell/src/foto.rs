//! The photo of Start: choosing it, and moving it in the settings on the card as it really is.
//! How it is cut and where it stands is `smooth_core::foto`; here is what moves it.
use crate::app::{App, Tick};
use crate::jobs;
use crate::state::*;
use crate::ui::*;
use crate::views::topic;
use smooth_compose::painter::Bitmap;
use smooth_core::color::Color;
use smooth_core::foto::{Foto, Taglio, CARD_H};
use smooth_core::{rect, Rect};
use smooth_motion::{Animated, Spring};
use smooth_platform::image::Pixels;
use std::rc::Rc;
use std::time::Instant;

/// The longer side of what is kept: enough for the largest size on a sharp screen.
pub const LATO: u32 = 1024;
/// How much of the card, from the right, takes hold of the photo.
const PRESA: f32 = 264.0;

/// What a click in the settings does with it.
#[derive(Clone, Debug, PartialEq)]
pub enum Fai {
    /// Dragged, or made larger with the wheel.
    Inquadra,
    Taglia(Taglio),
    Centra,
    File(Lavoro),
}
/// What is done with its file, away from the window.
#[derive(Clone, Debug, PartialEq)]
pub enum Lavoro {
    Leggi,
    Scegli,
    File(String),
    /// By the numbers of EXIF.
    Gira(u16),
    Togli,
}

/// The window it is seen through, its corners, the picture, and how much of the rim there is.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Scena([f32; 10]);
impl Scena {
    fn of(f: &Foto, b: &Bitmap) -> Scena {
        let (w, q) = f.taglio.window();
        let r = f.place((b.w as f32, b.h as f32));
        Scena([w.x, w.y, w.w, w.h, q, r.x, r.y, r.w, r.h, if f.taglio == Taglio::Sagoma { 0.0 } else { 1.0 }])
    }
    fn window(&self) -> Rect {
        rect(self.0[0], self.0[1], self.0[2], self.0[3])
    }
    fn picture(&self) -> Rect {
        rect(self.0[5], self.0[6], self.0[7], self.0[8])
    }
}
/// It on its way to where it belongs, and the one it takes the place of.
#[derive(Default)]
pub struct Mossa {
    at: Option<[Animated; 10]>,
    was: Option<(Rc<Bitmap>, Scena, Animated)>,
}
impl Mossa {
    pub fn moving(&self, now: Instant) -> bool {
        self.at.iter().flatten().any(|a| !a.settled(now)) || self.was.as_ref().is_some_and(|w| !w.2.settled(now))
    }
    fn go(&mut self, from: Scena, to: Scena, spring: Option<Spring>, now: Instant) {
        let at = self.at.get_or_insert_with(|| from.0.map(Animated::new));
        at.iter_mut().zip(to.0).for_each(|(a, v)| drop(a.go(now, v, spring)));
    }
}
fn scene(st: &State) -> Option<(&Rc<Bitmap>, Scena)> {
    let b = st.photo.as_ref()?;
    let now = Instant::now();
    let there = Scena::of(&st.cfg.photo, b);
    Some((b, st.photo_moves.at.as_ref().filter(|a| a.iter().any(|x| !x.settled(now))).map_or(there, |a| Scena(a.map(|x| x.value(now))))))
}
/// How high the middle of the rings behind it is: behind the head of a person, or around the window.
pub fn rings(st: &State) -> f32 {
    let round = scene(st).map_or(if st.no_photo { 1.0 } else { 0.0 }, |s| s.1 .0[9]);
    118.0 + (CARD_H / 2.0 - 118.0) * round
}

/// It on the card `r`.
pub fn draw(ui: &mut Ui, r: Rect) {
    let st = ui.st;
    let (dx, dy) = (r.right(), r.y);
    let one = |ui: &mut Ui, b: &Bitmap, s: &Scena, seen: f32| {
        let (win, pic, rim) = (s.window().offset(dx, dy), s.picture().offset(dx, dy), s.0[9].clamp(0.0, 1.0));
        if rim < 0.01 {
            ui.p.clip(win);
            ui.p.image_fit(b, pic, seen);
            return ui.p.unclip();
        }
        let q = s.0[4].clamp(0.0, win.w.min(win.h) / 2.0);
        ui.p.fill(win, q, Color::WHITE.alpha(0.16 * rim * seen));
        ui.p.inside(win, q, || ui.p.image_fit(b, pic, seen));
        ui.p.stroke(win.inset(-2.0, -2.0), q + 2.0, 2.0, Color::WHITE.alpha(0.8 * rim * seen));
    };
    let new = st.photo_moves.was.as_ref().map(|w| w.2.value(Instant::now()).clamp(0.0, 1.0)).unwrap_or(1.0);
    if let Some((b, s, _)) = st.photo_moves.was.as_ref().filter(|_| new < 1.0) {
        one(ui, b, s, 1.0 - new);
    }
    match scene(st) {
        Some((b, s)) => one(ui, b, &s, new),
        None if st.no_photo => {
            let (w, q) = Taglio::Tondo.window();
            let w = w.offset(dx, dy);
            ui.p.fill(w, q, Color::WHITE.alpha(0.12 * new));
            ui.p.icon(g::PERSON, w, 52.0, Color::WHITE.alpha(0.75 * new));
        }
        None => {}
    }
}
/// The part of the card where the photo is.
pub fn hold(r: Rect) -> Rect {
    rect(r.right() - PRESA, r.y, PRESA, r.h)
}

impl App {
    pub fn photo_wanted(&mut self) {
        if self.st.photo.is_none() {
            jobs::photo(&self.link, Lavoro::Leggi);
        }
    }
    pub fn photo_here(&mut self, p: Option<Pixels>, what: Lavoro) {
        let now = Instant::now();
        let fresh = what != Lavoro::Leggi;
        if fresh {
            // The one before melts into this one.
            let spring = self.motion.retreat();
            let mut seen = Animated::new(0.0);
            seen.go(now, 1.0, spring);
            self.st.photo_moves = Mossa { at: None, was: scene(&self.st).map(|(b, s)| (b.clone(), s, seen)) };
            let out = p.as_ref().is_some_and(Pixels::cut_out);
            let chosen = matches!(what, Lavoro::File(_));
            self.set(|c| {
                let taglio = match c.photo.taglio {
                    _ if chosen && out => Taglio::Sagoma,
                    Taglio::Sagoma if chosen => Taglio::Tondo,
                    t => t,
                };
                c.photo = Foto { taglio, ..Default::default() };
            });
            self.later(Tick::Frame, 0);
        }
        self.st.no_photo = p.is_none();
        self.st.photo = p.map(|p| Bitmap::new(p.w, p.h, p.bgra));
        self.dirty |= topic::VIEW;
    }
    fn photo_size(&self) -> Option<(f32, f32)> {
        self.st.photo.as_ref().map(|b| (b.w as f32, b.h as f32))
    }
    /// `spring`: by itself, instead of under the finger.
    fn photo_to(&mut self, f: Foto, spring: Option<Spring>) {
        let Some((b, from)) = scene(&self.st).map(|(b, s)| (b.clone(), s)) else { return };
        self.set(|c| c.photo = f);
        self.st.photo_moves.go(from, Scena::of(&self.st.cfg.photo, &b), spring, Instant::now());
        self.dirty |= topic::VIEW;
        if spring.is_some() {
            self.later(Tick::Frame, 0);
        }
    }
    /// As it is when it is taken.
    pub fn photo_grabbed(&self) -> Foto {
        self.st.cfg.photo
    }
    pub fn photo_drag(&mut self, was: Foto, dx: f32, dy: f32) {
        if let Some(size) = self.photo_size() {
            self.photo_to(was.moved(size, dx, dy), None);
        }
    }
    pub fn photo_wheel(&mut self, notches: f32, at: (f32, f32)) {
        if let Some(size) = self.photo_size() {
            let f = self.st.cfg.photo;
            self.photo_to(f.zoomed(size, f.zoom * (notches * 0.12).exp(), at), self.motion.retreat());
        }
    }
    pub fn photo_steps(&mut self, by: f32) -> bool {
        self.photo_wheel(by, self.st.cfg.photo.taglio.middle());
        true
    }
    pub fn photo_level(&mut self, v: f32) {
        if let Some(size) = self.photo_size() {
            let f = self.st.cfg.photo;
            self.photo_to(f.zoomed(size, f.zoom_at(v), f.taglio.middle()), None);
        }
    }
    pub fn photo_do(&mut self, what: Fai) {
        let now = self.st.cfg.photo;
        match what {
            Fai::Inquadra => {}
            // What was moved belongs to the other window.
            Fai::Taglia(t) if t == now.taglio => {}
            Fai::Taglia(taglio) => self.photo_to(Foto { taglio, ..Default::default() }, self.motion.retreat()),
            Fai::Centra => self.photo_to(Foto { taglio: now.taglio, ..Default::default() }, self.motion.retreat()),
            Fai::File(l) => jobs::photo(&self.link, l),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn it_goes_on_from_where_it_is() {
        let b = Bitmap::new(2, 1, vec![255; 8]);
        let (a, c) = (Scena::of(&Foto::default(), &b), Scena::of(&Foto { taglio: Taglio::Tondo, ..Default::default() }, &b));
        let (mut m, t) = (Mossa::default(), Instant::now());
        m.go(a, c, Some(Spring::new(19.0, 1.0)), t);
        assert!(m.moving(t));
        let half = t + std::time::Duration::from_millis(60);
        let there = m.at.unwrap().map(|x| x.value(half));
        assert!(there[4] > a.0[4] && there[4] < c.0[4]);
        m.go(a, c, None, half);
        assert!(!m.moving(half));
        assert_eq!(m.at.unwrap().map(|x| x.value(half)), c.0);
    }
}
