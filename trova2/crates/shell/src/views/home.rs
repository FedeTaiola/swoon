//! The right panel: the time, and who is looking for me. The arrangement is Trova's: weather and
//! notifications in one line, the month, what comes next. What moves it is smooth's.
use super::trova::*;
use crate::personal::{feast as holiday, OTHERS};
use crate::state::*;
use crate::ui::*;
use smooth_core::date::{clock, minutes, Date};
use smooth_core::feeds::{Sky, Weather};
use smooth_core::i18n::{capital, long_date, tr, weekday, weekday_short};
use smooth_core::ics::Event;
use smooth_core::{rect, Rect};
use smooth_platform::notify::Note;

const TOP: f32 = 56.0;
/// How many coming events are listed, and of how many days.
/// How high what opens under an event is, and the box for a new one.
const MORE: f32 = 66.0;
const NEW: f32 = 108.0;
/// The name of that box among what opens.
pub const PHRASE: &str = "ev:+";
const NEXT: usize = 20;
const DAYS: i64 = 90;
/// Months back and ahead of this one.
pub const BACK: i32 = 2;
pub const AHEAD: i32 = 6;
/// How high a week is, and how many are seen: every month fits.
pub const WEEK: f32 = 41.0;
const WEEKS: f32 = 6.0;
/// What is above the weeks in their card: title and names of the days.
const HEAD: f32 = 60.0;

pub fn size(st: &State, ctx: Ctx) -> (f32, f32) {
    column(st, ctx)
}

/// The line at the top, the month, what comes next.
fn parts(area: Rect) -> [Rect; 3] {
    let mut a = area.inset(PAD, PAD);
    let top = a.cut_top(TOP);
    a.cut_top(AIR);
    // Whole weeks only, fewer where the screen is low.
    let rows = ((a.h * 0.6 - HEAD - 8.0) / WEEK).floor().clamp(1.0, WEEKS);
    let month = a.cut_top(HEAD + rows * WEEK + 8.0);
    a.cut_top(AIR);
    [top, month, a]
}
/// Whether the wheel at this height of the panel moves the weeks.
pub fn on_month(st: &State, area: Rect, y: f32) -> bool {
    let m = parts(area)[1];
    matches!(st.tab, Tab::Day | Tab::Link) && y >= m.y && y < m.bottom()
}
/// The first and the last day of the calendar, in whole weeks.
pub fn span(today: Date, monday: bool) -> (Date, Date) {
    let first = Date::new(today.y, today.m, 1);
    (first.add_months(-BACK).week_start(monday), first.add_months(AHEAD + 1).add(-1).week_start(monday).add(6))
}
fn origin(st: &State) -> (Date, Date) {
    span(st.today(), st.cfg.general.week_starts_monday)
}
/// How far down the month of a day begins.
pub fn week_y(st: &State, d: Date) -> f32 {
    let weeks = (Date::new(d.y, d.m, 1).days() - origin(st).0.days()).div_euclid(7);
    weeks.max(0) as f32 * WEEK
}
/// The first of the month in the middle of what is seen from `y` on.
pub fn month_at(st: &State, y: f32) -> Date {
    let week = ((y + WEEKS * WEEK / 2.0) / WEEK).floor() as i64;
    let d = origin(st).0.add(week * 7 + 3);
    Date::new(d.y, d.m, 1)
}
/// So many months further, as far as events are read.
pub fn turned(st: &State, n: i32) -> Date {
    let far = |d: Date| (d.y - st.today().y) * 12 + d.m as i32 - st.today().m as i32;
    let now = far(st.day);
    let first = Date::new(st.day.y, st.day.m, 1);
    first.add_months((now + n).clamp(-BACK, AHEAD) - now)
}

pub fn draw(ui: &mut Ui) {
    match ui.st.tab {
        Tab::Notes => return notes(ui),
        Tab::Sky => return weather(ui),
        _ => {}
    }
    let [mut top, m, e] = parts(ui.p.area());
    if ui.st.cfg.home.notifications {
        let half = (top.w - AIR) / 2.0;
        bell(ui, top.cut_right(half));
        top.cut_right(AIR);
    }
    strip(ui, top);
    month(ui, m);
    card(ui, e);
    if ui.st.tab == Tab::Link {
        return link(ui, e.inset(16.0, 14.0));
    }
    let list = e.inset(8.0, 6.0);
    ui.out.body = Some((list, lines(ui.st).iter().map(Line::room).sum()));
}

// Weather.

