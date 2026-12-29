//! The left panel: how the computer is right now. One column of five cards, each in one of three
//! sizes. An opened card fills the frame, which stays as it is; only the page of the sizes changes it.
//! The arrangement is Trova's, what moves it is smooth's.
use super::bar::{net_glyph, volume_glyph};
use super::trova::*;
use crate::state::*;
use crate::ui::*;
use smooth_core::config::{Bar, Card, Span};
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};
use smooth_platform::media::Cmd;
use smooth_platform::power::{Battery, Mode};
use smooth_platform::switches::Switch;
use std::rc::Rc;

/// How high the cards are when small, medium and large, from top to bottom.
const HEIGHTS: [[f32; 3]; 5] = [[64.0, 132.0, 300.0], [52.0, 76.0, 146.0], [92.0, 128.0, 194.0], [46.0, 92.0, 158.0], [46.0, 84.0, 140.0]];
/// The first line of a card, and a row of a list inside one that is not opened.
const HEAD: f32 = 46.0;
const LINE: f32 = 28.0;

pub fn height(card: Card, span: Span) -> f32 {
    HEIGHTS[card as usize][span as usize]
}
/// The size a card takes when its edge is dragged to this height.
pub fn nearest(card: Card, h: f32) -> Span {
    let far = |s: &Span| (height(card, *s) - h).abs();
    Span::ALL.iter().copied().min_by(|a, b| far(a).total_cmp(&far(b))).unwrap_or(Span::Medium)
}
/// The sizes as a slider has them: nothing, half, all.
pub fn span_at(v: f32) -> Span {
    Span::ALL[(v * 2.0).round() as usize]
}

/// The sizes the cards get in this height. When not all fit, large ones give way first, then medium
/// ones, and of these the one that was not touched for longest. The `held` one is as high as the
/// finger wants it.
fn spans(bar: &Bar, room: f32, held: Option<(Card, f32)>) -> [Span; 5] {
    let mut s = [Span::Medium; 5];
    Card::ALL.iter().for_each(|c| s[*c as usize] = bar.span(*c));
    let high = |c: &Card, s: &[Span; 5]| held.filter(|h| h.0 == *c).map_or(height(*c, s[*c as usize]), |h| h.1);
    let touched = |c: &Card| bar.cards.iter().any(|t| t.0 == *c);
    let order: Vec<Card> = Card::ALL.iter().rev().copied().filter(|c| !touched(c)).chain(bar.cards.iter().map(|c| c.0)).collect();
    while Card::ALL.iter().map(|c| high(c, &s)).sum::<f32>() > room {
        let (last, others) = order.split_last().unwrap();
        let of = |span| others.iter().find(|c| s[**c as usize] == span);
        let c = *of(Span::Large).or_else(|| of(Span::Medium)).unwrap_or(last);
        s[c as usize] = match s[c as usize] {
            Span::Large => Span::Medium,
            Span::Medium => Span::Small,
            Span::Small => break,
        };
    }
    s
}

/// The icons that stand for programs in the background, those that may be closed first.
fn tray(st: &State) -> Vec<usize> {
    let mut v: Vec<usize> = st.tray.iter().enumerate().filter(|(_, i)| i.available()).map(|(i, _)| i).filter(|i| st.behind(*i).is_none_or(|b| !b.part_of_windows)).collect();
    v.sort_by_key(|i| st.behind(*i).map(|b| (b.needed, std::cmp::Reverse(b.memory))));
    // One program may have several icons; the list names it once.
    let mut seen = std::collections::HashSet::new();
    v.retain(|i| st.behind(*i).is_none_or(|b| seen.insert(b.exe.clone())));
    v
}

fn tray_label(st: &State, i: usize) -> String {
    let tip = &st.tray[i].tip;
    if tip.is_empty() {
        tr("App in the background").to_string()
    } else {
        tip.replace(['\r', '\n'], " ")
    }
}

pub(super) fn toggle_pin(key: String) -> Act {
    Act::Set(Rc::new(move |cfg| cfg.bar.toggle_tray_pin(&key)))
}

pub(super) fn tray_icon(ui: &mut Ui, i: usize, q: Rect) {
    let tip = tray_label(ui.st, i);
    let s = ui.spot(q, &tip, 11.0, Act::Tray(i));
    s.alt = Act::TrayMenu(i);
    s.tip = Some(tip);
    ui.picture(&IconRef::File(format!("tray:{i}")), q.center(16.0, 16.0));
}
fn brightness(st: &State, ctx: Ctx) -> Option<&smooth_platform::power::Screen> {
    st.screens.iter().find(|s| s.monitor == ctx.monitor)
}

#[test]
fn brightness_never_controls_a_different_screen() {
    let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
    let mut st = State::new(Default::default(), look);
    let ctx = Ctx { apps: 10, monitor: 1, w: 1920.0, h: 1080.0 };
    st.screens.push(smooth_platform::power::Screen { monitor: 2, level: 0.5 });
    assert!(brightness(&st, ctx).is_none());
    st.screens.push(smooth_platform::power::Screen { monitor: 1, level: 0.3 });
    assert_eq!(brightness(&st, ctx).unwrap().level, 0.3);
}

/// The heights of the cards in this column, and that of one that is held no further than there is room.
pub fn heights(bar: &Bar, ctx: Ctx, held: Option<(Card, f32)>) -> [f32; 5] {
    let room = column(ctx).1 - REST;
    let held = held.map(|(c, h)| {
        let others: f32 = Card::ALL.iter().filter(|o| **o != c).map(|o| height(*o, Span::Small)).sum();
        (c, h.min(height(c, Span::Large)).min(room - others).max(height(c, Span::Small)))
    });
    let s = spans(bar, room, held);
    let mut h = [0.0; 5];
    Card::ALL.iter().for_each(|c| h[*c as usize] = held.filter(|h| h.0 == *c).map_or(height(*c, s[*c as usize]), |h| h.1));
    h
}
/// As they are now, on their way from one size to another too.
fn now(st: &State, ctx: Ctx) -> [f32; 5] {
    st.deck.unwrap_or_else(|| heights(&st.cfg.bar, ctx, None))
}
fn cards(h: [f32; 5], mut a: Rect) -> [Rect; 5] {
    h.map(|h| {
        let r = a.cut_top(h);
        a.cut_top(AIR);
        r
    })
}
/// The line under the cards, where their sizes are changed.
const FOOT: f32 = 26.0;
/// What lies between and around the cards.
const REST: f32 = PAD * 2.0 + AIR * 4.0 + FOOT;

/// Whether this page is one card that fills the frame.
pub fn fills(q: Quick) -> bool {
    !matches!(q, Quick::Main | Quick::Sizes)
}
/// Where a click on a card leads: open it, or close it again.
fn go(q: Quick, card: Quick) -> Act {
    Act::Open(What::Quick(if q == card { Quick::Main } else { card }))
}

/// The frame is as high as the cards are when closed, whatever is open.
pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    (column(ctx).0, now(st, ctx).iter().sum::<f32>() + REST)
}

