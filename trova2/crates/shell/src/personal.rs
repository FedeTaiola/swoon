//! What differs from person to person, kept out of the code: `%APPDATA%\Trova\personale.json`, and the
//! addresses of the calendars, which are secrets. Both are the files the first Trova keeps.
use serde_json::Value;
use smooth_core::date::Date;
use smooth_core::finder::Habits;
use smooth_core::ics::Event;
use std::path::PathBuf;

/// From here on: calendars of other people, last in a day.
pub const OTHERS: i32 = 1000;
const BLUE: u32 = 0x4285f4;

#[derive(Clone, Debug, PartialEq)]
struct Look {
    find: Vec<String>,
    color: u32,
    others: bool,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Personal {
    pub name: String,
    /// Any day Claude was paid; the others follow month by month.
    pub renewal: Option<Date>,
    calendars: Vec<Look>,
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var_os("APPDATA").unwrap_or_default()).join("Trova")
}
pub fn photo() -> PathBuf {
    home().join("foto.png")
}
pub fn habits(file: &str) -> Habits {
    std::fs::read_to_string(home().join(file)).map(|t| Habits::read(&t)).unwrap_or_default()
}
/// Count something that was opened. The file is read again first: the other Trova may write there too.
pub fn opened(what: String, typed: String) {
    static ONE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    smooth_platform::util::thread("habits", move || {
        let _one = ONE.lock();
        let now = smooth_platform::util::now();
        let mut h = habits("uso.txt");
        h.add(&what, &typed, now);
        let _ = std::fs::create_dir_all(home());
        let _ = smooth_core::store::write_atomic(&home().join("uso.txt"), h.write(now).as_bytes());
    });
}
/// The apps pinned in the first Trova.
pub fn pins() -> Option<Vec<String>> {
    let t = std::fs::read_to_string(home().join("fissati.txt")).ok()?;
    Some(t.trim_start_matches('\u{feff}').lines().filter_map(|l| l.trim().strip_prefix(crate::search::SHELL)).map(Into::into).collect())
}
pub fn load() -> Personal {
    std::fs::read_to_string(home().join("personale.json")).map(|t| read(&t)).unwrap_or_default()
}
fn read(json: &str) -> Personal {
    let v: Value = serde_json::from_str(json.trim_start_matches('\u{feff}')).unwrap_or_default();
    let text = |v: &Value, k: &str| v[k].as_str().unwrap_or("").trim().to_string();
    Personal {
        name: text(&v, "nome"),
        renewal: Date::parse(&text(&v, "rinnovoClaude")),
        calendars: v["calendari"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|c| Look {
                find: text(c, "cerca").to_lowercase().split('|').filter(|s| !s.is_empty()).map(Into::into).collect(),
                color: u32::from_str_radix(text(c, "colore").trim_start_matches('#'), 16).unwrap_or(BLUE) & 0xff_ffff,
                others: c["altri"].as_bool().unwrap_or(false),
            })
            .collect(),
    }
}
impl Personal {
    /// How much a calendar counts, and its colour. The order is that of the file, then those not in it,
    /// then those of other people.
    fn of(&self, calendar: &str) -> (i32, u32) {
        let n = calendar.to_lowercase();
        match self.calendars.iter().position(|c| c.find.iter().any(|f| n.contains(f.as_str()))) {
            Some(i) => (i as i32 + if self.calendars[i].others { OTHERS } else { 0 }, self.calendars[i].color),
            None => (OTHERS - 1, BLUE),
        }
    }
    /// The events of several calendars as one list. One that is in two of them counts once.
    pub fn merge(&self, all: Vec<(String, Vec<Event>)>) -> Vec<Event> {
        let mut out: Vec<Event> = vec![];
        for (name, events) in all {
            let (rank, color) = self.of(&name);
            out.extend(events.into_iter().map(|e| Event { rank, color, ..e }));
        }
        out.sort_by(|a, b| (a.start, a.end, &a.title, a.rank).cmp(&(b.start, b.end, &b.title, b.rank)));
        out.dedup_by(|a, b| (a.start, a.end, &a.title) == (b.start, b.end, &b.title));
        out
    }
}