fn degrees(st: &State, t: f32) -> String {
    let t = if st.cfg.weather.units == smooth_core::config::Units::Fahrenheit { t * 1.8 + 32.0 } else { t };
    format!("{:.0}°", if t.round() == 0.0 { 0.0 } else { t })
}
pub fn phrase(s: Sky, day: bool) -> &'static str {
    match s {
        Sky::Clear if day => due("Soleggiato", "Sunny"),
        Sky::Clear => due("Sereno", "Clear"),
        Sky::Partly => due("Poco nuvoloso", "Partly cloudy"),
        Sky::Cloudy => due("Nuvoloso", "Cloudy"),
        Sky::Fog => due("Nebbia", "Fog"),
        Sky::Rain => due("Pioggia", "Rain"),
        Sky::Snow => due("Neve", "Snow"),
        Sky::Storm => due("Temporale", "Storm"),
    }
}
fn sky_colors(w: Option<&Weather>) -> (Color, Color) {
    let (a, b) = match w {
        None => (0x6e97c2, 0x2c4a72),
        Some(w) if !w.day => (0x2c62ae, 0x0c1a38),
        Some(w) => match w.sky {
            Sky::Clear => (0x4fb0f5, 0x0a62be),
            Sky::Rain | Sky::Storm => (0x5c7196, 0x2a3150),
            Sky::Snow => (0x7e93b4, 0x46547a),
            _ => (0x6e97c2, 0x2c4a72),
        },
    };
    (rgb(a), rgb(b))
}
fn range(st: &State, w: &Weather) -> Option<(String, String)> {
    w.days.first().map(|d| (degrees(st, d.1), degrees(st, d.2)))
}
fn strip(ui: &mut Ui, r: Rect) {
    let st = ui.st;
    let w = st.weather.as_ref();
    let (a, b) = sky_colors(w);
    ui.p.fill_gradient(r, CARD, &[(0.0, a), (1.0, b)], true);
    ui.p.stroke(r.inset(0.5, 0.5), CARD - 0.5, 1.0, WHITE.alpha(0.14));
    let mut t = r.inset(14.0, 0.0);
    let deg = w.map_or("–".into(), |w| degrees(st, w.temp));
    let dw = ui.p.measure(&deg, 25.0, 400) + 2.0;
    ui.text(&deg, t.cut_left(dw), 25.0, 400, WHITE);
    t.cut_left(10.0);
    let name = w.map_or(tr("Weather"), |w| phrase(w.sky, w.day));
    ui.text(name, rect(t.x, r.cy() - 17.0, t.w, 18.0), 12.5, 400, WHITE);
    if let Some((lo, hi)) = w.and_then(|w| range(st, w)) {
        ui.text(&due("Da {a} a {b}", "{a} to {b}").replace("{a}", &lo).replace("{b}", &hi), rect(t.x, r.cy() + 1.0, t.w, 15.0), 11.0, 400, WHITE.alpha(0.82));
    }
    ui.spot(r, due("Meteo ora per ora", "Weather by the hour"), CARD, Act::Tab(Tab::Sky)).detail = format!("{deg} {name}");
}
fn back(ui: &mut Ui, r: &mut Rect, name: &str) {
    let b = r.cut_left(40.0);
    ui.p.fill(b, 13.0, ui.c.card);
    ui.icon_button(b, g::BACK, due("Indietro", "Back"), Act::Tab(Tab::Day));
    r.cut_left(10.0);
    ui.text(name, *r, 16.0, 400, ui.c.text);
}
fn cloud(ui: &Ui, x: f32, y: f32, k: f32, col: Color) {
    for (cx, cy, q) in [(36.0, 48.0, 25.0), (70.0, 34.0, 33.0), (106.0, 46.0, 26.0)] {
        ui.p.circle(x + cx * k, y + cy * k, q * k, col);
    }
    ui.p.fill(rect(x + 12.0 * k, y + 46.0 * k, 120.0 * k, 27.0 * k), 13.0 * k, col);
}
/// Sun or moon, clouds, rain or snow at the right of the card.
fn sky(ui: &mut Ui, r: Rect, w: &Weather) {
    ui.p.clip(r.inset(1.0, 1.0));
    if !w.day {
        for i in 0..16 {
            let q = (1.5 + (i % 3) as f32) / 2.0;
            ui.p.circle(r.x + ((i * 83 + 20) % 330) as f32, r.y + ((i * 47 + 12) % 120) as f32, q, WHITE.alpha(0.3 + 0.12 * (i % 5) as f32));
        }
    }
    let ill = matches!(w.sky, Sky::Rain | Sky::Storm);
    if !ill && w.sky != Sky::Snow {
        let (x, y) = (r.x + 270.0, r.y + 68.0);
        let glow = if w.day { rgb(0xffe29a) } else { rgb(0xbfdbff) };
        for q in [104.0, 86.0, 68.0] {
            ui.p.circle(x, y, q, glow.alpha(if w.day { 0.13 } else { 0.07 }));
        }
        let (a, b) = if w.day { (rgb(0xfff3cf), rgb(0xffb84d)) } else { (WHITE, rgb(0xa9c4f0)) };
        ui.p.fill_gradient(rect(x - 46.0, y - 46.0, 92.0, 92.0), 46.0, &[(0.0, a), (1.0, b)], false);
    }
    let far = if ill { rgb(0xb4bfd6) } else { rgb(0xdfe9f6) };
    if !matches!(w.sky, Sky::Clear | Sky::Partly) {
        cloud(ui, r.x + 140.0, r.y + 58.0, 0.8, far);
    }
    if w.sky != Sky::Clear {
        cloud(ui, r.x + 186.0, r.y + 72.0, 1.1, if ill { rgb(0xd3dbea) } else { rgb(0xf6faff) });
    }
    match w.sky {
        Sky::Fog => (0..3).for_each(|i| ui.p.fill(rect(r.x + 160.0 + 22.0 * i as f32, r.y + 146.0 + 9.0 * i as f32, 190.0 - 30.0 * i as f32, 6.0), 3.0, WHITE.alpha(0.42 - 0.08 * i as f32))),
        Sky::Rain | Sky::Storm => (0..11).for_each(|i| ui.p.vector("M5 0L0 15", (r.x + 190.0 + i as f32 * 13.0, r.y + 150.0 + (i * 29 % 16) as f32 - 8.0), Some(2.0), WHITE.alpha(0.65))),
        Sky::Snow => (0..11).for_each(|i| ui.p.circle(r.x + 190.0 + i as f32 * 13.0, r.y + 154.0 + (i * 29 % 14) as f32, 3.0, WHITE.alpha(0.9))),
        _ => {}
    }
    if w.sky == Sky::Storm {
        ui.p.vector("M18 0L0 30L13 30L7 54L30 20L16 20L24 0Z", (r.x + 250.0, r.y + 112.0), None, rgb(0xffd25e));
    }
    ui.p.unclip();
}
fn weather(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(PAD, PAD);
    let mut head = a.cut_top(40.0);
    back(ui, &mut head, tr("Weather"));
    a.cut_top(10.0);
    let r = a.cut_top(172.0);
    let w = st.weather.as_ref();
    let (p, q) = sky_colors(w);
    ui.p.fill_gradient(r, CARD, &[(0.0, p), (1.0, q)], true);
    let Some(w) = w else {
        ui.text(due("Cerco il meteo", "Looking for the weather"), rect(r.x + 18.0, r.y + 60.0, r.w - 36.0, 22.0), 15.0, 400, WHITE);
        let t = due("Se non arriva, a Windows manca il permesso di dire dove sei.", "If it does not come, Windows may not tell where you are.");
        ui.para(t, rect(r.x + 18.0, r.y + 84.0, r.w - 36.0, 40.0), 12.0, WHITE.alpha(0.82));
        ui.spot(r, due("Permesso della posizione", "Location settings"), CARD, Act::Url("ms-settings:privacy-location".into()));
        return;
    };
    sky(ui, r, w);
    ui.p.stroke(r.inset(0.5, 0.5), CARD - 0.5, 1.0, WHITE.alpha(0.14));
    let t = rect(r.x + 18.0, r.y + 34.0, 200.0, 0.0);
    ui.text(&degrees(st, w.temp), rect(t.x - 3.0, t.y, t.w, 54.0), 46.0, 400, WHITE);
    ui.text(phrase(w.sky, w.day), rect(t.x, t.y + 56.0, t.w, 22.0), 15.0, 400, WHITE);
    ui.text(&w.place, rect(t.x, t.y + 78.0, 150.0, 18.0), 12.0, 400, WHITE.alpha(0.9));
    a.cut_top(10.0);
    let mut line = format!("{} {}", due("Percepiti", "Feels like"), degrees(st, w.feels));
    if let Some(uv) = w.uv {
        line += &format!(" · UV {:.0}, {}", uv.round(), uv_word(uv));
    }
    if let Some(air) = w.air {
        line += &format!(" · {}", due("aria {}", "air {}").replace("{}", air_word(air)));
    }
    ui.text(&line, a.cut_top(20.0).inset(10.0, 0.0), 13.0, 400, c.text);
    a.cut_top(12.0);
    let four = a.cut_top(86.0);
    card(ui, four);
    let rain = w.hours.iter().take(12).map(|h| h.3).fold(0.0, f32::max);
    let now = minutes(st.now);
    let (rise, set) = w.sun.first().copied().unwrap_or_default();
    let (when, name) = if now > rise && now < set {
        (set, due("tramonto", "sunset"))
    } else {
        (if now < rise { rise } else { w.sun.get(1).map_or(rise, |s| s.0) }, due("alba", "sunrise"))
    };
    let values = [
        ('\u{EB42}', smooth_core::i18n::percent(rain.round()), due("pioggia", "rain")),
        ('\u{EBE7}', format!("{:.0} km/h", w.wind), due("vento", "wind")),
        ('\u{E9CA}', smooth_core::i18n::percent(w.humidity.round()), due("umidità", "humidity")),
        (g::SUN, if w.sun.is_empty() { "–".into() } else { clock(when, st.h24()) }, name),
    ];
    for (r, (glyph, v, n)) in four.inset(4.0, 10.0).columns(4, 0.0).into_iter().zip(values) {
        ui.p.icon(glyph, rect(r.x, r.y, r.w, 20.0), 17.0, c.text);
        ui.center(&v, rect(r.x, r.y + 25.0, r.w, 20.0), 14.0, 400, c.text);
        ui.center(n, rect(r.x, r.y + 46.0, r.w, 16.0), 11.0, 400, c.dim);
    }
    a.cut_top(AIR);
    let r = a.cut_top(126.0);
    card(ui, r);
    // Another day than today: its hours, and its name above them.
    match (w.week.get(st.sky_day), w.days.get(st.sky_day)) {
        (Some(hours), Some(d)) if st.sky_day > 0 => {
            let mut q = r.inset(22.0, 6.0);
            let rain = hours.iter().map(|h| h.3).fold(0.0, f32::max);
            let name = format!("{}, {} {}", capital(weekday(d.0.weekday())), due("pioggia", "rain"), smooth_core::i18n::percent(rain.round()));
            ui.text(&name, q.cut_top(16.0), 11.0, 400, c.dim);
            curve(ui, q, hours);
        }
        _ => curve(ui, r.inset(22.0, 8.0), &w.hours[..w.hours.len().min(13)]),
    }
    a.cut_top(AIR);
    days(ui, a, w);
}
fn uv_word(uv: f32) -> &'static str {
    match uv.round() as i32 {
        ..=2 => due("basso", "low"),
        3..=5 => due("medio", "moderate"),
        6..=7 => due("alto", "high"),
        8..=10 => due("molto alto", "very high"),
        _ => due("estremo", "extreme"),
    }
}
/// The bands of the European air quality index.
fn air_word(aqi: f32) -> &'static str {
    match aqi {
        x if x <= 20.0 => due("buona", "good"),
        x if x <= 40.0 => due("discreta", "fair"),
        x if x <= 60.0 => due("media", "moderate"),
        x if x <= 80.0 => due("scarsa", "poor"),
        _ => due("pessima", "very poor"),
    }
}
/// The week: each day with its sky, rain, and how cold and warm, on one scale.
fn days(ui: &mut Ui, mut a: Rect, w: &Weather) {
    let (st, c) = (ui.st, ui.c);
    let n = w.days.len().min(7);
    // As high as there is room for.
    let row = ((a.h - 12.0) / n.max(1) as f32).min(31.0);
    if n == 0 || row < 18.0 {
        return;
    }
    let r = a.cut_top(n as f32 * row + 12.0);
    card(ui, r);
    let (lo, hi) = w.days.iter().take(n).fold((f32::MAX, f32::MIN), |m, d| (m.0.min(d.1), m.1.max(d.2)));
    let span = (hi - lo).max(1.0);
    let mut list = r.inset(8.0, 6.0);
    for (i, d) in w.days.iter().take(n).enumerate() {
        let q = list.cut_top(row);
        if i == st.sky_day {
            ui.p.fill(q, 8.0, c.track);
        }
        let mut t = q.inset(8.0, 0.0);
        let name = if i == 0 { tr("Today").to_string() } else { capital(weekday(d.0.weekday())) };
        ui.text(&name, t.cut_left(86.0), 12.5, 400, c.text);
        let glyph = match d.3 {
            Sky::Clear => g::SUN,
            Sky::Rain | Sky::Storm => '\u{EB42}',
            _ => '\u{E753}',
        };
        ui.p.icon(glyph, t.cut_left(22.0), 13.0, c.text);
        let rain = w.week.get(i).map_or(0.0, |v| v.iter().map(|h| h.3).fold(0.0, f32::max));
        let rain_at = t.cut_left(40.0);
        if rain >= 15.0 {
            ui.right(&smooth_core::i18n::percent(rain.round()), rain_at, 11.0, 400, c.dim);
        }
        t.cut_left(8.0);
        ui.right(&degrees(st, d.1), t.cut_left(30.0), 12.0, 400, c.dim);
        ui.right(&degrees(st, d.2), t.cut_right(30.0), 12.0, 400, c.text);
        let bar = rect(t.x + 8.0, q.cy() - 2.0, t.w - 14.0, 4.0);
        ui.p.fill(bar, 2.0, c.track);
        ui.p.fill(rect(bar.x + (d.1 - lo) / span * bar.w, bar.y, ((d.2 - d.1) / span * bar.w).max(4.0), 4.0), 2.0, c.accent);
        ui.spot(q, &name, 8.0, Act::SkyDay(i));
    }
}
/// The temperature of the next hours. Pointing at one tells its rain too.
fn curve(ui: &mut Ui, r: Rect, hours: &[(u8, f32, Sky, f32)]) {
    if hours.len() < 2 {
        return;
    }
    let (st, c) = (ui.st, ui.c);
    let (lo, hi) = hours.iter().fold((f32::MAX, f32::MIN), |m, h| (m.0.min(h.1), m.1.max(h.1)));
    let line = rect(r.x, r.y + 24.0, r.w, r.h - 50.0);
    let v: Vec<f32> = hours.iter().map(|h| (h.1 - lo) / (hi - lo).max(2.0)).collect();
    ui.p.chart(line, &v, 2.5, c.accent, true);
    let step = r.w / (hours.len() - 1) as f32;
    for (i, h) in hours.iter().enumerate() {
        let (x, y) = (r.x + i as f32 * step, line.bottom() - v[i] * line.h);
        if i % 3 == 0 {
            ui.center(&format!("{:02}", h.0), rect(x - 20.0, r.bottom() - 16.0, 40.0, 16.0), 10.5, 400, c.dim);
            ui.center(&degrees(st, h.1), rect(x - 20.0, y - 22.0, 40.0, 16.0), 11.5, 400, c.text);
        }
        let tip = format!("{}   {}   {} {}", st.clock(h.0 as i64 * 60), degrees(st, h.1), due("pioggia", "rain"), smooth_core::i18n::percent(h.3.round()));
        ui.spot(rect(x - step / 2.0, r.y, step, r.h), &tip, 9.0, Act::None).tip = Some(tip.clone());
    }
    let y = line.bottom() - v[0] * line.h;
    ui.p.circle(line.x, y, 5.5, c.accent);
    ui.p.circle(line.x, y, 3.2, WHITE);
}

