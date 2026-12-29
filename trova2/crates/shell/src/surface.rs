//! A piece of glass together with what is in it. Painting happens only here; everything that
//! moves is handed to the compositor.
use crate::state::{Assist, Field, Quick, State, What};
use crate::ui::{draw_sprite, pane, pane_at, Ctx, Drawn, Hinge, Out, Spot, Sprite, Ui};
use crate::views;
use smooth_compose::glass::{fade, go, scale, zoom};
use smooth_compose::parts::{glide, soft_edges, Card, Caret, Frame, Lens, Marquee, Wave};
use smooth_compose::play;
use smooth_compose::sea::Sea;
use smooth_compose::{Align, Gfx, Glass, GlassStyle, Layer, Painter, Shape, TextStyle};
use smooth_core::color::{Color, Palette};
use smooth_core::config::Edge;
use smooth_core::date::Date;
use smooth_core::{rect, Rect};
use smooth_motion::{Motion, Spring};
use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::UI::Composition::*;
use windows_numerics::{Matrix4x4, Vector2, Vector3};

/// What painting needs to know.
pub struct Cx<'a> {
    pub gfx: &'a Rc<Gfx>,
    pub st: &'a State,
    pub motion: Motion,
    pub ctx: Ctx,
    pub scale: f32,
    pub lens: &'a Lens,
}

const TILE: f32 = 480.0;
/// Where strip `i` begins and how high it is. It ends on a whole pixel, or two strips would share one,
/// and what is translucent would show a line there.
fn strip(i: i32, total: f32, k: f32) -> (f32, f32) {
    let tile = tile(k);
    let y = i as f32 * tile;
    // A hair less than whole pixels, as layers round up.
    (y, (tile - 0.01 / k).min(total - y).max(1.0))
}
fn tile(k: f32) -> f32 {
    (TILE * k).round() / k
}
/// How much an icon grows right under the pointer.
const GROWTH: f32 = 1.4;

pub fn px(r: Rect, k: f32) -> Rect {
    let (x, y) = ((r.x * k).round(), (r.y * k).round());
    rect(x, y, (r.right() * k).round() - x, (r.bottom() * k).round() - y)
}

/// One of the clickable places of a page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Chrome(usize),
    Body(usize),
    /// In the weeks of the calendar.
    Grid(usize),
}

/// The scrolled part. It is painted in strips, and only the ones near the view exist.
struct Body {
    clip: ContainerVisual,
    scroller: ContainerVisual,
    strips: BTreeMap<i32, Layer>,
    hover: Frame,
    ring: Option<Frame>,
    focus: Option<Frame>,
    caret: Option<Caret>,
    thumb: SpriteVisual,
    area: Rect,
    total: f32,
    scroll: f32,
    /// These are the weeks of the calendar, not the list.
    weeks: bool,
    /// As in `Out::tail`.
    tail: bool,
    out: Out,
}

impl Body {
    fn new(cx: &Cx, host: &ContainerVisual, area: Rect, total: f32, weeks: bool) -> Result<Body> {
        let c = &cx.gfx.compositor;
        let k = cx.scale;
        let a = px(area, k);
        let clip = c.CreateContainerVisual()?;
        clip.SetOffset(Vector3 { X: a.x, Y: a.y, Z: 0.0 })?;
        clip.SetSize(Vector2 { X: a.w, Y: a.h })?;
        clip.SetClip(&c.CreateInsetClip()?)?;
        let scroller = c.CreateContainerVisual()?;
        clip.Children()?.InsertAtTop(&scroller)?;
        let hover = Frame::new(cx.gfx, (a.w, total * k), 0.0, cx.st.pal.glow)?;
        scroller.Children()?.InsertAtTop(&hover.visual)?;
        let thumb = c.CreateSpriteVisual()?;
        thumb.SetBrush(&c.CreateColorBrushWithColor(smooth_compose::glass::ui_color(cx.st.pal.faint))?)?;
        thumb.SetOpacity(0.0)?;
        clip.Children()?.InsertAtTop(&thumb)?;
        host.Children()?.InsertAtTop(&clip)?;
        Ok(Body { clip, scroller, strips: BTreeMap::new(), hover, ring: None, focus: None, caret: None, thumb, area, total, scroll: 0.0, weeks, tail: false, out: Out::default() })
    }
    fn paint(&mut self, cx: &Cx, w: &What, again: bool) -> Result<()> {
        let k = cx.scale;
        let tile = tile(k);
        let last = ((self.total / tile).ceil() as i32 - 1).max(0);
        let from = (((self.scroll - tile * 0.5) / tile).floor() as i32).clamp(0, last);
        let to = (((self.scroll + self.area.h + tile * 0.5) / tile).floor() as i32).clamp(0, last);
        let kids = self.scroller.Children()?;
        self.strips.retain(|i, l| {
            let keep = (from - !again as i32..=to + !again as i32).contains(i);
            if !keep {
                let _ = kids.Remove(&l.visual);
            }
            keep
        });
        for i in from..=to {
            if self.strips.contains_key(&i) && !again {
                continue;
            }
            let (y, h) = strip(i, self.total, k);
            let fresh = !self.strips.contains_key(&i);
            if fresh {
                self.strips.insert(i, cx.gfx.layer()?);
            }
            let l = &self.strips[&i];
            let out = &mut self.out;
            l.paint(self.area.w, h, k, |p| {
                p.inner(rect(0.0, -y, self.area.w, self.total), |p| {
                    let mut ui = Ui::new(p, cx.st, cx.ctx);
                    if self.weeks { views::home::weeks(&mut ui) } else { views::body(&mut ui, w) }
                    *out = ui.out;
                })
            })?;
            if fresh {
                let top = (y * k).round();
                l.visual.SetOffset(Vector3 { X: 0.0, Y: top, Z: 0.0 })?;
                if self.limit() > 0.0 {
                    let soft = if self.weeks { 6.0 } else if self.tail { views::voce::SOTTO } else { 26.0 };
                    soft_edges(cx.gfx, l, &self.scroller.cast()?, top, self.area.h * k, self.total * k, soft * k)?;
                }
                kids.InsertAtBottom(&l.visual)?;
            }
        }
        match self.out.ring {
            Some((r, q)) => {
                if self.ring.is_none() {
                    let f = Frame::new(cx.gfx, (self.area.w * k, self.total * k), (2.0 * k).round(), cx.st.pal.accent)?;
                    kids.InsertAtTop(&f.visual)?;
                    self.ring = Some(f);
                }
                self.ring.as_ref().unwrap().go(px(r, k), q * k, cx.motion.follow(), Duration::ZERO)?;
            }
            None => {
                if let Some(f) = self.ring.take() {
                    kids.Remove(&f.visual)?;
                }
            }
        }
        match (self.out.caret, &self.caret) {
            (Some(r), Some(c)) => c.place(px(r, k))?,
            (Some(r), None) => {
                let c = Caret::new(cx.gfx, cx.st.pal.accent)?;
                kids.InsertAtTop(&c.visual)?;
                c.place(px(r, k))?;
                self.caret = Some(c);
            }
            (None, _) => {
                if let Some(c) = self.caret.take() {
                    kids.Remove(&c.visual)?;
                }
            }
        }
        Ok(())
    }
    /// Scroll no further than it takes to see all of `r`.
    fn show(&mut self, cx: &Cx, w: &What, r: Rect) -> Result<()> {
        let spring = cx.motion.follow().map(|s| Spring::new(s.omega, 1.0));
        // Clear of the edges, where everything fades. At the top the heading above it comes along.
        const EDGE: f32 = 24.0;
        if r.y < 60.0 {
            self.go(cx, w, 0.0, spring)
        } else if r.y - EDGE < self.scroll {
            self.go(cx, w, r.y - EDGE, spring)
        } else if r.bottom() + EDGE > self.scroll + self.area.h {
            self.go(cx, w, r.bottom() + EDGE - self.area.h, spring)
        } else {
            Ok(())
        }
    }
    fn limit(&self) -> f32 {
        (self.total - self.area.h).max(0.0)
    }
    /// Put the mark on the right edge where the scrolling has got to.
    fn mark(&self, k: f32, spring: Option<Spring>) -> Result<()> {
        let h = (self.area.h * self.area.h / self.total.max(1.0)).max(24.0);
        let y = (self.area.h - h) * self.scroll / self.limit().max(1.0);
        self.thumb.SetSize(Vector2 { X: (3.0 * k).round(), Y: h * k })?;
        glide(&self.thumb, ((self.area.w - 4.0) * k).round(), y * k, spring)
    }
    fn go(&mut self, cx: &Cx, w: &What, to: f32, spring: Option<Spring>) -> Result<()> {
        let to = to.clamp(0.0, self.limit());
        if to == self.scroll {
            return Ok(());
        }
        self.scroll = to;
        self.paint(cx, w, false)?;
        glide(&self.scroller, 0.0, -(to * cx.scale).round(), spring)?;
        // Show for a moment where we are.
        self.mark(cx.scale, spring)?;
        let a = cx.gfx.compositor.CreateScalarKeyFrameAnimation()?;
        for (t, v) in [(0.1, 1.0), (0.6, 1.0), (1.0, 0.0)] {
            a.InsertKeyFrame(t, v)?;
        }
        a.SetDuration(smooth_compose::glass::span(Duration::from_millis(900)))?;
        self.thumb.StartAnimation(h!("Opacity"), &a)
    }
    /// Begin where the page before this one had got to.
    fn resume(&mut self, cx: &Cx, w: &What, at: f32) -> Result<()> {
        self.scroll = at.clamp(0.0, self.limit());
        self.paint(cx, w, false)?;
        glide(&self.scroller, 0.0, -(self.scroll * cx.scale).round(), None)?;
        self.mark(cx.scale, None)
    }
}

