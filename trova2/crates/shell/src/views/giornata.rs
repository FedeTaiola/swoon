//! «Screen time» of the companion: the day is a sea, as high as the minutes at the computer in each hour.
//! Pointing or the arrows move the sun. The week is a tall picture that can be saved and shown.
use super::trova::*;
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Painter;
use smooth_core::date::Date;
use smooth_core::i18n::{capital, long_date, span, tr, weekday};
use smooth_core::store::ScreenTime;
use smooth_core::tavolozza::{ARANCIO, AZZURRO, INCHIOSTRO, NOTTE};
use smooth_core::{rect, Rect};

/// The page is as wide as the companion's others, less its margins.
const WAVE: f32 = 140.0;
const APP: f32 = 34.0;
const APPS: usize = 5;
/// The preview of the week: nine by sixteen.
const PREVIEW: (f32, f32) = (198.0, 352.0);
/// The picture as it is drawn; saved three times as large, 1080 by 1920.
pub const POSTER: (f32, f32) = (360.0, 640.0);

pub struct Week {
    /// Seconds of each day of the week.
    pub days: [i64; 7],
    pub first: Date,
    /// The app used most, and for how long.
    pub top: Option<(String, i64)>,
}

impl Week {
    pub fn of(screen: &ScreenTime, day: Date, monday: bool) -> Week {
        let first = day.week_start(monday);
        let days = std::array::from_fn(|i| screen.total(first.add(i as i64)));
        let mut apps = std::collections::BTreeMap::<&String, i64>::new();
        for (app, secs) in (0..7).filter_map(|i| screen.days.get(&first.add(i).key())).flatten() {
            *apps.entry(app).or_default() += secs;
        }
        let top = apps.into_iter().max_by_key(|a| a.1).map(|(a, s)| (a.clone(), s));
        Week { days, first, top }
    }
    pub fn total(&self) -> i64 {
        self.days.iter().sum()
    }
    pub fn fullest(&self) -> Option<Date> {
        let (i, secs) = self.days.iter().enumerate().max_by_key(|d| d.1)?;
        (*secs > 0).then(|| self.first.add(i as i64))
    }
}

/// Seconds at the computer in each hour of a day; none where hours were not kept.
fn hours(st: &State, day: Date) -> Option<[i64; 24]> {
    let kept = st.screen.hours.get(&day.key())?;
    Some(std::array::from_fn(|h| kept.get(&(h as u8)).map_or(0, |a| a.values().sum())))
}
/// The hours on show: those with something in them, never fewer than ten.
fn shown(v: &[i64; 24]) -> (usize, usize) {
    let first = v.iter().position(|s| *s > 0).unwrap_or(9);
    let last = v.iter().rposition(|s| *s > 0).unwrap_or(first);
    // Late in the day the ten hours end at the last one.
    let from = first.min(14);
    (from, last.max(from + 9))
}
/// The hour the sun stands on: the chosen one, or the fullest.
pub fn chosen(st: &State) -> Option<(usize, (usize, usize))> {
    let v = hours(st, st.today().add(st.screen_day))?;
    let (a, b) = shown(&v);
    let fullest = (a..=b).max_by_key(|h| v[*h]).unwrap_or(a);
    Some((st.hour.map_or(fullest, |h| (h as usize).clamp(a, b)), (a, b)))
}

pub fn height(st: &State) -> f32 {
    let page = 34.0 + 6.0 + 30.0;
    if st.week_view {
        return page + 10.0 + PREVIEW.1 + 12.0 + 34.0;
    }
    let day = st.today().add(st.screen_day);
    let sea = if st.screen.hours.contains_key(&day.key()) { 6.0 + WAVE + 8.0 + 42.0 } else { 0.0 };
    page + 8.0 + 30.0 + sea + APP * st.screen.top(day, APPS).len().max(1) as f32
}

/// A week is told in hours: `27h`, not `1d 3h`.
fn hours_long(secs: i64) -> String {
    if secs < 86_370 { span(secs) } else { format!("{}h", (secs + 1800) / 3600) }
}

/// A sea with a smooth top through `v` (each 0 to 1), from `x` to `x + w`, resting on `base`.
fn sea(v: &[f32], x: f32, w: f32, base: f32, calm: f32, high: f32) -> String {
    let n = v.len().max(2) - 1;
    let at = |i: usize| (x + w * i as f32 / n as f32, base - calm - v.get(i).copied().unwrap_or(0.0) * high);
    let (x0, y0) = at(0);
    let mut d = format!("M{x0} {y0}");
    for i in 1..=n {
        let ((ax, ay), (bx, by)) = (at(i - 1), at(i));
        let m = (ax + bx) / 2.0;
        d += &format!("C{m} {ay} {m} {by} {bx} {by}");
    }
    d + &format!("L{} {base}L{x} {base}Z", x + w)
}

