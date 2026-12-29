//! The left panel: how the computer is right now. One column of five cards that share the height of
//! the screen; small, medium and large say how much of it each one gets. What a card shows follows
//! from how high it is, so it looks right on every screen. An opened card fills the frame.
//! The arrangement is Trova's, what moves it is smooth's.
use super::bar::{net_glyph, volume_glyph};
use super::{devices, power, speed, words};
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

/// How high the cards are when small, medium and large, from top to bottom, before they share what is left.
const HEIGHTS: [[f32; 3]; 5] = [[64.0, 132.0, 300.0], [52.0, 76.0, 156.0], [92.0, 128.0, 194.0], [46.0, 92.0, 164.0], [46.0, 84.0, 156.0]];
/// The first line of a card, a row of a list inside one that is not opened, and one with a slider.
const HEAD: f32 = 46.0;
const LINE: f32 = 34.0;
const THIN: f32 = 28.0;

fn base(card: Card, span: Span) -> f32 {
    HEIGHTS[card as usize][span as usize]
}
/// The sizes as a slider has them: nothing, half, all.
pub fn span_at(v: f32) -> Span {
    Span::ALL[(v * 2.0).round() as usize]
}

/// How many rows each card has something for. Taken when the panel opens and kept until it closes,
/// so that nothing moves because a network or an app comes or goes.
pub fn fill(st: &State) -> [usize; 5] {
    let others = st.net.networks.iter().filter(|w| !w.connected).count();
    [coming(st).len().clamp(2, 10), others.max(st.net.devices.len()).clamp(2, 8), st.sounded.clamp(1, 5), 6, tray(st).len().min(12)]
}
/// How high each card is when it shows all it has.
fn caps(st: &State) -> [f32; 5] {
    let n = st.fill.map(|n| n as f32);
    [474.0 + LINE * n[0], 88.0 + LINE * n[1], 268.0 + THIN * n[2], 138.0 + LINE * n[3], (54.0 + LINE * n[4]).max(84.0)]
}