/// Where a scrolled part that has changed begins, and where it goes. `was`: whether it was being written, how far it was
/// scrolled and how far it could be. `now`: whether it is, and how far it can be.
fn follows(was: (bool, f32, f32), now: (bool, f32), view: f32) -> (f32, f32) {
    match (was.0, now.0) {
        (_, true) if was.1 >= was.2 - 1.0 => (was.1, now.1),
        // It is done: from its beginning, coming from no further than what has been painted.
        (true, false) => (was.1.min(view / 2.0), 0.0),
        _ => (was.1, was.1.clamp(0.0, now.1)),
    }
}

/// A sprite on screen. A picture has two parts: the outer one glides to its place and grows under
/// the pointer, the picture inside gives way and hops.
struct Live {
    sprite: Sprite,
    pic: Option<(ContainerVisual, Layer)>,
    dot: Option<Frame>,
    /// The Windows logo comes in four pieces, so that each can move.
    panes: Vec<Layer>,
    sea: Option<Sea>,
}

/// How far each pane of the logo is from its place.
fn apart(open: bool, near: bool) -> f32 {
    if open { 1.5 } else if near { 0.9 } else { 0.0 }
}
/// Move the panes that far away from the middle.
fn part(panes: &[Layer], r: Rect, k: f32, by: f32, on: Option<Spring>) -> Result<()> {
    for (i, p) in panes.iter().enumerate() {
        let a = pane_at(i, rect(0.0, 0.0, r.w, r.h));
        let away = |second: bool| if second { by } else { -by };
        glide(&p.visual, (a.x + away(i % 2 == 1)) * k, (a.y + away(i / 2 == 1)) * k, on)?;
    }
    Ok(())
}

/// What can happen to a picture.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Poke {
    Down,
    Up,
    /// So many units high.
    Hop(f32),
    Dip,
}
/// How far a hop goes when something opens, and when it only comes to the front.
pub const LEAP: f32 = 15.0;
pub const STEP: f32 = 6.0;

/// The button that is a thin line until somebody comes near.
struct Grip {
    card: Card,
    word: Layer,
    wide: Option<(bool, Rect)>,
    pointed: bool,
}
/// What the button is as long as nobody is near: a line in the middle of it.
pub fn line(r: Rect) -> Rect {
    let k = r.h / 21.0;
    rect(r.cx() - 18.0 * k, r.cy() + 1.5 * k, 36.0 * k, 4.0 * k)
}
fn around(r: Rect, k: f32) -> Rect {
    let i = -(2.0 * k).round();
    r.inset(i, i)
}
/// Blue while it leads back.
pub fn grip(p: &mut Painter, c: &Palette, r: Rect, word: &str, stays: bool) {
    let q = r.h / 2.0;
    if stays {
        p.fill_slant(r, q, c.fire.0, c.fire.1);
    } else {
        p.fill(r, q, c.raised);
    }
    p.text(word, r, TextStyle { size: 11.0, weight: 400, align: Align::Center, color: if stays { c.on_fire } else { c.text }, wrap: false });
}

/// A page that is one card of the left panel, opened: how it gets back to its place.
struct Fold {
    card: Card,
    /// What shows only when it is open.
    late: Layer,
    hinge: Option<Hinge>,
}

/// One content of the glass. Another panel is a new page fading in; another list under the
/// same chrome keeps this page and cross-fades only the list.
pub struct Page {
    root: ContainerVisual,
    above: ContainerVisual,
    /// The sea at the head of a panel. The glass cuts it, and it keeps to the upper edge while that grows.
    head: ContainerVisual,
    /// The pages of the left panel are one piece, so that an opened card can lie on the others.
    pane: Option<ContainerVisual>,
    fold: Option<Fold>,
    /// Which one it is, to come back to it while it is still leaving.
    shell: String,
    /// How wide it was when it was tied to that edge; 0 when it is not.
    headed: f32,
    chrome: Layer,
    size: Rect,
    body: Option<Body>,
    grid: Option<Body>,
    /// The day and the choice it was painted for.
    days: Option<(Date, Option<Date>)>,
    hover: Option<Frame>,
    /// One for every card that lights up, so that they come and go by themselves.
    lit: Vec<(Rect, Frame)>,
    halo: Option<Frame>,
    grip: Option<Grip>,
    ring: Option<Frame>,
    focus: Option<Frame>,
    caret: Option<Caret>,
    wave: Option<(Rect, Color, Wave)>,
    marquee: Option<(Rect, String, Marquee)>,
    sprites: HashMap<String, Live>,
    /// On their way out: from where to take them, and when.
    gone: Vec<(ContainerVisual, Visual, Instant)>,
    /// Start is open; the pointer is on its button.
    open: bool,
    near: bool,
    /// Follows the pointer, so it is not told where to be.
    pub held: Option<String>,
    pub out: Out,
}

impl Page {
    fn new(cx: &Cx, glass: &Glass, what: &What) -> Result<Page> {
        let c = &cx.gfx.compositor;
        let (root, above, head) = (c.CreateContainerVisual()?, c.CreateContainerVisual()?, c.CreateContainerVisual()?);
        let chrome = cx.gfx.layer()?;
        root.Children()?.InsertAtTop(&chrome.visual)?;
        let (mut pane, mut fold) = (None, None);
        match what {
            What::Quick(q) => {
                let v = if views::quick::fills(*q) {
                    let p = &cx.st.pal;
                    // A picture is its own ground.
                    let (fill, line) = if *q == Quick::Music { (Color::BLACK.alpha(0.0), Color::WHITE.alpha(0.14)) } else { (p.card, p.line) };
                    let card = Card::new(cx.gfx, p.tint.0.alpha(1.0), fill, (cx.scale, line))?;
                    let late = cx.gfx.layer()?;
                    root.Children()?.InsertAtTop(&late.visual)?;
                    let v = card.visual.clone();
                    card.put(&root)?;
                    card.put(&above)?;
                    fold = Some(Fold { card, late, hinge: None });
                    v
                } else {
                    let v = c.CreateContainerVisual()?;
                    v.Children()?.InsertAtTop(&root)?;
                    v.Children()?.InsertAtTop(&above)?;
                    v
                };
                glass.content.Children()?.InsertAtTop(&v)?;
                pane = Some(v);
            }
            _ => {
                glass.content.Children()?.InsertAtTop(&head)?;
                glass.content.Children()?.InsertAtTop(&root)?;
                glass.above.Children()?.InsertAtTop(&above)?;
            }
        }
        Ok(Page {
            pane,
            fold,
            shell: views::key(cx.st, what).shell,
            root,
            above,
            head,
            headed: 0.0,
            chrome,
            size: Rect::default(),
            body: None,
            grid: None,
            days: None,
            hover: None,
            lit: vec![],
            halo: None,
            grip: None,
            ring: None,
            focus: None,
            caret: None,
            wave: None,
            marquee: None,
            sprites: HashMap::new(),
            gone: vec![],
            open: false,
            near: false,
            held: None,
            out: Out::default(),
        })
    }

