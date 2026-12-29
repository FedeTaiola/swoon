//! «Prossimi» or «Parole» on the opened music card. The card is dark under it, so all is written in white.
use crate::state::{Act, State};
use crate::ui::Ui;
use crate::views::trova::due;
use smooth_core::color::rgb;
use smooth_core::{rect, Rect};

pub const TABS: f32 = 34.0;
const LINE: f32 = 30.0;

pub fn tabs(ui: &mut Ui, r: Rect) {
    let on = ui.st.words.tab;
    let halves = rect(r.x + 10.0, r.y, r.w - 20.0, 28.0).columns(2, 6.0);
    key(ui, halves[0], due("Prossimi", "Up next"), !on, Act::Words(false));
    key(ui, halves[1], due("Parole", "Lyrics"), on, Act::Words(true));
}
/// A button for the dark of the cover, in either theme.
fn key(ui: &mut Ui, r: Rect, label: &str, on: bool, act: Act) {
    let white = rgb(0xffffff);
    ui.p.fill(r, 8.0, if on { white.alpha(0.92) } else { white.alpha(0.16) });
    ui.center(label, r, 12.0, 400, if on { rgb(0x0f1b2a) } else { white });
    ui.spot(r, label, 8.0, act);
}

fn note(st: &State) -> Option<&'static str> {
    let w = &st.words;
    match &w.lines {
        _ if st.track.is_none() => Some(due("Nessun brano in ascolto", "Nothing is playing")),
        _ if w.failed => Some(due("lrclib.net non risponde", "lrclib.net does not answer")),
        None => Some(due("Cerco le parole…", "Looking for the words…")),
        Some(l) if l.is_empty() => Some(due("Per questo brano non ci sono parole a tempo", "No timed words for this song")),
        _ => None,
    }
}

pub fn draw(ui: &mut Ui, mut a: Rect) {
    let st = ui.st;
    let white = rgb(0xffffff);
    if !st.cfg.general.lyrics {
        let mid = rect(a.x + 16.0, a.cy() - 70.0, a.w - 32.0, 140.0);
        let said = due("Per cercarle, titolo e artista del brano vengono mandati a lrclib.net.", "To find them, the title and artist of the song are sent to lrclib.net.");
        ui.para(said, rect(mid.x, mid.y, mid.w, 60.0), 12.0, white);
        key(ui, rect(mid.cx() - 90.0, mid.y + 72.0, 180.0, 34.0), due("Accendi le parole", "Turn lyrics on"), false, Act::Lyrics(true));
        return;
    }
    let off = a.cut_bottom(28.0);
    key(ui, rect(off.cx() - 70.0, off.y, 140.0, 24.0), due("Spegni le parole", "Turn lyrics off"), false, Act::Lyrics(false));
    if let Some(said) = note(st) {
        ui.center(said, a.inset(12.0, 0.0), 12.0, 400, white.alpha(0.82));
        return;
    }
    let lines = st.words.lines.as_deref().unwrap_or_default();
    let now = st.track.as_ref().map_or(0.0, |t| t.now());
    let sung = smooth_core::lyrics::line_at(lines, now);
    ui.p.clip(a);
    // The sung one a little above the middle; the others move past it.
    let middle = a.y + a.h * 0.4;
    for (i, l) in lines.iter().enumerate() {
        let y = middle + (i as f32 - st.words.at) * LINE;
        if y + LINE <= a.y || y >= a.bottom() {
            continue;
        }
        let r = rect(a.x + 14.0, y, a.w - 28.0, LINE);
        let text = if l.text.is_empty() { "♪" } else { &l.text };
        let here = sung == Some(i);
        ui.text(text, r, if here { 15.0 } else { 13.0 }, 400, if here { white } else { white.alpha(0.55) });
        // Only those that are whole can be clicked.
        if y >= a.y && y + LINE <= a.bottom() && st.track.as_ref().is_some_and(|t| t.can_seek) {
            ui.spot(r, text, 8.0, Act::SeekTo((l.at * 1000.0) as u32));
        }
    }
    ui.p.unclip();
}
