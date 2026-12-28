//! What Trova's own panels are made of: glass 28, cards 16, controls 11, small things 9 round, 8 apart.
use crate::state::*;
use crate::ui::*;
pub use smooth_core::color::{rgb, Color};
pub use smooth_core::tavolozza::*;
use smooth_core::{rect, Rect};

/// How wide the two columns are.
pub const W: f32 = 386.0;
pub const PAD: f32 = 14.0;
pub const AIR: f32 = 8.0;
pub const CARD: f32 = 16.0;
pub const WHITE: Color = Color::WHITE;

/// A column as high as the screen, up to the height where its cards have the shape they were drawn with.
pub fn column(ctx: Ctx) -> (f32, f32) {
    (W, (ctx.h - 24.0).min(TALLEST))
}
const TALLEST: f32 = 766.0;

/// Texts that only Trova has, in Italian and for everybody else in English.
/// shortcut: two languages, add them to `core/src/lang` when somebody needs a third.
pub fn due(it: &'static str, en: &'static str) -> &'static str {
    if smooth_core::i18n::language_code() == "it" {
        it
    } else {
        en
    }
}

/// Days and months of holidays and Sundays.
pub fn feast(c: &smooth_core::color::Palette) -> Color {
    if c.dark { ALBICOCCA } else { RUGGINE }
}

pub fn card(ui: &Ui, r: Rect) {
    ui.p.fill(r, CARD, ui.c.card);
    ui.p.stroke(r.inset(0.5, 0.5), CARD - 0.5, 1.0, ui.c.line);
}
/// The little box with the arrow that opens a card. `over`: it lies on a picture.
pub fn chevron(ui: &Ui, r: Rect, open: bool, over: bool) {
    let (bg, fg) = if over { (Color::BLACK.alpha(0.3), WHITE) } else { (ui.c.track, ui.c.text) };
    ui.p.fill(r, 9.0, bg);
    ui.p.icon(if open { g::UP } else { g::DOWN }, r, 10.0, fg);
}
/// The first line of a card: sign, name, a value at the right and the arrow. All of it opens.
pub fn head(ui: &mut Ui, r: Rect, glyph: char, name: &str, value: &str, open: bool, act: Act) {
    let c = ui.c;
    let mut a = r;
    a.cut_left(12.0);
    ui.p.icon(glyph, a.cut_left(22.0), 16.0, c.text);
    a.cut_left(9.0);
    let arrow = a.cut_right(36.0);
    chevron(ui, rect(arrow.x, r.cy() - 14.0, 28.0, 28.0), open, false);
    if !value.is_empty() {
        let w = ui.p.measure(value, 11.0, 400) + 2.0;
        a.cut_right(8.0);
        ui.right(value, a.cut_right(w), 11.0, 400, c.dim);
    }
    a.cut_right(8.0);
    ui.text(name, a, 12.0, 400, c.text);
    ui.spot(r, name, CARD, act).detail = value.into();
}
/// A choice: white when it is the one.
pub fn pill(ui: &mut Ui, r: Rect, label: &str, on: bool, act: Act) {
    let c = ui.c;
    let q = (r.h * 0.3).round();
    let (bg, fg) = match (on, c.dark) {
        (true, true) => (WHITE, INCHIOSTRO),
        (true, false) => (c.accent, c.on_accent),
        _ => (c.track, c.text),
    };
    ui.p.fill(r, q, bg);
    ui.center(label, r.inset(6.0, 0.0), if r.h < 27.0 { 11.0 } else { 12.0 }, 400, fg);
    let s = ui.spot(r, label, q, act);
    if on {
        s.role = Role::Radio(true);
    }
}
/// A slider: a groove with a white knob in a blue ring. 27 high, or the pointer takes it for a thin one.
pub fn knob(ui: &mut Ui, r: Rect, value: f32, label: &str, slide: Slide) {
    let c = ui.c;
    let v = value.clamp(0.0, 1.0);
    let q = r.h / 2.0;
    ui.p.fill(r, q, c.track);
    let x = r.x + q + (r.w - r.h) * v;
    ui.p.fill_gradient(rect(r.x, r.y, x + q - r.x, r.h), q, &[(0.0, c.fire.0), (1.0, c.fire.1)], true);
    ui.p.circle(x, r.cy(), q - 3.5, WHITE);
    let s = ui.spot(r, label, q, Act::Slide(slide));
    s.role = Role::Slider;
    s.glow = None;
    s.value = v;
}
pub fn minutes(s: f64) -> String {
    format!("{}:{:02}", s as i64 / 60, s as i64 % 60)
}