    /// Tie it to the resting edge of the glass.
    fn pin(&self, glass: &Glass, w: f32, h: f32) -> Result<()> {
        let Some(pane) = &self.pane else {
            glass.pin(&self.root, w, h)?;
            return glass.pin(&self.above, w, h);
        };
        for v in [&self.root, &self.above] {
            v.SetSize(Vector2 { X: w, Y: h })?;
        }
        if let Some(f) = &self.fold {
            f.card.size(w, h)?;
        }
        glass.pin(pane, w, h)
    }
    /// What fades when it comes and goes.
    fn sheets(&self) -> Vec<&ContainerVisual> {
        self.pane.as_ref().map_or_else(|| vec![&self.root, &self.above], |p| vec![p])
    }
    /// The topmost of what is painted; highlights lie on it.
    fn paper(&self) -> &Layer {
        self.fold.as_ref().map_or(&self.chrome, |f| &f.late)
    }
    /// Stand where the hinge says. The pictures that are on `other` too go to their place there.
    fn pose(&self, cx: &Cx, other: Option<&Page>, open: bool, on: Option<Spring>) -> Result<()> {
        let k = cx.scale;
        let Some((f, h)) = self.fold.as_ref().and_then(|f| Some((f, f.hinge?))) else { return Ok(()) };
        let (r, dx, dy) = if open { (h.to, 0.0, 0.0) } else { (h.from, h.from.x - h.to.x, h.from.y - h.to.y + h.shift) };
        f.card.go(px(r, k), views::trova::CARD * k, on)?;
        for v in [&self.root, &self.above] {
            glide(v, (dx * k).round(), (dy * k).round(), on)?;
        }
        for (key, l) in &self.sprites {
            let (Some((holder, pic)), Some(o)) = (&l.pic, other.and_then(|o| o.sprites.get(key))) else { continue };
            let me = l.sprite.r;
            let to = if open { me } else { o.sprite.r.offset(-dx, -dy) };
            glide(holder, ((to.cx() - me.w / 2.0) * k).round(), ((to.cy() - me.h / 2.0) * k).round(), on)?;
            if on.is_none() {
                // What sets out next starts from here.
                pic.visual.SetScale(Vector3 { X: to.w / me.w, Y: to.w / me.w, Z: 1.0 })?;
            }
            scale(&pic.visual, None, to.w / me.w, on, Duration::ZERO)?;
        }
        Ok(())
    }
    /// Grow out of its place on `other`, or go back there. Returns how long it is to be seen.
    fn unfold(&self, cx: &Cx, other: &Page, open: bool, fresh: bool) -> Result<Duration> {
        let (Some(f), Some(pane)) = (&self.fold, &self.pane) else { return Ok(Duration::ZERO) };
        let (out, into) = (cx.motion.content_out(), cx.motion.content_in());
        let on = cx.motion.retreat();
        let there = on.map_or(Duration::ZERO, |s| Duration::from_secs_f32(s.settle(0.004)));
        let late = |open: bool| -> Result<()> {
            let (from, to, time, after) = if open { (fresh.then_some(0.0), 1.0, into, out) } else if self.out.live.is_some() { (None, 0.0, there / 2, there / 2) } else { (None, 0.0, out, Duration::ZERO) };
            fade(&f.late.visual, from, to, time, after)?;
            self.body.as_ref().map_or(Ok(()), |b| fade(&b.clip, from, to, time, after))
        };
        late(open)?;
        if open {
            if fresh {
                self.pose(cx, Some(other), false, None)?;
            }
            fade(pane, fresh.then_some(0.0), 1.0, out, Duration::ZERO)?;
            f.card.solid(false, into, into)?;
            self.pose(cx, Some(other), true, cx.motion.panel())?;
            return Ok(Duration::ZERO);
        }
        f.card.solid(true, out / 2, Duration::ZERO)?;
        self.pose(cx, Some(other), false, on)?;
        // What looks different when it is small melts into that while it arrives.
        let (time, after) = if f.hinge.is_some_and(|h| h.over) { (there / 2, there / 2) } else { (out, there) };
        fade(pane, Some(1.0), 0.0, time, after)?;
        Ok(time + after)
    }

    fn drop_part(&self, v: &impl Interface) {
        if let Ok(v) = v.cast::<Visual>() {
            let _ = self.root.Children().and_then(|c| c.Remove(&v));
        }
    }

    /// The list that was there fades out under the new one, then goes.
    fn retire(&mut self, cx: &Cx, old: Body) -> Result<()> {
        let out = cx.motion.content_out();
        fade(&old.clip, None, 0.0, out, Duration::ZERO)?;
        self.gone.push((self.root.clone(), old.clip.cast()?, Instant::now() + out));
        Ok(())
    }

    /// Only what moves by itself is painted again. Says whether that was enough.
    fn patch(&mut self, cx: &Cx, w: &What, at: Rect) -> Result<bool> {
        let (Some(f), Some(live)) = (&self.fold, self.out.live) else { return Ok(false) };
        let mut more = Out::default();
        let done = f.late.patch((at.w, at.h), cx.scale, live, |p| {
            let mut ui = Ui::new(p, cx.st, cx.ctx);
            views::more(&mut ui, w);
            more = ui.out;
        })?;
        // Its places are the same ones, with new values.
        if done && more.live == self.out.live && more.spots.len() <= self.out.spots.len() {
            let first = self.out.spots.len() - more.spots.len();
            self.out.spots.truncate(first);
            self.out.spots.append(&mut more.spots);
            return Ok(true);
        }
        Ok(false)
    }

    /// `at`: the glass' target in units of the interface. `swap`: another list under the same
    /// chrome, so the list cross-fades and starts at its top, however alike the two lists are.
    fn paint(&mut self, cx: &Cx, glass: &Glass, w: &What, at: Rect, swap: bool) -> Result<()> {
        let k = cx.scale;
        let p = px(at, k);
        if (p.w, p.h) != (self.size.w, self.size.h) {
            if glass.anchor().0 == 1.0 {
                // The page keeps to its right edge, and what stands on it does too.
                for l in self.sprites.values() {
                    if let Some((holder, _)) = &l.pic {
                        glide(holder, px(l.sprite.r, k).x + p.w - self.size.w, px(l.sprite.r, k).y, None)?;
                    }
                }
            }
            self.size = p;
            self.pin(glass, p.w, p.h)?;
            self.headed = 0.0;
            // These are as large as the page.
            let lit = std::mem::take(&mut self.lit).into_iter().map(|l| l.1);
            for f in [self.hover.take(), self.halo.take(), self.ring.take(), self.focus.take()].into_iter().flatten().chain(lit) {
                self.drop_part(&f.visual);
            }
        }
        let mut out = Out::default();
        self.chrome.paint(at.w, at.h, k, |p| {
            let mut ui = Ui::new(p, cx.st, cx.ctx);
            views::draw(&mut ui, w);
            out = ui.out;
        })?;
        let mut moved = false;
        if let Some(f) = &mut self.fold {
            let mut more = Out::default();
            f.late.paint(at.w, at.h, k, |p| {
                let mut ui = Ui::new(p, cx.st, cx.ctx);
                views::more(&mut ui, w);
                more = ui.out;
            })?;
            out.spots.append(&mut more.spots);
            (out.body, out.live) = (more.body, more.live);
            if f.hinge != out.hinge {
                f.hinge = out.hinge;
                moved = true;
            }
        }
        self.out = out;
        self.parts(cx)?;
        self.sprites(cx, w)?;
        if moved {
            self.pose(cx, None, true, None)?;
        }
        if self.headed != p.w && self.out.sprites.iter().any(|s| s.heads()) {
            self.headed = p.w;
            // What is said below the sea stays below it on the way.
            for v in [&self.head, &self.root, &self.above] {
                glass.pin_top(v, p.w)?;
            }
        }
        match self.out.body {
            Some((area, total)) => {
                if swap || self.body.as_ref().is_none_or(|b| b.area != area || b.total != total || b.tail != self.out.tail) {
                    let was = self.body.take();
                    let mut b = Body::new(cx, &self.root, area, total, false)?;
                    b.tail = self.out.tail;
                    if swap {
                        b.scroll = 0.0;
                        fade(&b.clip, Some(0.0), 1.0, cx.motion.content_in(), Duration::ZERO)?;
                        if let Some(old) = was {
                            self.retire(cx, old)?;
                        }
                    } else if let Some(old) = was {
                        self.drop_part(&old.clip);
                        let (from, to) = follows((old.tail, old.scroll, old.limit()), (b.tail, b.limit()), area.h);
                        b.scroll = to;
                        glide(&b.scroller, 0.0, -(from * k).round(), None)?;
                        // It has become shorter than where it stood: it goes there, it does not jump.
                        if b.scroll != from {
                            // Many lines at once leave one after the other, not in a flash.
                            let righe = ((b.scroll - from).abs() / 24.0).max(1.0);
                            let on = cx.motion.follow().map(|s| if b.tail { Spring::new(s.omega / righe.sqrt(), 1.0) } else { s });
                            glide(&b.scroller, 0.0, -(b.scroll * k).round(), on)?;
                        }
                    }
                    // It must be in its place before it is seen for the first time.
                    b.mark(k, None)?;
                    self.body = Some(b);
                }
                self.body.as_mut().unwrap().paint(cx, w, true)?;
            }
            None => {
                if let Some(b) = self.body.take() {
                    if swap {
                        self.retire(cx, b)?;
                    } else {
                        self.drop_part(&b.clip);
                    }
                }
            }
        }
        match self.out.grid {
            Some((area, total, start)) => {
                let fresh = self.grid.as_ref().is_none_or(|b| b.area != area || b.total != total);
                if fresh {
                    let mut b = Body::new(cx, &self.root, area, total, true)?;
                    let was = self.grid.take();
                    b.scroll = was.as_ref().map_or(start, |o| o.scroll).clamp(0.0, b.limit());
                    if let Some(old) = was {
                        self.drop_part(&old.clip);
                    }
                    glide(&b.scroller, 0.0, -(b.scroll * k).round(), None)?;
                    b.mark(k, None)?;
                    self.grid = Some(b);
                }
                // The months are long to paint and stay as they are while something unfolds beside them.
                let days = (cx.st.day, cx.st.picked);
                if fresh || self.days != Some(days) || !cx.st.unfold.moving(Instant::now()) {
                    self.grid.as_mut().unwrap().paint(cx, w, true)?;
                    self.days = Some(days);
                }
            }
            None => {
                if let Some(b) = self.grid.take() {
                    self.drop_part(&b.clip);
                }
            }
        }
        if swap {
            // Places have new numbers: no frame may stay on the place it had.
            self.hover(cx, None)?;
            self.focus(cx, w, None)?;
        }
        Ok(())
    }