// The month.

fn month(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    card(ui, r);
    let mut a = r.inset(8.0, 0.0);
    a.cut_top(6.0);
    let mut head = a.cut_top(32.0);
    head.cut_left(8.0);
    let today = st.today();
    ui.icon_button(head.cut_right(30.0).center(28.0, 28.0), g::DOWN, tr("Later"), Act::Day(turned(st, 1)));
    ui.icon_button(head.cut_right(30.0).center(28.0, 28.0), g::UP, tr("Earlier"), Act::Day(turned(st, -1)));
    if (st.day.y, st.day.m) != (today.y, today.m) || st.picked.is_some() {
        head.cut_right(4.0);
        let w = ui.p.measure(tr("Today"), 11.0, 400) + 24.0;
        pill(ui, head.cut_right(w).center(w, 26.0), tr("Today"), false, Act::Today);
    }
    ui.text(&capital(&smooth_core::i18n::month_year(st.day)), head, 16.0, 400, c.text);
    let (start, end) = origin(st);
    for (i, r) in a.cut_top(HEAD - 38.0).columns(7, 0.0).into_iter().enumerate() {
        let n: String = capital(weekday_short(start.add(i as i64).weekday())).chars().take(1).collect();
        ui.center(&n, r, 10.5, 400, c.dim);
    }
    a.h -= 8.0;
    let total = (end.days() - start.days() + 1) as f32 / 7.0 * WEEK;
    ui.out.grid = Some((a, total, week_y(st, st.day).min(total - a.h)));
}
/// All the weeks under the title. Only what is near the view is drawn.
pub fn weeks(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let today = st.today();
    let (start, end) = origin(st);
    let w = ui.p.area().w / 7.0;
    for at in 0..=(end.days() - start.days()) as usize {
        let d = start.add(at as i64);
        let (x, y) = ((at % 7) as f32 * w, (at / 7) as f32 * WEEK);
        let q = rect(x + 2.0, y + 1.5, w - 4.0, WEEK - 3.0);
        let on = st.picked == Some(d);
        let feast = holiday(d);
        let s = ui.spot(q, &long_date(d), 10.0, Act::Pick(d));
        s.role = Role::Radio(on);
        s.tip = feast.map(Into::into);
        if !ui.p.sees(rect(0.0, y, w * 7.0, WEEK)) {
            continue;
        }
        // A thin step where a month begins.
        if d.d == 1 && at > 0 {
            ui.p.fill(rect(x, y - 0.5, w * 7.0 - x, 1.0), 0.0, c.line);
            if x > 0.0 {
                ui.p.fill(rect(0.0, y + WEEK - 0.5, x, 1.0), 0.0, c.line);
                ui.p.fill(rect(x - 0.5, y, 1.0, WEEK), 0.0, c.line);
            }
        }
        let now = d == today;
        if now {
            ui.p.fill(q, 10.0, c.accent);
        }
        if on {
            ui.p.stroke(q.inset(1.0, 1.0), 9.0, 2.0, if now { c.text } else { c.accent });
        }
        let col = if now {
            c.on_accent
        } else if feast.is_some() || d.weekday() == 6 {
            super::trova::feast(&c)
        } else {
            c.text
        };
        let mut n = d.d.to_string();
        if d.d == 1 {
            n = format!("1 {}", smooth_core::i18n::month(d.m).chars().take(3).collect::<String>().to_lowercase());
        }
        ui.center(&n, rect(q.x, q.y + 5.0, q.w, 18.0), 14.0, 400, col);
        let mut colors: Vec<u32> = day(st, d).iter().map(|e| e.color).collect();
        colors.dedup();
        colors.truncate(3);
        for (k, dot) in colors.iter().enumerate() {
            let x = q.cx() + (k as f32 - (colors.len() - 1) as f32 / 2.0) * 6.5;
            ui.p.circle(x, q.y + 29.0, 2.2, if now { col } else { rgb(*dot) });
        }
    }
}

