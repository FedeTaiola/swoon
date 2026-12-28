//! The left panel: how the computer is right now. One column of six cards; opening one makes the
//! others small. The arrangement is Trova's, what moves it is smooth's.
use super::bar::{net_glyph, volume_glyph};
use super::trova::*;
use crate::state::*;
use crate::ui::*;
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};
use smooth_platform::media::Cmd;
use smooth_platform::power::{Battery, Mode};
use smooth_platform::switches::Switch;
use std::rc::Rc;

const SHUT: f32 = 46.0;
/// Music, connections, sound, screen, computer, apps; the music takes what is left.
const REST: [f32; 6] = [0.0, 58.0, 116.0, 46.0, 92.0, 80.0];
const HEAD: f32 = 44.0;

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

/// Which card a page has open.
fn opened(q: Quick) -> Option<usize> {
    match q {
        Quick::Main => None,
        Quick::Music => Some(0),
        Quick::Wifi | Quick::Bluetooth => Some(1),
        Quick::Sound => Some(2),
        Quick::Screen => Some(3),
        Quick::Power => Some(4),
        Quick::Tray => Some(5),
    }
}
/// The music card as it is when nothing is open.
fn music_height(a: Rect) -> f32 {
    a.h - AIR * 5.0 - REST.iter().sum::<f32>()
}
fn cards(q: Quick, mut a: Rect) -> [Rect; 6] {
    let free = a.h - AIR * 5.0;
    let mut h = REST;
    h[0] = music_height(a);
    if let Some(o) = opened(q) {
        for (i, h) in h.iter_mut().enumerate() {
            *h = match (i, o) {
                (3, 3) => 194.0,
                (0, 3) => 0.0,
                _ if i == o => 0.0,
                // The icons stay in sight where there is room for them.
                (5, 1 | 2 | 4) => REST[5],
                _ => SHUT,
            }
        }
        let rest = free - h.iter().sum::<f32>();
        h.iter_mut().filter(|h| **h == 0.0).for_each(|h| *h = rest);
    }
    h.map(|h| {
        let r = a.cut_top(h);
        a.cut_top(AIR);
        r
    })
}
/// Where a click on the head of a card leads: open it, or close it again.
fn go(q: Quick, card: Quick) -> Act {
    Act::Open(What::Quick(if q == card { Quick::Main } else { card }))
}

pub fn size(_: &State, ctx: Ctx, _: Quick) -> (f32, f32) {
    column(ctx)
}

pub fn draw(ui: &mut Ui, q: Quick) {
    let r = cards(q, ui.p.area().inset(PAD, PAD));
    music(ui, r[0], q);
    connections(ui, r[1], q);
    sound(ui, r[2], q);
    screen(ui, r[3], q);
    computer(ui, r[4], q);
    background(ui, r[5], q);
}