pub fn draw(ui: &mut Ui, q: Quick) {
    let a = ui.p.area();
    let h = now(ui.st, ui.ctx);
    let r = cards(h, a.inset(PAD, PAD));
    if q == Quick::Sizes {
        return sizes(ui, r, h);
    }
    let s: Vec<Span> = Card::ALL.iter().map(|c| nearest(*c, h[*c as usize])).collect();
    if q == Quick::Main {
        for c in Card::ALL {
            ground(ui, r[*c as usize], *c);
        }
        music(ui, r[0], q, s[0]);
        connections(ui, r[1], q, s[1]);
        levels(ui, r[2], q, s[2]);
        computer(ui, r[3], q, s[3]);
        background(ui, r[4], q, s[4]);
        return foot(ui, due("Misure", "Sizes"), Some('\u{E9E9}'), Quick::Sizes);
    }
    let full = a.inset(PAD, PAD);
    // Where its first line stands when it is closed and when it is open: the card grows from there.
    let half = r[1].columns(2, AIR);
    let small = |c: Card| s[c as usize] == Span::Small;
    let mid = |c: Card| height(c, if small(c) { Span::Small } else { Span::Medium }) / 2.0;
    let (from, was, is) = match q {
        Quick::Music => (r[0], if small(Card::Music) { 32.0 } else { 23.0 }, 23.0),
        Quick::Wifi | Quick::Bluetooth => (half[(q == Quick::Bluetooth) as usize], mid(Card::Links), height(Card::Links, Span::Medium) / 2.0),
        Quick::Screen => (r[2], light(s[2]) + 13.0, 27.0),
        Quick::Power => (r[3], mid(Card::Computer), height(Card::Computer, Span::Medium) / 2.0),
        Quick::Tray => (r[4], HEAD / 2.0, HEAD / 2.0),
        _ => (r[2], 27.0, 27.0),
    };
    // The cover glides by itself, the rest of the music keeps its place.
    let shift = if q == Quick::Music { 0.0 } else { was - is };
    ui.out.hinge = Some(Hinge { from, to: full, shift, arrow: (arrow(from, from.y + was), arrow(full, full.y + is)), over: q == Quick::Music });
    if q == Quick::Music {
        ground(ui, full, Card::Music);
    }
    let close = ui.spot(full, due("Chiudi la card", "Close the card"), CARD, Act::Open(What::Quick(Quick::Main)));
    close.glow = None;
    match q {
        Quick::Music => music(ui, full, q, Span::Medium),
        Quick::Wifi | Quick::Bluetooth => connections(ui, full, q, Span::Medium),
        Quick::Power => computer(ui, full, q, Span::Medium),
        Quick::Tray => background(ui, full, q, Span::Small),
        _ => levels(ui, full, q, Span::Small),
    }
}
/// What an opened card shows under its first lines. It comes when the card has made room for it.
pub fn more(ui: &mut Ui, q: Quick) {
    let r = ui.p.area().inset(PAD, PAD);
    let under = |y: f32, side: f32| rect(r.x + side, r.y + y, r.w - side * 2.0, r.h - y - 8.0);
    match q {
        Quick::Music => {
            let list = under(height(Card::Music, Span::Medium), 6.0);
            ui.out.body = Some((list, songs(ui.st).iter().map(Song::height).sum::<f32>().max(1.0)));
        }
        Quick::Wifi => wifi_list(ui, under(80.0, 8.0)),
        Quick::Bluetooth => blue_list(ui, under(80.0, 8.0)),
        Quick::Sound => {
            let mut a = under(50.0, 16.0);
            a.cut_left(INDENT - 16.0);
            outputs(ui, &mut a, true);
            a.cut_top(10.0);
            let c = ui.c;
            ui.text(due("Volume di ogni app", "Volume of each app"), rect(r.x + 16.0, a.y, a.w, 24.0), 11.0, 400, c.dim);
            a.cut_top(24.0);
            ui.out.body = Some((rect(r.x + 10.0, a.y, r.w - 24.0, a.h), ui.st.sound.sessions.len().max(1) as f32 * APP));
        }
        Quick::Screen => commands(ui, under(56.0, 14.0)),
        Quick::Power => memory(ui, under(height(Card::Computer, Span::Medium), 16.0)),
        Quick::Tray => {
            let a = under(HEAD, 6.0);
            let n = tray(ui.st).len();
            if n == 0 {
                let c = ui.c;
                ui.center(due("Nessuna app in background", "No apps in the background"), a, 12.0, 400, c.dim);
            } else {
                ui.out.body = Some((a, n as f32 * ROW));
            }
        }
        _ => {}
    }
}
/// The small button at the lower right.
fn foot(ui: &mut Ui, label: &str, glyph: Option<char>, to: Quick) {
    let a = ui.p.area();
    let c = ui.c;
    let w = ui.p.measure(label, 11.0, 400) + 20.0 + if glyph.is_some() { 19.0 } else { 0.0 };
    let r = rect(a.right() - PAD - w, a.bottom() - 33.0, w, 24.0);
    let mut t = r.inset(10.0, 0.0);
    match glyph {
        Some(g) => {
            ui.p.fill(r, 9.0, c.track);
            ui.p.icon(g, t.cut_left(13.0), 12.0, c.text);
            t.cut_left(6.0);
        }
        None => ui.p.fill_slant(r, 9.0, c.fire.0, c.fire.1),
    }
    ui.text(label, rect(t.x, t.y, t.w + 2.0, t.h), 11.0, 400, if glyph.is_some() { c.text } else { c.on_fire });
    ui.spot(r, label, 9.0, Act::Open(What::Quick(to)));
}
/// The ground of a closed card. That of an opened one grows with it, see `Hinge`.
fn ground(ui: &mut Ui, r: Rect, card: Card) {
    match card {
        Card::Links => r.columns(2, AIR).into_iter().for_each(|r| super::trova::card(ui, r)),
        Card::Music => {
            match &ui.st.soft {
                Some(b) => ui.p.image(b, r, CARD, 1.0),
                None => ui.p.fill_gradient(r, CARD, &[(0.0, rgb(0x0f5fb8)), (0.5, rgb(0x0b1f42)), (1.0, rgb(0x070d1c))], false),
            }
            ui.p.fill_gradient(r, CARD, &[(0.0, Color::BLACK.alpha(0.06)), (0.2, Color::BLACK.alpha(0.08)), (0.8, Color::BLACK.alpha(0.5)), (1.0, Color::BLACK.alpha(0.55))], false);
            ui.p.stroke(r.inset(0.5, 0.5), CARD, 1.0, WHITE.alpha(0.14));
        }
        _ => super::trova::card(ui, r),
    }
}

/// The page where the cards get their sizes. A card follows the finger; between two sizes what it
/// shows in one turns into what it shows in the other.
fn sizes(ui: &mut Ui, r: [Rect; 5], h: [f32; 5]) {
    for card in Card::ALL {
        let (card, r, h) = (*card, r[*card as usize], h[*card as usize]);
        ground(ui, r, card);
        let [s, m, l] = HEIGHTS[card as usize];
        let (low, t) = if h <= m { (0, (h - s) / (m - s)) } else { (1, (h - m) / (l - m)) };
        let t = ((t - 0.25) * 2.0).clamp(0.0, 1.0);
        let t = t * t * (3.0 - 2.0 * t);
        let mut out = std::mem::take(&mut ui.out);
        ui.p.clip(r);
        for (span, seen) in [(Span::ALL[low], 1.0 - t), (Span::ALL[low + 1], t)] {
            if seen < 0.01 {
                continue;
            }
            ui.p.veil(seen);
            let r = rect(r.x, r.y, r.w, height(card, span));
            match card {
                Card::Music => music(ui, r, Quick::Main, span),
                Card::Links => connections(ui, r, Quick::Main, span),
                Card::Levels => levels(ui, r, Quick::Main, span),
                Card::Computer => computer(ui, r, Quick::Main, span),
                Card::Tray => background(ui, r, Quick::Main, span),
            }
            // Nothing of it moves by itself here, so the pictures are painted with the rest.
            for s in std::mem::take(&mut ui.out).sprites {
                draw_sprite(ui.p, &ui.c, &s.draw, s.r);
            }
            ui.p.unveil();
        }
        ui.p.unclip();
        std::mem::swap(&mut ui.out, &mut out);
        let c = ui.c;
        let tiles = if card == Card::Links { r.columns(2, AIR) } else { vec![r] };
        for t in &tiles {
            ui.p.fill(*t, CARD, c.solid.alpha(0.72));
            ui.p.fill(rect(t.cx() - 18.0, t.y + 5.0, 36.0, 4.0), 2.0, c.accent);
        }
        let name = match card {
            Card::Music => due("Misura di Musica", "Size of Music"),
            Card::Links => due("Misura di Wi-Fi e Bluetooth", "Size of Wi-Fi and Bluetooth"),
            Card::Levels => due("Misura di Volume e luce", "Size of Volume and brightness"),
            Card::Computer => due("Misura di Batteria e PC", "Size of Battery and PC"),
            Card::Tray => due("Misura di App in background", "Size of Apps in the background"),
        };
        let is = nearest(card, h);
        // The whole card can be taken; the panel stands on the bar and grows away from it.
        let s = ui.spot(r, name, 0.0, Act::Slide(Slide::Card(card)));
        s.role = Role::Slider;
        s.glow = None;
        s.value = is as usize as f32 / 2.0;
        let g = tiles[0];
        let g = rect(g.cx() - 50.0, g.cy() - 11.0, 100.0, 28.0);
        ui.p.fill(g, 9.0, c.well);
        let short = [due("P", "S"), "M", due("G", "L")];
        let long = [due("piccola", "small"), due("media", "medium"), due("grande", "large")];
        for (i, b) in g.inset(2.0, 2.0).columns(3, 0.0).into_iter().enumerate() {
            let on = i == is as usize;
            let (bg, fg) = if c.dark { (WHITE, INCHIOSTRO) } else { (c.accent, c.on_accent) };
            if on {
                ui.p.fill(b, 7.0, bg);
            }
            ui.center(short[i], b, 11.0, 400, if on { fg } else { c.text });
            ui.spot(b, &format!("{name}: {}", long[i]), 7.0, Act::Size(card, Span::ALL[i])).role = Role::Radio(on);
        }
    }
    foot(ui, due("Fatto", "Done"), None, Quick::Main);
}
/// The columns every card keeps to: a sign at the left, the arrow at the right.
fn sign(r: Rect, y: f32) -> Rect {
    rect(r.x + 5.0, y - 18.0, 36.0, 36.0)
}
fn arrow(r: Rect, y: f32) -> Rect {
    rect(r.right() - 36.0, y - 14.0, 28.0, 28.0)
}
/// Where what stands beside the sign begins.
const INDENT: f32 = 43.0;