// What comes next.

/// In a day: mine before those of others, whole days first, then by the hour. The holiday is in the
/// title already, and what is there twice, once with a time, needs only that.
fn order<'a>(mut v: Vec<&'a Event>, d: Date) -> Vec<&'a Event> {
    let timed: Vec<String> = v.iter().filter(|e| !e.all_day).map(|e| e.title.to_lowercase()).collect();
    let feast = holiday(d).map(str::to_lowercase);
    v.retain(|e| {
        let t = e.title.to_lowercase();
        !e.all_day || feast.as_ref() != Some(&t) && (e.end - e.start > 86400 || !timed.contains(&t))
    });
    v.sort_by_key(|e| (e.rank >= OTHERS, !e.all_day, e.start, e.rank));
    v
}
fn day(st: &State, d: Date) -> Vec<&Event> {
    let (a, b) = (d.at(0), d.add(1).at(0));
    order(st.events.iter().filter(|e| e.start < b && (e.end > a || e.start >= a)).collect(), d)
}
/// From now on, day by day. What lasts several days is only in the first.
fn next(st: &State) -> Vec<(Date, Vec<&Event>)> {
    let today = st.today();
    let mut days: std::collections::BTreeMap<i64, Vec<&Event>> = Default::default();
    for e in st.events.iter().filter(|e| (e.end > st.now || e.start >= st.now) && e.start < today.add(DAYS).at(0)) {
        days.entry(Date::of(e.start).days().max(today.days())).or_default().push(e);
    }
    let mut left = NEXT;
    let mut out = vec![];
    for (d, v) in days {
        if left == 0 {
            break;
        }
        let d = Date::from_days(d);
        let v = order(v, d);
        left = left.saturating_sub(v.len());
        if !v.is_empty() {
            out.push((d, v));
        }
    }
    out
}
enum Line<'a> {
    Day(Date, bool),
    Whole(&'a Event),
    Timed(&'a Event),
    Say(&'static str),
    Link,
    /// What is under an open event, and how far it is open.
    More(&'a Event, f32),
    Phrase(f32),
}
impl Line<'_> {
    fn height(&self) -> f32 {
        match self {
            Line::Day(_, true) => 40.0,
            Line::Day(..) => 36.0,
            Line::Whole(_) => 32.0,
            Line::Timed(_) => 30.0,
            Line::Say(_) => 30.0,
            Line::Link => 44.0,
            Line::More(_, v) => MORE * v,
            Line::Phrase(v) => NEW * v,
        }
    }
    /// The place kept for it: all it needs from the first step on, or the whole list would be made anew at every step.
    fn room(&self) -> f32 {
        match self {
            Line::More(..) => MORE,
            Line::Phrase(_) => NEW,
            _ => self.height(),
        }
    }
}
fn lines<'a>(st: &'a State) -> Vec<Line<'a>> {
    let mut out = vec![];
    let row = |out: &mut Vec<Line<'a>>, e: &'a Event| {
        out.push(if e.all_day { Line::Whole(e) } else { Line::Timed(e) });
        let v = st.unfold.value(&key(e));
        if v > 0.0 {
            out.push(Line::More(e, v));
        }
    };
    let phrase = |out: &mut Vec<Line<'a>>| {
        let v = st.unfold.value(PHRASE);
        if v > 0.0 {
            out.push(Line::Phrase(v));
        }
    };
    match st.picked {
        Some(d) => {
            out.push(Line::Day(d, true));
            phrase(&mut out);
            let v = day(st, d);
            if v.is_empty() {
                out.push(Line::Say(due("Giornata libera", "Nothing on this day")));
            }
            v.into_iter().for_each(|e| row(&mut out, e));
        }
        None => {
            let v = next(st);
            // Today's title carries the buttons, even when nothing is left of it.
            if v.first().is_none_or(|x| x.0 != st.today()) {
                out.push(Line::Day(st.today(), true));
                phrase(&mut out);
                out.push(Line::Say(match (st.linked, st.events_read) {
                    (false, _) => due("Vedi qui i tuoi impegni", "See your plans here"),
                    (true, false) => due("Leggo Google Calendar", "Reading Google Calendar"),
                    _ if v.is_empty() => due("Niente in programma", "Nothing planned"),
                    _ => due("Oggi sei libero", "Nothing left today"),
                }));
                if !st.linked {
                    out.push(Line::Link);
                }
            }
            for (d, v) in v {
                let first = out.is_empty();
                out.push(Line::Day(d, first));
                if first {
                    phrase(&mut out);
                }
                v.into_iter().for_each(|e| row(&mut out, e));
            }
        }
    }
    out
}
pub fn key(e: &Event) -> String {
    format!("ev:{}|{}", e.start, e.title)
}
/// Where to go by foot or car: a place that is one, not the address of a call.
fn directions(e: &Event) -> Option<String> {
    let p = e.place.trim();
    (!p.is_empty() && !p.contains("://") && smooth_core::ics::meeting(p).is_none()).then(|| format!("https://www.google.com/maps/dir/?api=1&destination={}", smooth_core::search::encode(p)))
}
/// Under an open event: where, and the ways there.
fn more(ui: &mut Ui, r: Rect, e: &Event) {
    let c = ui.c;
    ui.p.clip(r);
    let mut a = rect(r.x + 14.0, r.y + 2.0, r.w - 18.0, MORE - 2.0);
    let way = directions(e);
    let place = match (&e.link, e.place.is_empty()) {
        (Some(_), _) if way.is_none() => due("Videochiamata", "Video call"),
        (_, false) => &e.place,
        _ => due("Nessun luogo", "No place"),
    };
    ui.text(place, a.cut_top(20.0), 12.0, 400, c.dim);
    a.cut_top(4.0);
    let mut row = a.cut_top(30.0);
    let d = Date::of(e.start);
    let google = format!("https://calendar.google.com/calendar/r/day/{}/{}/{}", d.y, d.m, d.d);
    let join = e.link.clone().map(|l| (due("Entra", "Join"), true, l));
    let go = way.map(|w| (due("Indicazioni", "Directions"), false, w));
    for (name, primary, url) in [join, go, Some((due("Apri in Google", "Open in Google"), false, google))].into_iter().flatten() {
        let w = ui.p.measure(name, 12.0, 400) + 28.0;
        pill(ui, row.cut_left(w), name, primary, Act::Url(url));
        row.cut_left(AIR);
    }
    ui.p.unclip();
}
/// The box for a new event: a phrase, what was understood of it, and the way on.
fn phrase_box(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    ui.p.clip(r);
    let mut a = rect(r.x, r.y + 4.0, r.w, NEW - 4.0);
    ui.field(a.cut_top(36.0), Field::Agenda, due("Dentista giovedì alle 15", "Dentist Thursday at 3pm"), None, 13.0);
    a.cut_top(6.0);
    let today = st.today();
    let understood = smooth_core::quickadd::parse(st.draft(Field::Agenda), today, st.picked.unwrap_or(today)).map(|e| {
        let mut s = format!("{} · {}", e.title, long_date(e.day));
        if let Some(m) = e.minutes {
            s += &format!(", {}", st.clock(m));
        }
        s
    });
    let known = understood.is_some();
    ui.text(understood.as_deref().unwrap_or(due("Scrivi cosa e quando", "Write what and when")), a.cut_top(18.0).inset(4.0, 0.0), 12.0, 400, if known { c.text } else { c.dim });
    a.cut_top(6.0);
    let name = due("Apri in Google Calendar", "Open in Google Calendar");
    let w = ui.p.measure(name, 12.0, 400) + 28.0;
    pill(ui, a.cut_top(30.0).cut_left(w), name, true, Act::Submit(Field::Agenda));
    ui.p.unclip();
}
fn day_name(st: &State, d: Date) -> String {
    match d.days() - st.today().days() {
        0 => tr("Today").into(),
        1 => due("Domani", "Tomorrow").into(),
        _ => capital(&long_date(d)),
    }
}
fn far(n: i64) -> String {
    match n {
        0 | 1 => String::new(),
        -1 => due("ieri", "yesterday").into(),
        2.. => due("tra {n} giorni", "in {n} days").replace("{n}", &n.to_string()),
        _ => due("{n} giorni fa", "{n} days ago").replace("{n}", &(-n).to_string()),
    }
}
fn events(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    for l in lines(st) {
        let mut r = a.cut_top(l.height()).inset(6.0, 0.0);
        match l {
            Line::Day(d, first) => {
                if first {
                    let (glyph, label, act) = if st.picked.is_some() {
                        (g::CLOSE, due("Torna ai prossimi", "Back to what comes next"), Act::Today)
                    } else {
                        (g::SETTINGS, due("Calendari", "Calendars"), Act::Tab(Tab::Link))
                    };
                    ui.icon_button(r.cut_right(32.0).center(32.0, 32.0), glyph, label, act);
                    ui.icon_button(r.cut_right(32.0).center(32.0, 32.0), g::ADD, due("Nuovo evento", "New event"), Act::Phrase);
                } else {
                    r.cut_top(6.0);
                }
                let size = if first { 15.0 } else { 13.0 };
                let name = day_name(st, d);
                let w = ui.p.measure(&name, size, 400).min(r.w) + 2.0;
                ui.text(&name, r.cut_left(w), size, 400, c.text);
                r.cut_left(10.0);
                match holiday(d) {
                    Some(f) => ui.text(f, r, 12.0, 400, super::trova::feast(&c)),
                    None => ui.text(&far(d.days() - st.today().days()), r, 11.5, 400, c.dim),
                }
            }
            Line::Whole(e) => {
                ui.spot(r, &e.title, 9.0, Act::Event(key(e)));
                let q = rect(r.x - 2.0, r.y + 2.0, r.w + 4.0, 28.0);
                let bg = rgb(e.color);
                let [red, green, blue] = [16, 8, 0].map(|s| (e.color >> s & 255) as f32);
                let ink = if red * 0.299 + green * 0.587 + blue * 0.114 > 135.0 { INCHIOSTRO } else { WHITE };
                ui.p.fill(q, 9.0, bg);
                let mut t = q.inset(10.0, 0.0);
                if e.end - e.start > 86400 {
                    let last = Date::of(e.end - 1);
                    let until = format!("{} {} {}", due("fino a", "until"), last.d, smooth_core::i18n::month(last.m));
                    let w = ui.p.measure(&until, 11.0, 400) + 2.0;
                    ui.right(&until, t.cut_right(w), 11.0, 400, ink.alpha(0.85));
                    t.cut_right(8.0);
                }
                ui.text(&e.title, t, 12.5, 400, ink);
            }
            Line::Timed(e) => {
                let row = r;
                ui.p.fill(rect(r.x, r.y + 4.0, 4.0, r.h - 8.0), 2.0, rgb(e.color));
                r.cut_left(14.0);
                let (from, to) = (st.clock(minutes(e.start)), st.clock(minutes(e.end)));
                let when = if e.end > e.start { format!("{from} – {to}") } else { from };
                let w = ui.p.measure(&when, 12.5, 400).max(82.0) + 2.0;
                ui.text(&when, r.cut_left(w), 12.5, 400, c.dim);
                r.cut_left(10.0);
                ui.text(&e.title, r, 12.5, 400, c.text);
                let long = ui.p.measure(&e.title, 12.5, 400) > r.w;
                let s = ui.spot(row, &e.title, 8.0, Act::Event(key(e)));
                s.tip = long.then(|| e.title.clone());
            }
            Line::Say(t) => ui.text(t, r, 12.5, 400, c.dim),
            Line::More(e, _) => more(ui, r, e),
            Line::Phrase(_) => phrase_box(ui, r),
            Line::Link => {
                let t = due("Collega Google Calendar", "Connect Google Calendar");
                let w = ui.p.measure(t, 12.0, 400) + 28.0;
                pill(ui, rect(r.x, r.y + 5.0, w, 32.0), t, true, Act::Tab(Tab::Link));
            }
        }
    }
}
/// How to connect the calendars.
fn link(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let mut head = a.cut_top(32.0);
    ui.icon_button(head.cut_right(32.0), g::CLOSE, tr("Close"), Act::Tab(Tab::Day));
    ui.text(due("I tuoi calendari", "Your calendars"), head, 15.0, 400, c.text);
    a.cut_top(4.0);
    let t = due(
        "Si apre Google Calendar. Per ogni calendario: tocca il suo nome, scendi fino a «Indirizzo segreto in formato iCal» e copialo. Swoon lo prende da solo e ti avvisa.",
        "Google Calendar opens. For each calendar: click its name, find \"Secret address in iCal format\" and copy it. Swoon takes it by itself and tells you.",
    );
    let h = ui.para(t, rect(a.x, a.y, a.w, a.h - 80.0), 12.5, c.dim);
    a.cut_top(h + 12.0);
    let mut row = a.cut_top(32.0);
    let add = if st.linked { due("Aggiungi", "Add") } else { due("Apri Google Calendar", "Open Google Calendar") };
    let w = ui.p.measure(add, 12.0, 400) + 30.0;
    pill(ui, row.cut_left(w), add, true, Act::Collect);
    if st.linked {
        row.cut_left(AIR);
        let all = due("Scollega tutti", "Disconnect all");
        let w = ui.p.measure(all, 12.0, 400) + 30.0;
        pill(ui, row.cut_left(w), all, false, Act::Disconnected);
    }
}