fn music(ui: &mut Ui, r: Rect, q: Quick) {
    let st = ui.st;
    match &st.soft {
        Some(b) => ui.p.image(b, r, CARD, 1.0),
        None => ui.p.fill_gradient(r, CARD, &[(0.0, rgb(0x0f5fb8)), (0.5, rgb(0x0b1f42)), (1.0, rgb(0x070d1c))], false),
    }
    ui.p.fill_gradient(r, CARD, &[(0.0, Color::BLACK.alpha(0.06)), (0.2, Color::BLACK.alpha(0.08)), (0.8, Color::BLACK.alpha(0.5)), (1.0, Color::BLACK.alpha(0.55))], false);
    ui.p.stroke(r.inset(0.5, 0.5), CARD, 1.0, Color::WHITE.alpha(0.14));
    let (title, artist, playing) = match &st.track {
        Some(t) => (t.title.as_str(), t.artist.as_str(), t.playing),
        None => (due("Metti un po' di musica", "Put on some music"), "", false),
    };
    let play = if st.track.is_some() { Act::Media(Cmd::Toggle) } else { Act::Url("spotify:".into()) };
    let glyph = if playing { g::PAUSE } else { g::PLAY };
    if r.h < 60.0 {
        let mut a = r.inset(4.0, 0.0);
        let k = a.cut_left(38.0).center(36.0, 36.0);
        ui.p.icon(glyph, k, 15.0, WHITE);
        let arrow = a.cut_right(40.0);
        chevron(ui, arrow.center(28.0, 28.0), false, true);
        a.cut_left(9.0);
        let w = ui.p.measure(artist, 11.0, 400).min(110.0);
        ui.right(artist, a.cut_right(w), 11.0, 400, WHITE.alpha(0.82));
        a.cut_right(10.0);
        ui.text(title, a, 12.0, 400, WHITE);
        ui.spot(r, due("Musica", "Music"), CARD, go(q, Quick::Music));
        ui.spot(k, due("Play o pausa", "Play or pause"), 11.0, play);
        return;
    }
    // Opened, the songs come under the part that is always there.
    let mut a = r;
    if q == Quick::Music {
        let big = rect(r.x, r.y, r.w, music_height(ui.p.area().inset(PAD, PAD)).min(r.h - 120.0));
        a = big;
        let list = rect(r.x + 6.0, big.bottom(), r.w - 12.0, r.bottom() - big.bottom() - 6.0);
        ui.out.body = Some((list, songs(st).iter().map(Song::height).sum::<f32>().max(1.0)));
    }
    covers(ui, rect(a.x, a.y + 2.0, a.w, a.h - 94.0));
    chevron(ui, rect(a.right() - 36.0, a.y + 8.0, 28.0, 28.0), q == Quick::Music, true);
    ui.spot(rect(a.right() - 36.0, a.y + 8.0, 28.0, 28.0), due("Prossimi brani e già sentiti", "What comes next and what was played"), 9.0, go(q, Quick::Music));

    let mut low = rect(a.x + 16.0, a.bottom() - 89.0, a.w - 32.0, 81.0);
    let line = low.cut_top(25.0);
    let aw = ui.p.measure(artist, 12.0, 400).min(130.0);
    let tw = ui.p.measure(title, 15.5, 400).min(line.w - if aw > 0.0 { aw + 8.0 } else { 0.0 });
    let mut both = line.center(tw + if aw > 0.0 { aw + 8.0 } else { 0.0 } + 1.0, 25.0);
    ui.text(title, both.cut_left(tw + 1.0), 15.5, 400, WHITE);
    both.cut_left(7.0);
    ui.text(artist, rect(both.x, both.y + 2.0, both.w + 2.0, both.h), 12.0, 400, WHITE.alpha(0.82));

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
    let k = keys.center(40.0, 40.0);
    ui.p.circle(k.cx(), k.cy(), 20.0, WHITE);
    ui.p.icon(glyph, k, 15.0, INCHIOSTRO);
    ui.spot(k, due("Play o pausa", "Play or pause"), 20.0, play);
    let (can_prev, can_next) = st.track.as_ref().map_or((false, false), |t| (t.can_prev, t.can_next));
    for (x, gl, l, cmd, can) in [(-46.0, '\u{E892}', due("Brano precedente", "Previous"), Cmd::Prev, can_prev), (46.0, '\u{E893}', due("Brano successivo", "Next"), Cmd::Next, can_next)] {
        let b = rect(k.cx() + x - 19.0, k.cy() - 19.0, 38.0, 38.0);
        ui.p.icon(gl, b, 16.0, WHITE.alpha(if can { 1.0 } else { 0.4 }));
        if can {
            ui.spot(b, l, 11.0, Act::Media(cmd));
        }
    }
    if playing {
        ui.out.wave = Some((rect(keys.x + 22.0, keys.cy() - 10.0, 26.0, 20.0), ARANCIO));
    }
}