fn music(ui: &mut Ui, r: Rect, q: Quick, span: Span) {
    let st = ui.st;
    let (title, artist, playing) = match &st.track {
        Some(t) => (t.title.as_str(), t.artist.as_str(), t.playing),
        None => (due("Metti un po' di musica", "Put on some music"), "", false),
    };
    let play = if st.track.is_some() { Act::Media(Cmd::Toggle) } else { Act::Url("spotify:".into()) };
    let glyph = if playing { g::PAUSE } else { g::PLAY };
    let dim = WHITE.alpha(0.82);
    // Opened, the songs come under the part that is always there.
    let a = if q == Quick::Music { rect(r.x, r.y, r.w, height(Card::Music, Span::Medium)) } else { r };
    if q == Quick::Main {
        ui.spot(r, due("Musica: prossimi brani e già sentiti", "Music: what comes next and what was played"), CARD, go(q, Quick::Music));
    }
    if span == Span::Small {
        let cover = rect(a.x + 10.0, a.y + 10.0, 44.0, 44.0);
        this_cover(ui, cover);
        let open = arrow(a, a.cy());
        chevron(ui, open, false, true);
        // With nothing playing there is nothing to skip.
        let wide = if st.track.is_some() { 110.0 } else { 38.0 };
        let keys = rect(open.x - wide - 4.0, a.y, wide, a.h);
        song_keys(ui, keys, glyph, play, 34.0);
        let x = cover.right() + 11.0;
        let y = if artist.is_empty() { a.cy() - 10.0 } else { a.cy() - 18.0 };
        ui.text(title, rect(x, y, keys.x - x - 6.0, 20.0), 13.0, 400, WHITE);
        ui.text(artist, rect(x, y + 19.0, keys.x - x - 6.0, 16.0), 11.0, 400, dim);
        return;
    }
    let open = rect(a.right() - 36.0, a.y + 9.0, 28.0, 28.0);
    if q == Quick::Main {
        chevron(ui, open, false, true);
    }

    let big = span == Span::Large;
    let mut low = if big {
        covers(ui, rect(a.x, a.y + 6.0, a.w, a.h - 100.0));
        let mut low = rect(a.x + 16.0, a.bottom() - 89.0, a.w - 32.0, 81.0);
        let line = low.cut_top(25.0);
        let aw = ui.p.measure(artist, 12.0, 400).min(130.0);
        let tw = ui.p.measure(title, 15.0, 400).min(line.w - if aw > 0.0 { aw + 8.0 } else { 0.0 });
        let mut both = line.center(tw + if aw > 0.0 { aw + 8.0 } else { 0.0 } + 1.0, 25.0);
        ui.text(title, both.cut_left(tw + 1.0), 15.0, 400, WHITE);
        both.cut_left(7.0);
        ui.text(artist, rect(both.x, both.y + 2.0, both.w + 2.0, both.h), 12.0, 400, dim);
        low
    } else {
        let cover = rect(a.x + 14.0, a.y + 14.0, 104.0, 104.0);
        this_cover(ui, cover);
        let x = cover.right() + 14.0;
        let y = if artist.is_empty() { a.y + 20.0 } else { a.y + 12.0 };
        ui.text(title, rect(x, y, open.x - x - 4.0, 22.0), 15.0, 400, WHITE);
        ui.text(artist, rect(x, y + 21.0, open.x - x - 4.0, 16.0), 11.0, 400, dim);
        rect(x, a.y + 56.0, a.right() - 16.0 - x, 64.0)
    };

    let mut line = low.cut_top(14.0);
    if let Some(t) = st.track.as_ref().filter(|t| t.duration > 0.0) {
        let v = (t.now() / t.duration) as f32;
        ui.text(&minutes(t.now()), line.cut_left(32.0), 10.0, 400, WHITE.alpha(0.82));
        ui.right(&minutes(t.duration), line.cut_right(32.0), 10.0, 400, WHITE.alpha(0.82));
        let b = rect(line.x, line.cy() - 2.0, line.w, 4.0);
        ui.p.fill(b, 2.0, WHITE.alpha(0.25));
        ui.p.fill(rect(b.x, b.y, (b.w * v).max(4.0), 4.0), 2.0, WHITE);
        if t.can_seek {
            let s = ui.spot(line, due("A che punto è", "Position"), 0.0, Act::Slide(Slide::Seek));
            s.role = Role::Slider;
            s.glow = None;
            s.value = v;
        }
    }
    let keys = low;
    song_keys(ui, keys, glyph, play, 40.0);
    if playing {
        // On the wide card at the left as ever, on the other where the keys leave room.
        let x = if big { keys.x + 22.0 } else { keys.right() - 26.0 };
        ui.out.wave = Some((rect(x, keys.cy() - 10.0, 26.0, 20.0), ARANCIO));
    }
}
/// Back, play, forward, in the middle of `keys`.
fn song_keys(ui: &mut Ui, keys: Rect, glyph: char, play: Act, side: f32) {
    let st = ui.st;
    let k = keys.center(side, side);
    ui.p.circle(k.cx(), k.cy(), side / 2.0, WHITE);
    ui.p.icon(glyph, k, side * 0.375, INCHIOSTRO);
    ui.spot(k, due("Play o pausa", "Play or pause"), side / 2.0, play);
    let (can_prev, can_next) = st.track.as_ref().map_or((false, false), |t| (t.can_prev, t.can_next));
    if keys.w < side * 3.0 {
        return;
    }
    let far = side + 4.0;
    for (x, gl, l, cmd, can) in [(-far, '\u{E892}', due("Brano precedente", "Previous"), Cmd::Prev, can_prev), (far, '\u{E893}', due("Brano successivo", "Next"), Cmd::Next, can_next)] {
        let b = rect(k.cx() + x - side / 2.0, k.cy() - side / 2.0, side, side);
        ui.p.icon(gl, b, 15.0, WHITE.alpha(if can { 1.0 } else { 0.4 }));
        if can {
            ui.spot(b, l, 11.0, Act::Media(cmd));
        }
    }
}
/// The cover of what plays; it keeps its name, so it glides when the card changes.
fn this_cover(ui: &mut Ui, r: Rect) {
    let st = ui.st;
    let key = st.track.as_ref().map_or("song:none".into(), |t| format!("song:{}", t.title));
    ui.out.sprites.push(Sprite { key, r, draw: Drawn::Cover(st.cover.as_ref().map(|c| c.1.clone()), true), magnify: false, tilt: 0.0 });
}