// Who is looking for me.

/// 0 people, 1 programs, 2 Windows and services.
fn from(n: &Note) -> usize {
    const PEOPLE: [&str; 16] =
        ["whatsapp", "telegram", "discord", "teams", "outlook", "gmail", "posta", "mail", "messenger", "instagram", "slack", "zoom", "skype", "signal", "collegamento al telefono", "phone link"];
    const SERVICES: [&str; 11] = ["onedrive", "windows", "sicurezza", "security", "impostazioni", "microsoft store", "mcafee", "intel", "java", "driver", "aggiornament"];
    let a = n.app.to_lowercase();
    if PEOPLE.iter().any(|p| a.contains(p)) {
        0
    } else if n.aumid.is_empty() || n.aumid.to_lowercase().starts_with("windows.") || SERVICES.iter().any(|p| a.contains(p)) {
        2
    } else {
        1
    }
}
fn bell(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    card(ui, r);
    let mut t = r.inset(14.0, 0.0);
    ui.p.icon(g::BELL, t.cut_left(21.0), 19.0, c.text);
    t.cut_left(12.0);
    let n = st.notes.len();
    let people = st.notes.iter().filter(|n| from(n) == 0).count();
    let name = match n {
        _ if st.notes_denied => due("Notifiche spente", "Notifications are off").into(),
        0 => due("Nessuna notifica", "No notifications").to_string(),
        1 => due("1 notifica", "1 notification").into(),
        n => format!("{n} {}", due("notifiche", "notifications")),
    };
    if people == 0 {
        ui.text(&name, t, 12.5, 400, c.text);
    } else {
        ui.text(&name, rect(t.x, r.cy() - 17.0, t.w, 18.0), 12.5, 400, c.text);
        ui.text(&format!("{people} {}", due("da persone", "from people")), rect(t.x, r.cy() + 1.0, t.w, 15.0), 11.0, 400, c.dim);
    }
    ui.spot(r, &name, CARD, Act::Tab(Tab::Notes));
}
fn notes(ui: &mut Ui) {
    let st = ui.st;
    let mut a = ui.p.area().inset(PAD, PAD);
    let mut head = a.cut_top(40.0);
    a.cut_top(6.0);
    if !st.notes.is_empty() {
        head.cut_right(4.0);
        let t = if st.clearing.is_some() { tr("Cancel") } else { due("Cancella tutte", "Clear all") };
        let w = ui.p.measure(t, 12.0, 400) + 28.0;
        pill(ui, head.cut_right(w).center(w, 32.0), t, st.clearing.is_some(), Act::NotesClear);
        head.cut_right(8.0);
    }
    back(ui, &mut head, tr("Notifications"));
    if st.notes_denied {
        ui.empty(rect(a.x, a.y, a.w, a.h * 0.5), g::BELL, tr("Windows is not sharing notifications"), tr("Allow access in Windows settings"));
        let b = rect(a.cx() - 80.0, a.y + a.h * 0.5, 160.0, 32.0);
        ui.button(b, None, tr("Open settings"), Kind::Normal, Act::Url("ms-settings:privacy-notifications".into()));
    } else if st.notes.is_empty() || st.clearing.is_some() {
        let sub = if st.clearing.is_some() { due("Hai qualche secondo per ripensarci", "You have some seconds to change your mind") } else { "" };
        ui.empty(a, g::CHECK, due("Hai visto tutto", "You have seen everything"), sub);
    } else {
        ui.out.body = Some((a, groups(st).iter().map(|x| x.height()).sum()));
    }
}
/// One program in the list, or the title of a group before it.
enum Pack<'a> {
    Title(usize),
    App(Vec<&'a Note>, bool),
}
const NOTE: f32 = 50.0;
impl Pack<'_> {
    fn height(&self) -> f32 {
        match self {
            Pack::Title(_) => 32.0,
            Pack::App(v, all) => 38.0 + shown(v, *all) as f32 * NOTE + if v.len() > 2 { 30.0 } else { 0.0 } + 6.0 + AIR,
        }
    }
}
fn shown(v: &[&Note], all: bool) -> usize {
    if all { v.len() } else { v.len().min(2) }
}
fn groups(st: &State) -> Vec<Pack<'_>> {
    let mut out = vec![];
    for g in 0..3 {
        let mut apps: Vec<Vec<&Note>> = vec![];
        for n in st.notes.iter().filter(|n| from(n) == g) {
            match apps.iter_mut().find(|v| v[0].app == n.app) {
                Some(v) => v.push(n),
                None => apps.push(vec![n]),
            }
        }
        if !apps.is_empty() {
            out.push(Pack::Title(g));
        }
        out.extend(apps.into_iter().map(|v| {
            let all = st.unfolded.contains(&v[0].app);
            Pack::App(v, all)
        }));
    }
    out
}
fn note_list(ui: &mut Ui) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area();
    for x in groups(st) {
        let r = a.cut_top(x.height());
        match x {
            Pack::Title(n) => {
                let t = [due("Persone", "People"), due("App", "Apps"), due("Windows e servizi", "Windows and services")][n];
                ui.text(t, r.inset(6.0, 0.0), 13.0, 400, c.dim);
            }
            Pack::App(v, all) => {
                let r = rect(r.x, r.y, r.w, r.h - AIR);
                card(ui, r);
                let mut b = r.inset(8.0, 0.0);
                let mut h = b.cut_top(38.0);
                h.cut_left(4.0);
                ui.sender(v[0], h.cut_left(20.0).center(20.0, 20.0));
                h.cut_left(9.0);
                if !v[0].aumid.is_empty() {
                    let t = super::settings::voice(st.cfg.alerts.voice(&v[0].aumid)).0;
                    let w = ui.p.measure(t, 11.0, 400) + 20.0;
                    pill(ui, h.cut_right(w).center(w, 24.0), t, false, Act::Open(What::Menu(Menu::Voice(v[0].aumid.clone()))));
                    h.cut_right(4.0);
                }
                if v.len() > 1 {
                    ui.right(&v.len().to_string(), h.cut_right(26.0).inset(4.0, 0.0), 11.0, 400, c.dim);
                }
                ui.text(&v[0].app, h, 12.5, 400, c.text);
                for n in &v[..shown(&v, all)] {
                    let q = b.cut_top(NOTE);
                    ui.spot(q, &format!("{}: {}. {}", n.app, n.title, n.body), 11.0, Act::NoteOpen(n.id));
                    let mut t = q.inset(6.0, 5.0);
                    ui.icon_button(t.cut_right(28.0).center(26.0, 26.0), g::CLOSE, tr("Dismiss"), Act::NoteDismiss(n.id));
                    let when = ago(st, n.at);
                    let w = ui.p.measure(&when, 11.0, 400) + 2.0;
                    let mut top = t.cut_top(20.0);
                    ui.right(&when, top.cut_right(w), 11.0, 400, c.dim);
                    top.cut_right(8.0);
                    ui.text(&n.title, top, 12.5, 400, c.text);
                    ui.text(&n.body.replace('\n', " "), t, 11.5, 400, c.dim);
                }
                if v.len() > 2 {
                    let t = if all { due("Mostra meno", "Show less").into() } else { due("Mostra le altre {n}", "Show {n} more").replace("{n}", &(v.len() - 2).to_string()) };
                    let q = b.cut_top(30.0);
                    ui.center(&t, q, 11.5, 400, c.accent);
                    ui.spot(q, &t, 9.0, Act::Unfold(v[0].app.clone()));
                }
            }
        }
    }
}