/// The picture of a week, at any size that is nine by sixteen. `app` is the name of the app used most.
pub fn poster(p: &Painter, r: Rect, week: &Week, app: &str) {
    let k = r.w / POSTER.0;
    let q = |x: f32, y: f32, w: f32, h: f32| rect(r.x + x * k, r.y + y * k, w * k, h * k);
    let say = |s: &str, x: f32, y: f32, h: f32, size: f32, col: Color| {
        p.text(s, q(x, y, POSTER.0 - 2.0 * x, h), Ui::style(size * k, 400, col, smooth_compose::painter::Align::Left));
    };
    p.fill_slant(r, 0.0, NOTTE.0, NOTTE.1);
    say(due("La mia settimana", "My week"), 32.0, 40.0, 30.0, 20.0, WHITE);
    let last = week.first.add(6);
    let dates = format!("{} – {}", long_date(week.first), long_date(last));
    say(&dates, 32.0, 72.0, 20.0, 12.0, WHITE.alpha(0.75));
    match &week.top {
        Some((_, secs)) => {
            say(&span(*secs), 32.0, 130.0, 70.0, 52.0, WHITE);
            say(&due("su {}", "on {}").replace("{}", app), 32.0, 200.0, 28.0, 18.0, WHITE);
        }
        None => say(tr("Nothing recorded that day"), 32.0, 150.0, 28.0, 16.0, WHITE),
    }
    if let Some(d) = week.fullest() {
        say(due("Il giorno più pieno", "The fullest day"), 32.0, 262.0, 20.0, 12.0, WHITE.alpha(0.75));
        say(&capital(weekday(d.weekday())), 32.0, 282.0, 28.0, 20.0, WHITE);
    }
    say(&due("{} al PC", "{} at the PC").replace("{}", &hours_long(week.total())), 32.0, 326.0, 22.0, 13.0, WHITE.alpha(0.85));
    let most = week.days.iter().copied().max().unwrap_or(0).max(3600) as f32;
    let v: Vec<f32> = week.days.iter().map(|s| *s as f32 / most).collect();
    p.circle(r.x + 278.0 * k, r.y + 384.0 * k, 30.0 * k, ARANCIO);
    let base = r.bottom();
    p.vector(&sea(&v, r.x, r.w, base, 90.0 * k, 160.0 * k), (0.0, 0.0), None, AZZURRO);
    p.vector(&sea(&v, r.x, r.w, base, 52.0 * k, 138.0 * k), (0.0, 0.0), None, WHITE);
    for (i, _) in v.iter().enumerate() {
        let name: String = capital(weekday(week.first.add(i as i64).weekday())).chars().take(1).collect();
        let x = (i as f32 / 6.0 * (POSTER.0 - 48.0) + 24.0) * k;
        p.text(&name, rect(r.x + x - 12.0 * k, base - 30.0 * k, 24.0 * k, 18.0 * k), Ui::style(12.0 * k, 400, INCHIOSTRO, smooth_compose::painter::Align::Center));
    }
}