/// The song before, this one and the next, turned a little to each other. Every cover keeps its
/// name, so it glides on when the song changes.
fn covers(ui: &mut Ui, a: Rect) {
    let st = ui.st;
    let side = (a.h - 26.0).min(120.0);
    let (now, dx) = (a.center(side, side), side * 0.9);
    let beside = |x: f32| now.offset(x, 0.0);
    let title = st.track.as_ref().map(|t| t.title.as_str());
    let last = st.heard.iter().chain(&st.played).find(|s| Some(s.title.as_str()) != title);
    let next = st.queue.first();
    let mut put = |key: String, cover: Option<Rc<smooth_compose::Bitmap>>, r: Rect, tilt: f32| {
        ui.out.sprites.push(Sprite { key, r, draw: Drawn::Cover(cover, tilt == 0.0), magnify: false, tilt });
    };
    match last {
        Some(s) => put(format!("song:{}", s.title), s.cover.clone(), beside(-dx), 1.0),
        None => put("song:before".into(), None, beside(-dx), 1.0),
    }
    match next.filter(|s| last.is_none_or(|l| l.title != s.title) && Some(s.title.as_str()) != title) {
        Some(s) => put(format!("song:{}", s.title), s.cover.clone(), beside(dx), -1.0),
        None => put("song:after".into(), None, beside(dx), -1.0),
    }
    put(title.map_or("song:none".into(), |t| format!("song:{t}")), st.cover.as_ref().map(|c| c.1.clone()), now, 0.0);
    if let Some(t) = &st.track {
        for (x, can, cmd, l) in [(-dx, t.can_prev, Cmd::Prev, due("Brano precedente", "Previous")), (dx, t.can_next, Cmd::Next, due("Brano successivo", "Next"))] {
            if can {
                ui.spot(beside(x), l, 14.0, Act::Media(cmd)).glow = None;
            }
        }
    }
}

enum Song<'a> {
    Head(&'static str),
    Note(&'static str),
    Link,
    One(&'a crate::state::Song, Option<usize>),
}
impl Song<'_> {
    fn height(&self) -> f32 {
        match self {
            Song::Head(_) => 28.0,
            Song::Note(_) => 28.0,
            Song::Link => 40.0,
            Song::One(..) => 46.0,
        }
    }
}
fn songs(st: &State) -> Vec<Song<'_>> {
    let mut v = vec![];
    if st.spotify.ready && !st.spotify.linked {
        v.push(Song::Link);
    } else if st.spotify.linked && st.track.as_ref().is_some_and(|t| !crate::spotify::plays(&t.app)) {
        v.push(Song::Note(due("I prossimi si vedono quando suona Spotify", "What comes next is shown while Spotify plays")));
    }
    if !st.queue.is_empty() {
        v.push(Song::Head(due("Dopo questa", "After this one")));
        v.extend(st.queue.iter().enumerate().map(|(i, s)| Song::One(s, Some(i + 1))));
    }
    let was = if st.played.len() > st.heard.len() { &st.played } else { &st.heard };
    if !was.is_empty() {
        v.push(Song::Head(due("Sentiti prima", "Played before")));
        v.extend(was.iter().map(|s| Song::One(s, None)));
    }
    if v.is_empty() {
        v.push(Song::Head(due("Qui compaiono i brani che senti", "The songs you hear appear here")));
    }
    v
}

fn connections(ui: &mut Ui, r: Rect, q: Quick, span: Span) {
    let st = ui.st;
    // Opened, one of the two has all the room.
    let tiles = if q == Quick::Main { r.columns(2, AIR) } else { vec![rect(r.x, r.y, r.w, height(Card::Links, Span::Medium)); 2] };
    let n = &st.net;
    let (wifi, name, sub) = match n.wifi {
        Some(false) => (false, due("Wi-Fi spento", "Wi-Fi off").to_string(), due("Spento", "Off")),
        _ if n.name.is_empty() => (n.wifi == Some(true), due("Nessuna rete", "No network").into(), due("Non connesso", "Not connected")),
        _ => (true, n.name.clone(), if n.online { due("Connesso", "Connected") } else { due("Senza internet", "No internet") }),
    };
    let glyph = if n.wifi == Some(false) { g::WIFI[0] } else { net_glyph(st) };
    if q != Quick::Bluetooth {
        tile(ui, tiles[0], glyph, &name, sub, wifi, Act::Wifi(n.wifi != Some(true)), go(q, Quick::Wifi), q == Quick::Wifi);
    }
    let here: Vec<_> = n.devices.iter().filter(|d| d.connected).collect();
    let blue = n.bluetooth == Some(true);
    let name = match (n.bluetooth, here.as_slice()) {
        (None, _) => due("Non c'è", "Not available").to_string(),
        (Some(false), _) => due("Bluetooth spento", "Bluetooth off").into(),
        (_, []) => "Bluetooth".into(),
        (_, [d]) => d.name.clone(),
        (_, [d, more @ ..]) => format!("{} +{}", d.name, more.len()),
    };
    let sub = if !blue { due("Spento", "Off") } else if here.is_empty() { due("Niente collegato", "Nothing connected") } else { due("Collegato", "Connected") };
    if q != Quick::Wifi {
        tile(ui, tiles[1], g::BLUETOOTH, &name, sub, blue, Act::Bluetooth(!blue), go(q, Quick::Bluetooth), q == Quick::Bluetooth);
    }
    if q == Quick::Main && span == Span::Large {
        let top = height(Card::Links, Span::Medium);
        let list = |t: Rect| rect(t.x + 16.0, t.y + top, t.w - 32.0, t.h - top);
        some_networks(ui, list(tiles[0]));
        some_devices(ui, list(tiles[1]));
    }
}
/// The networks one could go to. One that wants a password opens the page, where it is asked for.
fn some_networks(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let others: Vec<_> = st.net.networks.iter().filter(|w| !w.connected).take(2).collect();
    if others.is_empty() {
        let why = match st.net.wifi {
            Some(true) if st.net.blocked => tr("Windows hides the network list"),
            Some(true) if st.net.networks.is_empty() => tr("Looking for networks…"),
            Some(true) => due("Nessun'altra rete", "No other network"),
            _ => tr("Wi-Fi is off"),
        };
        return ui.text(why, a.cut_top(LINE), 11.0, 400, c.dim);
    }
    for w in others {
        let mut r = a.cut_top(LINE);
        let act = if w.secure && !w.known { Act::Open(What::Quick(Quick::Wifi)) } else { Act::Connect(w.ssid.clone(), false) };
        ui.spot(r.inset(-6.0, 1.0), &w.ssid, 9.0, act);
        ui.p.icon(g::WIFI[(w.signal as usize / 25).clamp(1, 4)], r.cut_left(16.0), 14.0, c.dim);
        r.cut_left(10.0);
        ui.text(&w.ssid, r, 11.0, 400, c.text);
    }
}
fn some_devices(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut all: Vec<_> = st.net.devices.iter().collect();
    all.sort_by_key(|d| !d.connected);
    if all.is_empty() || st.net.bluetooth != Some(true) {
        let why = if st.net.bluetooth == Some(true) { due("Nessun dispositivo abbinato", "No paired devices") } else { tr("Bluetooth is off") };
        return ui.text(why, a.cut_top(LINE), 11.0, 400, c.dim);
    }
    for d in all.into_iter().take(2) {
        let mut r = a.cut_top(LINE);
        ui.p.icon(g::BLUETOOTH, r.cut_left(16.0), 14.0, if d.connected { c.accent } else { c.dim });
        r.cut_left(10.0);
        if let Some(b) = d.battery {
            ui.right(&format!("{b}%"), r.cut_right(34.0), 11.0, 400, c.dim);
        }
        ui.text(&d.name, r, 11.0, 400, if d.connected { c.text } else { c.dim });
    }
}
#[allow(clippy::too_many_arguments)]
fn tile(ui: &mut Ui, r: Rect, glyph: char, name: &str, sub: &str, on: bool, act: Act, more: Act, open: bool) {
    let c = ui.c;
    // The first line of the card, which is all of it unless it is large.
    let small = r.h < height(Card::Links, Span::Medium);
    let line = rect(r.x, r.y, r.w, if small { r.h } else { height(Card::Links, Span::Medium) });
    let (side, x) = if small { (30.0, 11.0) } else { (36.0, 16.0) };
    let b = rect(r.x + x, line.cy() - side / 2.0, side, side);
    let to = arrow(r, line.cy());
    if !open {
        chevron(ui, to, false, false);
    }
    let a = rect(b.right() + 12.0, line.y, to.x + 8.0 - b.right() - 12.0, line.h);
    if small {
        ui.text(name, a, 12.0, 400, c.text);
    } else {
        ui.text(name, rect(a.x, a.cy() - 18.0, a.w, 18.0), 12.0, 400, c.text);
        ui.text(sub, rect(a.x, a.cy() + 1.0, a.w, 16.0), 11.0, 400, c.dim);
    }
    if !open {
        ui.spot(r, &format!("{name}: {sub}"), CARD, more);
    }
    lamp(ui, b, b.h / 2.0, on);
    ui.p.icon(glyph, b, 16.0, if on { c.on_fire } else { c.text });
    let s = ui.spot(b, &format!("{name}: {}", if on { due("spegni", "turn off") } else { due("accendi", "turn on") }), side / 2.0, act);
    s.role = Role::Toggle(on);
}

