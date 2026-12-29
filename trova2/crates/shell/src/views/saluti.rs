//! What Swoon says when it is opened: another greeting every time, by the hour and the day. Chosen by Fede on 29/12/2026.
//! No words that would have to know whether they speak to a man or a woman.
use super::trova::due;
use crate::state::State;
use smooth_core::date::{minutes, Date};

type Line = (&'static str, &'static str);
const MORNING: &[Line] = &[
    ("Buongiorno, {}", "Good morning, {}"),
    ("Ehilà, {}", "Hey there, {}"),
    ("Caffè e si comincia?", "Coffee first?"),
    ("Già in piedi, {}?", "Up already, {}?"),
    ("Mare calmo, si parte", "Calm sea, off we go"),
    ("Che si fa oggi?", "What is the plan today?"),
];
const AFTERNOON: &[Line] = &[
    ("Buon pomeriggio, {}", "Good afternoon, {}"),
    ("Di nuovo all'opera, {}", "Back at it, {}"),
    ("Novità, {}?", "What's new, {}?"),
    ("Come va, {}?", "How is it going, {}?"),
    ("Pausa o si tira dritto?", "A break, or straight on?"),
];
const EVENING: &[Line] = &[
    ("Buonasera, {}", "Good evening, {}"),
    ("{} è tra noi!", "{} returns!"),
    ("Com'è andata oggi, {}?", "How was your day, {}?"),
    ("Rieccoti, {}", "There you are, {}"),
];
const NIGHT: &[Line] = &[
    ("Sessione notturna, {}?", "Night session, {}?"),
    ("Ciao, creatura notturna", "Hello, night owl"),
    ("Che hai in mente stasera?", "What's on your mind tonight?"),
    ("Come procede, {}?", "How is it coming along, {}?"),
    ("Ancora qui, {}?", "Still here, {}?"),
];
/// From Monday on.
const DAYS: [&[Line]; 7] = [
    &[("Lunedì, si riparte", "Monday, here we go again")],
    &[("Buon martedì, {}", "Happy Tuesday, {}")],
    &[("Metà settimana, {}", "Halfway there, {}")],
    &[("Quasi venerdì, {}", "Almost Friday, {}")],
    &[("Profumo di venerdì", "That Friday feeling")],
    &[("Benvenuto weekend", "Welcome to the weekend"), ("Sabato libero, {}?", "Saturday off, {}?")],
    &[("Benvenuto weekend", "Welcome to the weekend"), ("Sessione domenicale, {}?", "Sunday session, {}?")],
];

/// All that fit an hour of a day; the first weekday is Monday.
fn fitting(hour: i64, weekday: usize, full: bool) -> Vec<Line> {
    let (own, day) = match hour {
        6..=11 => (MORNING, DAYS[weekday]),
        12..=16 => (AFTERNOON, DAYS[weekday]),
        17..=20 => (EVENING, &[][..]),
        _ => (NIGHT, &[][..]),
    };
    let tight: &[Line] = if full { &[("Si sta stretti qui, {}", "It is getting tight here, {}")] } else { &[] };
    [own, day, tight].concat()
}
/// Without a name what would stand around it goes as well.
fn named(line: &str, name: &str) -> Option<String> {
    if !name.is_empty() {
        return Some(line.replace("{}", name));
    }
    (!line.starts_with("{}")).then(|| line.replace(", {}", ""))
}
/// `full`: whether it may complain about the disk.
pub fn greet(st: &State, name: &str, full: bool) -> String {
    let all: Vec<_> = fitting(minutes(st.now) / 60, Date::of(st.now).weekday(), full).into_iter().filter_map(|(it, en)| named(due(it, en), name)).collect();
    all[st.hello % all.len()].clone()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn never_the_same_twice_and_nothing_left_around_a_missing_name() {
        for (hour, day, full) in (0..24).flat_map(|h| (0..7).flat_map(move |d| [(h, d, false), (h, d, true)])) {
            for name in ["", "Ada"] {
                let all: Vec<_> = fitting(hour, day, full).iter().filter_map(|l| named(l.0, name)).collect();
                assert!(all.len() > 2 && all.iter().all(|s| !s.contains("{}") && !s.starts_with(',')), "{all:?}");
                assert!((0..all.len()).all(|i| all[i] != all[(i + 1) % all.len()]));
            }
        }
        assert_eq!(named("Già in piedi, {}?", "").unwrap(), "Già in piedi?");
    }
}