    fn parts(&mut self, cx: &Cx) -> Result<()> {
        let (k, pal, kids) = (cx.scale, &cx.st.pal, self.root.Children()?);
        let area = (self.size.w, self.size.h);
        // The cards have new places: the light goes with the next look at the pointer.
        for i in (0..self.lit.len()).rev().filter(|i| !self.out.lit.contains(&self.lit[*i].0)).collect::<Vec<_>>() {
            let l = self.lit.remove(i);
            self.drop_part(&l.1.visual);
        }
        if let Some((r, word, stays)) = self.out.grip {
            if self.grip.is_none() {
                let card = Card::new(cx.gfx, pal.tint.0.alpha(1.0), pal.raised, (k, Color::BLACK.alpha(0.0)))?;
                card.solid(true, Duration::ZERO, Duration::ZERO)?;
                let (holder, word) = (cx.gfx.compositor.CreateContainerVisual()?, cx.gfx.layer()?);
                word.visual.SetOpacity(0.0)?;
                holder.Children()?.InsertAtTop(&word.visual)?;
                card.put(&holder)?;
                self.pane.as_ref().unwrap_or(&self.root).Children()?.InsertAtTop(&card.visual)?;
                self.grip = Some(Grip { card, word, wide: None, pointed: false });
            }
            let g = self.grip.as_ref().unwrap();
            g.card.visual.SetSize(Vector2 { X: area.0, Y: area.1 })?;
            g.card.size(area.0, area.1)?;
            g.word.paint(r.w, r.h, k, |p| grip(p, pal, p.area(), word, stays))?;
            let r = px(r, k);
            g.word.visual.SetOffset(Vector3 { X: r.x, Y: r.y, Z: 0.0 })?;
            self.swell(cx)?;
        }
        match self.out.ring {
            Some((r, q)) => {
                if self.ring.is_none() {
                    let f = Frame::new(cx.gfx, area, (2.0 * k).round(), pal.accent)?;
                    kids.InsertAtTop(&f.visual)?;
                    self.ring = Some(f);
                }
                self.ring.as_ref().unwrap().go(px(r, k), q * k, cx.motion.follow(), Duration::ZERO)?;
            }
            None => {
                if let Some(f) = self.ring.take() {
                    self.drop_part(&f.visual);
                }
            }
        }
        match self.out.wave {
            Some((r, c)) => {
                let r = px(r, k);
                match &mut self.wave {
                    Some((at, col, w)) if *at == r => {
                        if *col != c {
                            *col = c;
                            w.color(cx.gfx, c)?;
                        }
                    }
                    _ => {
                        if let Some(w) = self.wave.take() {
                            self.drop_part(&w.2.visual);
                        }
                        let w = Wave::new(cx.gfx, r, c)?;
                        kids.InsertAtTop(&w.visual)?;
                        self.wave = Some((r, c, w));
                    }
                }
            }
            None => {
                if let Some(w) = self.wave.take() {
                    self.drop_part(&w.2.visual);
                }
            }
        }
        match self.out.marquee.clone() {
            Some((r, t, s)) => {
                let r = px(r, k);
                if self.marquee.as_ref().is_none_or(|m| m.0 != r || m.1 != t) {
                    if let Some(m) = self.marquee.take() {
                        self.drop_part(&m.2.visual);
                    }
                    let m = Marquee::new(cx.gfx, r, k, &t, s)?;
                    kids.InsertAtTop(&m.visual)?;
                    self.marquee = Some((r, t, m));
                }
            }
            None => {
                if let Some(m) = self.marquee.take() {
                    self.drop_part(&m.2.visual);
                }
            }
        }
        match self.out.caret {
            Some(r) => {
                if self.caret.is_none() {
                    let c = Caret::new(cx.gfx, pal.accent)?;
                    kids.InsertAtTop(&c.visual)?;
                    self.caret = Some(c);
                }
                self.caret.as_ref().unwrap().place(px(r, k))?;
            }
            None => {
                if let Some(c) = self.caret.take() {
                    self.drop_part(&c.visual);
                }
            }
        }
        Ok(())
    }

    /// Where the sea stands higher or lower than on the page before, it is still one sea: it goes there from where it was.
    fn same_sea(&mut self, cx: &Cx, was: &Page) -> Result<()> {
        for (key, l) in &mut self.sprites {
            let Some(old) = was.sprites.get(key).filter(|o| (o.sprite.r.w, o.sprite.r.h) == (l.sprite.r.w, l.sprite.r.h) && o.sprite.r.y != l.sprite.r.y) else { continue };
            let (Some(sea), Some((holder, _)), Some(_), Some((under, _))) = (&mut l.sea, &l.pic, &old.sea, &old.pic) else { continue };
            let (from, to, on) = (px(old.sprite.r, cx.scale).y, px(l.sprite.r, cx.scale).y, cx.motion.panel());
            if on.is_none() {
                continue;
            }
            fade(under, None, 0.0, Duration::ZERO, Duration::ZERO)?;
            go(holder, h!("Offset.Y"), Some(from), to, on, Duration::ZERO)?;
            sea.basso(old.sprite.r.y < 0.0, None)?;
            sea.basso(l.sprite.r.y < 0.0, on)?;
        }
        Ok(())
    }