fn wifi_list(ui: &mut Ui, mut a: Rect) {
    let st = ui.st;
    let on = st.net.wifi.unwrap_or(false);
    let mut foot = a.cut_bottom(34.0);
    if on {
        let refresh = foot.cut_left(120.0);
        foot.cut_left(AIR);
        if st.net.scanning {
            pill(ui, refresh, due("Cerco…", "Looking…"), false, Act::None);
        } else {
            pill(ui, refresh, due("Aggiorna", "Refresh"), false, Act::RefreshWifi);
        }
    }
    pill(ui, foot, due("Altre impostazioni di rete", "Network settings"), false, Act::Url("ms-settings:network-wifi".into()));
    a.cut_bottom(8.0);
    if !on {
        ui.empty(a, g::WIFI[0], tr("Wi-Fi is off"), "");
    } else if st.net.blocked {
        ui.empty(rect(a.x, a.y, a.w, a.h - 40.0), g::PLACE, tr("Windows hides the network list"), tr("Allow location access for desktop apps"));
        pill(ui, rect(a.cx() - 90.0, a.bottom() - 40.0, 180.0, 34.0), due("Apri", "Open"), false, Act::Url("ms-settings:privacy-location".into()));
    } else if st.net.networks.is_empty() {
        ui.empty(a, g::WIFI[4], tr("Looking for networks…"), "");
    } else {
        let ask = st.wifi_ask.is_some() as u8 as f32 * 46.0;
        ui.out.body = Some((a, st.net.networks.len() as f32 * ROW + ask));
    }
}
fn blue_list(ui: &mut Ui, mut a: Rect) {
    let st = ui.st;
    let foot = a.cut_bottom(34.0);
    pill(ui, foot, due("Aggiungi un dispositivo", "Add a device"), false, Act::Url("ms-settings:bluetooth".into()));
    a.cut_bottom(8.0);
    if st.net.bluetooth != Some(true) {
        ui.empty(a, g::BLUETOOTH, tr("Bluetooth is off"), "");
    } else if st.net.devices.is_empty() {
        ui.empty(a, g::BLUETOOTH, due("Nessun dispositivo abbinato", "No paired devices"), "");
    } else {
        ui.out.body = Some((a, st.net.devices.len() as f32 * ROW));
    }
}
const ROW: f32 = 42.0;

/// «Headphones (Realtek Audio)»: the name of the maker says nothing, that of a headset does.
fn plain_name(n: &str) -> &str {
    let Some((before, inside)) = n.split_once(" (") else { return n };
    let maker = ["realtek", "high definition", "intel", "amd", "nvidia", "usb"].iter().any(|m| inside.to_lowercase().contains(m));
    if maker { before } else { inside.trim_end_matches(')') }
}

/// Where the light stands under the volume.
fn light(span: Span) -> f32 {
    [52.0, 88.0, 154.0][span as usize]
}
/// Volume and light: two sliders of one kind, one under the other. Opened, one of them is at the top
/// and its page comes under it.
fn levels(ui: &mut Ui, r: Rect, q: Quick, span: Span) {
    let (st, c) = (ui.st, ui.c);
    let out = due("Uscita audio e volume di ogni app", "Output and volume of each app");
    if q == Quick::Main {
        ui.spot(r, out, CARD, go(q, Quick::Sound));
    }
    if q != Quick::Screen {
        let line = rect(r.x, r.y + 14.0, r.w, 26.0);
        let volume = (st.sound.volume * 100.0).round();
        let mute = sign(r, line.cy());
        ui.p.icon(volume_glyph(st), mute, 16.0, c.text);
        ui.spot(mute, due("Silenzia", "Mute"), 11.0, Act::Mute).role = Role::Toggle(st.sound.muted);
        level(ui, line, if st.sound.muted { 0.0 } else { st.sound.volume }, volume, "Volume", Slide::Volume);
        if q == Quick::Main {
            chevron(ui, arrow(line, line.cy()), false, false);
        }
    }
    if q == Quick::Sound {
        return;
    }
    let light = rect(r.x, r.y + if q == Quick::Screen { 14.0 } else { light(span) }, r.w, 26.0);
    if q == Quick::Main && span != Span::Small {
        let mut a = rect(r.x + INDENT, r.y + 48.0, r.w - INDENT - 14.0, light.y - r.y - 48.0);
        outputs(ui, &mut a, false);
        a.cut_top(8.0);
        if span == Span::Large {
            if st.sound.sessions.is_empty() {
                ui.text(nobody_plays(), rect(a.x, a.y, a.w, LINE), 11.0, 400, c.dim);
            }
            let mut a = rect(r.x + 10.0, a.y, r.w - 24.0, a.h);
            for s in st.sound.sessions.iter().take(2) {
                app_volume(ui, a.cut_top(LINE), s);
            }
        }
    }
    let sun = sign(r, light.cy());
    ui.p.icon(g::SUN, sun, 16.0, c.text);
    match brightness(st, ui.ctx) {
        Some(s) => level(ui, light, s.level, (s.level * 100.0).round(), due("Luminosità", "Brightness"), Slide::Brightness(s.monitor)),
        None => ui.text(due("Schermo", "Screen"), rect(r.x + INDENT, light.y, 200.0, light.h), 12.0, 400, c.dim),
    }
    if q == Quick::Main {
        let to = arrow(light, light.cy());
        chevron(ui, to, false, false);
        ui.spot(to, due("Altri comandi: aereo, luce calda, rotazione, tema", "More: airplane mode, night light, rotation, theme"), 9.0, go(q, Quick::Screen));
    }
}
/// A slider with its number, between the sign and the arrow.
fn level(ui: &mut Ui, line: Rect, value: f32, number: f32, label: &str, slide: Slide) {
    let x = line.x + INDENT;
    knob(ui, rect(x, line.cy() - 11.0, line.right() - 72.0 - x, 22.0), value, label, slide);
    ui.right(&format!("{number}"), rect(line.right() - 68.0, line.y, 28.0, line.h), 12.0, 400, ui.c.text);
}
/// Where the sound comes out. Small words: it is chosen now and then, the slider is what one is here for.
fn outputs(ui: &mut Ui, a: &mut Rect, all: bool) {
    let (st, c) = (ui.st, ui.c);
    let mut list: Vec<_> = st.sound.devices.iter().collect();
    let on = |d: &smooth_platform::audio::Device| d.id == st.sound.device;
    let mut row = a.cut_top(24.0);
    if list.is_empty() {
        return ui.text(due("Nessuna uscita", "No output"), row, 11.0, 400, c.dim);
    }
    if !all {
        // One line, and the one in use is always on it.
        if let Some(i) = list.iter().position(|d| on(d)).filter(|i| *i > 2) {
            list.swap(2, i);
        }
        list.truncate(3);
    }
    let most = if all { 170.0 } else { (row.w - 6.0 * (list.len() - 1) as f32) / list.len() as f32 };
    let mut x = row.x;
    for d in list {
        let name = plain_name(&d.name);
        let w = (ui.p.measure(name, 11.0, 400) + 22.0).min(most);
        if x + w > row.right() + 0.5 && x > row.x {
            a.cut_top(6.0);
            (row, x) = (a.cut_top(24.0), a.x);
        }
        let r = rect(x, row.y, w, 24.0);
        choice(ui, r, name, on(d), Act::Output(d.id.clone()));
        x += w + 6.0;
    }
}
/// One of a few small words, of which one is on.
fn choice(ui: &mut Ui, r: Rect, name: &str, on: bool, act: Act) {
    let c = ui.c;
    ui.p.fill(r, 8.0, if on { c.accent.alpha(0.18) } else { c.track });
    ui.center(name, r.inset(6.0, 0.0), 11.0, 400, if on { c.accent } else { c.text });
    ui.spot(r, name, 8.0, act).role = Role::Radio(on);
}
fn nobody_plays() -> &'static str {
    due("Nessuna app sta suonando adesso", "No app is playing right now")
}
/// The row of an app on the page of the sound; in the large card it is `LINE` high.
const APP: f32 = 38.0;
fn app_volume(ui: &mut Ui, mut r: Rect, s: &smooth_platform::audio::Session) {
    let (st, c) = (ui.st, ui.c);
    let side = if r.h < APP { 18.0 } else { 22.0 };
    let name = if s.exe.is_empty() { "Windows".to_string() } else { st.app_name(&s.exe) };
    let i = r.cut_left(26.0).center(side, side);
    if s.exe.is_empty() {
        ui.p.icon(g::SPEAKER, i, 16.0, c.dim);
    } else {
        ui.picture(&IconRef::App(s.exe.clone()), i);
    }
    ui.spot(i.inset(-3.0, -3.0), &format!("{} {name}", if s.muted { tr("Unmute") } else { tr("Mute") }), 9.0, Act::MuteApp(s.exe.clone(), !s.muted)).role = Role::Toggle(s.muted);
    r.cut_left(7.0);
    ui.text(&name, r.cut_left(88.0), 11.0, 400, if s.muted { c.faint } else { c.text });
    r.cut_left(8.0);
    let h = side - 2.0;
    knob(ui, rect(r.x, r.cy() - h / 2.0, r.w, h), if s.muted { 0.0 } else { s.volume }, &name, Slide::App(s.exe.clone()));
}

