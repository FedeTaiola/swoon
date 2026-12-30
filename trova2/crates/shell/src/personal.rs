//! What differs from person to person, kept out of the code: `%APPDATA%\Trova\personale.json`, and the
//! addresses of the calendars, which are secrets. Both are the files the first Trova keeps.
use serde_json::Value;
use smooth_core::config::Aspetto;
use smooth_core::date::Date;
use smooth_core::finder::Habits;
use smooth_core::ics::Event;
use smooth_platform::image::Pixels;
use std::path::{Path, PathBuf};

/// From here on: calendars of other people, last in a day.
pub const OTHERS: i32 = 1000;
const BLUE: u32 = 0x4285f4;
/// Those a calendar can have, one after the other.
pub const COLORS: [u32; 6] = [0x3f51b5, 0x33b679, 0xf4511e, 0x8e24aa, 0x039be5, 0xf6bf26];

/// A calendar as the settings show it.
#[derive(Clone, Debug, PartialEq)]
pub struct Calendario {
    pub name: String,
    pub look: Aspetto,
}
/// What stands for an address. The settings are TOML, which knows no number above `i64::MAX`: with one in it the whole
/// file could not be read any more.
pub fn number(link: &str) -> u64 {
    link.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3)) & i64::MAX as u64
}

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
/// Keep this photo; the one before stays beside it as `foto-prima.png`, unless it is the same one turned.
pub fn keep_photo(p: &Pixels, another: bool) -> bool {
    keep_in(&home(), p, another)
}
/// Nothing is deleted: it only gets another name.
pub fn forget_photo() -> bool {
    forget_in(&home())
}
fn keep_in(dir: &Path, p: &Pixels, another: bool) -> bool {
    let new = dir.join("foto-nuova.png");
    let _ = std::fs::create_dir_all(dir);
    if smooth_platform::image::save_png(&new, p).is_err() {
        let _ = std::fs::remove_file(&new);
        return false;
    }
    (!another || forget_in(dir)) && std::fs::rename(new, dir.join("foto.png")).is_ok()
}
fn forget_in(dir: &Path) -> bool {
    let now = dir.join("foto.png");
    !now.exists() || std::fs::rename(now, dir.join("foto-prima.png")).is_ok()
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
    /// The events of several calendars as one list, and the calendars in the order they count. An event that is
    /// in two of them counts once. What was chosen in the settings comes before what the file says.
    pub fn merge(&self, chosen: &[Aspetto], all: Vec<(u64, String, Vec<Event>)>) -> (Vec<Event>, Vec<Calendario>) {
        let mut out: Vec<Event> = vec![];
        let mut who: Vec<(i32, Calendario)> = vec![];
        for (n, (id, name, events)) in all.into_iter().enumerate() {
            let (place, look) = match chosen.iter().position(|c| c.id == id) {
                Some(i) => (i as i32, chosen[i].clone()),
                None => {
                    let (rank, color) = self.of(&name);
                    // Whoever never wrote that file still tells them apart.
                    let color = if self.calendars.is_empty() { COLORS[n % COLORS.len()] } else { color };
                    let others = rank >= OTHERS;
                    let unknown = rank == OTHERS - 1;
                    (if unknown { OTHERS / 2 + n as i32 } else { rank }, Aspetto { id, color, others })
                }
            };
            let rank = place % OTHERS + if look.others { OTHERS } else { 0 };
            out.extend(events.into_iter().map(|e| Event { rank, color: look.color, ..e }));
            who.push((place, Calendario { name, look }));
        }
        who.sort_by_key(|w| w.0);
        out.sort_by(|a, b| (a.start, a.end, &a.title, a.rank).cmp(&(b.start, b.end, &b.title, b.rank)));
        out.dedup_by(|a, b| (a.start, a.end, &a.title) == (b.start, b.end, &b.title));
        (out, who.into_iter().map(|w| w.1).collect())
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
/// Take back the address with this number, if it is one of them.
pub fn drop_link(id: u64) -> bool {
    let mut v = links();
    let n = v.len();
    v.retain(|l| number(l) != id);
    if v.is_empty() && n > 0 {
        return forget_links();
    }
    n != v.len() && smooth_platform::secret::seal(v.join("\n").as_bytes()).is_some_and(|b| smooth_core::store::write_atomic(&links_file(), &b).is_ok())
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
    fn the_settings_can_be_read_again_whatever_the_calendar() {
        use smooth_core::config::{Aspetto, Config};
        let mut c = Config::default();
        c.feeds.looks = (0..64).map(|i| Aspetto { id: number(&format!("https://example.com/{i}.ics")), ..Default::default() }).collect();
        let f = std::env::temp_dir().join(format!("swoon-looks-{}.toml", std::process::id()));
        c.save(&f).unwrap();
        let again = Config::load(&f);
        let _ = std::fs::remove_file(&f);
        assert_eq!(again.feeds.looks, c.feeds.looks);
    }
    #[test]
    fn a_new_photo_never_deletes_the_one_before() {
        unsafe { _ = windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED) };
        let dir = std::env::temp_dir().join(format!("swoon-foto-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let p = |v: u8| Pixels { w: 2, h: 1, bgra: vec![v, v, v, 255, 0, 0, 0, 255] };
        let see = |f: &str| smooth_platform::image::load(&dir.join(f).to_string_lossy(), 0).ok().map(|p| p.bgra[0]);
        assert!(keep_in(&dir, &p(10), true) && keep_in(&dir, &p(20), true));
        assert_eq!((see("foto.png"), see("foto-prima.png")), (Some(20), Some(10)));
        // Turned it is still the same one.
        assert!(keep_in(&dir, &p(30), false));
        assert_eq!((see("foto.png"), see("foto-prima.png")), (Some(30), Some(10)));
        assert!(forget_in(&dir) && forget_in(&dir));
        assert_eq!((see("foto.png"), see("foto-prima.png")), (None, Some(30)));
        let _ = std::fs::remove_dir_all(&dir);
    }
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
        let all = vec![(1, "Anna".to_string(), vec![e.clone()]), (2, "Casa mia".to_string(), vec![e])];
        let (v, who) = p.merge(&[], all.clone());
        assert_eq!((v.len(), v[0].color, v[0].rank), (1, 0xff0000, 0));
        assert_eq!(who.iter().map(|w| w.look.id).collect::<Vec<_>>(), [2, 1]);
        // What is chosen in the settings wins, in its order.
        let (v, who) = p.merge(&[Aspetto { id: 1, color: 7, others: false }, Aspetto { id: 2, color: 8, others: true }], all.clone());
        assert_eq!((v[0].color, v[0].rank, who[0].look.id), (7, 0, 1));
        let (_, who) = Personal::default().merge(&[], all);
        assert!(who[0].look.color != who[1].look.color && !who[0].look.others);
    }
    #[test]
    fn only_secret_addresses_of_google_count() {
        assert!(secret_link(" https://calendar.google.com/calendar/ical/a%40b/private-1/basic.ics\n").is_some());
        assert!(secret_link("https://evil.example/calendar/ical/basic.ics").is_none());
        assert!(secret_link("https://calendar.google.com/calendar/r").is_none());
    }
}