    /// Match the sprites on screen with the ones the view declared: move, change, add, remove.
    fn sprites(&mut self, cx: &Cx, w: &What) -> Result<()> {
        let k = cx.scale;
        // The light of the pointer lies on buttons, so they belong to the paper.
        let (above, head, paper) = (self.above.Children()?, self.head.Children()?, self.paper().visual.Children()?);
        let list = std::mem::take(&mut self.out.sprites);
        let first = self.sprites.is_empty();
        let mut old = std::mem::take(&mut self.sprites);
        for s in &list {
            let r = px(s.r, k);
            let was = old.remove(&s.key);
            let fresh = was.is_none();
            let mut live = was.unwrap_or(Live { sprite: s.clone(), pic: None, dot: None, panes: vec![], sea: None });
            let q = r.h / 2.0;
            let kids = if s.heads() { &head } else if matches!(s.draw, Drawn::Button(..)) { &paper } else { &above };
            match &s.draw {
                Drawn::Az(..) => self.letter_sprite(cx, &mut live, s, fresh)?,
                Drawn::Dot(col) => {
                    if live.dot.is_none() {
                        let f = Frame::new(cx.gfx, (self.size.w * 4.0, self.size.h * 2.0), 0.0, *col)?;
                        kids.InsertAtBottom(&f.visual)?;
                        live.dot = Some(f);
                    }
                    let d = live.dot.as_ref().unwrap();
                    if live.sprite.draw != s.draw {
                        d.color(cx.gfx, *col)?;
                    }
                    d.go(r, q, cx.motion.follow(), cx.motion.content_in())?;
                }
                _ => {
                    let changed = live.sprite.draw != s.draw || live.sprite.r.w != s.r.w;
                    if live.pic.is_none() {
                        let (holder, l) = (cx.gfx.compositor.CreateContainerVisual()?, cx.gfx.layer()?);
                        holder.Children()?.InsertAtTop(&l.visual)?;
                        kids.InsertAtTop(&holder)?;
                        live.pic = Some((holder, l));
                    }
                    let (holder, l) = live.pic.as_ref().unwrap();
                    let lost = l.stale();
                    if fresh || changed || lost {
                        // Twice the pixels where the picture may grow.
                        let more = if s.magnify { 2.0 } else { 1.0 };
                        let mark = s.draw == Drawn::Mark;
                        l.paint(s.r.w, s.r.h, k * more, |p| {
                            let a = p.area();
                            if !mark && !matches!(s.draw, Drawn::Sea(_)) {
                                draw_sprite(p, &cx.st.pal, &s.draw, a)
                            }
                        })?;
                        if mark {
                            for i in 0..4 {
                                if live.panes.len() == i {
                                    let one = cx.gfx.layer()?;
                                    l.visual.Children()?.InsertAtTop(&one.visual)?;
                                    live.panes.push(one);
                                }
                                let (one, a) = (&live.panes[i], pane_at(i, rect(0.0, 0.0, s.r.w, s.r.h)));
                                one.paint(a.w, a.h, k * more, |p| pane(p, &cx.st.pal, i, p.area()))?;
                                one.stretch()?;
                                one.visual.SetSize(Vector2 { X: a.w * k, Y: a.h * k })?;
                                one.visual.SetCenterPoint(Vector3 { X: a.w * k / 2.0, Y: a.h * k / 2.0, Z: 0.0 })?;
                            }
                            part(&live.panes, s.r, k, apart(self.open, self.near), None)?;
                        }
                        if let Drawn::Sea(m) = s.draw {
                            if fresh || lost || live.sprite.r.w != s.r.w {
                                let sea = Sea::new(cx.gfx, s.r.w, s.r.h, k)?;
                                l.visual.Children()?.RemoveAll()?;
                                l.visual.Children()?.InsertAtTop(&sea.root)?;
                                live.sea = Some(sea);
                            }
                            live.sea.as_mut().unwrap().mood(m, !cx.motion.reduced)?;
                            if fresh && *w == What::Assist(Assist::Rest) && !cx.motion.reduced {
                                live.sea.as_ref().unwrap().dive()?;
                            }
                        }
                        l.stretch()?;
                        l.visual.SetSize(Vector2 { X: r.w, Y: r.h })?;
                        holder.SetSize(Vector2 { X: r.w, Y: r.h })?;
                    }
                    if fresh {
                        // It stands on the edge of the screen; the mark turns around its middle.
                        let ground = if matches!(s.draw, Drawn::Mark | Drawn::Sea(_) | Drawn::Sign(..) | Drawn::Button(..)) { r.h / 2.0 } else { self.ground(cx, r.h) };
                        l.visual.SetCenterPoint(Vector3 { X: r.w / 2.0, Y: ground, Z: 0.0 })?;
                    }
                    if matches!(s.draw, Drawn::Cover(..)) {
                        // Seen from in front of its middle, so that the far side gets smaller.
                        let away = 1.0 / (r.w * 3.4);
                        let m = Matrix4x4 { M31: -r.w / 2.0 * away, M32: -r.h / 2.0 * away, M34: -away, ..Matrix4x4::translation(0.0, 0.0, 0.0) };
                        holder.SetTransformMatrix(m)?;
                        l.visual.SetCenterPoint(Vector3 { X: r.w / 2.0, Y: r.h / 2.0, Z: 0.0 })?;
                        l.visual.SetRotationAxis(Vector3 { X: 0.0, Y: 1.0, Z: 0.0 })?;
                        let on = cx.motion.panel().filter(|_| !fresh);
                        go(&l.visual, h!("RotationAngleInDegrees"), None, 34.0 * s.tilt, on, Duration::ZERO)?;
                        if !fresh || first {
                            scale(&l.visual, None, 1.0 - 0.11 * s.tilt.abs(), on, Duration::ZERO)?;
                        }
                    }
                    if fresh && s.magnify {
                        holder.SetCenterPoint(Vector3 { X: r.w / 2.0, Y: self.ground(cx, r.h), Z: 0.0 })?;
                        if cx.st.cfg.bar.magnify && !cx.motion.reduced {
                            cx.lens.attach(&holder.cast()?, 92.0 * k, GROWTH)?;
                        }
                    }
                    // A spring that is started again loses its speed, and a button is painted often while words appear.
                    let still = !fresh && matches!(s.draw, Drawn::Button(..)) && live.sprite.r == s.r;
                    if let Some(sea) = &mut live.sea {
                        sea.basso(s.r.y < 0.0, cx.motion.follow().filter(|_| !fresh))?;
                    }
                    if self.held.as_deref() != Some(&s.key) && !still {
                        glide(holder, r.x, r.y, cx.motion.follow().filter(|_| !fresh))?;
                    }
                    if fresh && (!first || matches!(s.draw, Drawn::Sign(..))) {
                        // A sign waits until the glass has got there.
                        let wait = if matches!(s.draw, Drawn::Sign(..)) { cx.motion.content_out() } else { Duration::ZERO };
                        fade(holder, Some(0.0), 1.0, cx.motion.content_in(), wait)?;
                        scale(&l.visual, Some(0.35), 1.0 - 0.11 * s.tilt.abs(), cx.motion.bounce(), wait)?;
                    }
                }
            }
            live.sprite = s.clone();
            self.sprites.insert(s.key.clone(), live);
        }
        let out = cx.motion.popover();
        for (_, l) in old {
            let v: Visual = match (&l.pic, &l.dot) {
                (Some((holder, l)), _) => {
                    zoom(&l.visual, None, 0.4, out)?;
                    holder.cast()?
                }
                (_, Some(d)) => d.visual.cast()?,
                _ => continue,
            };
            fade(&v, None, 0.0, out, Duration::ZERO)?;
            let host = if l.sprite.heads() { self.head.clone() } else if matches!(l.sprite.draw, Drawn::Button(..)) { self.paper().visual.cast()? } else { self.above.clone() };
            self.gone.push((host, v, Instant::now() + out));
        }
        self.out.sprites = list;
        Ok(())
    }
    /// A letter of the jump: painted once at three times its size, then moved, grown and cleared by springs.
    /// It comes in by the spring of panels and follows the pointer by the one of followers.
    fn letter_sprite(&mut self, cx: &Cx, live: &mut Live, s: &Sprite, fresh: bool) -> Result<()> {
        let Drawn::Az(l, mine, grow, alpha) = s.draw else { return Ok(()) };
        let (k, r) = (cx.scale, px(s.r, cx.scale));
        if live.pic.is_none() {
            let (holder, layer) = (cx.gfx.compositor.CreateContainerVisual()?, cx.gfx.layer()?);
            holder.Children()?.InsertAtTop(&layer.visual)?;
            self.above.Children()?.InsertAtTop(&holder)?;
            live.pic = Some((holder, layer));
        }
        let (holder, layer) = live.pic.as_ref().unwrap();
        // A spring that is started again loses its speed: what has not moved is left alone.
        let still = !fresh && live.sprite.r == s.r && matches!(live.sprite.draw, Drawn::Az(_, _, g, a) if (g, a) == (grow, alpha));
        if fresh || live.sprite.draw != s.draw || layer.stale() {
            let big = k * 3.0;
            layer.paint(s.r.w, s.r.h, big, |p| draw_sprite(p, &cx.st.pal, &Drawn::Az(l, mine, 1.0, 1.0), p.area()))?;
            layer.stretch()?;
            layer.visual.SetSize(Vector2 { X: r.w, Y: r.h })?;
            layer.visual.SetCenterPoint(Vector3 { X: r.w, Y: r.h / 2.0, Z: 0.0 })?;
            holder.SetSize(Vector2 { X: r.w, Y: r.h })?;
        }
        if still {
            return Ok(());
        }
        if fresh {
            glide(holder, r.x + 14.0 * k, r.y, None)?;
            fade(holder, Some(0.0), alpha, cx.motion.content_in(), Duration::ZERO)?;
        } else {
            fade(holder, None, alpha, Duration::from_millis(90), Duration::ZERO)?;
        }
        glide(holder, r.x, r.y, if fresh { cx.motion.panel() } else { cx.motion.follow() })?;
        scale(&layer.visual, None, grow, cx.motion.follow().filter(|_| !fresh), Duration::ZERO)
    }
    /// The letters alone, for where the pointer is now: the page is not painted again.
    pub fn letters(&mut self, cx: &Cx, w: &What) -> Result<()> {
        if !self.out.sprites.iter().any(|s| matches!(s.draw, Drawn::Az(..))) {
            return Ok(());
        }
        let strip = views::start::letters_at(self.size.w / cx.scale, self.size.h / cx.scale);
        self.out.sprites = views::az::sprites(cx.st, strip, &views::start::letters(cx.st));
        self.sprites(cx, w)
    }
    /// Take the list to `y`, by a spring of its own: slower than the wheel, so that the way is seen.
    pub fn jump(&mut self, cx: &Cx, w: &What, y: f32) -> Result<()> {
        let spring = cx.motion.follow().map(|_| Spring::new(13.0, 0.92));
        match &mut self.body {
            Some(b) => b.go(cx, w, y, spring),
            None => Ok(()),
        }
    }
    /// Put a held sprite under the pointer.
    pub fn carry(&self, key: &str, x: f32, k: f32) -> Result<()> {
        if let Some((l, s)) = self.sprites.get(key).and_then(|l| Some((l.pic.as_ref()?, &l.sprite))) {
            glide(&l.0, ((x - s.r.w / 2.0) * k).round(), (s.r.y * k).round(), None)?;
        }
        Ok(())
    }