/// What else there is about the screen.
fn commands(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    // Signs without words; the name comes when the pointer rests on one. Three kinds that look
    // different, because they do different things: switches, ways into Windows, the theme. All
    // buttons are of one size.
    let switches = [
        ('\u{E709}', due("Modalità aereo", "Airplane mode"), Switch::Airplane),
        ('\u{F08C}', due("Luce calda", "Night light"), Switch::NightLight),
        ('\u{E755}', due("Blocco rotazione", "Rotation lock"), Switch::RotationLock),
        ('\u{E704}', "Hotspot", Switch::Hotspot),
    ];
    for (r, (gl, name, w)) in a.cut_top(34.0).columns(4, 8.0).into_iter().zip(switches) {
        let on = st.switches.get(w);
        lamp(ui, r, 11.0, on);
        ui.p.icon(gl, r, 16.0, if on { c.on_fire } else { c.text });
        let s = ui.spot(r, name, 11.0, Act::Switch(w, !on));
        s.role = Role::Toggle(on);
        s.tip = Some(name.into());
    }
    a.cut_top(8.0);
    let doors = [
        ('\u{EC15}', due("Trasmetti", "Cast"), "ms-settings-connectabledevices:devicediscovery"),
        ('\u{EBC6}', due("Proietta", "Project"), "displayswitch.exe"),
        ('\u{E72D}', due("Condividi", "Share"), "ms-settings:crossdevice"),
        ('\u{E776}', due("Accessibilità", "Accessibility"), "ms-settings:easeofaccess"),
    ];
    for (r, (gl, name, url)) in a.cut_top(34.0).columns(4, 8.0).into_iter().zip(doors) {
        lamp(ui, r, 11.0, false);
        ui.p.icon(gl, r, 16.0, c.text);
        ui.spot(r, name, 11.0, Act::Url(url.into())).tip = Some(name.into());
    }
    a.cut_top(8.0);
    theme(ui, a.cut_top(34.0));
}
/// Light or dark: a groove with a sun and a moon, and the one that is on lies on top. Orange and
/// blue like day and night, so it is not taken for one more switch.
fn theme(ui: &mut Ui, r: Rect) {
    let c = ui.c;
    ui.p.fill(r, 11.0, c.well);
    let sides = [
        (g::SUN, due("Tema chiaro", "Light theme"), true, FIAMMA),
        ('\u{E708}', due("Tema scuro", "Dark theme"), false, AZZURRO),
    ];
    for (r, (gl, name, light, col)) in r.inset(3.0, 3.0).columns(2, 3.0).into_iter().zip(sides) {
        let on = light != c.dark;
        if on {
            ui.p.fill(r, 8.0, c.raised);
        }
        ui.p.icon(gl, r, 16.0, if on { col } else { c.dim });
        let s = ui.spot(r, name, 8.0, Act::Theme(light));
        s.role = Role::Radio(on);
        s.tip = Some(name.into());
    }
}

/// Under the number only when there is something to know.
fn battery_line(b: &Battery) -> &'static str {
    match b {
        b if b.plugged && b.percent >= 99 => due("Carica completa", "Fully charged"),
        b if b.plugged && !b.charging => due("Collegato, non carica", "Plugged in, not charging"),
        b if b.plugged && b.saver => due("In carica, in risparmio", "Charging, saving energy"),
        b if b.plugged => due("In carica", "Charging"),
        b if b.saver => due("In risparmio energetico", "Saving energy"),
        b if b.percent <= 20 => due("Conviene collegarlo", "Better plug it in"),
        _ => "",
    }
}
fn battery_left(b: &Battery) -> String {
    match b.minutes {
        _ if b.plugged => String::new(),
        Some(m) if m > 0 => due("Ti bastano per {}", "Enough for {}").replace("{}", &smooth_core::i18n::span(m as i64 * 60)),
        _ => String::new(),
    }
}