fn links_file() -> PathBuf {
    PathBuf::from(std::env::var_os("LOCALAPPDATA").unwrap_or_default()).join(r"Programs\Trova\calendario.dat")
}
/// The addresses, readable only by this Windows user.
pub fn links() -> Vec<String> {
    let text = std::fs::read(links_file()).ok().and_then(|b| smooth_platform::secret::open(&b)).and_then(|b| String::from_utf8(b).ok()).unwrap_or_default();
    text.lines().map(str::trim).filter(|l| secret_link(l).is_some()).map(Into::into).collect()
}
/// Whether it could be kept. An unreadable file is not written over.
pub fn add_link(link: &str) -> bool {
    let mut v = links();
    let f = links_file();
    if v.is_empty() && f.exists() {
        return false;
    }
    if !v.iter().any(|l| l == link) {
        v.push(link.into());
    }
    let _ = f.parent().map(std::fs::create_dir_all);
    smooth_platform::secret::seal(v.join("\n").as_bytes()).is_some_and(|b| smooth_core::store::write_atomic(&f, &b).is_ok())
}
pub fn forget_links() -> bool {
    std::fs::remove_file(links_file()).is_ok()
}
/// The secret address of a Google calendar, if that is what this is.
pub fn secret_link(text: &str) -> Option<&str> {
    let t = text.trim();
    let rest = t.strip_prefix("https://calendar.google.com/calendar/ical/")?;
    (rest.ends_with(".ics") && !rest.contains(char::is_whitespace) && t.len() < 500).then_some(t)
}

/// The holidays of Italy.
pub fn feast(d: Date) -> Option<&'static str> {
    let y = d.y;
    let (a, b, c) = (y % 19, y / 100, y % 100);
    let k = (19 * a + b - b / 4 - (b - (b + 8) / 25 + 1) / 3 + 15) % 30;
    let e = (32 + 2 * (b % 4) + 2 * (c / 4) - k - c % 4) % 7;
    let f = k + e - 7 * ((a + 11 * k + 22 * e) / 451) + 114;
    let easter = Date::new(y, (f / 31) as u8, (f % 31 + 1) as u8);
    if d == easter {
        return Some("Pasqua");
    }
    if d == easter.add(1) {
        return Some("Pasquetta");
    }
    Some(match (d.m, d.d) {
        (1, 1) => "Capodanno",
        (1, 6) => "Epifania",
        (4, 25) => "Liberazione",
        (5, 1) => "Festa del Lavoro",
        (6, 2) => "Festa della Repubblica",
        (8, 15) => "Ferragosto",
        (10, 4) if y >= 2026 => "San Francesco",
        (11, 1) => "Ognissanti",
        (12, 8) => "Immacolata",
        (12, 25) => "Natale",
        (12, 26) => "Santo Stefano",
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn easter_moves() {
        assert_eq!(feast(Date::new(2026, 4, 5)), Some("Pasqua"));
        assert_eq!(feast(Date::new(2027, 3, 29)), Some("Pasquetta"));
        assert_eq!(feast(Date::new(2025, 10, 4)), None);
    }
    #[test]
    fn mine_come_first_and_twins_count_once() {
        let p = read(r##"{"nome":"A","calendari":[{"cerca":"casa|home","colore":"#ff0000"},{"cerca":"anna","colore":"#00ff00","altri":true}]}"##);
        let e = Event { title: "x".into(), start: 5, end: 6, ..Default::default() };
        let v = p.merge(vec![("Anna".into(), vec![e.clone()]), ("Casa mia".into(), vec![e])]);
        assert_eq!((v.len(), v[0].color, v[0].rank), (1, 0xff0000, 0));
    }
    #[test]
    fn only_secret_addresses_of_google_count() {
        assert!(secret_link(" https://calendar.google.com/calendar/ical/a%40b/private-1/basic.ics\n").is_some());
        assert!(secret_link("https://evil.example/calendar/ical/basic.ics").is_none());
        assert!(secret_link("https://calendar.google.com/calendar/r").is_none());
    }
}