    /// The side of a picture that is towards the edge of the screen.
    fn ground(&self, cx: &Cx, h: f32) -> f32 {
        if cx.st.cfg.bar.edge == Edge::Bottom {
            h
        } else {
            0.0
        }
    }
    /// Let a picture feel what happened to it.
    pub fn poke(&self, cx: &Cx, key: &str, p: Poke) -> Result<()> {
        let Some((_, l)) = self.sprites.get(key).and_then(|l| l.pic.as_ref()) else { return Ok(()) };
        let up = if cx.st.cfg.bar.edge == Edge::Bottom { cx.scale } else { -cx.scale };
        let v: Visual = l.visual.cast()?;
        match p {
            _ if cx.motion.reduced => Ok(()),
            Poke::Down => scale(&v, None, 0.8, cx.motion.feedback(), Duration::ZERO),
            Poke::Up => scale(&v, None, 1.0, cx.motion.bounce(), Duration::ZERO),
            Poke::Hop(_) if cx.motion.hop().is_zero() => scale(&v, None, 1.0, cx.motion.bounce(), Duration::ZERO),
            // A smaller hop takes less time.
            Poke::Hop(high) => play::hop(&v, high * up, cx.motion.hop().mul_f32((high / LEAP).sqrt().min(1.0))),
            Poke::Dip => play::dip(&v, 7.0 * up, cx.motion.bounce()),
        }
    }
    /// The pictures come out one after another, starting at the pointer. `x` is where that is on the page.
    pub fn emerge(&self, cx: &Cx, x: f32, after: Duration) -> Result<()> {
        let down = if cx.st.cfg.bar.edge == Edge::Bottom { 30.0 } else { -30.0 } * cx.scale;
        for l in self.sprites.values().filter(|l| l.sprite.magnify) {
            let Some((_, p)) = &l.pic else { continue };
            let far = (l.sprite.r.cx() - x).abs();
            let after = after + cx.motion.wave(far * 2.2);
            let on = cx.motion.emerge((1.0 - far / 400.0).max(0.0));
            go(&p.visual, h!("Offset.Y"), on.map(|_| down), 0.0, on, after)?;
            scale(&p.visual, on.map(|_| 0.3), 1.0, on, after)?;
        }
        Ok(())
    }
    /// The window opens with Start: it turns once and its panes come up one after another, clockwise.
    /// They stay apart until Start is closed.
    pub fn turn(&mut self, cx: &Cx, on: bool) -> Result<()> {
        if std::mem::replace(&mut self.open, on) == on {
            return Ok(());
        }
        let Some(m) = self.sprites.values().find(|l| l.sprite.draw == Drawn::Mark) else { return Ok(()) };
        if let (true, Some((_, l)), false) = (on, &m.pic, cx.motion.reduced) {
            // A quarter turn looks the same at both ends, so the logo always stands upright.
            go(&l.visual, h!("RotationAngleInDegrees"), Some(-90.0), 0.0, cx.motion.panel(), Duration::ZERO)?;
            for (n, i) in [0, 1, 3, 2].into_iter().enumerate() {
                if let Some(p) = m.panes.get(i) {
                    scale(&p.visual, Some(0.45), 1.0, cx.motion.bounce(), cx.motion.wave(n as f32 * 320.0))?;
                }
            }
        }
        part(&m.panes, m.sprite.r, cx.scale, apart(on, self.near), cx.motion.bounce())
    }
    /// The panes make a little room when the pointer comes.
    fn greet(&mut self, cx: &Cx, on: bool) -> Result<()> {
        if std::mem::replace(&mut self.near, on) == on {
            return Ok(());
        }
        let Some(m) = self.sprites.values().find(|l| l.sprite.draw == Drawn::Mark) else { return Ok(()) };
        part(&m.panes, m.sprite.r, cx.scale, apart(self.open, on), cx.motion.bounce())
    }

    /// A place gives way under the finger and lights up from there; `None` when it is let go.
    pub fn press(&mut self, cx: &Cx, p: Place, at: Option<(f32, f32)>) -> Result<()> {
        let k = cx.scale;
        let frame = match p {
            Place::Chrome(_) => self.hover.as_ref(),
            _ => self.part(p).map(|b| &b.hover),
        };
        if let Some(f) = frame {
            let (by, on) = if at.is_some() { (2.0 * k, cx.motion.feedback()) } else { (0.0, cx.motion.bounce()) };
            f.squeeze(by, on)?;
        }
        let time = cx.motion.bloom();
        let Some(((x, y), (r, q))) = at.zip(self.spot(p).and_then(|s| Some((s.r, s.glow?)))).filter(|_| !time.is_zero()) else { return Ok(()) };
        let c = cx.st.pal.glow;
        let light = c.alpha((c.a * 3.2).min(0.5));
        // Above what is painted, below what moves.
        let (host, above, x, y): (_, Visual, _, _) = match self.part(p) {
            Some(b) => (b.scroller.clone(), b.hover.visual.cast()?, x - b.area.x, y - b.area.y + b.scroll),
            None => (self.root.clone(), self.paper().visual.cast()?, x, y),
        };
        let v = play::bloom(cx.gfx, px(r, k), q * k, (x * k, y * k), light, time)?;
        host.Children()?.InsertAbove(&v, &above)?;
        self.gone.push((host, v.cast()?, Instant::now() + time));
        Ok(())
    }

    pub fn levels(&self, v: &[f32; 5], time: Duration) {
        if let Some(w) = &self.wave {
            let _ = w.2.set(v, time);
        }
    }
    /// The same for the sea, when it listens.
    pub fn voce(&mut self, level: f32) {
        for sea in self.sprites.values_mut().filter_map(|l| l.sea.as_mut()) {
            let _ = sea.voce(level);
        }
    }
    pub fn has_wave(&self) -> bool {
        self.wave.is_some()
    }

    /// What is at a point of the page. Later spots lie on top of earlier ones.
    pub fn hit(&self, x: f32, y: f32) -> Option<Place> {
        for (b, place) in [(&self.body, Place::Body as fn(usize) -> Place), (&self.grid, Place::Grid)] {
            if let Some(b) = b.as_ref().filter(|b| b.area.contains(x, y)) {
                let (bx, by) = (x - b.area.x, y - b.area.y + b.scroll);
                if let Some(i) = b.out.spots.iter().rposition(|s| s.r.contains(bx, by)) {
                    return Some(place(i));
                }
                // Between the rows an opened card is still itself.
                if self.fold.is_none() {
                    return None;
                }
            }
        }
        self.out.spots.iter().rposition(|s| s.r.contains(x, y)).map(Place::Chrome)
    }
    pub fn spot(&self, p: Place) -> Option<&Spot> {
        match p {
            Place::Chrome(i) => self.out.spots.get(i),
            Place::Body(i) | Place::Grid(i) => self.part(p)?.out.spots.get(i),
        }
    }
    /// The scrolled part a place is in.
    fn part(&self, p: Place) -> Option<&Body> {
        match p {
            Place::Chrome(_) => None,
            Place::Body(_) => self.body.as_ref(),
            Place::Grid(_) => self.grid.as_ref(),
        }
    }
    /// Where a spot is on the page, scrolling included.
    pub fn place(&self, p: Place) -> Option<Rect> {
        let r = self.spot(p)?.r;
        Some(self.part(p).map_or(r, |b| r.offset(b.area.x, b.area.y - b.scroll)))
    }
    /// Whether a place at `r` of the page can be seen, or has been scrolled away.
    pub fn in_view(&self, p: Place, r: Rect) -> bool {
        self.part(p).is_none_or(|b| r.bottom() > b.area.y + 2.0 && r.y < b.area.bottom() - 2.0)
    }
    /// All places in reading order: what is above the scrolled part, the part itself, the rest.
    pub fn order(&self) -> Vec<Place> {
        let mut all: Vec<Place> = (0..self.out.spots.len()).map(Place::Chrome).collect();
        for (b, place) in [(&self.grid, Place::Grid as fn(usize) -> Place), (&self.body, Place::Body)] {
            let Some(b) = b else { continue };
            let (top, bottom): (Vec<_>, Vec<_>) = all.into_iter().partition(|p| !matches!(p, Place::Chrome(i) if self.out.spots[*i].r.y >= b.area.y));
            all = top.into_iter().chain((0..b.out.spots.len()).map(place)).chain(bottom).collect();
        }
        all
    }
    /// The place of a field's text on the page and the size of its letters.
    pub fn edit(&self, f: Field) -> Option<(Rect, f32)> {
        let find = |o: &Out| o.edits.iter().find(|e| e.0 == f).map(|e| (e.1, e.2));
        find(&self.out).or_else(|| {
            let b = self.body.as_ref()?;
            find(&b.out).map(|(r, s)| (r.offset(b.area.x, b.area.y - b.scroll), s))
        })
    }
    /// The caret on the page, for input methods.
    pub fn caret(&self) -> Option<Rect> {
        self.out.caret.or_else(|| {
            let b = self.body.as_ref()?;
            b.out.caret.map(|r| r.offset(b.area.x, b.area.y - b.scroll))
        })
    }

    pub fn hover(&mut self, cx: &Cx, p: Option<Place>) -> Result<()> {
        let k = cx.scale;
        let on = p.and_then(|p| self.spot(p)).map(|s| (s.r, s.halo));
        let glow = p.and_then(|p| self.spot(p).filter(|s| !s.halo && !self.out.lit.contains(&s.r)).and_then(|s| Some((p, s.r, s.glow?))));
        self.shine(cx, on)?;
        let start = p.and_then(|p| self.spot(p)?.pic.as_ref()).and_then(|key| self.sprites.get(key)).is_some_and(|l| l.sprite.draw == Drawn::Mark);
        self.greet(cx, start)?;
        let at = p.and_then(|p| self.spot(p)?.pic.clone());
        for (key, l) in &mut self.sprites {
            if let Some(sea) = &mut l.sea {
                sea.rise(at.as_ref() == Some(key), !cx.motion.reduced)?;
            }
        }
        let (time, spring) = (cx.motion.content_in().mul_f32(0.6), cx.motion.feedback());
        // Within a list the highlight slides, across the page it does not.
        let near = |f: &Frame, r: Rect| {
            spring.filter(|_| {
                f.at().is_some_and(|a| (a.w - r.w).abs() < 1.0 && (a.cx() - r.cx()).abs().min((a.cy() - r.cy()).abs()) < 1.0 && (a.cx() - r.cx()).hypot(a.cy() - r.cy()) < r.w.max(r.h) * 1.6)
            })
        };
        let mut done = [false; 3];
        match glow {
            Some((Place::Chrome(_), r, q)) => {
                if self.hover.is_none() {
                    let f = Frame::new(cx.gfx, (self.size.w, self.size.h), 0.0, cx.st.pal.glow)?;
                    self.root.Children()?.InsertAbove(&f.visual, &self.paper().visual)?;
                    self.hover = Some(f);
                }
                let f = self.hover.as_ref().unwrap();
                let r = px(r, k);
                f.go(r, q * k, near(f, r), time)?;
                done[0] = true;
            }
            Some((p, r, q)) => {
                if let Some(b) = self.part(p) {
                    let r = px(r, k);
                    b.hover.go(r, q * k, near(&b.hover, r), time)?;
                    done[if b.weeks { 2 } else { 1 }] = true;
                }
            }
            None => {}
        }
        if let Some(f) = self.hover.as_ref().filter(|_| !done[0]) {
            f.hide(time)?;
        }
        for (b, _) in [(&self.body, done[1]), (&self.grid, done[2])].into_iter().filter(|x| !x.1) {
            if let Some(b) = b {
                b.hover.hide(time)?;
            }
        }
        Ok(())
    }