fn computer(ui: &mut Ui, mut r: Rect, q: Quick, span: Span) {
    let (st, c) = (ui.st, ui.c);
    let open = q == Quick::Power;
    let (cpu, ram) = (st.stats.cpu, st.stats.mem_used as f32 / st.stats.mem_total.max(1) as f32);
    let more = due("Processore, memoria ed energia", "Processor, memory and energy");
    if span == Span::Small {
        let y = r.cy();
        let mut a = rect(r.x + INDENT, r.y, r.w - INDENT - 40.0, r.h);
        let both = format!("CPU {:.0}%   RAM {:.0}%", cpu * 100.0, ram * 100.0);
        let w = ui.p.measure(&both, 11.0, 400) + 2.0;
        ui.right(&both, a.cut_right(w), 11.0, 400, c.dim);
        a.cut_right(8.0);
        let (glyph, name) = match &st.battery {
            Some(b) => ((if b.plugged { g::CHARGING } else { g::BATTERY })[(b.percent as usize / 10).min(10)], format!("{}%", b.percent)),
            None => (g::CPU, "PC".into()),
        };
        ui.p.icon(glyph, sign(r, y), 18.0, c.text);
        let w = ui.p.measure(&name, 14.0, 400) + 2.0;
        ui.text(&name, a.cut_left(w), 14.0, 400, c.text);
        a.cut_left(8.0);
        let line = st.battery.as_ref().map_or("", battery_line);
        ui.text(line, a, 11.0, 400, c.dim);
        chevron(ui, arrow(r, y), false, false);
        ui.spot(r, more, CARD, go(q, Quick::Power)).detail = format!("{name} {line} {both}");
        return;
    }
    if !open {
        ui.spot(r, more, CARD, go(q, Quick::Power));
    }
    let mut a = r.cut_top(height(Card::Computer, Span::Medium));
    let to = arrow(a, a.cy());
    a.cut_right(36.0);
    if !open {
        chevron(ui, to, false, false);
    }
    a.cut_right(6.0);
    if let Some(b) = &st.battery {
        let mut p = a.cut_left(188.0);
        p.cut_left(16.0);
        let line = battery_line(b);
        let mid = p.cy() - if line.is_empty() { 0.0 } else { 9.0 };
        let text = format!("{}%", b.percent);
        let w = ui.p.measure(&text, 35.0, 400) + 2.0;
        ui.text(&text, rect(p.x, mid - 23.0, w + 6.0, 46.0), 35.0, 400, c.text);
        // The battery itself is the switch of the energy saver.
        let pile = rect(p.x + w + 9.0, mid - 13.5, 52.0, 27.0);
        battery(ui, pile, b);
        let s = ui.spot(rect(pile.x - 6.0, pile.y - 8.0, 68.0, 43.0), if b.saver { due("Spegni il risparmio energetico", "Turn the energy saver off") } else { due("Accendi il risparmio energetico", "Turn the energy saver on") }, 11.0, Act::Saver(!b.saver));
        s.role = Role::Toggle(b.saver);
        s.tip = Some(s.label.clone());
        ui.text(line, rect(p.x + 1.0, p.y + 58.0, p.w - 8.0, 18.0), 11.0, 400, c.dim);
        ui.p.fill(rect(a.x, a.y + 16.0, 1.5, a.h - 32.0), 0.75, c.track);
    }
    a.cut_left(14.0);
    let mut two = a.center(a.w, 55.0);
    for (name, v) in [("CPU", cpu), ("RAM", ram)] {
        let mut t = two.cut_top(17.0);
        ui.right(&format!("{:.0}%", v * 100.0), t.cut_right(44.0), 12.0, 400, c.text);
        ui.text(name, t, 11.0, 400, c.dim);
        two.cut_top(1.0);
        let b = two.cut_top(5.0);
        ui.p.fill(b, 2.5, c.track);
        ui.p.fill(rect(b.x, b.y, (b.w * v).clamp(6.0, b.w), 5.0), 2.5, c.accent);
        two.cut_top(9.0);
    }
    let mut a = r.inset(16.0, 0.0);
    if !open && span == Span::Large {
        for p in st.top.iter().take(2) {
            hungry(ui, a.cut_top(LINE), p);
        }
    }
}
/// Who takes the most memory, and how much the computer should try.
fn memory(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let top = a.cut_top(26.0);
    ui.text(due("Chi usa più memoria", "What takes the most memory"), top, 11.0, 400, c.dim);
    if let Some(b) = &st.battery {
        ui.right(&battery_left(b), top, 11.0, 400, c.dim);
    }
    let mut foot = a.cut_bottom(34.0);
    for p in st.top.iter().take((a.h / APP) as usize) {
        hungry(ui, a.cut_top(APP), p);
    }
    if let Some(m) = st.mode {
        for (x, name) in [(Mode::Performance, due("Prestazioni", "Performance")), (Mode::Balanced, due("Bilanciata", "Balanced")), (Mode::Efficiency, due("Efficiente", "Efficient"))] {
            let w = ui.p.measure(name, 11.0, 400) + 18.0;
            choice(ui, foot.cut_right(w).center(w, 24.0), name, x == m, Act::Mode(x));
            foot.cut_right(6.0);
        }
    }
}
/// A program and the memory it takes.
fn hungry(ui: &mut Ui, mut l: Rect, p: &smooth_platform::stats::Process) {
    let (st, c) = (ui.st, ui.c);
    let side = if l.h < APP { 18.0 } else { 22.0 };
    ui.picture(&IconRef::App(p.exe.clone()), l.cut_left(side).center(side, side));
    l.cut_left(10.0);
    ui.right(&bytes(p.memory), l.cut_right(70.0), 11.0, 400, c.dim);
    ui.text(&st.app_name(&p.exe), l, if side < 20.0 { 11.0 } else { 12.0 }, 400, c.text);
}
/// The ground of a switch: blue when it is on.
fn lamp(ui: &Ui, r: Rect, q: f32, on: bool) {
    let (a, b) = if on { ui.c.fire } else { (ui.c.track, ui.c.track) };
    ui.p.fill_slant(r, q, a, b);
}
/// Yellow with a leaf: saving. Accent with a bolt: plugged in. Orange: little left.
fn battery(ui: &mut Ui, r: Rect, b: &Battery) {
    let c = ui.c;
    let gold = rgb(if c.dark { 0xffd21f } else { 0xf5b800 });
    let col = match b {
        b if b.saver => gold,
        b if b.plugged => c.accent,
        b if b.percent <= 20 => FIAMMA,
        _ => c.text,
    };
    // The rim too: with little charge the colour inside is only a sliver.
    let rim = if !b.saver { c.text } else if c.dark { gold } else { rgb(0xb98000) };
    ui.p.stroke(r.inset(0.7, 0.7), 8.5, 1.4, rim);
    let full = b.percent as f32 / 100.0;
    ui.p.fill(rect(r.x + 4.4, r.y + 4.4, 43.0 * full.max(0.14), r.h - 8.8), 5.0, col);
    ui.p.fill(rect(r.right() + 1.0, r.cy() - 4.5, 3.0, 9.0), 1.5, rim);
    if b.plugged || b.saver {
        let on = if b.percent < 50 { rim } else if b.saver || c.dark { INCHIOSTRO } else { WHITE };
        ui.p.icon(if b.plugged { g::BOLT } else { '\u{E8BE}' }, r, 15.0, on);
    }
}

fn background(ui: &mut Ui, mut r: Rect, q: Quick, span: Span) {
    let (st, c) = (ui.st, ui.c);
    let open = q == Quick::Tray;
    let list = tray(st);
    let title = match list.len() {
        1 => due("1 app in background", "1 app in the background").to_string(),
        n => format!("{n} {}", due("app in background", "apps in the background")),
    };
    let all: u64 = list.iter().filter_map(|i| st.behind(*i)).map(|b| b.memory).sum();
    let value = if all > 0 { bytes(all) } else { String::new() };
    if !open {
        ui.spot(r, &title, CARD, go(q, Quick::Tray)).detail = value.clone();
    }
    head(ui, r.cut_top(HEAD), '\u{E74C}', &title, &value, open);
    if open || span == Span::Small {
        return;
    }
    if span == Span::Large {
        let mut a = r.inset(16.0, 0.0);
        for i in list.into_iter().take(3) {
            let mut l = a.cut_top(LINE);
            let b = st.behind(i);
            let name = b.map_or_else(|| tray_label(st, i), |b| b.name.clone());
            ui.spot(l.inset(-6.0, 1.0), &name, 9.0, Act::Tray(i)).alt = Act::TrayMenu(i);
            ui.picture(&IconRef::File(format!("tray:{i}")), l.cut_left(18.0).center(16.0, 16.0));
            l.cut_left(10.0);
            if let Some(b) = b {
                ui.right(&bytes(b.memory), l.cut_right(70.0), 11.0, 400, c.dim);
            }
            ui.text(&name, l, 11.0, 400, c.text);
        }
        return;
    }
    for (k, i) in list.into_iter().take(10).enumerate() {
        let b = rect(r.x + 7.0 + k as f32 * 33.0, r.y - 3.0, 32.0, 32.0);
        tray_icon(ui, i, b);
    }
}

