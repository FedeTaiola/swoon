//! Where the islands of one screen go.
use crate::state::State;
use crate::ui::Ctx;
use crate::views::assist::REST;
use crate::views::bar;
use smooth_compose::painter::Shared;
use smooth_core::config::{Edge, Island};
use smooth_core::layout::{fit_apps, grow, Item, Placed};
use smooth_core::{rect, Rect};
use std::cmp::Ordering;

pub const GAP: f32 = 8.0;
/// Between the pill and the apps: close to the Windows button, but a thing of its own.
pub const NEAR: f32 = 6.0;
pub const MARGIN: f32 = 8.0;
/// The strip kept free for the bar.
pub const STRIP: f32 = bar::H + MARGIN * 2.0 - 4.0;

/// The bar in one piece, a little over the edges of the screen: only its two inner corners show, round
/// like those of the windows above it.
pub fn plate(st: &State, ctx: Ctx) -> Rect {
    let y = if st.cfg.bar.edge == Edge::Bottom { ctx.h - STRIP } else { -PLATE_CORNER - 1.0 };
    rect(-1.0, y, ctx.w + 2.0, STRIP + PLATE_CORNER + 1.0)
}
pub const PLATE_CORNER: f32 = 8.0;

/// The thin line half way between the mark and the Windows button. `apps`: where those are.
pub fn thread(apps: Rect) -> Rect {
    rect(apps.x + 5.0, apps.y + bar::H / 2.0 - 10.0, 1.0, 18.0)
}

/// Places in units of the interface, on a screen of `w`×`h` such units. Fills in `ctx.apps`.
/// `grown`: an island that has turned into a panel of that size; the others make room for it.
pub fn islands(st: &State, sh: &Shared, ctx: &mut Ctx, grown: Option<(Island, (f32, f32))>) -> Vec<(Island, Rect)> {
    let order = &st.cfg.bar.order;
    let mid = order.iter().position(|i| *i == Island::Apps).unwrap_or(0);
    let mut items: Vec<_> = order.iter().map(|i| Item { kind: *i, w: if *i == Island::Apps { 0.0 } else { bar::size(st, sh, *ctx, *i).0 } }).collect();
    // The pill at rest: the others are placed as if it never spoke, so the Windows button does not move.
    items.iter_mut().filter(|i| i.kind == Island::Pill).for_each(|i| i.w = REST);
    // Keep the user's position in the order even when all favourite apps are closed.
    items.retain(|i| i.kind != Island::Tray || i.w > 0.0);
    // The apps take what the others leave.
    let n = st.tasks_on(ctx.monitor).len();
    loop {
        let others: f32 = items.iter().filter(|i| i.kind != Island::Apps).map(|i| i.w + GAP).sum();
        let (least, room) = (2.0 * bar::PAD + bar::SLOT, ctx.w - MARGIN * 2.0 - others);
        ctx.apps = fit_apps(n, bar::SLOT, least, room);
        if ctx.apps >= n.min(4) && room >= least {
            break;
        }
        // Too tight: apps matter more than the widgets, and those furthest from the pill go first.
        let far = |i: &Item<Island>| order.iter().position(|o| *o == i.kind).unwrap_or(mid).abs_diff(mid);
        let Some(out) = items.iter().filter(|i| !i.kind.fixed()).max_by_key(|i| far(i)).map(|i| i.kind) else { break };
        items.retain(|i| i.kind != out);
    }
    for i in items.iter_mut().filter(|i| i.kind == Island::Apps) {
        i.w = bar::size(st, sh, *ctx, Island::Apps).0;
    }
    // Three groups: what comes before the apps stands at the left edge, what comes after at the right one, the apps in the middle of the screen.
    let at = items.iter().position(|i| i.kind == Island::Apps).unwrap_or(0);
    let mut placed = vec![];
    let mut x = MARGIN;
    for i in &items[..at] {
        placed.push(Placed { kind: i.kind, x, w: i.w });
        x += i.w + GAP;
    }
    let mut right = ctx.w - MARGIN - items[at + 1..].iter().map(|i| i.w + GAP).sum::<f32>();
    let w = items[at].w;
    placed.push(Placed { kind: Island::Apps, x: ((ctx.w - w) / 2.0).round().min(right - w).max(x), w });
    for i in &items[at + 1..] {
        right += GAP;
        placed.push(Placed { kind: i.kind, x: right, w: i.w });
        right += i.w;
    }
    let wish = match grown {
        Some((Island::Pill, s)) => s.0,
        _ => bar::size(st, sh, *ctx, Island::Pill).0,
    };
    let fits = speak(&mut placed, wish, bar::least(st, sh));
    if let Some((i, s)) = grown.filter(|g| g.0 != Island::Pill || !fits) {
        // A panel keeps the edge its island stands at.
        let hold = match placed.iter().position(|p| p.kind == i).unwrap_or(at).cmp(&at) {
            _ if i == Island::Pill => 1.0,
            Ordering::Less => 0.0,
            Ordering::Equal => 0.5,
            Ordering::Greater => 1.0,
        };
        // The smaller gap: with the other one the apps would jump away from the pill.
        placed = grow(&placed, i, s.0, hold, ctx.w, NEAR, MARGIN);
    }
    let bottom = st.cfg.bar.edge == Edge::Bottom;
    let line = if bottom { ctx.h - MARGIN - bar::H / 2.0 } else { MARGIN + bar::H / 2.0 };
    let place = |p: Placed<Island>| {
        let h = match grown {
            Some((i, s)) if i == p.kind => s.1,
            _ => bar::H,
        };
        // Panels grow away from the edge.
        (p.kind, rect(p.x, if bottom { line + bar::H / 2.0 - h } else { line - bar::H / 2.0 }, p.w, h))
    };
    placed.into_iter().map(place).collect()
}