pub fn draw(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    let today = st.today();
    let day = today.add(st.screen_day);
    let mut h = a.cut_top(34.0);
    a.cut_top(6.0);
    if st.screen_day < 0 {
        ui.icon_button(h.cut_right(30.0).center(28.0, 28.0), g::RIGHT, tr("Next day"), Act::ScreenDay(st.screen_day + 1));
    } else {
        h.cut_right(30.0);
    }
    ui.icon_button(h.cut_right(30.0).center(28.0, 28.0), g::LEFT, tr("Previous day"), Act::ScreenDay(st.screen_day - 1));
    super::assist::back(ui, rect(h.x - 6.0, h.y, 30.0, h.h));
    h.cut_left(30.0);
    ui.text(tr("Screen time"), h, 15.0, 400, c.text);
    let mut tabs = a.cut_top(30.0);
    for (name, week) in [(due("Oggi", "Today"), false), (due("La settimana", "The week"), true)] {
        let name = match st.screen_day {
            0 => name,
            _ if week => name,
            _ => due("Il giorno", "The day"),
        };
        let w = ui.p.measure(name, 12.0, 400) + 26.0;
        pill(ui, tabs.cut_left(w).center(w, 26.0), name, st.week_view == week, Act::WeekView(week));
        tabs.cut_left(6.0);
    }
    if st.week_view {
        let week = Week::of(&st.screen, day, st.cfg.general.week_starts_monday);
        a.cut_top(10.0);
        let r = a.cut_top(PREVIEW.1).center(PREVIEW.0, PREVIEW.1);
        let app = week.top.as_ref().map_or_else(String::new, |t| st.app_name(&t.0));
        ui.p.inside(r, CARD, || poster(ui.p, r, &week, &app));
        a.cut_top(12.0);
        let name = match st.saved {
            Some(true) => due("Salvata in Immagini", "Saved to Pictures"),
            Some(false) => due("Non sono riuscito a salvarla", "It could not be saved"),
            None => due("Salva immagine", "Save picture"),
        };
        ui.slim(a.cut_top(34.0), None, name, Kind::Primary, Act::SaveWeek);
        return;
    }
    a.cut_top(8.0);
    let t = a.cut_top(30.0);
    let name = match st.screen_day {
        // The tab has said it.
        0 => String::new(),
        -1 => tr("Yesterday").to_string(),
        _ => long_date(day),
    };
    let total = span(st.screen.total(day));
    let w = ui.p.measure(&total, 22.0, 400) + 2.0;
    ui.text(&total, rect(t.x, t.y, w, t.h), 22.0, 400, c.text);
    ui.right(&name, t, 12.5, 400, c.dim);
    if let (Some((sel, (from, to))), Some(v)) = (chosen(st), hours(st, day)) {
        a.cut_top(6.0);
        let r = a.cut_top(WAVE);
        a.cut_top(8.0);
        let values: Vec<f32> = (from..=to).map(|h| (v[h] as f32 / 3600.0).min(1.0)).collect();
        let step = r.w / (to - from) as f32;
        let (base, calm, high) = (r.bottom() - 18.0, 14.0, r.h - 18.0 - 14.0 - 30.0);
        ui.p.inside(r, CARD, || {
            ui.p.fill_slant(r, CARD, NOTTE.0, NOTTE.1);
            ui.p.vector(&sea(&values, r.x, r.w, r.bottom(), calm + 18.0, high), (0.0, 0.0), None, AZZURRO);
            ui.p.vector(&sea(&values, r.x, r.w, r.bottom(), 18.0, high * 0.9), (0.0, 0.0), None, WHITE);
        });
        for h in (from..=to).step_by(3) {
            let x = (r.x + (h - from) as f32 * step).clamp(r.x + 12.0, r.right() - 12.0);
            ui.center(&format!("{h:02}"), rect(x - 14.0, base, 28.0, 16.0), 10.0, 400, INCHIOSTRO);
        }
        for h in from..=to {
            let q = rect(r.x + ((h - from) as f32 - 0.5) * step, r.y, step, r.h);
            let q = rect(q.x.max(r.x), q.y, q.right().min(r.right()) - q.x.max(r.x), q.h);
            let label = format!("{} · {}", st.clock(h as i64 * 60), span(v[h]));
            ui.spot(q, &label, 0.0, Act::Hour(h as u8)).glow = None;
        }
        // The sun rides the crest; it is a sprite, so that a spring carries it.
        let x = (r.x + (sel - from) as f32 * step).clamp(r.x + 13.0, r.right() - 13.0);
        let y = r.bottom() - calm - 18.0 - values[sel - from] * high - 17.0;
        ui.out.sprites.push(Sprite { key: "sun".into(), r: rect(x - 11.0, y - 11.0, 22.0, 22.0), draw: Drawn::Dot(ARANCIO), magnify: false, tilt: 0.0 });
        let app = st.screen.hours.get(&day.key()).and_then(|d| d.get(&(sel as u8))).and_then(|a| a.iter().max_by_key(|x| x.1));
        let app = app.map_or_else(|| due("PC spento o fermo", "Nothing going on").to_string(), |x| st.app_name(x.0));
        let mut l = a.cut_top(42.0);
        ui.text(&format!("{} · {app}", st.clock(sel as i64 * 60)), l.cut_top(19.0), 13.0, 400, c.text);
        ui.text(&due("{} al PC in quest'ora", "{} at the PC in this hour").replace("{}", &span(v[sel])), l.cut_top(17.0), 11.5, 400, c.dim);
    }
    let top = st.screen.top(day, APPS);
    if top.is_empty() {
        ui.text(tr("Nothing recorded that day"), a.cut_top(APP), 13.0, 400, c.faint);
    }
    for (id, s) in top {
        let mut r = a.cut_top(APP);
        ui.picture(&IconRef::App(id.clone()), r.cut_left(24.0).center(22.0, 22.0));
        r.cut_left(10.0);
        ui.right(&span(s), r.cut_right(74.0), 12.0, 400, c.dim);
        ui.text(&st.app_name(&id), r, 12.5, 400, c.text);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_week_and_its_hours() {
        let mut s = ScreenTime::default();
        let thu = Date::new(2026, 12, 24);
        s.add(thu, "Edge", 100);
        s.add(thu.add(1), "Editor", 3000);
        s.add(thu.add(-7), "Old", 9000);
        let w = Week::of(&s, thu, true);
        assert_eq!((w.total(), w.top.clone(), w.fullest()), (3100, Some(("Editor".into(), 3000)), Some(thu.add(1))));
        assert_eq!(Week::of(&ScreenTime::default(), thu, true).fullest(), None);
        let mut v = [0; 24];
        assert_eq!(shown(&v), (9, 18));
        v[22] = 1;
        v[23] = 1;
        let (a, b) = shown(&v);
        assert!(a <= 14 && b == 23 && b - a >= 9, "{a} {b}");
        (v[22], v[23], v[8], v[19]) = (0, 0, 1, 1);
        assert_eq!(shown(&v), (8, 19));
    }
}