    /// The card under the pointer lights up, whatever on it is pointed at, and a switch gets its ring.
    fn shine(&mut self, cx: &Cx, on: Option<(Rect, bool)>) -> Result<()> {
        let (k, area, time) = (cx.scale, (self.size.w, self.size.h), cx.motion.content_in());
        let card = on.and_then(|(s, _)| self.out.lit.iter().find(|c| c.contains(s.cx(), s.cy())).copied());
        for (_, f) in self.lit.iter().filter(|l| Some(l.0) != card) {
            f.hide(time)?;
        }
        if let Some(c) = card {
            if !self.lit.iter().any(|l| l.0 == c) {
                let f = Frame::new(cx.gfx, area, 0.0, cx.st.pal.glow)?;
                self.root.Children()?.InsertAbove(&f.visual, &self.paper().visual)?;
                self.lit.push((c, f));
            }
            let f = &self.lit.iter().find(|l| l.0 == c).unwrap().1;
            f.go(px(c, k), views::trova::CARD * k, None, time)?;
        }
        match on.filter(|o| o.1) {
            Some((r, _)) => {
                if self.halo.is_none() {
                    let f = Frame::new(cx.gfx, area, (4.0 * k).round(), cx.st.pal.accent.alpha(0.3))?;
                    self.root.Children()?.InsertAbove(&f.visual, &self.paper().visual)?;
                    self.halo = Some(f);
                }
                let r = r.inset(-4.0, -4.0);
                self.halo.as_ref().unwrap().go(px(r, k), r.w / 2.0 * k, None, time)?;
            }
            None => self.halo.iter().try_for_each(|f| f.hide(time))?,
        }
        if let Some(g) = &mut self.grip {
            g.pointed = self.out.grip.is_some_and(|g| on.is_some_and(|o| o.0 == g.0));
        }
        self.swell(cx)
    }
    /// The line in the rim is a button while the pointer or the keyboard is on it.
    fn swell(&mut self, cx: &Cx) -> Result<()> {
        let (Some((r, _, stays)), k) = (self.out.grip, cx.scale) else { return Ok(()) };
        let r = px(r, k);
        let keys = self.focus.as_ref().is_some_and(|f| f.at() == Some(around(r, k)));
        let Some(g) = &mut self.grip else { return Ok(()) };
        let wide = stays || g.pointed || keys;
        let to = if wide { r } else { line(r) };
        let was = g.wide.replace((wide, to));
        if was == Some((wide, to)) {
            return Ok(());
        }
        let on = cx.motion.panel().filter(|_| was.is_some());
        g.card.go(to, to.h / 2.0, on)?;
        fade(&g.word.visual, None, if wide { 1.0 } else { 0.0 }, if wide { cx.motion.content_in() } else { cx.motion.content_out() }, Duration::ZERO)
    }

    /// The frame that shows where the keyboard is.
    pub fn focus(&mut self, cx: &Cx, w: &What, p: Option<Place>) -> Result<()> {
        self.focus_at(cx, w, p)?;
        self.swell(cx)
    }
    fn focus_at(&mut self, cx: &Cx, w: &What, p: Option<Place>) -> Result<()> {
        if let Some(f) = &self.focus {
            f.hide(Duration::ZERO)?;
        }
        for f in [&self.body, &self.grid].into_iter().flatten().filter_map(|b| b.focus.as_ref()) {
            f.hide(Duration::ZERO)?;
        }
        let Some((p, r, q)) = p.and_then(|p| self.spot(p).map(|s| (p, s.r, s.glow.unwrap_or(10.0)))) else { return Ok(()) };
        let k = cx.scale;
        let make = |w: f32, h: f32| Frame::new(cx.gfx, (w, h), (2.0 * k).round(), cx.st.pal.text);
        match p {
            Place::Chrome(_) => {
                if self.focus.is_none() {
                    let f = make(self.size.w, self.size.h)?;
                    self.root.Children()?.InsertAtTop(&f.visual)?;
                    self.focus = Some(f);
                }
                let at = px(r, k);
                // The button in the rim lies over everything, so its frame goes around it.
                let at = if self.out.grip.is_some_and(|g| g.0 == r) { around(at, k) } else { at };
                self.focus.as_ref().unwrap().go(at, q * k, None, Duration::ZERO)
            }
            Place::Body(_) | Place::Grid(_) => {
                let list = if matches!(p, Place::Grid(_)) { &mut self.grid } else { &mut self.body };
                let Some(b) = list else { return Ok(()) };
                if b.focus.is_none() {
                    let f = make(b.area.w * k, b.total * k)?;
                    b.scroller.Children()?.InsertAtTop(&f.visual)?;
                    b.focus = Some(f);
                }
                b.focus.as_ref().unwrap().go(px(r, k), q * k, None, Duration::ZERO)?;
                b.show(cx, w, r)
            }
        }
    }

    /// Bring what is selected in the scrolled part into view.
    pub fn reveal(&mut self, cx: &Cx, w: &What) -> Result<()> {
        match self.body.as_mut().and_then(|b| Some((b.out.ring?.0, b))) {
            Some((r, b)) => b.show(cx, w, r),
            None => Ok(()),
        }
    }
    /// Returns whether there was anything to scroll. The pointer may be anywhere on the page.
    pub fn scroll(&mut self, cx: &Cx, w: &What, by: f32) -> Result<bool> {
        let spring = cx.motion.follow().map(|s| Spring::new(s.omega, 1.0));
        match self.body.as_mut().filter(|b| b.limit() > 0.0) {
            Some(b) => b.go(cx, w, b.scroll + by, spring).map(|_| true),
            None => Ok(false),
        }
    }

    /// Move the weeks of the calendar by so much, or to a place, but never to between two of them.
    /// Returns where they are now.
    pub fn turn_weeks(&mut self, cx: &Cx, w: &What, by: f32, to: Option<f32>) -> Result<Option<f32>> {
        let spring = cx.motion.follow().map(|s| Spring::new(s.omega, 1.0));
        let Some(b) = &mut self.grid else { return Ok(None) };
        let week = views::home::WEEK;
        b.go(cx, w, ((to.unwrap_or(b.scroll) + by) / week).round() * week, spring)?;
        Ok(Some(b.scroll))
    }

    fn leave(&self, time: Duration) -> Result<()> {
        fade(&self.head, None, 0.0, time, Duration::ZERO)?;
        self.sheets().into_iter().try_for_each(|v| fade(v, None, 0.0, time, Duration::ZERO))
    }
    fn remove(&self, glass: &Glass) {
        if let Some(p) = &self.pane {
            let _ = glass.content.Children().and_then(|c| c.Remove(p));
            return;
        }
        let _ = glass.content.Children().and_then(|c| c.Remove(&self.root));
        let _ = glass.above.Children().and_then(|c| c.Remove(&self.above));
        let _ = glass.content.Children().and_then(|c| c.Remove(&self.head));
    }
    fn surge(&self, open: bool, on: Option<Spring>) -> Result<()> {
        self.sprites.values().filter(|l| l.sprite.heads()).filter_map(|l| l.sea.as_ref()).try_for_each(|s| s.unfold(open, on))
    }
    /// What is on the glass opens up together with it.
    fn open_up(&self, cx: &Cx, glass: &Glass, still: bool) -> Result<()> {
        let (out, into) = (cx.motion.content_out(), cx.motion.content_in());
        if into.is_zero() {
            return Ok(());
        }
        let (ax, ay) = glass.anchor();
        for v in self.sheets() {
            if still {
                // The same cards under another light: one turns into the other.
                fade(v, Some(0.0), 1.0, into, Duration::ZERO)?;
                continue;
            }
            fade(v, Some(0.0), 1.0, into, out.mul_f32(0.5))?;
            v.SetCenterPoint(Vector3 { X: self.size.w * ax, Y: self.size.h * ay, Z: 0.0 })?;
            zoom(v, Some(0.95), 1.0, into * 3)?;
        }
        Ok(())
    }
    fn tick(&mut self, now: Instant) -> Option<Instant> {
        // Touching the compositor without need would wake this thread again, forever.
        self.gone.retain(|(host, v, t)| {
            if now >= *t {
                let _ = host.Children().and_then(|c| c.Remove(v));
            }
            now < *t
        });
        self.gone.iter().map(|g| g.2).min()
    }
}