pub fn body(ui: &mut Ui) {
    if ui.st.tab == Tab::Notes {
        note_list(ui)
    } else {
        events(ui)
    }
}

pub fn ago(st: &State, utc: i64) -> String {
    let s = (super::bar::utc(st) - utc).max(0);
    match s {
        0..=59 => tr("now").into(),
        60..=3599 => format!("{} {}", s / 60, tr("min")),
        3600..=86399 => format!("{} {}", s / 3600, tr("h")),
        _ => smooth_core::i18n::plural((s / 86400) as u64, "day", "days"),
    }
}

pub(super) fn transport_keys(
    ui: &mut Ui,
    keys: Rect,
    playing: bool,
    prev: Option<smooth_platform::media::Cmd>,
    toggle: Option<smooth_platform::media::Cmd>,
    next: Option<smooth_platform::media::Cmd>,
) {
    let c = ui.c;
    let m = keys.center(128.0, 32.0);
    let [p, k, n] = [0.0, 48.0, 96.0].map(|x| rect(m.x + x, m.y, 32.0, 32.0));
    if let Some(cmd) = prev {
        ui.icon_button(p, g::PREV, tr("Previous"), Act::Media(cmd));
    }
    if let Some(cmd) = toggle {
        ui.p.circle(k.cx(), k.cy(), 16.0, c.text);
        let ink = if c.dark { smooth_core::color::rgb(0x111114) } else { smooth_core::color::Color::WHITE };
        ui.p.icon(if playing { g::PAUSE } else { g::PLAY }, k, 14.0, ink);
        ui.spot(k, if playing { tr("Pause") } else { tr("Play") }, 16.0, Act::Media(cmd));
    }
    if let Some(cmd) = next {
        ui.icon_button(n, g::NEXT, tr("Next"), Act::Media(cmd));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn state() -> State {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        st.now = Date::new(2026, 12, 28).at(15 * 60);
        st.day = st.today();
        st
    }
    fn event(title: &str, d: i64, from: i64, to: i64, all_day: bool) -> Event {
        let day = Date::new(2026, 12, 28).add(d).at(0);
        Event { title: title.into(), start: day + from * 3600, end: day + to * 3600, all_day, ..Default::default() }
    }
    #[test]
    fn what_is_over_is_not_next() {
        let mut st = state();
        st.events = vec![event("over", 0, 9, 10, false), event("now", 0, 14, 16, false), event("trip", -2, 0, 24 * 5, true), event("late", 91, 9, 10, false)];
        let v = next(&st);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].1.iter().map(|e| e.title.as_str()).collect::<Vec<_>>(), ["trip", "now"]);
    }
    #[test]
    fn others_come_last_and_a_feast_is_said_once() {
        let mut st = state();
        st.events = vec![Event { rank: OTHERS, ..event("theirs", 4, 0, 24, true) }, event("mine", 4, 20, 21, false), event("Capodanno", 4, 0, 24, true)];
        assert_eq!(day(&st, Date::new(2027, 1, 1)).iter().map(|e| e.title.as_str()).collect::<Vec<_>>(), ["mine", "theirs"]);
    }
    #[test]
    fn months_stop_where_events_do() {
        let mut st = state();
        assert_eq!(turned(&st, 1), Date::new(2027, 1, 1));
        st.day = turned(&st, -9);
        assert_eq!(st.day, Date::new(2026, 10, 1));
        assert_eq!(turned(&st, -1), st.day);
    }
    #[test]
    fn every_month_is_named_when_its_weeks_are_seen() {
        let st = state();
        let (first, last) = origin(&st);
        assert_eq!((first, last), (Date::new(2026, 9, 28), Date::new(2027, 7, 4)));
        for n in -BACK..=AHEAD {
            let m = turned(&st, n);
            assert_eq!(month_at(&st, week_y(&st, m)), m);
        }
        // The card shows whole weeks, however low the screen, and so does the end of the list.
        for h in [420.0, 560.0, 700.0, 1000.0] {
            let rows = (parts(rect(0.0, 0.0, 400.0, h))[1].h - HEAD - 8.0) / WEEK;
            assert_eq!(rows, rows.round());
        }
        // Week by week the title moves on by one month at most, and never back.
        let all: Vec<i64> = (0..34).map(|w| month_at(&st, w as f32 * WEEK).days()).collect();
        assert!(all.windows(2).all(|p| (0..=31).contains(&(p[1] - p[0]))));
    }
}