/// Stand the pill right beside the apps and let it grow to the left until it is `wish` wide. What stands there makes
/// room: first the tools, down to `least`, then the islands that could be switched off, the outermost first.
/// `false` when all of that is not enough; then the pill takes what there is.
fn speak(row: &mut Vec<Placed<Island>>, wish: f32, least: f32) -> bool {
    let place = |row: &[Placed<Island>], k| row.iter().position(|p| p.kind == k);
    let (Some(pill), Some(apps)) = (place(row, Island::Pill), place(row, Island::Apps)) else { return false };
    if pill > apps {
        return false;
    }
    let right = row[apps].x - NEAR;
    let mut before: Vec<_> = row.drain(..=pill).take(pill).collect();
    let narrow = |p: &Placed<Island>| if p.kind == Island::Status { p.w.min(least) } else { p.w };
    let left = |b: &[Placed<Island>]| right - MARGIN - b.iter().map(|p| narrow(p) + GAP).sum::<f32>();
    while left(&before) < wish {
        let Some(out) = before.iter().position(|p| !p.kind.fixed()) else { break };
        before.remove(out);
    }
    let w = wish.min(left(&before)).max(REST);
    let mut spare = left(&before) - w;
    let mut x = MARGIN;
    for p in &mut before {
        let to = p.w.min(narrow(p) + spare.max(0.0));
        spare -= to - narrow(p);
        (p.x, p.w) = (x, to);
        x += to + GAP;
    }
    before.push(Placed { kind: Island::Pill, x: right - w, w });
    row.splice(0..0, before);
    w >= wish
}

/// The scale of the interface on a screen of `w`×`h` pixels: what Windows says, but never so big that Start or the
/// columns would not fit.
pub fn scale(wanted: f32, w: i32, h: i32) -> f32 {
    wanted.min(w as f32 / LEAST.0).min(h as f32 / LEAST.1).max(0.5)
}
const LEAST: (f32, f32) = (820.0, 640.0);