pub struct Surface {
    pub what: What,
    key: views::Key,
    /// The list under the chrome changed since anyone asked: places have new numbers.
    pub swapped: bool,
    pub glass: Glass,
    pub page: Page,
    old: Vec<(Page, Instant)>,
    /// Where it is or is heading, in units of the interface.
    pub rect: Rect,
}

impl Surface {
    /// `anchor`: the point that stays while the glass grows.
    pub fn new(cx: &Cx, style: &GlassStyle, overlay: (f32, f32), what: &What, r: Rect, anchor: (f32, f32)) -> Result<Surface> {
        let glass = Glass::new(cx.gfx, overlay)?;
        if matches!(what, What::Menu(_)) {
            glass.over()?;
        }
        glass.style(style, &cx.st.pal)?;
        glass.set_anchor(anchor.0, anchor.1)?;
        let mut s = Surface { what: what.clone(), key: views::key(cx.st, what), swapped: false, page: Page::new(cx, &glass, what)?, glass, old: vec![], rect: r };
        s.glass.move_to(s.shape(cx, r), None)?;
        s.page.paint(cx, &s.glass, what, r, false)?;
        Ok(s)
    }
    fn shape(&self, cx: &Cx, r: Rect) -> Shape {
        Shape { rect: px(r, cx.scale), radius: views::radius(&self.what) * cx.scale }
    }
    /// Show `what` at `r`. Paints only when `dirty` touches what is shown.
    pub fn update(&mut self, cx: &Cx, what: &What, r: Rect, dirty: u32, spring: Option<Spring>) -> Result<()> {
        let key = views::key(cx.st, what);
        let mut change = views::change(&self.key, &key);
        let other = self.what != *what;
        if change == views::Change::InPlace && other && !views::flows(&self.what, what) {
            change = views::Change::Page;
        }
        let turn = views::unfolds(&self.what, what);
        let still = matches!((&self.what, what), (What::Quick(_), What::Quick(_)));
        self.what = what.clone();
        let sized = (px(r, cx.scale).w, px(r, cx.scale).h) != (self.page.size.w, self.page.size.h);
        if change == views::Change::Content {
            // The chrome is painted again where it stands; only the list cross-fades.
            self.key = key;
            self.swapped = true;
            self.page.paint(cx, &self.glass, what, r, true)?;
        } else if let (views::Change::Page, Some(open)) = (change, turn) {
            // A card of the left panel opens or closes. Whichever page is still on its way out turns around.
            let time = cx.motion.content_in().mul_f32(1.6);
            let back = self.old.iter().position(|o| o.0.shell == key.shell).map(|i| self.old.remove(i).0);
            let fresh = back.is_none();
            let mut next = match back {
                Some(p) => p,
                None => Page::new(cx, &self.glass, what)?,
            };
            self.key = key;
            next.paint(cx, &self.glass, what, r, false)?;
            next.hover(cx, None)?;
            next.focus(cx, what, None)?;
            let was = std::mem::replace(&mut self.page, next);
            let seen = if open {
                self.page.unfold(cx, &was, true, fresh)?;
                was.leave(time)?;
                time
            } else {
                if let (true, Some(v)) = (fresh, &self.page.pane) {
                    // It has been under the card all along.
                    let kids = self.glass.content.Children()?;
                    kids.Remove(v)?;
                    kids.InsertAtBottom(v)?;
                }
                for v in self.page.sheets() {
                    fade(v, fresh.then_some(0.0), 1.0, time, Duration::ZERO)?;
                }
                was.unfold(cx, &self.page, false, false)?
            };
            self.old.push((was, Instant::now() + seen));
        } else if change == views::Change::Page {
            self.key = key;
            // A card that is still going back does not wait for its end.
            let soon = cx.motion.content_out();
            for (p, t) in self.old.iter_mut().filter(|o| o.0.fold.is_some()) {
                p.leave(soon)?;
                *t = (*t).min(Instant::now() + soon);
            }
            let ring = self.page.ring.as_ref().and_then(|f| f.at());
            let mut next = Page::new(cx, &self.glass, what)?;
            // The selection frame crosses over from the old page.
            if let Some(at) = ring {
                let f = Frame::new(cx.gfx, (px(r, cx.scale).w, px(r, cx.scale).h), (2.0 * cx.scale).round(), cx.st.pal.accent)?;
                f.go(at, 12.0 * cx.scale, None, Duration::ZERO)?;
                next.root.Children()?.InsertAtTop(&f.visual)?;
                next.size = px(r, cx.scale);
                next.pin(&self.glass, next.size.w, next.size.h)?;
                next.ring = Some(f);
            }
            next.paint(cx, &self.glass, what, r, false)?;
            let out = cx.motion.content_out();
            next.open_up(cx, &self.glass, still)?;
            next.same_sea(cx, &self.page)?;
            let was = std::mem::replace(&mut self.page, next);
            if still {
                let into = cx.motion.content_in();
                was.sheets().into_iter().try_for_each(|v| fade(v, None, 0.0, into, into / 2))?;
                self.old.push((was, Instant::now() + into * 3 / 2));
            } else {
                was.leave(out)?;
                self.old.push((was, Instant::now() + out));
            }
        } else if sized || other || dirty & views::topics(what) != 0 {
            let only = !sized && !other && dirty & views::topics(what) == views::topic::TIDE;
            if !(only && self.page.patch(cx, what, r)?) {
                self.page.paint(cx, &self.glass, what, r, false)?;
            }
        }
        self.rect = r;
        self.glass.move_to(self.shape(cx, r), spring)
    }
    /// Grow out of another piece of glass, which stays where it is.
    pub fn grow(&self, cx: &Cx, from: Shape) -> Result<()> {
        self.glass.move_to(from, None)?;
        self.glass.show()?;
        fade(&self.glass.root, Some(0.0), 1.0, cx.motion.content_out(), Duration::ZERO)?;
        self.page.open_up(cx, &self.glass, false)?;
        self.page.surge(true, cx.motion.panel())?;
        self.glass.move_to(self.shape(cx, self.rect), cx.motion.panel())
    }
    /// Go back into it.
    pub fn shrink(&self, cx: &Cx, into: Shape) -> Result<()> {
        let out = cx.motion.content_out();
        for v in self.page.sheets() {
            fade(v, None, 0.0, out, Duration::ZERO)?;
        }
        self.page.surge(false, cx.motion.retreat())?;
        self.glass.move_to(into, cx.motion.retreat())?;
        self.glass.melt(out, cx.motion.popover())
    }
    /// Colours or sizes changed: start over, without a transition.
    pub fn redo(&mut self, cx: &Cx, style: &GlassStyle) -> Result<()> {
        self.glass.style(style, &cx.st.pal)?;
        for (p, _) in self.old.drain(..) {
            p.remove(&self.glass);
        }
        let mut next = Page::new(cx, &self.glass, &self.what)?;
        next.paint(cx, &self.glass, &self.what, self.rect, false)?;
        if let (Some(b), Some(old)) = (&mut next.body, &self.page.body) {
            b.resume(cx, &self.what, old.scroll)?;
        }
        if let (Some(b), Some(old)) = (&mut next.grid, &self.page.grid) {
            b.resume(cx, &self.what, old.scroll)?;
        }
        std::mem::replace(&mut self.page, next).remove(&self.glass);
        Ok(())
    }
    /// A point of the overlay as a point of the page, if it is on this glass.
    pub fn local(&self, x: f32, y: f32) -> Option<(f32, f32)> {
        self.rect.contains(x, y).then_some((x - self.rect.x, y - self.rect.y))
    }
    pub fn tick(&mut self, now: Instant) -> Option<Instant> {
        let glass = &self.glass;
        self.old.retain(|(p, t)| {
            if now >= *t {
                p.remove(glass);
            }
            now < *t
        });
        let a = self.glass.tick(now).ok().flatten();
        let b = self.page.tick(now);
        self.old.iter().map(|o| o.1).chain(a).chain(b).min()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn strips_meet_without_sharing_a_pixel() {
        for screen in [1.0, 1.25, 1.5, 1.75, 2.0, 2.25, 3.0] {
            for size in [0.88, 1.0, 1.14, 1.3] {
                let k: f32 = screen * size;
                for i in 0..20 {
                    let (y, h) = strip(i, 1e5, k);
                    let next = strip(i + 1, 1e5, k).0;
                    assert_eq!((y * k).round() + (h * k).ceil(), (next * k).round(), "strip {i} at {k}");
                    assert!(((y * k) - (y * k).round()).abs() < 0.01);
                }
            }
        }
    }
    #[test]
    fn what_is_being_written_stays_at_its_end() {
        assert_eq!(follows((true, 24.0, 24.0), (true, 48.0), 132.0), (24.0, 48.0), "a line more");
        assert_eq!(follows((true, 0.0, 24.0), (true, 48.0), 132.0), (0.0, 0.0), "somebody reads further up");
        assert_eq!(follows((true, 900.0, 900.0), (false, 700.0), 222.0), (111.0, 0.0), "done: from its beginning");
        assert_eq!(follows((false, 80.0, 90.0), (false, 40.0), 132.0), (80.0, 40.0), "a list that got shorter");
    }
}
