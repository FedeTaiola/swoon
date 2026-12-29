//! What the companion says when it is opened: the one thing that helps most right now, with its button, and
//! something it noticed. Plain rules on what is on this computer already; nobody is asked, nothing is sent.
use super::assist::{ahead, until};
use super::carta::{Mezzo, Piede};
use super::saluti::greet;
use super::trova::due;
use crate::state::*;
use smooth_compose::sea::Mood;
use smooth_core::date::{minutes, Date};
use smooth_core::i18n::{capital, span, weekday};

const HOUR: i64 = 3600;
/// So long without a break is worth a word.
const LONG: i64 = 2 * HOUR;
/// Less than this at the computer does not count as a day.
const A_DAY: i64 = 600;
/// What somebody works on. Pictures and films are opened to be looked at.
const WORK: [&str; 26] = [
    "doc", "docx", "odt", "rtf", "pdf", "txt", "md", "tex", "xls", "xlsx", "ods", "csv", "ppt", "pptx", "odp", "ipynb", "psd", "ai", "afdesign", "afphoto", "svg", "drp", "prproj", "blend", "dwg", "fig",
];

#[derive(Clone)]
pub struct Idea {
    pub id: String,
    pub title: String,
    pub sub: String,
    /// The title is a number, and that is the news.
    pub number: bool,
    /// Its button; without a word there is none.
    pub yes: (&'static str, Act),
    /// The other button, where it is not «not now».
    pub no: Option<(&'static str, Act)>,
    pub mood: Mood,
    /// What stands between the words and the buttons, and below those.
    pub mezzo: Mezzo,
    pub piede: Piede,
    /// It is worth a word in the pill, once. With its sign and the reason.
    pub forte: Option<(char, String)>,
}
impl Default for Idea {
    fn default() -> Idea {
        Idea { id: String::new(), title: String::new(), sub: String::new(), number: false, yes: ("", Act::None), no: None, mood: Mood::Calm, mezzo: Mezzo::Niente, piede: Piede::Niente, forte: None }
    }
}

/// The first that is true and was not put off today.
pub fn idea(st: &State) -> Option<Idea> {
    use crate::compagno::{abitudine, casa, ciak, regia, scena};
    let put_off = |i: &Idea| st.cfg.alerts.not_now.get(&i.id) == Some(&st.today());
    let all: [fn(&State) -> Option<Idea>; 12] = [ciak, soon, super::puntini::puntino, casa, regia, scena, resume, abitudine, pause, tomorrow, disk, super::sapevi::consiglio];
    all.into_iter().filter_map(|f| f(st)).find(|i| !put_off(i))
}
/// What the first page is about: what is being talked over with the user comes before any idea.
pub fn current(st: &State) -> Option<Idea> {
    st.comp.carta.clone().or_else(|| idea(st))
}
fn calendar() -> (&'static str, Act) {
    (due("Apri calendario", "Open calendar"), Act::Open(What::Home))
}
fn soon(st: &State) -> Option<Idea> {
    // Without a time they are kept at midnight.
    let (start, title, place) = ahead(st).into_iter().find(|e| e.0 >= st.now - 300 && e.0 - st.now <= HOUR && minutes(e.0) != 0)?;
    let left = ((start - st.now + 59) / 60).max(0) as u8;
    let mut sub = capital(&until(st, start));
    if !place.is_empty() && !place.contains("://") {
        sub += &format!(" · {place}");
    }
    let link = st.events.iter().filter(|e| e.start == start && e.title == title).find_map(|e| e.link.clone());
    let yes = link.map_or_else(calendar, |l| (due("Entra", "Join"), Act::Url(l)));
    Some(Idea { id: format!("soon{start}{title}"), title, sub, yes, mood: if left > 0 { Mood::Soon(left) } else { Mood::Calm }, ..Default::default() })
}
/// In the morning, before anything was opened: what was open last.
fn resume(st: &State) -> Option<Idea> {
    // Who works past midnight is still in the day before.
    let day = |at: i64| Date::of(at - 5 * HOUR);
    if !(5 * 60..12 * 60).contains(&minutes(st.now)) || st.recent.first().is_none_or(|r| day(r.2) >= day(st.now)) {
        return None;
    }
    let work = |path: &str| std::path::Path::new(path).extension().is_some_and(|e| WORK.iter().any(|w| e.eq_ignore_ascii_case(w)));
    let (name, path, at) = st.recent.iter().find(|r| work(&r.1))?;
    let when = match day(st.now).days() - day(*at).days() {
        1 => due("Ieri", "Yesterday").to_string(),
        2..=4 => capital(weekday(day(*at).weekday())),
        _ => return None,
    };
    let sub = due("{} eri su ", "{} you were on ").replace("{}", &when) + name;
    Some(Idea { id: "resume".into(), title: greet(st, st.name(), false), sub, yes: (due("Riprendi", "Resume"), Act::Url(path.clone())), ..Default::default() })
}
fn pause(st: &State) -> Option<Idea> {
    if st.streak < LONG || st.timer.is_some() {
        return None;
    }
    Some(Idea {
        id: "pause".into(),
        title: span(st.streak),
        sub: due("di fila al PC. Una pausa?", "in a row at the PC. A break?").into(),
        number: true,
        yes: (due("Pausa 10 min", "10 min break"), Act::Timer(600)),
        ..Default::default()
    })
}
/// Late in the evening: tomorrow begins early.
fn tomorrow(st: &State) -> Option<Idea> {
    let late = minutes(st.now) < 4 * 60;
    if !late && minutes(st.now) < 21 * 60 {
        return None;
    }
    let day = st.today().add(if late { 0 } else { 1 });
    let (start, _, title, ..) = st.agenda(day).into_iter().find(|e| e.0 > day.at(0) && e.0 > st.now)?;
    if minutes(start) > 10 * 60 {
        return None;
    }
    let begins = if late { due("Oggi si inizia: {}", "Today begins: {}") } else { due("Domani si inizia: {}", "Tomorrow begins: {}") };
    Some(Idea { id: "tomorrow".into(), title: st.clock(minutes(start)), sub: begins.replace("{}", &title), number: true, yes: calendar(), ..Default::default() })
}
fn disk(st: &State) -> Option<Idea> {
    Some(Idea {
        id: DISK.into(),
        title: crate::ui::bytes(st.disk.filter(|_| st.disk_news())?.0),
        sub: due("liberi: disco quasi pieno", "free: the disk is nearly full").into(),
        number: true,
        yes: (due("Libera spazio", "Free up space"), Act::Url("ms-settings:storagesense".into())),
        ..Default::default()
    })
}
/// Putting this one off keeps it away for a week, in the pill as well.
pub const DISK: &str = "disk";

fn in_a_row(st: &State) -> String {
    due("Al PC da {} di fila", "At the PC for {} in a row").replace("{}", &span(st.streak))
}
/// How long a usual day at the computer is, from the two weeks before that day; too few of them say nothing.
fn usual(st: &State, before: Date) -> Option<i64> {
    let days: Vec<i64> = (1..=14).map(|n| st.screen.total(before.add(-n))).filter(|t| *t >= A_DAY).collect();
    (days.len() >= 4).then(|| days.iter().sum::<i64>() / days.len() as i64)
}
pub struct Noticed {
    pub words: String,
    pub value: String,
    /// That day and the usual one, where it is about the two.
    pub bars: Option<[(&'static str, i64); 2]>,
}
/// Something about the user, compared with nobody but themselves: the words, and a value beside them.
pub fn noticed(st: &State, idea: Option<&Idea>) -> Option<Noticed> {
    let day = st.today();
    let against = |name, day| usual(st, day).map(|u| [(name, st.screen.total(day)), (due("Di solito", "Usually"), u)]);
    let diff = |b: &Option<[(&str, i64); 2]>| b.map_or(0, |[a, u]| a.1 - u.1);
    let bars = against(due("Oggi", "Today"), day);
    let more = diff(&bars);
    if more >= HOUR {
        return Some(Noticed { words: due("Oggi al PC più del solito", "More at the PC than usual").into(), value: format!("+{}", span(more)), bars });
    }
    if st.streak >= LONG && idea.is_none_or(|i| i.id != "pause") {
        return Some(Noticed { words: in_a_row(st), value: String::new(), bars: None });
    }
    let past = day.add(-1);
    let bars = against(due("Ieri", "Yesterday"), past);
    let (then, diff) = (st.screen.total(past), diff(&bars));
    if minutes(st.now) < 12 * 60 && then >= A_DAY && diff.abs() >= HOUR {
        let words = if diff > 0 { due("Ieri al PC più del solito", "Yesterday more than usual") } else { due("Ieri al PC meno del solito", "Yesterday less than usual") };
        return Some(Noticed { words: words.into(), value: format!("{}{}", if diff > 0 { "+" } else { "−" }, span(diff.abs())), bars });
    }
    let (app, secs) = st.screen.top(day, 1).pop().filter(|t| t.1 >= HOUR / 2)?;
    Some(Noticed { words: due("Oggi soprattutto {}", "Mostly {} today").replace("{}", &st.app_name(&app)), value: span(secs), bars: None })
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_core::config::Config;
    use smooth_core::store::OwnEvent;

    fn at(hour: i64, min: i64) -> State {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Config::default(), look);
        st.now = Date::new(2026, 12, 29).at(hour * 60 + min);
        st
    }
    fn says(st: &State) -> String {
        idea(st).map_or(String::new(), |i| i.id)
    }
    #[test]
    fn the_most_useful_comes_first_and_can_be_put_off() {
        let mut st = at(9, 0);
        assert_eq!(says(&st), "");
        st.disk = Some((5, 100));
        assert_eq!(says(&st), "disk");
        st.streak = LONG;
        assert_eq!(says(&st), "pause");
        st.recent = vec![("a.docx".into(), r"C:\a.docx".into(), st.now - 12 * HOUR)];
        assert_eq!(says(&st), "resume");
        st.own = vec![OwnEvent { title: "Exam".into(), start: st.now + 20 * 60 }];
        let first = idea(&st).unwrap();
        assert!(first.id.starts_with("soon") && first.mood == Mood::Soon(20));
        st.cfg.alerts.not_now.insert(first.id, st.today());
        assert_eq!(says(&st), "resume");
        st.cfg.alerts.not_now.insert("resume".into(), st.today().add(-1));
        assert_eq!(says(&st), "resume", "that was yesterday");
        st.cfg.alerts.disk_seen = Some(st.today());
        (st.recent, st.streak) = (vec![], 0);
        st.own.clear();
        assert_eq!(says(&st), "", "a week of rest from the disk");
    }
    #[test]
    fn resumes_only_work_of_another_day() {
        let mut st = at(9, 0);
        let file = |n: &str, at| (n.to_string(), format!(r"C:\{n}"), at);
        let now = st.now;
        let mut with = |v: Vec<(String, String, i64)>| {
            st.recent = v;
            idea(&st).map_or(String::new(), |i| i.sub)
        };
        assert_eq!(with(vec![file("film.mp4", now - 11 * HOUR), file("a.PDF", now - 12 * HOUR)]), "Yesterday you were on a.PDF");
        assert_eq!(with(vec![file("a.pdf", now - 7 * HOUR)]), "Yesterday you were on a.pdf", "at two in the night");
        assert_eq!(with(vec![file("a.pdf", now - 72 * HOUR)]), "Saturday you were on a.pdf");
        assert_eq!(with(vec![file("a.pdf", now - 200 * HOUR)]), "");
        assert_eq!(with(vec![file("b.png", now - HOUR), file("a.pdf", now - 12 * HOUR)]), "", "already at it");
    }
    #[test]
    fn speaks_of_tomorrow_only_when_it_is_late_and_that_is_early() {
        let mut st = at(22, 0);
        let day = st.today().add(1);
        let own = |min| vec![OwnEvent { title: "Lesson".into(), start: day.at(min) }];
        st.own = own(8 * 60 + 30);
        let first = idea(&st).unwrap();
        assert_eq!((first.title.as_str(), first.sub.as_str(), first.number), ("8:30", "Tomorrow begins: Lesson", true));
        st.own = own(11 * 60);
        assert_eq!(says(&st), "");
        st.own = own(0);
        assert_eq!(says(&st), "", "it has no time");
        st.own = own(8 * 60 + 30);
        st.now = day.at(60);
        assert_eq!(idea(&st).unwrap().sub, "Today begins: Lesson");
        st.now = day.at(-6 * 60);
        assert_eq!(says(&st), "");
    }
    #[test]
    fn compares_with_the_usual_only_when_there_is_one() {
        let mut st = at(10, 0);
        let day = st.today();
        let told = |st: &State| noticed(st, None).map_or(String::new(), |n| format!("{} {}", n.words, n.value).trim_end().to_string());
        assert_eq!(told(&st), "");
        st.screen.add(day.add(-1), "a", HOUR);
        assert_eq!(told(&st), "", "one day is no habit");
        for n in 2..=5 {
            st.screen.add(day.add(-n), "a", 3 * HOUR);
        }
        assert_eq!(told(&st), "Yesterday less than usual −2h");
        assert_eq!(noticed(&st, None).unwrap().bars, Some([("Yesterday", HOUR), ("Usually", 3 * HOUR)]));
        st.streak = LONG;
        assert_eq!(told(&st), "At the PC for 2h in a row");
        let break_ = idea(&st);
        assert_ne!(noticed(&st, break_.as_ref()).unwrap().words, "At the PC for 2h in a row", "not twice");
        st.screen.add(day, "a", 5 * HOUR);
        assert!(told(&st).starts_with("More at the PC than usual +"));
    }
}