/// The sizes the cards get in this height. When not all fit, large ones give way first, then medium
/// ones, and of these the one that was not touched for longest.
fn spans(bar: &Bar, room: f32, caps: [f32; 5]) -> [Span; 5] {
    let mut s = [Span::Medium; 5];
    Card::ALL.iter().for_each(|c| s[*c as usize] = bar.span(*c));
    let touched = |c: &Card| bar.cards.iter().any(|t| t.0 == *c);
    let order: Vec<Card> = Card::ALL.iter().rev().copied().filter(|c| !touched(c)).chain(bar.cards.iter().map(|c| c.0)).collect();
    while Card::ALL.iter().map(|c| base(*c, s[*c as usize]).min(caps[*c as usize])).sum::<f32>() > room {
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
/// What the cards have together.
fn room(st: &State, ctx: Ctx) -> f32 {
    size(st, ctx).1 - PAD * 2.0 - AIR * 4.0
}

/// The heights of the cards on this screen: together always all the room there is. What is left goes
/// first to the large ones, then to whoever has more to show, then to everybody.
pub fn heights(st: &State, bar: &Bar, ctx: Ctx) -> [f32; 5] {
    let (room, caps) = (room(st, ctx), caps(st));
    let s = spans(bar, room, caps);
    let mut h = [0.0f32; 5];
    Card::ALL.iter().for_each(|c| h[*c as usize] = base(*c, s[*c as usize]).min(caps[*c as usize]));
    let left = |h: &[f32; 5]| room - h.iter().sum::<f32>();
    for weight in [s.map(|s| [0.0, 1.0, 2.2][s as usize]), [1.0; 5]] {
        // Whoever is full leaves the rest to the others.
        for _ in 0..5 {
            let w: [f32; 5] = std::array::from_fn(|i| if h[i] < caps[i] - 0.01 { weight[i] } else { 0.0 });
            let (all, more) = (w.iter().sum::<f32>(), left(&h));
            if all == 0.0 || more < 0.01 {
                break;
            }
            (0..5).for_each(|i| h[i] = (h[i] + more * w[i] / all).min(caps[i]));
        }
    }
    let k = room / h.iter().sum::<f32>();
    if k > 1.0 {
        h = h.map(|h| h * k);
    }
    h
}
/// The edge by which a card is taken: the lower one, or the upper one of the two at the bottom, whose
/// lower edge has nowhere to go.
pub fn by_its_foot(card: Card) -> bool {
    !matches!(card, Card::Computer | Card::Tray)
}
/// One card is held at this height. Those beyond the edge that moves give or take first, so that the
/// edge stays under the finger; when they cannot, the others do. There is never a gap.
/// `from`: the heights when it was taken.
pub fn hold(st: &State, ctx: Ctx, from: [f32; 5], card: Card, h: f32) -> [f32; 5] {
    let (i, room, caps) = (card as usize, room(st, ctx), caps(st));
    // How far each can give way when this one grows, or take what it leaves.
    let grows = h > from[i];
    let end = |j: usize| if grows { HEIGHTS[j][0].min(from[j]) } else { caps[j].max(from[j]) };
    let own = if grows { caps[i].max(from[i]) } else { HEIGHTS[i][0].min(from[i]) };
    let mut left = (h - from[i]).abs().min((own - from[i]).abs());
    let mut to = from;
    let first = |j: usize| if by_its_foot(card) { j > i } else { j < i };
    for near in [true, false] {
        let group = |j: &usize| *j != i && first(*j) == near;
        let all: f32 = (0..5).filter(group).map(|j| (end(j) - from[j]).abs()).sum();
        let part = left.min(all);
        if part > 0.0 {
            (0..5).filter(group).for_each(|j| to[j] += (end(j) - from[j]) * part / all);
            left -= part;
        }
    }
    to[i] = room - (0..5).filter(|j| *j != i).map(|j| to[j]).sum::<f32>();
    to
}
/// The size whose height is nearest to this one. Where two are alike, the one it has.
pub fn nearest(st: &State, ctx: Ctx, card: Card, h: f32) -> Span {
    let far = |s: Span| {
        let mut bar = st.cfg.bar.clone();
        bar.resize(card, s);
        (heights(st, &bar, ctx)[card as usize] - h).abs()
    };
    let has = st.cfg.bar.span(card);
    Span::ALL.iter().copied().fold(has, |best, s| if far(s) < far(best) - 0.5 { s } else { best })
}

/// How much a card shows: its kind (0 one line, 1 its usual face, 2 the large one of the music), how
/// many rows, and three parts that are there or not. Between two of these it is on its way.
pub type Look = [f32; 5];
/// What fits in this height: whole rows only, nothing cut.
pub fn look(st: &State, card: Card, h: f32) -> Look {
    let n = st.fill[card as usize];
    let fit = |h: f32, row: f32| ((h + 0.5) / row).floor().clamp(0.0, n as f32);
    let two = n.min(2) as f32;
    let on = |b: bool| b as u8 as f32;
    match card {
        Card::Music if h >= 300.0 => [2.0, fit(h - 310.0 - grown(h), LINE), 0.0, 0.0, 0.0],
        Card::Music if h >= 120.0 => [1.0, fit(h - 38.0 - cover(h), LINE), 0.0, 0.0, 0.0],
        Card::Music => [0.0; 5],
        Card::Links => [on(h >= 70.0), fit(h - 84.0, LINE), 0.0, 0.0, 0.0],
        Card::Levels => {
            let least = 136.0 + two * THIN;
            let (a, b, d) = (h >= 122.0, h >= least + 90.0, h >= least + 132.0);
            let under = if d { 132.0 } else if b { 90.0 } else { 0.0 };
            [1.0, if a { fit(h - 136.0 - under, THIN) } else { 0.0 }, on(a), on(b), on(d)]
        }
        Card::Computer => {
            let a = h >= 138.0 + LINE * two;
            [on(h >= 80.0), fit(h - 94.0 - if a { 44.0 } else { 0.0 }, LINE), on(a), 0.0, 0.0]
        }
        Card::Tray => {
            let rows = if h > 86.0 && h >= 54.0 + LINE * two { fit(h - 54.0, LINE) } else { 0.0 };
            [on(h >= 74.0), rows, on(rows == 0.0 && n > 0 && h >= 74.0), 0.0, 0.0]
        }
    }
}
/// The cover beside the title, and how much more than usual the large one has.
fn cover(h: f32) -> f32 {
    (h - 28.0).clamp(92.0, 140.0)
}
fn grown(h: f32) -> f32 {
    (h - 300.0).clamp(0.0, 160.0)
}
/// What is free between the parts of a card: over and under them, and between those of the sliders.
fn slack(card: Card, l: &Look, h: f32) -> f32 {
    let some = l[1].min(1.0);
    let rows = l[1] * LINE + some * 8.0;
    let (need, parts) = match card {
        Card::Music => (h, 1.0),
        Card::Links => (along(l[0], [52.0, 76.0, 76.0]) + rows, 1.0),
        Card::Levels => (92.0 + l[2] * 36.0 + l[1] * THIN + some * 8.0 + l[3] * 90.0 + l[4] * 42.0, 2.0 + l[2] + some + l[3]),
        Card::Computer => (along(l[0], [HEAD, 92.0, 92.0]) + rows + l[2] * 42.0, 1.0),
        Card::Tray => (HEAD + l[2] * 38.0 + rows, 1.0),
    };
    (h - need).max(0.0) / (parts + 1.0)
}
/// From the first over the second to the third, as `t` goes from 0 over 1 to 2.
fn along(t: f32, v: [f32; 3]) -> f32 {
    if t <= 1.0 { v[0] + (v[1] - v[0]) * t } else { v[1] + (v[2] - v[1]) * (t - 1.0) }
}
/// Paint something that is only partly there yet.
pub fn seen(ui: &mut Ui, o: f32, draw: impl FnOnce(&mut Ui)) {
    if o > 0.99 {
        return draw(ui);
    }
    if o < 0.01 {
        return;
    }
    ui.p.veil(o);
    let before = ui.out.sprites.len();
    draw(ui);
    for s in ui.out.sprites.split_off(before) {
        draw_sprite(ui.p, &ui.c, &s.draw, s.r);
    }
    ui.p.unveil();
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

/// The heights as they are now, on their way from one size to another too, and what fits in them.
fn now(st: &State, ctx: Ctx) -> ([f32; 5], [Look; 5]) {
    st.deck.unwrap_or_else(|| {
        let h = heights(st, &st.cfg.bar, ctx);
        (h, std::array::from_fn(|i| look(st, Card::ALL[i], h[i])))
    })
}
fn cards(h: [f32; 5], mut a: Rect) -> [Rect; 5] {
    h.map(|h| {
        let r = a.cut_top(h);
        a.cut_top(AIR);
        r
    })
}

/// Whether this page is one card that fills the frame.
pub fn fills(q: Quick) -> bool {
    !matches!(q, Quick::Main | Quick::Sizes)
}
fn opens(q: Quick) -> Act {
    Act::Open(What::Quick(q))
}

/// The frame is as high as the screen, whatever is open.
pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    (W, crate::layout::tallest(st, ctx))
}
/// Whether the networks and devices are listed under their switches.
pub fn lists_networks(st: &State, ctx: Ctx) -> bool {
    now(st, ctx).1[Card::Links as usize][1] > 0.0
}

pub fn draw(ui: &mut Ui, q: Quick) {
    let a = ui.p.area();
    let (h, l) = now(ui.st, ui.ctx);
    let r = cards(h, a.inset(PAD, PAD));
    if !fills(q) {
        for c in Card::ALL {
            let i = *c as usize;
            ground(ui, r[i], *c);
            if q == Quick::Sizes {
                size_of(ui, *c, r[i], &l[i]);
            } else {
                face(ui, *c, r[i], &l[i]);
            }
        }
        // A thin line in the rim, that is the button when somebody comes near.
        let (label, name) = match q {
            Quick::Main => (due("Misure", "Sizes"), due("Cambia le misure delle card", "Change the sizes of the cards")),
            _ => (due("Fatto", "Done"), due("Fatto", "Done")),
        };
        let pill = rect(a.cx() - 39.0, a.bottom() - 23.0, 78.0, 21.0);
        ui.out.grip = Some((pill, label, q == Quick::Sizes));
        ui.spot(pill, name, 10.5, opens(if q == Quick::Main { Quick::Sizes } else { Quick::Main })).glow = None;
        return;
    }
    let full = a.inset(PAD, PAD);
    // Where its first line stands when it is closed: the card grows from there.
    let half = r[1].columns(2, AIR);
    let free = |c: Card| slack(c, &l[c as usize], h[c as usize]);
    let (from, shift) = match q {
        Quick::Wifi | Quick::Bluetooth => (half[(q == Quick::Bluetooth) as usize], free(Card::Links) + along(l[1][0], [26.0, 38.0, 38.0]) - 38.0),
        Quick::Power => (r[3], free(Card::Computer) + along(l[3][0], [23.0, 46.0, 46.0]) - 46.0),
        Quick::Tray => (r[4], free(Card::Tray)),
        Quick::Sound => (r[2], free(Card::Levels)),
        // The cover glides by itself, the rest of the music keeps its place.
        _ => (r[0], 0.0),
    };
    ui.out.hinge = Some(Hinge { from, to: full, shift, over: matches!(q, Quick::Music | Quick::Sound) });
    if q == Quick::Music {
        ground(ui, full, Card::Music);
    }
    ui.spot(full, due("Chiudi la card", "Close the card"), CARD, opens(Quick::Main)).glow = None;
    match q {
        Quick::Music => music(ui, rect(full.x, full.y, full.w, base(Card::Music, Span::Medium)), &[1.0, 0.0, 0.0, 0.0, 0.0]),
        Quick::Wifi => wifi(ui, rect(full.x, full.y, full.w, 76.0), 1.0),
        Quick::Bluetooth => bluetooth(ui, rect(full.x, full.y, full.w, 76.0), 1.0),
        Quick::Power => battery_and_load(ui, rect(full.x, full.y, full.w, 92.0)),
        Quick::Tray => tray_head(ui, rect(full.x, full.y, full.w, HEAD)),
        // All of it comes with `more`.
        _ => {}
    }
}
/// A closed card. All of it opens; what has a click of its own lies on top.
fn face(ui: &mut Ui, card: Card, r: Rect, l: &Look) {
    let tiles = if card == Card::Links { r.columns(2, AIR) } else { vec![r] };
    let pages: &[(Quick, &str)] = match card {
        Card::Music => &[(Quick::Music, due("Musica: prossimi brani e già sentiti", "Music: what comes next and what was played"))],
        Card::Links => &[(Quick::Wifi, due("Reti Wi-Fi", "Wi-Fi networks")), (Quick::Bluetooth, due("Dispositivi Bluetooth", "Bluetooth devices"))],
        Card::Levels => &[(Quick::Sound, due("Volume di ogni app, luce e altri comandi", "Volume of each app, brightness and more"))],
        Card::Computer => &[(Quick::Power, due("Processore, memoria ed energia", "Processor, memory and energy"))],
        Card::Tray => &[(Quick::Tray, due("App in background", "Apps in the background"))],
    };
    let details = match card {
        Card::Links => vec![wifi_now(ui.st), bluetooth_now(ui.st)].into_iter().map(|(_, name, sub)| format!("{name}: {sub}")).collect(),
        Card::Computer => {
            let (_, name, both) = computer_now(ui.st);
            vec![format!("{name} {} {both}", ui.st.battery.as_ref().map_or("", battery_line))]
        }
        Card::Tray => vec![tray_now(ui.st).0],
        _ => vec![String::new()],
    };
    for ((t, (q, name)), detail) in tiles.iter().zip(pages).zip(details) {
        ui.spot(*t, name, CARD, opens(*q)).detail = detail;
        ui.out.lit.push(*t);
    }
    inside(ui, card, r, l);
}
/// What is on a closed card.
fn inside(ui: &mut Ui, card: Card, r: Rect, l: &Look) {
    match card {
        Card::Music => music(ui, r, l),
        Card::Links => connections(ui, r, l),
        Card::Levels => levels(ui, r, l),
        Card::Computer => computer(ui, r, l),
        Card::Tray => background(ui, r, l),
    }
}
/// What an opened card shows under its first lines. It comes when the card has made room for it.
pub fn more(ui: &mut Ui, q: Quick) {
    let c = ui.c;
    let r = ui.p.area().inset(PAD, PAD);
    let under = |y: f32, side: f32| rect(r.x + side, r.y + y, r.w - side * 2.0, r.h - y - 8.0);
    match q {
        Quick::Music => {
            let mut list = under(base(Card::Music, Span::Medium), 6.0);
            words::tabs(ui, list.cut_top(words::TABS));
            if ui.st.words.tab {
                words::draw(ui, list);
            } else {
                ui.out.body = Some((list, songs(ui.st).iter().map(Song::height).sum::<f32>().max(1.0)));
            }
        }
        Quick::Wifi => wifi_list(ui, under(80.0, 8.0)),
        Quick::Bluetooth => blue_list(ui, under(80.0, 8.0)),
        // The volume, and under it all there is about the light.
        Quick::Sound => {
            // The apps keep the same room while they come and go.
            let [t, o, a, b, d] = sound_page(r.inset(14.0, 14.0), ui.st.sound.devices.len(), ui.st.fill[Card::Levels as usize].max(ui.st.sound.sessions.len()));
            ui.out.live = Some(t);
            match brightness(ui.st, ui.ctx) {
                Some(s) => {
                    let (level, monitor) = (s.level, s.monitor);
                    let v = t.columns(2, 10.0);
                    sea(ui, v[0]);
                    sun(ui, v[1], level, monitor);
                }
                None => sea(ui, t),
            }
            all_outputs(ui, o);
            ui.out.body = Some((rect(r.x + 12.0, a.y, r.w - 26.0, a.h), ui.st.sound.sessions.len().max(1) as f32 * APP));
            commands(ui, b);
            theme(ui, d, true);
        }
        Quick::Power => memory(ui, under(base(Card::Computer, Span::Medium), 16.0)),
        Quick::Tray => {
            let a = under(HEAD, 6.0);
            let n = tray(ui.st).len();
            if n == 0 {
                ui.center(due("Nessuna app in background", "No apps in the background"), a, 12.0, 400, c.dim);
            } else {
                ui.out.body = Some((a, n as f32 * ROW));
            }
        }
        _ => {}
    }
}
/// The page of volume and light, from top to bottom: the two pictures, the outputs, the apps, the commands, the theme.
/// The pictures take what the others leave, so that nothing stays empty on any screen.
fn sound_page(mut a: Rect, outputs: usize, apps: usize) -> [Rect; 5] {
    const LEAST: f32 = 170.0;
    let rows = outputs.max(1).div_ceil(2) as f32;
    let (mut out, mut cmd) = (if outputs > 4 { 32.0 } else { 50.0 }, 56.0);
    let rest = |out: f32, cmd: f32| a.h - (36.0 + 10.0) - (cmd * 2.0 + 8.0 + 12.0) - (rows * out + (rows - 1.0) * 7.0 + 12.0) - 8.0;
    let list = (apps.max(1) as f32).min(((rest(out, cmd) - LEAST) / APP).floor()).max(1.0) * APP;
    // On a tall screen the buttons get some of it too.
    let more = (rest(out, cmd) - list - 460.0).max(0.0);
    cmd += (more / 4.0).min(24.0);
    out += (more / 8.0).min(12.0);
    let top = a.cut_top(rest(out, cmd) - list);
    a.cut_top(12.0);
    let o = a.cut_top(rows * out + (rows - 1.0) * 7.0);
    a.cut_top(8.0);
    let l = a.cut_top(list);
    a.cut_top(12.0);
    let b = a.cut_top(cmd * 2.0 + 8.0);
    a.cut_top(10.0);
    [top, o, l, b, a]
}
/// Where the sea and the sun should stand.
pub fn tides(st: &State, ctx: Ctx) -> [f32; 2] {
    [if st.sound.muted { 0.0 } else { st.sound.volume }, brightness(st, ctx).map_or(0.0, |s| s.level)].map(|v| v.clamp(0.0, 1.0))
}
/// The top of a wave from side to side, and all that is under it.
fn water(r: Rect, y: f32, high: f32, phase: f32) -> String {
    let mut d = format!("M{:.1},{:.1}", r.x, r.bottom() + 1.0);
    let steps = (r.w / 5.0).ceil();
    for i in 0..=steps as i32 {
        let t = i as f32 / steps;
        d += &format!(" L{:.2},{:.2}", r.x + r.w * t, y + (t * 6.0 + phase).sin() * high);
    }
    d + &format!(" L{:.1},{:.1} Z", r.right(), r.bottom() + 1.0)
}
const TILE: f32 = 10.0;
/// The number, large, and what it is.
fn figure(ui: &Ui, r: Rect, number: &str, name: &str, col: Color) {
    ui.text(number, rect(r.x + 14.0, r.y + 8.0, r.w - 28.0, 50.0), 42.0, 400, col);
    ui.text(name, rect(r.x + 15.0, r.y + 56.0, r.w - 30.0, 18.0), 12.0, 400, col);
}
fn tall(ui: &mut Ui, r: Rect, label: &str, value: f32, slide: Slide) {
    let s = ui.spot(r, label, TILE, Act::Slide(slide));
    s.role = Role::Slider;
    (s.glow, s.value, s.tall) = (None, value, true);
}
/// The volume is a sea that rises.
fn sea(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    let set = tides(st, ui.ctx);
    let look = st.tide.unwrap_or(crate::tide::Look { level: set, ..Default::default() });
    let v = look.level[0];
    // Without a sound the sea is gone, waves and all.
    let high = (3.5 + 6.0 * look.push[0]) * (v * 12.0).min(1.0);
    // All the way up it fills the picture, waves and all.
    let y = r.bottom() + 4.0 - (r.h + 20.0) * v;
    let front = water(r, y + 6.0 * (v * 12.0).min(1.0), high, look.phase);
    let number = if st.sound.muted { due("Muto", "Muted").to_string() } else { format!("{:.0}", st.sound.volume * 100.0) };
    let name = "Volume";
    ui.p.fill(r, TILE, c.track);
    ui.p.inside(r, TILE, || {
        ui.p.vector(&water(r, y, high, look.phase * 0.8 + 2.2), (0.0, 0.0), None, AZZURRO);
        figure(ui, r, &number, name, c.text);
        ui.p.vector(&front, (0.0, 0.0), None, BLU);
        // What the water has reached is read in white, to the line of the wave.
        ui.p.inside_path(r, &front, || figure(ui, r, &number, name, WHITE));
    });
    tall(ui, r, "Volume", set[0], Slide::Volume);
    let m = rect(r.right() - 42.0, r.bottom() - 42.0, 34.0, 34.0);
    ui.p.fill(m, 8.0, if c.dark { INCHIOSTRO.alpha(0.55) } else { WHITE.alpha(0.88) });
    ui.p.icon(volume_glyph(st), m, 16.0, if c.dark { WHITE } else { INCHIOSTRO });
    ui.spot(m, due("Silenzia", "Mute"), 8.0, Act::Mute).role = Role::Toggle(st.sound.muted);
}
/// The brightness is a sun that rises, and with it comes the day.
fn sun(ui: &mut Ui, r: Rect, level: f32, monitor: isize) {
    let look = ui.st.tide.unwrap_or(crate::tide::Look { level: [0.0, level], ..Default::default() });
    let v = look.level[1];
    let sea = r.bottom() - 26.0;
    let y = sea - (sea - r.y - 36.0) * v;
    ui.p.fill_slant(r, TILE, NOTTE.0.mix(CELESTE.mix(BLU, 0.35), v), NOTTE.1.mix(CELESTE, v));
    ui.p.inside(r, TILE, || {
        ui.p.circle(r.right() - 38.0, y, 22.0, ARANCIO);
        let high = 3.5 + 5.0 * look.push[1];
        ui.p.vector(&water(r, sea, high, look.phase * 0.8 + 2.2), (0.0, 0.0), None, AZZURRO);
        ui.p.vector(&water(r, sea + 9.0, high, look.phase), (0.0, 0.0), None, BLU);
    });
    figure(ui, r, &format!("{:.0}", level * 100.0), due("Luce", "Light"), WHITE);
    tall(ui, r, due("Luminosità", "Brightness"), level, Slide::Brightness(monitor));
}
/// Where the sound comes out, two in a row; of a wireless one also how much charge it has.
fn all_outputs(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    let list = &st.sound.devices;
    if list.is_empty() {
        return ui.text(due("Nessuna uscita", "No output"), r, 12.0, 400, c.dim);
    }
    let rows = list.len().div_ceil(2);
    let h = (r.h - 7.0 * (rows - 1) as f32) / rows as f32;
    for (i, d) in list.iter().enumerate() {
        let line = rect(r.x, r.y + (i / 2) as f32 * (h + 7.0), r.w, h);
        // The last one of an odd number has the line for itself.
        let b = if i + 1 == list.len() && i % 2 == 0 { line } else { line.columns(2, 10.0)[i % 2] };
        let on = d.id == st.sound.device;
        lamp(ui, b, 8.0, on);
        let (ink, dim) = if on { (c.on_fire, c.on_fire.alpha(0.85)) } else { (c.text, c.dim) };
        let mut t = b.inset(12.0, 0.0);
        ui.p.icon(if d.headphones { '\u{E7F6}' } else { g::SPEAKER }, t.cut_left(18.0), 17.0, ink);
        t.cut_left(10.0);
        let name = plain_name(&d.name);
        let charge = st.net.devices.iter().find(|x| x.connected && !x.name.is_empty() && d.name.contains(&x.name)).and_then(|x| x.battery).filter(|_| h >= 44.0);
        match charge {
            Some(p) => {
                ui.text(name, rect(t.x, b.cy() - 17.0, t.w, 18.0), 12.0, 400, ink);
                ui.text(&format!("{p}%"), rect(t.x, b.cy() + 1.0, t.w, 15.0), 11.0, 400, dim);
            }
            None => ui.text(name, t, 12.0, 400, ink),
        }
        ui.spot(b, name, 8.0, Act::Output(d.id.clone())).role = Role::Radio(on);
    }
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

/// A card on the page where they get their sizes. It follows the finger, and what it shows comes
/// and goes with the room it has.
fn size_of(ui: &mut Ui, card: Card, r: Rect, l: &Look) {
    let c = ui.c;
    let mut out = std::mem::take(&mut ui.out);
    ui.p.clip(r);
    inside(ui, card, r, l);
    // Nothing of it moves by itself here, so the pictures are painted with the rest.
    for s in std::mem::take(&mut ui.out).sprites {
        draw_sprite(ui.p, &c, &s.draw, s.r);
    }
    ui.p.unclip();
    std::mem::swap(&mut ui.out, &mut out);
    let tiles = if card == Card::Links { r.columns(2, AIR) } else { vec![r] };
    for t in &tiles {
        ui.p.fill(*t, CARD, c.solid.alpha(0.72));
        ui.p.fill(rect(t.cx() - 18.0, if by_its_foot(card) { t.bottom() - 9.0 } else { t.y + 5.0 }, 36.0, 4.0), 2.0, c.accent);
    }
    let name = match card {
        Card::Music => due("Misura di Musica", "Size of Music"),
        Card::Links => due("Misura di Wi-Fi e Bluetooth", "Size of Wi-Fi and Bluetooth"),
        Card::Levels => due("Misura di Volume e luce", "Size of Volume and brightness"),
        Card::Computer => due("Misura di Batteria e PC", "Size of Battery and PC"),
        Card::Tray => due("Misura di App in background", "Size of Apps in the background"),
    };
    let is = ui.st.held.filter(|h| h.0 == card).map_or_else(|| spans(&ui.st.cfg.bar, room(ui.st, ui.ctx), caps(ui.st))[card as usize], |h| h.1);
    // The whole card can be taken; the line is on the edge that follows the finger.
    let s = ui.spot(r, name, 0.0, Act::Slide(Slide::Card(card)));
    s.role = Role::Slider;
    s.glow = None;
    s.value = is as usize as f32 / 2.0;
    let t = tiles[tiles.len() - 1];
    let g = rect(t.right() - 114.0, t.cy() - 13.0, 100.0, 28.0);
    ui.p.fill(g, 9.0, c.solid.alpha(0.9));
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
/// The column every card keeps to: a sign at the left.
fn sign(r: Rect, y: f32) -> Rect {
    rect(r.x + 5.0, y - 18.0, 36.0, 36.0)
}
/// Where what stands beside the sign begins.
const INDENT: f32 = 43.0;

fn music(ui: &mut Ui, r: Rect, l: &Look) {
    let st = ui.st;
    let (title, artist, playing) = match &st.track {
        Some(t) => (t.title.as_str(), t.artist.as_str(), t.playing),
        None => (due("Metti un po' di musica", "Put on some music"), "", false),
    };
    let dim = WHITE.alpha(0.82);
    let k = l[0];
    let list = l[1] * LINE + l[1].min(1.0) * 8.0;
    let (side, g) = (cover(r.h), grown(r.h));
    // One line, the cover beside the title, or the cover over it: each in the middle of the room it has.
    let free = |need: f32| ((r.h - need - list) / 2.0).max(0.0);
    let (d0, d1, d2) = (((r.h - 64.0) / 2.0).max(0.0), free(side + 28.0), free(300.0 + g));
    let (tx, ty) = (side + 28.0, d1 + 14.0 + (side - 104.0) / 2.0);
    let (large, mid) = ((k - 1.0).clamp(0.0, 1.0), (k * 2.0 - 1.0).clamp(0.0, 1.0));

    let big = 120.0 + g;
    let s = along(k, [44.0, side, big]);
    let pic = rect(r.x + along(k, [10.0, 14.0, (r.w - big) / 2.0]), r.y + along(k, [10.0 + d0, 14.0 + d1, 28.0 + d2]), s, s);
    // Beside a larger one there is no room for the others.
    seen(ui, large * (1.0 - g / 12.0).clamp(0.0, 1.0), |ui| beside(ui, pic));
    this_cover(ui, pic);

    let one = if st.track.is_some() { 55.0 } else { 17.0 };
    let bar = r.w - 18.0 - tx;
    let keys = (r.x + along(k, [r.w - 12.0 - one, tx + bar / 2.0 - 8.0, r.w / 2.0]), r.y + along(k, [32.0 + d0, ty + 81.0, 268.0 + g + d2]));
    let wide = along(k, [r.w - 12.0 - one * 2.0 - 71.0, r.w - 16.0 - tx, r.w - 32.0]);
    let (size, small) = (along(k, [13.0, 15.0, 15.0]), along(k, [11.0, 11.0, 12.0]));
    let middle = |ui: &Ui, t: &str, size: f32| (r.w - ui.p.measure(t, size, 400).min(r.w - 32.0)) / 2.0;
    let lone = if artist.is_empty() { 8.0 } else { 0.0 };
    let at = rect(r.x + along(k, [65.0, tx, middle(ui, title, 15.0)]), r.y + along(k, [13.0 + d0, ty - 2.0, 180.0 + g + d2]) + lone, wide + 1.0, 22.0);
    ui.text(title, at, size, 400, WHITE);
    let at = rect(r.x + along(k, [65.0, tx, middle(ui, artist, 12.0)]), r.y + along(k, [33.0 + d0, ty + 19.0, 202.0 + g + d2]), wide + 1.0, 16.0);
    ui.text(artist, at, small, 400, dim);

    if let Some(t) = st.track.as_ref().filter(|t| t.duration > 0.0) {
        let mut line = rect(r.x + along(k, [tx, tx, 16.0]), r.y + along(k, [50.0 + d0, ty + 42.0, 226.0 + g + d2]), along(k, [bar, bar, r.w - 32.0]), 14.0);
        seen(ui, mid, |ui| {
            let v = (t.now() / t.duration) as f32;
            ui.text(&minutes(t.now()), line.cut_left(32.0), 10.0, 400, dim);
            ui.right(&minutes(t.duration), line.cut_right(32.0), 10.0, 400, dim);
            let b = rect(line.x, line.cy() - 2.0, line.w, 4.0);
            ui.p.fill(b, 2.0, WHITE.alpha(0.25));
            ui.p.fill(rect(b.x, b.y, (b.w * v).max(4.0), 4.0), 2.0, WHITE);
            if t.can_seek {
                let s = ui.spot(line, due("A che punto è", "Position"), 0.0, Act::Slide(Slide::Seek));
                s.role = Role::Slider;
                s.glow = None;
                s.value = v;
            }
        });
    }
    song_keys(ui, keys, playing, along(k, [34.0, 40.0, 40.0]));
    if playing && k > 0.5 {
        ui.out.wave = Some((rect(r.right() - 42.0, keys.1 - 10.0, 26.0, 20.0), ARANCIO));
    }

    let top = r.y + along(k, [64.0 + d0, d1 + side + 24.0, 302.0 + g + d2]);
    let songs = coming(st);
    if songs.is_empty() {
        let a = rect(r.x + 16.0, top, r.w - 32.0, LINE);
        return seen(ui, l[1].min(1.0), |ui| ui.text(due("Qui compaiono i brani che senti", "The songs you hear appear here"), a, 11.0, 400, dim));
    }
    for (i, (s, at)) in songs.into_iter().enumerate() {
        let mut a = rect(r.x + 16.0, top + i as f32 * LINE, r.w - 32.0, LINE);
        seen(ui, (l[1] - i as f32).clamp(0.0, 1.0), |ui| {
            if let Some(n) = at {
                ui.spot(a.inset(-6.0, 1.0), &format!("{}, {}", s.title, s.artist), 9.0, Act::Skip(n));
            }
            ui.p.icon(if at.is_some() { '\u{EC4F}' } else { '\u{E81C}' }, a.cut_left(18.0), 14.0, dim);
            a.cut_left(10.0);
            let w = ui.p.measure(&s.artist, 11.0, 400).min(120.0) + 2.0;
            ui.right(&s.artist, a.cut_right(w), 11.0, 400, dim);
            a.cut_right(10.0);
            ui.text(&s.title, a, 12.0, 400, WHITE);
        });
    }
}
/// The songs after this one with how far away they are, or without any, those that were played.
fn coming(st: &State) -> Vec<(&crate::state::Song, Option<usize>)> {
    if !st.queue.is_empty() {
        return st.queue.iter().enumerate().map(|(i, s)| (s, Some(i + 1))).collect();
    }
    let was = if st.played.len() > st.heard.len() { &st.played } else { &st.heard };
    was.iter().map(|s| (s, None)).collect()
}
/// Back, play, forward around this point.
fn song_keys(ui: &mut Ui, (x, y): (f32, f32), playing: bool, side: f32) {
    let st = ui.st;
    let k = rect(x - side / 2.0, y - side / 2.0, side, side);
    ui.p.circle(x, y, side / 2.0, WHITE);
    ui.p.icon(if playing { g::PAUSE } else { g::PLAY }, k, side * 0.375, INCHIOSTRO);
    // With nothing playing there is nothing to skip.
    let play = if st.track.is_some() { Act::Media(Cmd::Toggle) } else { Act::Url("spotify:".into()) };
    ui.spot(k, due("Play o pausa", "Play or pause"), side / 2.0, play);
    let Some(t) = &st.track else { return };
    let far = side + 4.0;
    for (dx, gl, l, cmd, can) in [(-far, '\u{E892}', due("Brano precedente", "Previous"), Cmd::Prev, t.can_prev), (far, '\u{E893}', due("Brano successivo", "Next"), Cmd::Next, t.can_next)] {
        let b = k.offset(dx, 0.0);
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

/// The song before and the next beside this one, turned a little to it. Every cover keeps its name,
/// so it glides on when the song changes.
fn beside(ui: &mut Ui, now: Rect) {
    let st = ui.st;
    let dx = now.w * 0.9;
    let title = st.track.as_ref().map(|t| t.title.as_str());
    let last = st.heard.iter().chain(&st.played).find(|s| Some(s.title.as_str()) != title);
    let next = st.queue.first().filter(|s| last.is_none_or(|l| l.title != s.title) && Some(s.title.as_str()) != title);
    for (x, tilt, song, none) in [(-dx, 1.0, last, "song:before"), (dx, -1.0, next, "song:after")] {
        let key = song.map_or(none.into(), |s| format!("song:{}", s.title));
        ui.out.sprites.push(Sprite { key, r: now.offset(x, 0.0), draw: Drawn::Cover(song.and_then(|s| s.cover.clone()), false), magnify: false, tilt });
    }
    if let Some(t) = &st.track {
        for (x, can, cmd, l) in [(-dx, t.can_prev, Cmd::Prev, due("Brano precedente", "Previous")), (dx, t.can_next, Cmd::Next, due("Brano successivo", "Next"))] {
            if can {
                ui.spot(now.offset(x, 0.0), l, 14.0, Act::Media(cmd)).glow = None;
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

fn connections(ui: &mut Ui, r: Rect, l: &Look) {
    let tiles = r.columns(2, AIR);
    let y = slack(Card::Links, l, r.h);
    let high = along(l[0], [52.0, 76.0, 76.0]);
    let head = |t: Rect| rect(t.x, t.y + y, t.w, high);
    wifi(ui, head(tiles[0]), l[0]);
    bluetooth(ui, head(tiles[1]), l[0]);
    let list = |t: Rect| rect(t.x + 16.0, t.y + y + high + 2.0, t.w - 32.0, LINE);
    some_networks(ui, list(tiles[0]), l[1]);
    some_devices(ui, list(tiles[1]), l[1]);
}
/// Whether it is on, the network and how it is doing.
fn wifi_now(st: &State) -> (bool, String, &'static str) {
    let n = &st.net;
    match n.wifi {
        Some(false) => (false, due("Wi-Fi spento", "Wi-Fi off").to_string(), due("Spento", "Off")),
        _ if n.name.is_empty() => (n.wifi == Some(true), due("Nessuna rete", "No network").into(), due("Non connesso", "Not connected")),
        _ => (true, n.name.clone(), if n.online { due("Connesso", "Connected") } else { due("Senza internet", "No internet") }),
    }
}
fn wifi(ui: &mut Ui, r: Rect, k: f32) {
    let st = ui.st;
    let (on, name, sub) = wifi_now(st);
    let glyph = if st.net.wifi == Some(false) { g::WIFI[0] } else { net_glyph(st) };
    tile(ui, r, k, glyph, (&name, sub), on, Act::Wifi(st.net.wifi != Some(true)));
}
fn bluetooth_now(st: &State) -> (bool, String, &'static str) {
    let n = &st.net;
    let here: Vec<_> = n.devices.iter().filter(|d| d.connected).collect();
    let on = n.bluetooth == Some(true);
    let name = match (n.bluetooth, here.as_slice()) {
        (None, _) => due("Non c'è", "Not available").to_string(),
        (Some(false), _) => due("Bluetooth spento", "Bluetooth off").into(),
        (_, []) => "Bluetooth".into(),
        (_, [d]) => d.name.clone(),
        (_, [d, more @ ..]) => format!("{} +{}", d.name, more.len()),
    };
    let sub = if !on { due("Spento", "Off") } else if here.is_empty() { due("Niente collegato", "Nothing connected") } else { due("Collegato", "Connected") };
    (on, name, sub)
}
fn bluetooth(ui: &mut Ui, r: Rect, k: f32) {
    let (on, name, sub) = bluetooth_now(ui.st);
    tile(ui, r, k, g::BLUETOOTH, (&name, sub), on, Act::Bluetooth(!on));
}
/// The networks one could go to. One that wants a password opens the page, where it is asked for.
fn some_networks(ui: &mut Ui, a: Rect, rows: f32) {
    let (st, c) = (ui.st, ui.c);
    let mut others = st.net.networks.iter().filter(|w| !w.connected).peekable();
    if others.peek().is_none() {
        let why = match st.net.wifi {
            Some(true) if st.net.blocked => tr("Windows hides the network list"),
            Some(true) if st.net.networks.is_empty() => tr("Looking for networks…"),
            Some(true) => due("Nessun'altra rete", "No other network"),
            _ => tr("Wi-Fi is off"),
        };
        return seen(ui, rows.min(1.0), |ui| ui.text(why, a, 11.0, 400, c.dim));
    }
    for (i, w) in others.enumerate() {
        let mut r = a.offset(0.0, i as f32 * LINE);
        let act = if w.secure && !w.known { opens(Quick::Wifi) } else { Act::Connect(w.ssid.clone(), false) };
        seen(ui, (rows - i as f32).clamp(0.0, 1.0), |ui| {
            ui.spot(r.inset(-6.0, 1.0), &w.ssid, 9.0, act);
            ui.p.icon(g::WIFI[(w.signal as usize / 25).clamp(1, 4)], r.cut_left(18.0), 14.0, c.dim);
            r.cut_left(10.0);
            ui.text(&w.ssid, r, 11.0, 400, c.text);
        });
    }
}
fn some_devices(ui: &mut Ui, a: Rect, rows: f32) {
    let (st, c) = (ui.st, ui.c);
    let mut all: Vec<_> = st.net.devices.iter().collect();
    all.sort_by_key(|d| !d.connected);
    if all.is_empty() || st.net.bluetooth != Some(true) {
        let why = if st.net.bluetooth == Some(true) { due("Nessun dispositivo abbinato", "No paired devices") } else { tr("Bluetooth is off") };
        return seen(ui, rows.min(1.0), |ui| ui.text(why, a, 11.0, 400, c.dim));
    }
    for (i, d) in all.into_iter().enumerate() {
        let mut r = a.offset(0.0, i as f32 * LINE);
        seen(ui, (rows - i as f32).clamp(0.0, 1.0), |ui| {
            ui.p.icon(g::BLUETOOTH, r.cut_left(18.0), 14.0, if d.connected { c.accent } else { c.dim });
            r.cut_left(10.0);
            if let Some(b) = d.battery {
                ui.right(&format!("{b}%"), r.cut_right(34.0), 11.0, 400, c.dim);
            }
            ui.text(&d.name, r, 11.0, 400, if d.connected { c.text } else { c.dim });
        });
    }
}
/// A switch with what it is connected to. `k`: 0 only the name, 1 what it does under it.
fn tile(ui: &mut Ui, r: Rect, k: f32, glyph: char, (name, sub): (&str, &str), on: bool, act: Act) {
    let c = ui.c;
    let side = along(k, [30.0, 36.0, 36.0]);
    let b = rect(r.x + along(k, [11.0, 16.0, 16.0]), r.cy() - side / 2.0, side, side);
    let a = rect(b.right() + 12.0, r.cy(), r.right() - 10.0 - b.right() - 12.0, 0.0);
    ui.text(name, rect(a.x, a.y - 9.0 - 9.0 * k, a.w, 18.0), 12.0, 400, c.text);
    seen(ui, k, |ui| ui.text(sub, rect(a.x, a.y + 1.0, a.w, 16.0), 11.0, 400, c.dim));
    lamp(ui, b, side / 2.0, on);
    ui.p.icon(glyph, b, 16.0, if on { c.on_fire } else { c.text });
    let s = ui.spot(b, &format!("{name}: {}", if on { due("spegni", "turn off") } else { due("accendi", "turn on") }), side / 2.0, act);
    s.role = Role::Toggle(on);
    // Here a click switches instead of opening, and one sees it before.
    s.halo = true;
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
    if on && !st.net.blocked {
        // However high it grows, two networks stay above it.
        let h = st.speed.height.max(speed::REST).min((a.h - ROW * 2.0 - 8.0).max(speed::REST));
        speed::draw(ui, a.cut_bottom(h));
        a.cut_bottom(8.0);
    }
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
        ui.out.body = Some((a, devices::height(&st.net)));
    }
}
const ROW: f32 = 42.0;

/// «Headphones (Realtek Audio)»: the name of the maker says nothing, that of a headset does.
fn plain_name(n: &str) -> &str {
    let Some((before, inside)) = n.split_once(" (") else { return n };
    let maker = ["realtek", "high definition", "intel", "amd", "nvidia", "usb"].iter().any(|m| inside.to_lowercase().contains(m));
    if maker { before } else { inside.trim_end_matches(')') }
}

/// Volume and light: two sliders of one kind, one under the other, and between and under them as
/// much of the page as there is room for.
fn levels(ui: &mut Ui, r: Rect, l: &Look) {
    let (st, c) = (ui.st, ui.c);
    let [_, rows, a, b, d] = *l;
    let air = slack(Card::Levels, l, r.h);
    let mut y = r.y + 14.0 + air;
    volume(ui, rect(r.x, y, r.w, 26.0));
    y += 38.0 + air;
    seen(ui, a, |ui| outputs(ui, rect(r.x + INDENT, y - 3.0, r.w - INDENT - 14.0, 24.0)));
    y += a * (36.0 + air) - 2.0;
    if st.sound.sessions.is_empty() {
        seen(ui, rows.min(1.0), |ui| ui.text(nobody_plays(), rect(r.x + 16.0, y, r.w - 32.0, THIN), 11.0, 400, c.dim));
    }
    for (i, s) in st.sound.sessions.iter().enumerate() {
        seen(ui, (rows - i as f32).clamp(0.0, 1.0), |ui| app_volume(ui, rect(r.x + 10.0, y + i as f32 * THIN, r.w - 26.0, THIN), s));
    }
    y += rows * THIN + rows.min(1.0) * (8.0 + air) + 2.0;
    light(ui, rect(r.x, y, r.w, 26.0));
    y += 40.0 + air;
    seen(ui, b, |ui| commands(ui, rect(r.x + 14.0, y, r.w - 28.0, 76.0)));
    seen(ui, d, |ui| theme(ui, rect(r.x + 14.0, y + 84.0, r.w - 28.0, 34.0), false));
}
fn volume(ui: &mut Ui, line: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mute = sign(line, line.cy());
    ui.p.icon(volume_glyph(st), mute, 16.0, c.text);
    ui.spot(mute, due("Silenzia", "Mute"), 11.0, Act::Mute).role = Role::Toggle(st.sound.muted);
    level(ui, line, if st.sound.muted { 0.0 } else { st.sound.volume }, (st.sound.volume * 100.0).round(), "Volume", Slide::Volume);
}
fn light(ui: &mut Ui, line: Rect) {
    let (st, c) = (ui.st, ui.c);
    ui.p.icon(g::SUN, sign(line, line.cy()), 16.0, c.text);
    match brightness(st, ui.ctx) {
        Some(s) => level(ui, line, s.level, (s.level * 100.0).round(), due("Luminosità", "Brightness"), Slide::Brightness(s.monitor)),
        None => ui.text(due("Schermo", "Screen"), rect(line.x + INDENT, line.y, 200.0, line.h), 12.0, 400, c.dim),
    }
}
/// A slider with its number, beside the sign.
fn level(ui: &mut Ui, line: Rect, value: f32, number: f32, label: &str, slide: Slide) {
    let x = line.x + INDENT;
    knob(ui, rect(x, line.cy() - 11.0, line.right() - 46.0 - x, 22.0), value, label, slide);
    ui.right(&format!("{number}"), rect(line.right() - 44.0, line.y, 28.0, line.h), 12.0, 400, ui.c.text);
}
/// Where the sound comes out. Small words: it is chosen now and then, the slider is what one is here for.
fn outputs(ui: &mut Ui, row: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut list: Vec<_> = st.sound.devices.iter().collect();
    let on = |d: &smooth_platform::audio::Device| d.id == st.sound.device;
    if list.is_empty() {
        return ui.text(due("Nessuna uscita", "No output"), row, 11.0, 400, c.dim);
    }
    // One line, and the one in use is always on it.
    if let Some(i) = list.iter().position(|d| on(d)).filter(|i| *i > 2) {
        list.swap(2, i);
    }
    list.truncate(3);
    let most = (row.w - 6.0 * (list.len() - 1) as f32) / list.len() as f32;
    let mut x = row.x;
    for d in list {
        let name = plain_name(&d.name);
        let w = (ui.p.measure(name, 11.0, 400) + 22.0).min(most);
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
    if r.h >= APP {
        ui.right(&format!("{:.0}", s.volume * 100.0), r.cut_right(26.0), 12.0, 400, if s.muted { c.faint } else { c.text });
        r.cut_right(6.0);
    }
    knob(ui, rect(r.x, r.cy() - h / 2.0, r.w, h), if s.muted { 0.0 } else { s.volume }, &name, Slide::App(s.exe.clone()));
}

/// What else there is about the screen.
fn commands(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    // Signs without words; the name comes when the pointer rests on one. Three kinds that look
    // different, because they do different things: switches, ways into Windows, the theme. All
    // buttons are of one size. On the page there is room for their names, short ones.
    let h = (a.h - 8.0) / 2.0;
    let face = |ui: &Ui, r: Rect, gl: char, short: &str, on: bool| {
        let ink = if on { c.on_fire } else { c.text };
        if h < 50.0 {
            lamp(ui, r, 11.0, on);
            return ui.p.icon(gl, r, 16.0, ink);
        }
        lamp(ui, r, 8.0, on);
        ui.p.icon(gl, rect(r.x, r.cy() - 20.0, r.w, 20.0), 17.0, ink);
        ui.center(short, rect(r.x + 2.0, r.cy() + 3.0, r.w - 4.0, 16.0), 10.5, 400, ink);
    };
    let switches = [
        ('\u{E709}', due("Modalità aereo", "Airplane mode"), due("Aereo", "Airplane"), Switch::Airplane),
        ('\u{F08C}', due("Luce calda", "Night light"), due("Luce calda", "Night light"), Switch::NightLight),
        ('\u{E755}', due("Blocco rotazione", "Rotation lock"), due("Rotazione", "Rotation"), Switch::RotationLock),
        ('\u{E704}', "Hotspot", "Hotspot", Switch::Hotspot),
    ];
    for (r, (gl, name, short, w)) in a.cut_top(h).columns(4, 8.0).into_iter().zip(switches) {
        let on = st.switches.get(w);
        face(ui, r, gl, short, on);
        let s = ui.spot(r, name, if h < 50.0 { 11.0 } else { 8.0 }, Act::Switch(w, !on));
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
    for (r, (gl, name, url)) in a.cut_top(h).columns(4, 8.0).into_iter().zip(doors) {
        face(ui, r, gl, name, false);
        ui.spot(r, name, if h < 50.0 { 11.0 } else { 8.0 }, Act::Url(url.into())).tip = Some(name.into());
    }
}
/// Light or dark: a groove with a sun and a moon, and the one that is on lies on top. Orange and
/// blue like day and night, so it is not taken for one more switch.
fn theme(ui: &mut Ui, r: Rect, words: bool) {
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
        if words {
            let word = if light { due("Chiaro", "Light") } else { due("Scuro", "Dark") };
            let w = ui.p.measure(word, 12.0, 400) + 1.0;
            let mut l = r.center(w + 24.0, r.h);
            ui.p.icon(gl, l.cut_left(16.0), 15.0, if on { col } else { c.dim });
            l.cut_left(8.0);
            ui.text(word, l, 12.0, 400, if on { c.text } else { c.dim });
        } else {
            ui.p.icon(gl, r, 16.0, if on { col } else { c.dim });
        }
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

fn computer(ui: &mut Ui, r: Rect, l: &Look) {
    let st = ui.st;
    let [k, rows, modes, ..] = *l;
    let y = r.y + slack(Card::Computer, l, r.h);
    seen(ui, 1.0 - k * 2.0, |ui| computer_line(ui, rect(r.x, y, r.w, HEAD)));
    seen(ui, k * 2.0 - 1.0, |ui| battery_and_load(ui, rect(r.x, y, r.w, 92.0)));
    let y = y + along(k, [HEAD, 92.0, 92.0]) - 2.0;
    for (i, p) in st.top.iter().enumerate() {
        seen(ui, (rows - i as f32).clamp(0.0, 1.0), |ui| hungry(ui, rect(r.x + 16.0, y + i as f32 * LINE, r.w - 32.0, LINE), p));
    }
    seen(ui, modes, |ui| choose_mode(ui, rect(r.x + 16.0, y + rows * LINE + 5.0, r.w - 32.0, 28.0)));
}
/// A sign, the charge, and how busy it is.
fn computer_now(st: &State) -> (char, String, String) {
    let (glyph, name) = match &st.battery {
        Some(b) => ((if b.plugged { g::CHARGING } else { g::BATTERY })[(b.percent as usize / 10).min(10)], format!("{}%", b.percent)),
        None => (g::CPU, "PC".into()),
    };
    (glyph, name, format!("CPU {:.0}%   RAM {:.0}%", st.stats.cpu * 100.0, st.stats.mem_used as f32 / st.stats.mem_total.max(1) as f32 * 100.0))
}
/// All of it in one line.
fn computer_line(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut a = rect(r.x + INDENT, r.y, r.w - INDENT - 16.0, r.h);
    let (glyph, name, both) = computer_now(st);
    let w = ui.p.measure(&both, 11.0, 400) + 2.0;
    ui.right(&both, a.cut_right(w), 11.0, 400, c.dim);
    a.cut_right(8.0);
    ui.p.icon(glyph, sign(r, r.cy()), 18.0, c.text);
    let w = ui.p.measure(&name, 14.0, 400) + 2.0;
    ui.text(&name, a.cut_left(w), 14.0, 400, c.text);
    a.cut_left(8.0);
    ui.text(st.battery.as_ref().map_or("", battery_line), a, 11.0, 400, c.dim);
}
/// The battery large, and beside it how busy the computer is.
fn battery_and_load(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    a.cut_right(16.0);
    if let Some(b) = &st.battery {
        let mut p = a.cut_left(196.0);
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
    a.cut_left(16.0);
    let mut two = a.center(a.w, 55.0);
    for (name, v) in [("CPU", st.stats.cpu), ("RAM", st.stats.mem_used as f32 / st.stats.mem_total.max(1) as f32)] {
        let mut t = two.cut_top(17.0);
        ui.right(&format!("{:.0}%", v * 100.0), t.cut_right(44.0), 12.0, 400, c.text);
        ui.text(name, t, 11.0, 400, c.dim);
        two.cut_top(1.0);
        let b = two.cut_top(5.0);
        ui.p.fill(b, 2.5, c.track);
        ui.p.fill(rect(b.x, b.y, (b.w * v).clamp(6.0, b.w), 5.0), 2.5, c.accent);
        two.cut_top(9.0);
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
    let foot = a.cut_bottom(34.0);
    a.cut_bottom(8.0);
    // The minute and the disks take what they need, the programs what is left.
    let below = a.cut_bottom(power::height(st).min(a.h - APP * 2.0));
    for p in st.top.iter().take((a.h / APP) as usize) {
        hungry(ui, a.cut_top(APP), p);
    }
    power::draw(ui, rect(below.x, a.y + 6.0, below.w, below.bottom() - a.y - 6.0));
    choose_mode(ui, foot);
}
fn choose_mode(ui: &mut Ui, mut a: Rect) {
    let Some(m) = ui.st.mode else { return };
    for (x, name) in [(Mode::Performance, due("Prestazioni", "Performance")), (Mode::Balanced, due("Bilanciata", "Balanced")), (Mode::Efficiency, due("Efficiente", "Efficient"))] {
        let w = ui.p.measure(name, 11.0, 400) + 18.0;
        choice(ui, a.cut_right(w).center(w, 24.0), name, x == m, Act::Mode(x));
        a.cut_right(6.0);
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

fn background(ui: &mut Ui, r: Rect, l: &Look) {
    let (st, c) = (ui.st, ui.c);
    let [_, rows, icons, ..] = *l;
    let y = r.y + slack(Card::Tray, l, r.h);
    tray_head(ui, rect(r.x, y, r.w, HEAD));
    let list = tray(st);
    seen(ui, icons, |ui| {
        for (k, i) in list.iter().take(10).enumerate() {
            tray_icon(ui, *i, rect(r.x + 7.0 + k as f32 * 33.0, y + 43.0, 32.0, 32.0));
        }
    });
    for (n, i) in list.into_iter().enumerate() {
        let mut l = rect(r.x + 16.0, y + HEAD + n as f32 * LINE, r.w - 32.0, LINE);
        seen(ui, (rows - n as f32).clamp(0.0, 1.0), |ui| {
            let b = st.behind(i);
            let name = b.map_or_else(|| tray_label(st, i), |b| b.name.clone());
            ui.spot(l.inset(-6.0, 1.0), &name, 9.0, Act::Tray(i)).alt = Act::TrayMenu(i);
            ui.picture(&IconRef::File(format!("tray:{i}")), l.cut_left(18.0).center(16.0, 16.0));
            l.cut_left(10.0);
            if let Some(b) = b {
                ui.right(&bytes(b.memory), l.cut_right(70.0), 11.0, 400, c.dim);
            }
            ui.text(&name, l, 11.0, 400, c.text);
        });
    }
}
/// How many there are and how much memory they take.
fn tray_now(st: &State) -> (String, String) {
    let list = tray(st);
    let title = match list.len() {
        1 => due("1 app in background", "1 app in the background").to_string(),
        n => format!("{n} {}", due("app in background", "apps in the background")),
    };
    let all: u64 = list.iter().filter_map(|i| st.behind(*i)).map(|b| b.memory).sum();
    (title, if all > 0 { bytes(all) } else { String::new() })
}
fn tray_head(ui: &mut Ui, r: Rect) {
    let (title, value) = tray_now(ui.st);
    head(ui, r, '\u{E74C}', &title, &value);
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
        Quick::Bluetooth => devices::list(ui, a),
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

    fn state(fill: [usize; 5]) -> State {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        st.fill = fill;
        st
    }
    fn on(h: f32) -> Ctx {
        Ctx { apps: 10, monitor: 1, w: 1920.0, h }
    }
    fn every_mix() -> impl Iterator<Item = Bar> {
        (0..3usize.pow(5)).map(|n| {
            let mut bar = Bar::default();
            for (i, c) in Card::ALL.iter().enumerate() {
                bar.resize(*c, Span::ALL[n / 3usize.pow(i as u32) % 3]);
            }
            bar
        })
    }
    const SCREENS: [f32; 13] = [640.0, 672.0, 720.0, 768.0, 864.0, 900.0, 1067.0, 1080.0, 1152.0, 1440.0, 1600.0, 1920.0, 2160.0];
    const FILLS: [[usize; 5]; 4] = [[2, 2, 1, 6, 0], [2, 2, 1, 6, 1], [4, 3, 3, 6, 3], [10, 8, 5, 6, 12]];

    /// Nothing of the page of the volume lies on something else, and nothing stays empty.
    #[test]
    fn the_page_of_the_volume_fills_every_screen() {
        for screen in SCREENS {
            let a = rect(0.0, 0.0, 330.0, room(&state(FILLS[0]), on(screen)) + AIR * 4.0 - 28.0);
            for (outputs, apps) in [(0, 0), (1, 1), (2, 3), (3, 4), (6, 12)] {
                let p = sound_page(a, outputs, apps);
                assert!(p[0].h >= 120.0 && p[2].h >= APP && (p[4].h - 36.0).abs() < 0.1, "{screen} {outputs} {apps} {p:?}");
                assert!(p.windows(2).all(|w| w[0].bottom() < w[1].y) && (p[4].bottom() - a.bottom()).abs() < 0.1, "{screen} {p:?}");
            }
        }
    }
    /// Every screen, every mix of sizes, with little and with much to show.
    #[test]
    fn the_cards_always_fill_the_screen_and_what_they_show_fits() {
        for fill in FILLS {
            let st = state(fill);
            for (screen, bar) in SCREENS.iter().flat_map(|s| every_mix().map(move |b| (*s, b))) {
                let h = heights(&st, &bar, on(screen));
                assert!((h.iter().sum::<f32>() - room(&st, on(screen))).abs() < 0.1, "{screen} {fill:?} {:?}: {h:?}", bar.cards);
                for c in Card::ALL {
                    let (h, i) = (h[*c as usize], *c as usize);
                    let l = look(&st, *c, h);
                    let rows = l[1] * if *c == Card::Levels { THIN } else { LINE };
                    let need = match c {
                        Card::Music => [64.0, cover(h) + 28.0, 300.0 + grown(h)][l[0] as usize] + rows,
                        Card::Links => [52.0, 70.0][l[0] as usize] + rows,
                        Card::Levels => 92.0 + l[2] * 30.0 + rows + l[3] * 90.0 + l[4] * 42.0,
                        Card::Computer => [46.0, 80.0][l[0] as usize] + rows + l[2] * 36.0,
                        Card::Tray => 46.0 + l[2] * 28.0 + rows,
                    };
                    assert!(h >= HEIGHTS[i][0].min(caps(&st)[i]) - 0.1 && need <= h + 0.1, "{screen} {fill:?} {c:?} {h}: {l:?} needs {need}");
                }
            }
        }
    }
    #[test]
    fn a_larger_size_is_never_lower() {
        for (fill, screen) in FILLS.iter().flat_map(|f| SCREENS.map(|s| (*f, s))) {
            let st = state(fill);
            for (bar, c) in every_mix().flat_map(|b| Card::ALL.iter().map(move |c| (b.clone(), *c))) {
                let h = [Span::Small, Span::Medium, Span::Large].map(|s| {
                    let mut b = bar.clone();
                    b.resize(c, s);
                    heights(&st, &b, on(screen))[c as usize]
                });
                assert!(h[0] <= h[1] + 0.1 && h[1] <= h[2] + 0.1, "{screen} {fill:?} {c:?} {:?}: {h:?}", bar.cards);
            }
        }
    }
    #[test]
    fn a_held_card_is_where_the_finger_is_and_the_others_leave_no_gap() {
        for (fill, screen) in FILLS.iter().flat_map(|f| [640.0, 720.0, 1080.0, 1600.0].map(|s| (*f, s))) {
            let st = state(fill);
            for (bar, c) in every_mix().step_by(7).flat_map(|b| Card::ALL.iter().map(move |c| (b.clone(), *c))) {
                let from = heights(&st, &bar, on(screen));
                assert!(hold(&st, on(screen), from, c, from[c as usize]).iter().zip(from).all(|(a, b)| (a - b).abs() < 0.1));
                for y in [0.0, 60.0, 101.5, 180.0, 299.0, 900.0] {
                    let h = hold(&st, on(screen), from, c, y);
                    assert!((h.iter().sum::<f32>() - room(&st, on(screen))).abs() < 0.1, "{screen} {fill:?} {c:?} at {y}: {from:?} {h:?}");
                    assert!(h.iter().enumerate().all(|(i, h)| *h >= HEIGHTS[i][0].min(from[i]) - 0.1), "{screen} {c:?} at {y}: {h:?}");
                }
                // As long as those beyond the edge have something to give, it is exactly under the finger.
                let h = hold(&st, on(screen), from, c, from[c as usize] - 1.0);
                assert!((h[c as usize] - from[c as usize]).abs() <= 1.1);
            }
        }
    }
    #[test]
    fn the_edge_of_a_held_card_follows_the_finger() {
        let st = state(FILLS[2]);
        let from = heights(&st, &Bar::default(), on(1080.0));
        for c in Card::ALL {
            let i = *c as usize;
            for by in [-20.0, 20.0] {
                let h = hold(&st, on(1080.0), from, *c, from[i] + by);
                let beyond = |h: &[f32; 5]| if by_its_foot(*c) { h[i + 1..].iter().sum::<f32>() } else { h[..i].iter().sum() };
                // It stops at the most it has to show.
                let by = by.min(caps(&st)[i] - from[i]);
                assert!((beyond(&from) - beyond(&h) - by).abs() < 0.1 && (h[i] - from[i] - by).abs() < 0.1, "{c:?} by {by}: {from:?} {h:?}");
            }
        }
    }
    #[test]
    fn a_touch_never_changes_the_size() {
        for (fill, screen) in FILLS.iter().flat_map(|f| SCREENS.map(|s| (*f, s))) {
            let mut st = state(fill);
            for (bar, c) in every_mix().step_by(5).flat_map(|b| Card::ALL.iter().map(move |c| (b.clone(), *c))) {
                st.cfg.bar = bar;
                st.cfg.bar.resize(c, st.cfg.bar.span(c));
                let h = heights(&st, &st.cfg.bar, on(screen))[c as usize];
                assert_eq!(nearest(&st, on(screen), c, h), st.cfg.bar.span(c), "{screen} {fill:?} {c:?}");
            }
        }
    }
    #[test]
    fn a_floating_panel_leaves_the_bar_free() {
        for (screen, magnify) in SCREENS.iter().flat_map(|s| [(*s, false), (*s, true)]) {
            let mut st = state(FILLS[2]);
            (st.cfg.bar.floating_panels, st.cfg.bar.magnify) = (true, magnify);
            let s = size(&st, on(screen));
            assert_eq!(crate::layout::popover(&st, on(screen), rect(1700.0, screen - 48.0, 100.0, 40.0), s).h, s.1);
            for bar in every_mix() {
                assert!((heights(&st, &bar, on(screen)).iter().sum::<f32>() - room(&st, on(screen))).abs() < 0.1);
            }
        }
    }
    #[test]
    fn a_card_let_go_heads_for_the_nearest_size() {
        let mut st = state(FILLS[2]);
        for c in Card::ALL {
            for s in Span::ALL {
                st.cfg.bar = Bar::default();
                st.cfg.bar.resize(*c, *s);
                let h = heights(&st, &st.cfg.bar, on(1080.0));
                let to = nearest(&st, on(1080.0), *c, h[*c as usize]);
                st.cfg.bar.resize(*c, to);
                assert!((heights(&st, &st.cfg.bar, on(1080.0))[*c as usize] - h[*c as usize]).abs() < 0.1);
                assert_eq!(span_at(*s as usize as f32 / 2.0), *s);
            }
        }
    }
    #[test]
    fn what_was_not_touched_for_longest_gives_way() {
        let mut bar = Bar::default();
        let caps = [900.0; 5];
        assert_eq!(spans(&bar, 612.0, caps), [Span::Medium; 5]);
        bar.resize(Card::Music, Span::Large);
        bar.resize(Card::Levels, Span::Large);
        assert_eq!(spans(&bar, 612.0, caps), [Span::Medium, Span::Medium, Span::Large, Span::Medium, Span::Medium]);
    }
    #[test]
    fn the_maker_of_a_sound_card_is_no_name() {
        assert_eq!(plain_name("Altoparlanti (Realtek(R) Audio)"), "Altoparlanti");
        assert_eq!(plain_name("Cuffie (Buds Pro)"), "Buds Pro");
        assert_eq!(plain_name("HDMI"), "HDMI");
    }
}