pub fn body(ui: &mut Ui, q: Quick) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    match q {
        Quick::Tray => {
            for i in tray(st) {
                let mut r = a.cut_top(ROW);
                let b = st.behind(i);
                let name = b.map_or_else(|| tray_label(st, i), |b| b.name.clone());
                if let Some(b) = b.filter(|b| !b.needed) {
                    let x = r.cut_right(74.0);
                    pill(ui, rect(x.x, x.cy() - 14.0, 70.0, 28.0), due("Chiudi", "Close"), false, Act::Open(What::Menu(Menu::Behind(b.exe.clone()))));
                    r.cut_right(4.0);
                }
                let s = ui.spot(r, &name, 11.0, Act::Tray(i));
                s.alt = Act::TrayMenu(i);
                r.cut_left(10.0);
                ui.picture(&IconRef::File(format!("tray:{i}")), r.cut_left(20.0).center(20.0, 20.0));
                r.cut_left(12.0);
                r.cut_right(8.0);
                match b {
                    Some(b) => {
                        ui.right(&bytes(b.memory), r.cut_right(56.0), 11.0, 400, c.dim);
                        ui.text(&name, rect(r.x, r.cy() - 18.0, r.w, 19.0), 13.0, 400, c.text);
                        ui.text(&b.what, rect(r.x, r.cy(), r.w, 16.0), 11.0, 400, c.dim);
                    }
                    None => ui.text(&name, r, 13.0, 400, c.text),
                }
            }
        }
        Quick::Music => {
            for s in songs(st) {
                let mut r = a.cut_top(s.height());
                match s {
                    Song::Head(t) => ui.text(t, r.inset(10.0, 0.0), 12.0, 400, WHITE),
                    Song::Note(t) => ui.text(t, r.inset(10.0, 0.0), 11.0, 400, WHITE.alpha(0.82)),
                    Song::Link => {
                        ui.p.icon(g::LINK, rect(r.x + 8.0, r.y, 24.0, r.h), 14.0, WHITE);
                        let t = due("Collega Spotify: vedrai i prossimi brani", "Connect Spotify to see what comes next");
                        ui.text(t, rect(r.x + 42.0, r.y, r.w - 50.0, r.h), 12.0, 400, WHITE);
                        ui.spot(r, t, 11.0, Act::Spotify);
                    }
                    Song::One(s, at) => {
                        if let Some(n) = at {
                            ui.spot(r.inset(0.0, 1.0), &format!("{}, {}", s.title, s.artist), 11.0, Act::Skip(n));
                        }
                        r.cut_left(8.0);
                        let p = r.cut_left(32.0).center(32.0, 32.0);
                        draw_sprite(ui.p, &c, &Drawn::Cover(s.cover.clone(), true), p);
                        r.cut_left(12.0);
                        ui.text(&s.title, rect(r.x, r.cy() - 17.0, r.w - 8.0, 18.0), 12.0, 400, WHITE);
                        ui.text(&s.artist, rect(r.x, r.cy() + 1.0, r.w - 8.0, 15.0), 11.0, 400, WHITE.alpha(0.82));
                    }
                }
            }
        }
        Quick::Wifi => {
            for w in &st.net.networks {
                let r = a.cut_top(ROW);
                let ask = w.secure && !w.known;
                if w.connected {
                    ui.p.fill(r.inset(0.0, 1.0), 11.0, c.accent.alpha(0.18));
                }
                ui.spot(r.inset(0.0, 1.0), &w.ssid, 11.0, if w.connected { Act::Disconnect } else { Act::Connect(w.ssid.clone(), ask) }).role = Role::Radio(w.connected);
                let mut r = r.inset(12.0, 0.0);
                ui.p.icon(g::WIFI[(w.signal as usize / 25).clamp(1, 4)], r.cut_left(20.0), 15.0, if w.connected { c.accent } else { c.text });
                r.cut_left(12.0);
                let how = match w {
                    w if w.connected => due("Connessa", "Connected"),
                    w if st.net.failed.as_deref() == Some(&w.ssid) => due("Non entra", "Could not connect"),
                    w if w.known => due("Conosciuta", "Known"),
                    w if w.secure => due("Protetta", "Secured"),
                    _ => due("Aperta", "Open"),
                };
                let wide = ui.p.measure(how, 11.0, 400) + 2.0;
                ui.right(how, r.cut_right(wide), 11.0, 400, c.dim);
                r.cut_right(8.0);
                ui.text(&w.ssid, r, 12.0, 400, c.text);
                if st.wifi_ask.as_deref() == Some(&w.ssid) {
                    let mut f = a.cut_top(46.0).inset(0.0, 4.0);
                    ui.button(f.cut_right(90.0), None, tr("Connect"), Kind::Primary, Act::Submit(Field::WifiPassword));
                    f.cut_right(8.0);
                    ui.field(f, Field::WifiPassword, tr("Password"), Some(g::KEY), 13.0);
                }
            }
        }
        Quick::Bluetooth => {
            for d in &st.net.devices {
                let mut r = a.cut_top(ROW).inset(12.0, 0.0);
                ui.p.icon(g::BLUETOOTH, r.cut_left(20.0), 15.0, if d.connected { c.accent } else { c.dim });
                r.cut_left(12.0);
                let how = if d.connected { due("Collegato", "Connected") } else { due("Abbinato", "Paired") };
                let how = d.battery.map_or(how.to_string(), |b| format!("{how}, {b}%"));
                let wide = ui.p.measure(&how, 11.0, 400) + 2.0;
                ui.right(&how, r.cut_right(wide), 11.0, 400, c.dim);
                r.cut_right(8.0);
                ui.text(&d.name, r, 12.0, 400, c.text);
            }
        }
        Quick::Sound => {
            if st.sound.sessions.is_empty() {
                ui.text(nobody_plays(), a.cut_top(30.0).inset(6.0, 0.0), 11.0, 400, c.dim);
            }
            for s in &st.sound.sessions {
                app_volume(ui, a.cut_top(APP), s);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(h: f32) -> Ctx {
        Ctx { apps: 10, monitor: 1, w: 1920.0, h }
    }
    /// What an opened card needs under its head, besides a list that scrolls.
    #[test]
    fn the_frame_is_never_too_low_for_an_opened_card() {
        let mut bar = Bar::default();
        Card::ALL.iter().for_each(|c| bar.resize(*c, Span::Small));
        let inside = heights(&bar, screen(1080.0), None).iter().sum::<f32>() + REST - PAD * 2.0;
        assert!(inside > 56.0 + 3.0 * 34.0 + 2.0 * 8.0, "the commands of the screen");
        assert!(inside > height(Card::Computer, Span::Medium) + 26.0 + APP * 3.0 + 42.0, "three programs and the choice under them");
        assert!(inside > height(Card::Music, Span::Medium) + 200.0);
    }
    #[test]
    fn every_mix_of_sizes_fits_and_the_card_just_touched_keeps_its_own() {
        for n in 0..3usize.pow(5) {
            let mut bar = Bar::default();
            for (i, c) in Card::ALL.iter().enumerate() {
                bar.resize(*c, Span::ALL[n / 3usize.pow(i as u32) % 3]);
            }
            for last in Card::ALL {
                bar.resize(*last, bar.span(*last));
                for high in [644.0, 1080.0] {
                    let h = heights(&bar, screen(high), None);
                    assert!(h.iter().sum::<f32>() + REST <= column(screen(high)).1, "{:?}", bar.cards);
                    if high > 700.0 {
                        assert_eq!(h[*last as usize], height(*last, bar.span(*last)), "{:?}", bar.cards);
                    }
                }
            }
        }
    }
    #[test]
    fn what_was_not_touched_for_longest_gives_way() {
        let mut bar = Bar::default();
        assert_eq!(spans(&bar, 680.0, None), [Span::Medium; 5]);
        bar.resize(Card::Music, Span::Large);
        bar.resize(Card::Levels, Span::Large);
        assert_eq!(spans(&bar, 680.0, None), [Span::Medium, Span::Medium, Span::Large, Span::Medium, Span::Medium]);
    }
    #[test]
    fn a_held_card_is_where_the_finger_is_and_the_others_make_room() {
        let bar = Bar::default();
        for y in [0.0, 64.0, 101.5, 180.0, 299.0, 900.0] {
            let h = heights(&bar, screen(1080.0), Some((Card::Music, y)));
            assert_eq!(h[0], y.clamp(64.0, 300.0));
            assert!(h.iter().sum::<f32>() + REST <= column(screen(1080.0)).1);
        }
    }
    #[test]
    fn a_card_let_go_heads_for_the_nearest_size() {
        assert_eq!([0.0, 90.0, 110.0, 230.0, 900.0].map(|h| nearest(Card::Music, h)), [Span::Small, Span::Small, Span::Medium, Span::Large, Span::Large]);
        for c in Card::ALL {
            assert!(Span::ALL.iter().all(|s| nearest(*c, height(*c, *s)) == *s && span_at(*s as usize as f32 / 2.0) == *s));
        }
    }
    #[test]
    fn the_maker_of_a_sound_card_is_no_name() {
        assert_eq!(plain_name("Altoparlanti (Realtek(R) Audio)"), "Altoparlanti");
        assert_eq!(plain_name("Cuffie (Buds Pro)"), "Buds Pro");
        assert_eq!(plain_name("HDMI"), "HDMI");
    }
}