/// How far from the edge of the screen a panel stays that keeps the whole row clear.
fn clear_of_bar(st: &State) -> f32 {
    MARGIN + bar::H + if st.cfg.bar.magnify { 16.0 } else { 10.0 }
}
/// How high a side panel can be: as the screen, but one that floats leaves the bar free.
pub fn tallest(st: &State, ctx: Ctx) -> f32 {
    ctx.h - MARGIN - if st.cfg.bar.floating_panels { clear_of_bar(st) } else { MARGIN }
}
/// Keep the whole row clear.
pub fn popover(st: &State, ctx: Ctx, from: Rect, size: (f32, f32)) -> Rect {
    let inset = clear_of_bar(st);
    let w = size.0.min((ctx.w - 2.0 * MARGIN).max(1.0));
    let h = size.1.min((ctx.h - inset - MARGIN).max(1.0));
    let x = (from.cx() - w / 2.0).clamp(MARGIN, (ctx.w - w - MARGIN).max(MARGIN));
    let y = if st.cfg.bar.edge == Edge::Bottom { ctx.h - inset - h } else { inset };
    rect(x, y, w, h)
}

/// A panel of size `s` that floats next to `from`, away from the edge.
pub fn above(st: &State, ctx: Ctx, from: Rect, s: (f32, f32), gap: f32) -> Rect {
    let x = (from.cx() - s.0 / 2.0).clamp(MARGIN, (ctx.w - s.0 - MARGIN).max(MARGIN));
    let bottom = ctx.h - MARGIN - bar::H;
    let y = if st.cfg.bar.edge == Edge::Bottom { from.y.min(bottom + 3.0) - gap - s.1 } else { from.bottom().max(MARGIN + bar::H - 3.0) + gap };
    rect(x, y.clamp(MARGIN, (ctx.h - s.1 - MARGIN).max(MARGIN)), s.0, s.1)
}
/// A menu at a point: beside the pointer, or next to the bar, never off the screen.
pub fn at(st: &State, ctx: Ctx, x: f32, y: f32, s: (f32, f32)) -> Rect {
    let bottom = st.cfg.bar.edge == Edge::Bottom;
    if if bottom { y > ctx.h - STRIP } else { y < STRIP } {
        return above(st, ctx, rect(x, if bottom { ctx.h - STRIP } else { STRIP }, 0.0, 0.0), s, 4.0);
    }
    let top = if y + s.1 > ctx.h - MARGIN { y - s.1 } else { y };
    rect(x.clamp(MARGIN, (ctx.w - s.0 - MARGIN).max(MARGIN)), top.clamp(MARGIN, (ctx.h - s.1 - MARGIN).max(MARGIN)), s.0, s.1)
}
pub fn middle(ctx: Ctx, s: (f32, f32)) -> Rect {
    rect(((ctx.w - s.0) / 2.0).round(), ((ctx.h - s.1) / 2.0 - 12.0).max(MARGIN).round(), s.0, s.1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_compose::Gfx;
    fn screen(w: f32, h: f32) -> (Ctx, State) {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        (Ctx { apps: 0, monitor: 0, w, h }, State::new(Default::default(), look))
    }
    fn shared() -> Shared {
        Gfx::fonts().unwrap()
    }
    #[test]
    fn tray_only_takes_space_for_visible_pins() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1920.0, 1080.0);
        let original = islands(&st, &sh, &mut ctx, None);
        st.cfg.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(islands(&st, &sh, &mut ctx, None), original);
        let mut icon = smooth_platform::tray::Icon::default();
        icon.pin_key = "app:chat:1".into();
        icon.image = Some(smooth_platform::image::Pixels { w: 1, h: 1, bgra: vec![255; 4] }.into());
        st.tray.push(icon);
        let shown = islands(&st, &sh, &mut ctx, None);
        assert!(shown.iter().any(|(i, r)| *i == Island::Tray && r.w > 0.0));
        st.tray[0].hidden = true;
        assert_eq!(islands(&st, &sh, &mut ctx, None), original);
        st.tray[0].hidden = false;
        assert_eq!(islands(&st, &sh, &mut ctx, None), shown);
        for i in 2..=30 {
            let mut other = st.tray[0].clone();
            other.pin_key = format!("app:chat:{i}");
            st.cfg.bar.toggle_tray_pin(&other.pin_key);
            st.tray.push(other);
        }
        let width = bar::size(&st, &sh, ctx, Island::Tray).0;
        assert!(width > 42.0 && width <= ctx.w * 0.2);
    }

    #[test]
    fn neighbours_make_room_for_an_open_panel() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (2560.0, 1440.0), (1366.0, 768.0), (1080.0, 1920.0)] {
            for grown in [None, Some((Island::Pill, (456.0, 700.0))), Some((Island::Clock, (456.0, 700.0))), Some((Island::Status, (384.0, 500.0)))] {
                let (mut ctx, st) = screen(w, h);
                let v = islands(&st, &sh, &mut ctx, grown);
                assert!(v.iter().any(|i| i.0 == Island::Pill));
                if let Some((i, s)) = grown {
                    let r = v.iter().find(|x| x.0 == i).unwrap().1;
                    assert_eq!((r.w, r.h), s);
                }
                for (i, r) in &v {
                    assert!(r.x >= 0.0 && r.right() <= w && r.y >= 0.0 && r.bottom() <= h, "{i:?} {r:?} on {w}x{h}");
                }
            }
        }
    }
    #[test]
    fn cards_keep_their_measure_and_never_overlap() {
        let sh = shared();
        for (w, h) in [(820.0, 640.0), (1093.0, 614.0), (1280.0, 720.0), (1366.0, 768.0), (1920.0, 1080.0), (2560.0, 1440.0), (3440.0, 1440.0), (3840.0, 2160.0)] {
            for (n, laptop) in [0, 1, 5, 9, 14, 20, 40].into_iter().flat_map(|n| [(n, true), (n, false)]) {
                let (mut ctx, mut st) = screen(w, h);
                st.battery = laptop.then_some(smooth_platform::power::Battery { percent: 100, charging: false, plugged: false, saver: false, minutes: None });
                st.tasks = (0..n).map(|i| smooth_core::tasks::Task { id: format!("{i}"), windows: vec![i], pinned: true }).collect();
                let v = islands(&st, &sh, &mut ctx, None);
                for p in v.windows(2) {
                    assert!(p[0].1.right() + NEAR <= p[1].1.x + 0.5, "{n} apps on {w}: {p:?}");
                }
                assert!(v[0].1.x >= MARGIN && v[3].1.right() <= w - MARGIN + 0.5, "{n} apps on {w}");
            }
        }
    }
    #[test]
    fn signs_keep_their_distance_on_every_screen() {
        let sh = shared();
        let mut seen = vec![];
        for (w, h) in [(1093.0, 614.0), (1280.0, 720.0), (1536.0, 864.0), (1920.0, 1080.0), (2560.0, 1440.0), (3840.0, 2160.0)] {
            // On the smallest one twelve apps fill the row: there they do give way.
            for n in [0, 3, 8, 12].into_iter().filter(|n| *n < 12 || w >= 1280.0) {
                let (mut ctx, mut st) = screen(w, h);
                st.battery = Some(smooth_platform::power::Battery { percent: 100, charging: false, plugged: false, saver: false, minutes: None });
                st.tasks = (0..n).map(|i| smooth_core::tasks::Task { id: format!("{i}"), windows: vec![i], pinned: true }).collect();
                let v = islands(&st, &sh, &mut ctx, None);
                seen.push((v[0].1.w, v[3].1.w));
                // What comes and goes stands left of the clock and moves nothing else.
                st.in_use.microphone = vec!["x".into()];
                let with = islands(&st, &sh, &mut ctx, None);
                assert_eq!((v[0], v[1], v[2], v[3].1.right()), (with[0], with[1], with[2], with[3].1.right()), "{n} apps on {w}");
                assert!(with[3].1.w > v[3].1.w);
            }
        }
        assert!(seen.iter().all(|s| *s == seen[0]), "neither the screen nor the apps change it: {seen:?}");
    }
    #[test]
    fn the_pill_speaks_without_moving_the_windows_button() {
        let sh = shared();
        for (w, h) in [(820.0, 640.0), (1093.0, 614.0), (1280.0, 720.0), (1920.0, 1080.0), (3840.0, 2160.0)] {
            for (n, extra) in [(0, false), (5, false), (5, true), (30, false)] {
                let (mut ctx, mut st) = screen(w, h);
                if extra {
                    st.cfg.bar.order.splice(0..0, [Island::Cpu, Island::Memory]);
                }
                st.tasks = (0..n).map(|i| smooth_core::tasks::Task { id: format!("{i}"), windows: vec![i], pinned: true }).collect();
                let quiet = islands(&st, &sh, &mut ctx, None);
                let text = "Something long that somebody wrote to somebody else";
                crate::state::tests::toast(&mut st, text);
                for grown in [None, Some((Island::Pill, (300.0, 400.0)))] {
                    let v = islands(&st, &sh, &mut ctx, grown);
                    let of = |v: &[(Island, Rect)], k| v.iter().find(|i| i.0 == k).map(|i| i.1);
                    if grown.is_none() || w >= 1280.0 && n < 30 {
                        for k in [Island::Apps, Island::Clock] {
                            assert_eq!(of(&v, k), of(&quiet, k), "{k:?} with {n} on {w}");
                        }
                        assert_eq!(of(&v, Island::Pill).unwrap().right(), of(&quiet, Island::Pill).unwrap().right());
                        assert!(of(&v, Island::Status).is_some_and(|r| r.w >= bar::least(&st, &sh)), "{n} on {w}: {v:?}");
                    }
                    for p in v.windows(2) {
                        assert!(p[0].1.right() + NEAR <= p[1].1.x + 0.5, "{n} apps on {w}: {p:?}");
                    }
                    assert!(v[0].1.x >= MARGIN, "{n} apps on {w}: {v:?}");
                }
            }
        }
    }
    #[test]
    fn small_screens_get_a_smaller_scale() {
        assert_eq!(scale(1.5, 1920, 1080), 1.5);
        assert_eq!(scale(1.0, 1920, 1080), 1.0);
        assert_eq!(scale(1.0, 1024, 768), 1.0);
        for (s, w, h) in [(1.5, 1366, 768), (2.0, 1920, 1080), (1.5, 1080, 1920), (1.95, 1920, 1080)] {
            let k = scale(s, w, h);
            assert!(k < s && w as f32 / k >= 819.9 && h as f32 / k >= 639.9);
        }
    }
    #[test]
    fn popovers_clear_the_bar_on_both_edges() {
        let sh = shared();
        for (w, h) in [(1920.0, 1080.0), (1366.0, 768.0), (800.0, 600.0), (540.0, 960.0)] {
            let (mut ctx, mut st) = screen(w, h);
            for edge in [Edge::Bottom, Edge::Top] {
                st.cfg.bar.edge = edge;
                let row = islands(&st, &sh, &mut ctx, None);
                for (_, from) in &row {
                    for size in [(640.0, 740.0), (800.0, 478.0), (384.0, 500.0)] {
                        let r = popover(&st, ctx, *from, size);
                        assert!(r.x >= MARGIN && r.right() <= w - MARGIN && r.y >= MARGIN && r.bottom() <= h - MARGIN, "{r:?} on {w}x{h}");
                        for (_, island) in &row {
                            match edge {
                                Edge::Bottom => assert!(r.bottom() + 10.0 <= island.y),
                                Edge::Top => assert!(r.y >= island.bottom() + 10.0),
                            }
                        }
                    }
                }
            }
        }
    }
    #[test]
    fn start_and_search_share_an_anchor() {
        let (ctx, mut st) = screen(1920.0, 1080.0);
        st.cfg.bar.magnify = false;
        let button = rect(902.0, 1033.0, 36.0, 32.0);
        for size in [(640.0, 615.0), (800.0, 478.0)] {
            let r = popover(&st, ctx, button, size);
            assert_eq!((r.w, r.h), size);
            assert_eq!(r.cx(), button.cx());
            assert_eq!(r.bottom(), ctx.h - MARGIN - bar::H - 10.0);
        }
    }
    #[test]
    fn tools_left_apps_in_the_middle_clock_right() {
        let sh = shared();
        let (mut ctx, mut st) = screen(1280.0, 720.0);
        st.battery = Some(smooth_platform::power::Battery { percent: 78, charging: false, plugged: false, saver: false, minutes: None });
        let v = islands(&st, &sh, &mut ctx, None);
        assert_eq!(v.iter().map(|i| i.0).collect::<Vec<_>>(), [Island::Status, Island::Pill, Island::Apps, Island::Clock]);
        assert_eq!((v[0].1.x, v[3].1.right()), (MARGIN, ctx.w - MARGIN));
        assert!((v[2].1.cx() - ctx.w / 2.0).abs() <= 1.0);
        assert_eq!((v[1].1.w, v[1].1.right()), (REST, v[2].1.x - NEAR), "a circle beside the Windows button");
        assert_eq!((v[3].1.w, v[3].1.h), (v[0].1.w, v[0].1.h), "the two at the sides are of one size");
        // A panel keeps its edge, and who is not in its way stays.
        for (i, n) in [(Island::Status, 0), (Island::Clock, 3)] {
            let g = islands(&st, &sh, &mut ctx, Some((i, (400.0, 500.0))));
            assert_eq!(if n == 0 { g[0].1.x } else { ctx.w - g[3].1.right() }, MARGIN);
            assert_eq!((g[1], g[2], g[3 - n]), (v[1], v[2], v[3 - n]));
        }
        st.cfg.bar.order.push(Island::ShowDesktop);
        let v = islands(&st, &sh, &mut ctx, None);
        assert_eq!((v[4].0, v[4].1.right()), (Island::ShowDesktop, ctx.w - MARGIN));
    }
    #[test]
    fn a_full_bar_gives_up_widgets_before_apps() {
        let sh = shared();
        let mut st = screen(0.0, 0.0).1;
        // One that may stand apart from the row has a test of its own.
        st.cfg.bar.order = Island::ALL.iter().copied().filter(|i| *i != Island::ShowDesktop).collect();
        for w in [1920.0, 1366.0, 1080.0, 800.0] {
            let mut ctx = screen(w, 900.0).0;
            let v = islands(&st, &sh, &mut ctx, None);
            for must in [Island::Pill, Island::Status, Island::Apps, Island::Clock] {
                assert!(v.iter().any(|i| i.0 == must), "{must:?} on {w}");
            }
            let (first, last) = (v[0].1, v[v.len() - 1].1);
            assert!(first.x >= MARGIN && (first.x - (w - last.right())).abs() <= 1.0, "{first:?} {last:?} on {w}");
        }
    }
    #[test]
    fn panels_and_menus_stay_on_the_screen() {
        let (ctx, st) = screen(1366.0, 768.0);
        for x in [0.0, 700.0, 1366.0] {
            let r = above(&st, ctx, rect(x, 720.0, 40.0, 40.0), (400.0, 600.0), 10.0);
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.y >= MARGIN && r.bottom() < 720.0);
            let r = at(&st, ctx, x, 767.0, (200.0, 300.0));
            assert!(r.x >= MARGIN && r.right() <= ctx.w - MARGIN && r.bottom() <= ctx.h);
        }
    }
}