/// The song before, this one and the next, turned a little to each other. Every cover keeps its
/// name, so it glides on when the song changes.
fn covers(ui: &mut Ui, a: Rect) {
    let st = ui.st;
    let side = (a.h - 26.0).min(96.0);
    if side < 30.0 {
        return;
    }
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

fn connections(ui: &mut Ui, mut r: Rect, q: Quick) {
    let st = ui.st;
    let open = opened(q).is_some();
    let tiles = r.cut_top(if open { SHUT } else { 58.0 }).columns(2, AIR);
    let n = &st.net;
    let (wifi, name, sub) = match n.wifi {
        Some(false) => (false, due("Wi-Fi spento", "Wi-Fi off").to_string(), due("Spento", "Off")),
        _ if n.name.is_empty() => (n.wifi == Some(true), due("Nessuna rete", "No network").into(), due("Non connesso", "Not connected")),
        _ => (true, n.name.clone(), if n.online { due("Connesso", "Connected") } else { due("Senza internet", "No internet") }),
    };
    let glyph = if n.wifi == Some(false) { g::WIFI[0] } else { net_glyph(st) };
    tile(ui, tiles[0], glyph, &name, sub, wifi, Act::Wifi(n.wifi != Some(true)), go(q, Quick::Wifi), q == Quick::Wifi);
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
    tile(ui, tiles[1], g::BLUETOOTH, &name, sub, blue, Act::Bluetooth(!blue), go(q, Quick::Bluetooth), q == Quick::Bluetooth);
    if !matches!(q, Quick::Wifi | Quick::Bluetooth) {
        return;
    }
    r.cut_top(AIR);
    card(ui, r);
    let a = r.inset(8.0, 8.0);
    if q == Quick::Wifi {
        wifi_list(ui, a)
    } else {
        blue_list(ui, a)
    }
}
#[allow(clippy::too_many_arguments)]
fn tile(ui: &mut Ui, r: Rect, glyph: char, name: &str, sub: &str, on: bool, act: Act, more: Act, open: bool) {
    let c = ui.c;
    card(ui, r);
    let mut a = r;
    a.cut_left(9.0);
    let b = a.cut_left(34.0).center(34.0, 34.0);
    a.cut_left(10.0);
    let arrow = a.cut_right(36.0);
    chevron(ui, rect(arrow.x, r.cy() - 14.0, 28.0, 28.0), open, false);
    if r.h > 50.0 {
        ui.text(name, rect(a.x, r.cy() - 18.0, a.w - 4.0, 18.0), 12.0, 400, c.text);
        ui.text(sub, rect(a.x, r.cy(), a.w - 4.0, 16.0), 11.0, 400, c.dim);
    } else {
        ui.text(name, rect(a.x, r.y, a.w - 4.0, r.h), 12.0, 400, c.text);
    }
    ui.spot(r, &format!("{name}: {sub}"), CARD, more);
    lamp(ui, b, b.h / 2.0, on);
    ui.p.icon(glyph, b, 16.0, if on { c.on_fire } else { c.text });
    let s = ui.spot(b, &format!("{name}: {}", if on { due("spegni", "turn off") } else { due("accendi", "turn on") }), 17.0, act);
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

fn sound(ui: &mut Ui, mut r: Rect, q: Quick) {
    let (st, c) = (ui.st, ui.c);
    card(ui, r);
    let open = q == Quick::Sound;
    let out = st.sound.devices.iter().find(|d| d.id == st.sound.device);
    let volume = (st.sound.volume * 100.0).round();
    let small = opened(q).is_some() && !open;
    let glyph = if out.is_some_and(|d| d.headphones) { g::HEADPHONES } else { g::SPEAKER };
    let value = if small { format!("Volume {volume}") } else { String::new() };
    head(ui, r.cut_top(if small { SHUT } else { HEAD }), glyph, out.map_or(due("Nessuna uscita", "No output"), |d| plain_name(&d.name)), &value, open, go(q, Quick::Sound));
    if small {
        return;
    }
    let mut line = rect(r.x + 4.0, r.y - 5.0, r.w - 14.0, 36.0);
    let mute = line.cut_left(38.0);
    ui.p.icon(volume_glyph(st), mute, 16.0, c.text);
    ui.spot(mute, due("Silenzia", "Mute"), 11.0, Act::Mute).role = Role::Toggle(st.sound.muted);
    ui.right(&format!("{volume}"), line.cut_right(34.0), 12.0, 400, c.text);
    knob(ui, line.inset(4.0, 4.5), if st.sound.muted { 0.0 } else { st.sound.volume }, "Volume", Slide::Volume);
    let mut a = rect(r.x + 10.0, r.y + 34.0, r.w - 16.0, r.bottom() - r.y - 34.0);
    let mut x = a.x;
    let mut row = a.cut_top(29.0);
    for d in &st.sound.devices {
        let name = plain_name(&d.name);
        let w = (ui.p.measure(name, 12.0, 400) + 26.0).min(170.0);
        if x + w > row.right() {
            // Closed, there is one line.
            if !open || x == row.x {
                break;
            }
            a.cut_top(6.0);
            (row, x) = (a.cut_top(29.0), a.x);
        }
        pill(ui, rect(x, row.y, w, 29.0), name, d.id == st.sound.device, Act::Output(d.id.clone()));
        x += w + 7.0;
    }
    if open {
        ui.text(due("Volume di ogni app", "Volume of each app"), rect(a.x + 4.0, a.y + 12.0, a.w, 20.0), 12.0, 400, c.text);
        a.cut_top(36.0);
        a.cut_bottom(8.0);
        ui.out.body = Some((rect(a.x + 4.0, a.y, a.w - 6.0, a.h), st.sound.sessions.len().max(1) as f32 * 40.0));
    }
}

fn screen(ui: &mut Ui, mut r: Rect, q: Quick) {
    let (st, c) = (ui.st, ui.c);
    card(ui, r);
    let open = q == Quick::Screen;
    let mut line = r.cut_top(SHUT);
    line.cut_left(4.0);
    let sun = line.cut_left(38.0).center(38.0, 38.0);
    let arrow = line.cut_right(36.0);
    ui.p.icon(g::SUN, sun, 16.0, c.text);
    let more = due("Altri comandi: aereo, luce calda, rotazione, tema", "More: airplane mode, night light, rotation, theme");
    ui.spot(sun, more, 11.0, go(q, Quick::Screen));
    chevron(ui, rect(arrow.x, line.cy() - 14.0, 28.0, 28.0), open, false);
    ui.spot(rect(arrow.x, line.cy() - 14.0, 28.0, 28.0), more, 9.0, go(q, Quick::Screen));
    match brightness(st, ui.ctx) {
        Some(s) => {
            line.cut_right(8.0);
            ui.right(&format!("{}", (s.level * 100.0).round()), line.cut_right(30.0), 12.0, 400, c.text);
            knob(ui, line.inset(4.0, 9.5), s.level, due("Luminosità", "Brightness"), Slide::Brightness(s.monitor));
        }
        None => ui.text(due("Schermo", "Screen"), rect(line.x + 5.0, line.y, line.w, line.h), 12.0, 400, c.dim),
    }
    if !open {
        return;
    }
    // Signs without words; the name comes when the pointer rests on one. Three kinds that look
    // different, because they do different things: switches, ways into Windows, the theme. All
    // buttons are of one size.
    let mut a = r.inset(12.0, 0.0);
    a.cut_top(2.0);
    let switches = [
        ('\u{E709}', due("Modalità aereo", "Airplane mode"), Switch::Airplane),
        ('\u{F08C}', due("Luce calda", "Night light"), Switch::NightLight),
        ('\u{E755}', due("Blocco rotazione", "Rotation lock"), Switch::RotationLock),
        ('\u{E704}', "Hotspot", Switch::Hotspot),
    ];
    for (r, (gl, name, w)) in a.cut_top(40.0).columns(4, 8.0).into_iter().zip(switches) {
        let on = st.switches.get(w);
        lamp(ui, r, 13.0, on);
        ui.p.icon(gl, r, 19.0, if on { c.on_fire } else { c.text });
        let s = ui.spot(r, name, 13.0, Act::Switch(w, !on));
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
    for (r, (gl, name, url)) in a.cut_top(40.0).columns(4, 8.0).into_iter().zip(doors) {
        lamp(ui, r, 13.0, false);
        ui.p.icon(gl, r, 19.0, c.text);
        ui.spot(r, name, 13.0, Act::Url(url.into())).tip = Some(name.into());
    }
    a.cut_top(8.0);
    theme(ui, a.cut_top(40.0));
}
/// Light or dark: a groove with a sun and a moon, and the one that is on lies on top. Orange and
/// blue like day and night, so it is not taken for one more switch.
fn theme(ui: &mut Ui, r: Rect) {
    let c = ui.c;
    ui.p.fill(r, 15.0, c.well);
    let sides = [
        (g::SUN, due("Tema chiaro", "Light theme"), true, FIAMMA),
        ('\u{E708}', due("Tema scuro", "Dark theme"), false, AZZURRO),
    ];
    for (r, (gl, name, light, col)) in r.inset(4.0, 4.0).columns(2, 4.0).into_iter().zip(sides) {
        let on = light != c.dark;
        if on {
            ui.p.fill(r, 11.0, c.raised);
        }
        ui.p.icon(gl, r, 19.0, if on { col } else { c.dim });
        let s = ui.spot(r, name, 11.0, Act::Theme(light));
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

fn computer(ui: &mut Ui, mut r: Rect, q: Quick) {
    let (st, c) = (ui.st, ui.c);
    card(ui, r);
    let open = q == Quick::Power;
    let (cpu, ram) = (st.stats.cpu, st.stats.mem_used as f32 / st.stats.mem_total.max(1) as f32);
    if opened(q).is_some() && !open {
        let name = st.battery.map_or("PC".to_string(), |b| {
            let how = match b {
                b if !b.plugged => due("non in carica", "not charging"),
                b if b.percent >= 99 => due("carica e collegata", "full and plugged in"),
                b if b.charging => due("in carica", "charging"),
                _ => due("collegata, ferma", "plugged in, idle"),
            };
            format!("{}%, {how}", b.percent)
        });
        return head(ui, r, g::BATTERY[10], &name, &format!("CPU {:.0}  RAM {:.0}", cpu * 100.0, ram * 100.0), false, go(q, Quick::Power));
    }
    let mut a = r.cut_top(REST[4]);
    let arrow = a.cut_right(36.0);
    chevron(ui, rect(arrow.x, a.cy() - 14.0, 28.0, 28.0), open, false);
    ui.spot(rect(arrow.x, a.cy() - 14.0, 28.0, 28.0), due("Processore, memoria ed energia", "Processor, memory and energy"), 9.0, go(q, Quick::Power));
    a.cut_right(6.0);
    if let Some(b) = &st.battery {
        let mut p = a.cut_left(188.0);
        p.cut_left(16.0);
        let line = battery_line(b);
        let mid = p.cy() - if line.is_empty() { 0.0 } else { 9.0 };
        let text = format!("{}%", b.percent);
        let w = ui.p.measure(&text, 40.0, 400) + 2.0;
        ui.text(&text, rect(p.x, mid - 26.0, w + 6.0, 52.0), 40.0, 400, c.text);
        // The battery itself is the switch of the energy saver.
        let pile = rect(p.x + w + 9.0, mid - 13.5, 52.0, 27.0);
        battery(ui, pile, b);
        let s = ui.spot(rect(pile.x - 6.0, pile.y - 8.0, 68.0, 43.0), if b.saver { due("Spegni il risparmio energetico", "Turn the energy saver off") } else { due("Accendi il risparmio energetico", "Turn the energy saver on") }, 11.0, Act::Saver(!b.saver));
        s.role = Role::Toggle(b.saver);
        s.tip = Some(s.label.clone());
        ui.text(line, rect(p.x + 1.0, p.y + 60.0, p.w, 20.0), 12.0, 400, c.text);
        ui.p.fill(rect(a.x, a.y + 16.0, 1.5, a.h - 32.0), 0.75, c.track);
    }
    a.cut_left(14.0);
    let mut two = a.center(a.w, 55.0);
    for (name, v) in [("CPU", cpu), ("RAM", ram)] {
        let mut t = two.cut_top(17.0);
        ui.right(&format!("{:.0}%", v * 100.0), t.cut_right(44.0), 12.5, 400, c.text);
        ui.text(name, t, 11.0, 400, c.dim);
        two.cut_top(1.0);
        let b = two.cut_top(5.0);
        ui.p.fill(b, 2.5, c.track);
        ui.p.fill(rect(b.x, b.y, (b.w * v).clamp(6.0, b.w), 5.0), 2.5, c.accent);
        two.cut_top(9.0);
    }
    if !open {
        return;
    }
    let mut a = r.inset(15.0, 0.0);
    ui.text(due("Chi usa più memoria adesso", "What takes the most memory now"), a.cut_top(26.0), 12.0, 400, c.text);
    let mut foot = a.cut_bottom(42.0);
    foot.cut_bottom(8.0);
    for p in st.top.iter().take((a.h / 40.0) as usize) {
        let mut l = a.cut_top(40.0);
        ui.picture(&IconRef::App(p.exe.clone()), l.cut_left(26.0).center(26.0, 26.0));
        l.cut_left(12.0);
        ui.right(&bytes(p.memory), l.cut_right(70.0), 11.0, 400, c.dim);
        ui.text(&st.app_name(&p.exe), l, 12.0, 400, c.text);
    }
    if let Some(m) = st.mode {
        for (x, name) in [(Mode::Performance, due("Prestazioni", "Performance")), (Mode::Balanced, due("Bilanciata", "Balanced")), (Mode::Efficiency, due("Efficiente", "Efficient"))] {
            let w = ui.p.measure(name, 11.0, 400) + 18.0;
            pill(ui, foot.cut_right(w).center(w, 26.0), name, x == m, Act::Mode(x));
            foot.cut_right(4.0);
        }
    }
    if let Some(b) = &st.battery {
        ui.text(&battery_left(b), foot, 11.0, 400, c.dim);
    }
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

fn background(ui: &mut Ui, mut r: Rect, q: Quick) {
    let (st, c) = (ui.st, ui.c);
    card(ui, r);
    let open = q == Quick::Tray;
    let list = tray(st);
    let title = match list.len() {
        1 => due("1 app in background", "1 app in the background").to_string(),
        n => format!("{n} {}", due("app in background", "apps in the background")),
    };
    let all: u64 = list.iter().filter_map(|i| st.behind(*i)).map(|b| b.memory).sum();
    let tall = r.h;
    head(ui, r.cut_top(if tall < 60.0 { tall } else { HEAD }), '\u{E74C}', &title, &if all > 0 { bytes(all) } else { String::new() }, open, go(q, Quick::Tray));
    if tall < 60.0 {
        return;
    }
    if open {
        let a = rect(r.x + 6.0, r.y, r.w - 12.0, r.h - 6.0);
        if list.is_empty() {
            ui.center(due("Nessuna app in background", "No apps in the background"), a, 12.0, 400, c.dim);
        } else {
            ui.out.body = Some((a, list.len() as f32 * ROW));
        }
        return;
    }
    for (k, i) in list.into_iter().take(10).enumerate() {
        let b = rect(r.x + 9.0 + k as f32 * 33.0, r.y - 5.0, 32.0, 32.0);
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
                ui.text(due("Nessuna app sta suonando adesso", "No app is playing right now"), a.cut_top(30.0), 11.0, 400, c.dim);
            }
            for s in &st.sound.sessions {
                let mut r = a.cut_top(40.0);
                let name = if s.exe.is_empty() { due("Windows", "Windows").to_string() } else { st.app_name(&s.exe) };
                let i = r.cut_left(26.0).center(26.0, 26.0);
                if s.exe.is_empty() {
                    ui.p.icon(g::SPEAKER, i, 17.0, c.dim);
                } else {
                    ui.picture(&IconRef::App(s.exe.clone()), i);
                }
                ui.spot(i.inset(-3.0, -3.0), &format!("{} {name}", if s.muted { tr("Unmute") } else { tr("Mute") }), 9.0, Act::MuteApp(s.exe.clone(), !s.muted)).role = Role::Toggle(s.muted);
                r.cut_left(12.0);
                ui.text(&name, r.cut_left(90.0), 12.0, 400, if s.muted { c.faint } else { c.text });
                r.cut_left(6.0);
                r.cut_right(8.0);
                knob(ui, rect(r.x, r.cy() - 13.5, r.w, 27.0), if s.muted { 0.0 } else { s.volume }, &name, Slide::App(s.exe.clone()));
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cards_always_fill_the_column() {
        for h in [668.0, 1028.0] {
            let a = rect(PAD, PAD, 358.0, h);
            for q in [Quick::Main, Quick::Music, Quick::Wifi, Quick::Bluetooth, Quick::Sound, Quick::Screen, Quick::Power, Quick::Tray] {
                let r = cards(q, a);
                assert!((r[5].bottom() - a.bottom()).abs() < 0.01, "{q:?}");
                assert!(r.iter().all(|r| r.h >= SHUT), "{q:?} {r:?}");
                if let Some(o) = opened(q) {
                    // Under the light there are three rows of buttons, not a list.
                    let least = if q == Quick::Screen { SHUT + 2.0 + 40.0 * 3.0 + 8.0 * 2.0 } else { 200.0 };
                    assert!(r[o].h >= least, "{q:?} has room for what is in it");
                }
            }
        }
    }
    #[test]
    fn the_maker_of_a_sound_card_is_no_name() {
        assert_eq!(plain_name("Altoparlanti (Realtek(R) Audio)"), "Altoparlanti");
        assert_eq!(plain_name("Cuffie (Buds Pro)"), "Buds Pro");
        assert_eq!(plain_name("HDMI"), "HDMI");
    }
}
