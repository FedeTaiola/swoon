//! Settings. One TOML file; anything missing or wrong falls back to its default.
use crate::color::Color;
use crate::feeds::Town;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

macro_rules! choice {
    ($(#[$m:meta])* $n:ident { $($v:ident),+ }) => {
        $(#[$m])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        #[serde(rename_all = "kebab-case")]
        pub enum $n { #[default] $($v),+ }
        impl $n { pub const ALL: &'static [$n] = &[$($n::$v),+]; }
    };
}

choice!(Edge { Bottom, Top });
choice!(
    /// The cards of the left panel, from top to bottom.
    Card { Music, Links, Levels, Computer, Tray }
);
choice!(
    /// A new version: say that it is there, put it in when nobody is at the computer, or do not even ask GitHub.
    Updates { Tell, Auto, Never }
);
choice!(Span { Small, Medium, Large });
choice!(
    /// What the notifications of a program may do: wait in the list, count on its icon, or speak in the pill as well.
    /// A program that was never heard of before starts with the first.
    Voice { Mute, Count, Speak }
);
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Sender {
    pub name: String,
    pub voice: Voice,
}
choice!(
    /// Which open apps the bar of a screen shows, when there is one on every screen. `MainAndOwn`: all of them on the
    /// main one, elsewhere those with a window there. `Own`: on each those with a window there; pins stay on the main one.
    AppsOn { Everywhere, MainAndOwn, Own }
);
choice!(
    /// When the bar leaves by itself.
    Hide { Never, Covered, Always }
);
choice!(
    /// Which limit of an account stands for all of them.
    Number { Fullest, Session, Week }
);
choice!(
    /// What the numbers and rings of the AI limits stand for.
    Count { Left, Used }
);
choice!(
    /// How much of the AI limits the bar shows: only rings, one inside the other, or also words.
    Detail { Rings, Numbers, Names }
);
choice!(
    /// Whether the icon of T3 Code tells that an agent cannot go on alone.
    Agents { Off, Needed }
);
choice!(
    /// Where an AI account is shown.
    Seat { Bar, Panel, Hidden }
);
choice!(
    /// What the disk island tells: the space that is left, or how busy the drive is.
    DiskShows { Free, Activity }
);
choice!(Glass { Live, Wallpaper, Solid });
choice!(Theme { Dark, Light, Auto });
choice!(MotionStyle { Springy, Calm });
choice!(MotionSpeed { Normal, Relaxed, Snappy });
choice!(Clock { Auto, H24, H12 });
choice!(Units { Celsius, Fahrenheit });
choice!(Size { Normal, Small, Large, Larger });
choice!(Engine { Google, DuckDuckGo, Bing, Brave });

choice!(
    /// What a card at the bottom of Start is. An empty place leaves its room to the other one.
    Scheda { Vuota, Usate, Cartelle, Youtube, Film, Google, Siti, Chiedi, Consumi }
);
choice!(
    /// Who is asked what the computer does not know. The first two get the question with the address, at the others it is pasted.
    Chi { DuckAi, ChatGpt, Gemini, Copilot, Claude, ClaudeCode }
);

impl Chi {
    /// Who answers here: the one chosen, if he is on this computer.
    pub fn scelto(ask: Option<Chi>, claude_code: bool) -> Chi {
        match ask {
            Some(Chi::ClaudeCode) | None if claude_code => Chi::ClaudeCode,
            Some(Chi::ClaudeCode) | None => Chi::DuckAi,
            Some(c) => c,
        }
    }
    pub fn nome(self) -> &'static str {
        match self {
            Chi::DuckAi => "Duck.ai",
            Chi::ChatGpt => "ChatGPT",
            Chi::Gemini => "Gemini",
            Chi::Copilot => "Copilot",
            Chi::Claude => "Claude",
            Chi::ClaudeCode => "Claude Code",
        }
    }
    /// The page to open for a question, and whether it has to be pasted there. Tried on 30/12/2026: Copilot loses what
    /// its address carries, Claude and Gemini do not take it.
    pub fn pagina(self, q: &str) -> (String, bool) {
        let q = q.trim();
        // An address has its limits.
        let lungo = q.len() > 1500;
        let con = |base: &str, coda: &str| format!("{base}{}{coda}", crate::search::encode(q));
        match self {
            Chi::DuckAi if !q.is_empty() && !lungo => (con("https://duckduckgo.com/?q=", "&ia=chat"), false),
            Chi::ChatGpt if !q.is_empty() && !lungo => (con("https://chatgpt.com/?q=", ""), false),
            Chi::DuckAi => ("https://duck.ai/".into(), true),
            Chi::ChatGpt => ("https://chatgpt.com/".into(), true),
            Chi::Gemini => ("https://gemini.google.com/app".into(), true),
            Chi::Copilot => ("https://copilot.microsoft.com/".into(), true),
            Chi::Claude | Chi::ClaudeCode => ("https://claude.ai/new".into(), true),
        }
    }
}

/// The first page of Start.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Start {
    /// Left and right; `None` until somebody chooses: then what suits this computer.
    pub cards: Option<[Scheda; 2]>,
    /// Addresses of the card with one's own sites.
    pub sites: Vec<String>,
}
impl Start {
    pub const SITES: usize = 4;
    /// Put a card in a place. If the other one has it, they change places; both cannot be empty.
    pub fn put(now: [Scheda; 2], at: usize, x: Scheda) -> [Scheda; 2] {
        let (mut v, other) = (now, 1 - at);
        if x == Scheda::Vuota && now[other] == Scheda::Vuota {
            return now;
        }
        if x != Scheda::Vuota && now[other] == x {
            v[other] = now[at];
        }
        v[at] = x;
        v
    }
}

impl Size {
    pub fn factor(self) -> f32 {
        match self {
            Size::Small => 0.88,
            Size::Normal => 1.0,
            Size::Large => 1.14,
            Size::Larger => 1.3,
        }
    }
}

impl Engine {
    pub fn url(self, q: &str) -> String {
        let base = match self {
            Engine::Google => "https://www.google.com/search?q=",
            Engine::DuckDuckGo => "https://duckduckgo.com/?q=",
            Engine::Bing => "https://www.bing.com/search?q=",
            Engine::Brave => "https://search.brave.com/search?q=",
        };
        format!("{base}{}", crate::search::encode(q))
    }
    pub fn name(self) -> &'static str {
        match self {
            Engine::Google => "Google",
            Engine::DuckDuckGo => "DuckDuckGo",
            Engine::Bing => "Bing",
            Engine::Brave => "Brave",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Island {
    Status,
    /// The assistant, beside the Windows button.
    Pill,
    Apps,
    Clock,
    Memory,
    Cpu,
    Disk,
    Network,
    Ai,
    Github,
    ScreenTime,
    Wallpaper,
    Tray,
    ShowDesktop,
}

impl Island {
    pub const ALL: &'static [Island] = &[
        Island::Status,
        Island::Pill,
        Island::Apps,
        Island::Clock,
        Island::Memory,
        Island::Cpu,
        Island::Disk,
        Island::Network,
        Island::Ai,
        Island::Github,
        Island::ScreenTime,
        Island::Wallpaper,
        Island::Tray,
        Island::ShowDesktop,
    ];
    /// These four are the bar itself; the rest can be switched off.
    pub fn fixed(self) -> bool {
        matches!(self, Island::Pill | Island::Apps | Island::Status | Island::Clock)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: General,
    pub look: Look,
    pub bar: Bar,
    pub home: Home,
    pub photo: crate::foto::Foto,
    pub start: Start,
    pub weather: WeatherCfg,
    pub search: SearchCfg,
    pub alerts: Alerts,
    pub games: Games,
    pub feeds: Feeds,
    pub ai: Ai,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct General {
    /// `auto`, or the code of one of the languages in `i18n`.
    pub language: String,
    pub name: String,
    pub size: Size,
    pub replace_taskbar: bool,
    pub win_key: bool,
    pub alt_tab: bool,
    pub media_keys: bool,
    /// Win+V opens our list of copied things.
    pub clips_key: bool,
    /// Timed words of songs, from lrclib.net: title and artist are sent there, so only after a yes.
    pub lyrics: bool,
    pub clock: Clock,
    pub week_starts_monday: bool,
    pub welcomed: bool,
    pub updates: Updates,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Look {
    pub theme: Theme,
    pub glass: Glass,
    /// 0.3 (clear) – 0.95 (nearly solid).
    pub tint: f32,
    /// `#rrggbb`; empty follows the wallpaper.
    pub accent: String,
    pub font: String,
    pub style: MotionStyle,
    pub speed: MotionSpeed,
    pub album_colour: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Bar {
    pub edge: Edge,
    pub order: Vec<Island>,
    pub all_screens: bool,
    /// Only with a bar on every screen.
    pub apps_on: AppsOn,
    /// Open panels beside the bar without moving its islands.
    pub floating_panels: bool,
    pub hide: Hide,
    /// Only while the bar never hides.
    pub reserve_space: bool,
    /// App icon size in device-independent pixels.
    pub icon_size: f32,
    pub magnify: bool,
    pub middle_click_closes: bool,
    pub labels: bool,
    pub disk: DiskShows,
    /// App ids. `None` until the first change: then the taskbar's own pins are used.
    pub pins: Option<Vec<String>>,
    pub hidden_apps: Vec<String>,
    pub icons: BTreeMap<String, String>,
    pub start_pins: Option<Vec<String>>,
    /// Persistent notification icon identities, in the order they were pinned.
    pub tray_pins: Vec<String>,
    /// Cards of the left panel that were given a size; the one touched last comes last.
    pub cards: Vec<(Card, Span)>,
}

impl Bar {
    pub fn span(&self, card: Card) -> Span {
        self.cards.iter().rfind(|c| c.0 == card).map_or(Span::Medium, |c| c.1)
    }
    pub fn resize(&mut self, card: Card, span: Span) {
        self.cards.retain(|c| c.0 != card);
        self.cards.push((card, span));
    }
    pub fn toggle_tray_pin(&mut self, key: &str) {
        if self.tray_pins.iter().any(|k| k == key) {
            self.tray_pins.retain(|k| k != key);
        } else {
            self.tray_pins.push(key.to_owned());
            if !self.order.contains(&Island::Tray) {
                let at = self.order.iter().position(|i| *i == Island::Status).unwrap_or(0);
                self.order.insert(at, Island::Tray);
            }
        }
    }
}

impl Bar {
    pub const ICON_SIZE_MIN: f32 = 16.0;
    pub const ICON_SIZE_MAX: f32 = 32.0;
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Home {
    /// Music controls below the windows of an app.
    pub media: bool,
    /// The bell in the right panel, and Win+N.
    pub notifications: bool,
    pub focus_minutes: i64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct WeatherCfg {
    pub town: Option<Town>,
    pub units: Units,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SearchCfg {
    pub engine: Engine,
    pub files: bool,
    /// Without Everything only a part of the files is found, and that is fine: not said any more.
    pub partly: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Alerts {
    pub do_not_disturb: bool,
    pub in_pill: bool,
    pub codes: bool,
    pub seconds: u32,
    pub agents: Agents,
    /// Screenshots wait in the pill for a moment, to be dragged somewhere.
    pub shots: bool,
    /// Tell in the pill when a download is complete.
    pub downloads: bool,
    /// Tell of what is about to begin.
    pub events: bool,
    /// What the companion proposed and was told «not now», and the day: enough for that day.
    pub not_now: BTreeMap<String, crate::date::Date>,
    /// The programs somebody has chosen something for, by their id.
    pub apps: BTreeMap<String, Sender>,
    /// What all the others may do. Whoever is new here hears them, as nobody has chosen yet.
    pub others: Voice,
}
impl Alerts {
    pub fn voice(&self, id: &str) -> Voice {
        self.apps.get(id).map_or(self.others, |s| s.voice)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Games {
    pub step_aside: bool,
    pub exes: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Feeds {
    pub github: String,
    pub calendars: Vec<String>,
    /// How the calendars look, in the order they count; empty until one of them is changed.
    pub looks: Vec<Aspetto>,
    pub clipboard: bool,
}
/// A calendar by its address, of which only a number is kept: some addresses are secrets.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Aspetto {
    pub id: u64,
    pub color: u32,
    pub others: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ai {
    /// Read what T3 Code knows.
    pub t3: bool,
    /// Read what the Claude app and Claude Code tell.
    pub claude: bool,
    pub codex: bool,
    /// Files and https addresses with numbers of one's own.
    pub sources: Vec<String>,
    pub number: Number,
    pub count: Count,
    pub detail: Detail,
    pub warn: bool,
    /// Who is asked in the companion; `None`: Claude Code if it is there, else Duck.ai.
    pub ask: Option<Chi>,
    /// The day of the month on which Claude is paid; 0: not said.
    pub renews: u8,
    /// By account. For the others see `usage::seats`.
    pub accounts: BTreeMap<String, Seat>,
}

impl Default for General {
    fn default() -> Self {
        Self {
            language: crate::i18n::AUTO.into(),
            name: String::new(),
            size: Size::Normal,
            replace_taskbar: true,
            win_key: true,
            alt_tab: false,
            media_keys: true,
            clips_key: true, lyrics: false,
            clock: Clock::Auto,
            week_starts_monday: true,
            welcomed: false,
            updates: Updates::Tell,
        }
    }
}
impl Default for Look {
    fn default() -> Self {
        Self {
            theme: Theme::Auto,
            glass: Glass::Live,
            tint: 0.62,
            accent: String::new(),
            font: "Poppins".into(),
            style: MotionStyle::Springy,
            speed: MotionSpeed::Normal,
            album_colour: true,
        }
    }
}
impl Default for Bar {
    fn default() -> Self {
        use Island::*;
        Self {
            edge: Edge::Bottom,
            order: vec![Status, Pill, Apps, Clock],
            all_screens: true,
            apps_on: AppsOn::Everywhere,
            floating_panels: false,
            hide: Hide::Never,
            reserve_space: true,
            icon_size: 26.0,
            magnify: true,
            middle_click_closes: false,
            labels: true,
            disk: DiskShows::Free,
            pins: None,
            hidden_apps: vec![],
            icons: BTreeMap::new(),
            start_pins: None,
            tray_pins: vec![],
            cards: vec![],
        }
    }
}
impl Default for Home {
    fn default() -> Self {
        Self { media: true, notifications: true, focus_minutes: 25 }
    }
}
impl Default for WeatherCfg {
    fn default() -> Self {
        Self { town: None, units: Units::Celsius }
    }
}
impl Default for SearchCfg {
    fn default() -> Self {
        Self { engine: Engine::Google, files: true, partly: false }
    }
}
impl Default for Alerts {
    fn default() -> Self {
        Self { do_not_disturb: false, in_pill: true, codes: true, seconds: 6, agents: Agents::Off, shots: true, downloads: true, events: true, not_now: BTreeMap::new(), apps: BTreeMap::new(), others: Voice::Speak }
    }
}
impl Default for Games {
    fn default() -> Self {
        Self { step_aside: true, exes: vec![] }
    }
}
impl Default for Feeds {
    fn default() -> Self {
        Self { github: String::new(), calendars: vec![], looks: vec![], clipboard: true }
    }
}

impl Default for Ai {
    fn default() -> Self {
        Self { t3: true, claude: true, codex: true, sources: vec![], number: Number::Fullest, count: Count::Left, detail: Detail::Rings, warn: true, ask: None, renews: 0, accounts: BTreeMap::new() }
    }
}
impl Ai {
    /// What to show for a limit of which this share, 0–1, is used.
    pub fn shown(&self, used: f32) -> f32 {
        match self.count {
            Count::Left => 1.0 - used,
            Count::Used => used,
        }
    }
}
impl Config {
    /// One bad value must not throw away the whole file, so each section is read on its own.
    pub fn parse(text: &str) -> Config {
        let Ok(t) = text.parse::<toml::Table>() else { return Config::default() };
        fn section<T: for<'a> Deserialize<'a> + Default + Serialize>(t: &toml::Table, k: &str) -> T {
            let Some(v) = t.get(k) else { return T::default() };
            if let Ok(x) = v.clone().try_into() {
                return x;
            }
            // Drop the keys that do not parse, keep the rest.
            let mut good = toml::Table::new();
            for (key, val) in v.as_table().into_iter().flatten() {
                let mut one = toml::Table::new();
                one.insert(key.clone(), val.clone());
                if toml::Value::Table(one).try_into::<T>().is_ok() {
                    good.insert(key.clone(), val.clone());
                }
            }
            toml::Value::Table(good).try_into().unwrap_or_default()
        }
        let mut c = Config {
            general: section(&t, "general"),
            look: section(&t, "look"),
            bar: section(&t, "bar"),
            home: section(&t, "home"),
            photo: section(&t, "photo"),
            start: section(&t, "start"),
            weather: section(&t, "weather"),
            search: section(&t, "search"),
            alerts: section(&t, "alerts"),
            games: section(&t, "games"),
            feeds: section(&t, "feeds"),
            ai: section(&t, "ai"),
        };
        if let Some(a) = t.get("alerts").and_then(|a| a.as_table()).filter(|a| !a.contains_key("others")) {
            // The first version with three voices was silent until something was chosen; the one before had a list of the silent.
            if a.contains_key("apps") {
                c.alerts.others = Voice::Mute;
            }
            for id in a.get("muted").and_then(|m| m.as_array()).into_iter().flatten().filter_map(|m| m.as_str()) {
                c.alerts.apps.entry(id.into()).or_default();
            }
        }
        c.repair();
        c
    }
    /// Does anything need the notifications of other programs? If not, nobody reads them.
    pub fn reads_notifications(&self) -> bool {
        self.home.notifications || self.alerts.in_pill || self.alerts.codes
    }
    pub fn repair(&mut self) {
        // A language this version does not have, from a newer one or a typo, follows the system.
        if crate::i18n::find(&self.general.language).is_none() {
            self.general.language = crate::i18n::AUTO.into();
        }
        let mut seen = std::collections::HashSet::new();
        self.bar.order.retain(|i| seen.insert(*i));
        // Tools on the left, the clock on the right, the apps before the clock.
        let place = |o: &[Island], i| o.iter().position(|x| *x == i);
        if place(&self.bar.order, Island::Status).is_none() {
            self.bar.order.insert(0, Island::Status);
        }
        if place(&self.bar.order, Island::Clock).is_none() {
            // Up to 0.7 the pill was the clock as well. Now it speaks for itself, so it may do so.
            match place(&self.bar.order, Island::Pill) {
                Some(i) => self.bar.order[i] = Island::Clock,
                None => self.bar.order.push(Island::Clock),
            }
            (self.alerts.in_pill, self.alerts.codes) = (true, true);
        }
        if place(&self.bar.order, Island::Apps).is_none() {
            let at = place(&self.bar.order, Island::Clock).unwrap_or(0);
            self.bar.order.insert(at, Island::Apps);
        }
        // The pill belongs to the Windows button, wherever the others are dragged.
        self.bar.order.retain(|i| *i != Island::Pill);
        let at = place(&self.bar.order, Island::Apps).unwrap_or(0);
        self.bar.order.insert(at, Island::Pill);
        self.look.tint = if self.look.tint.is_finite() { self.look.tint.clamp(0.3, 0.95) } else { 0.62 };
        self.bar.icon_size = if self.bar.icon_size.is_finite() { self.bar.icon_size.clamp(Bar::ICON_SIZE_MIN, Bar::ICON_SIZE_MAX).round() } else { 26.0 };
        if !matches!(self.look.accent.as_str(), "" | "windows") && Color::parse(&self.look.accent).is_none() {
            self.look.accent.clear();
        }
        self.alerts.seconds = self.alerts.seconds.clamp(2, 60);
        self.home.focus_minutes = self.home.focus_minutes.clamp(1, 240);
        self.photo.repair();
        if self.start.cards.is_some_and(|c| c[0] == c[1]) {
            self.start.cards = None;
        }
        self.start.sites.truncate(Start::SITES);
    }
    pub fn load(path: &Path) -> Config {
        let Some(t) = crate::store::read(path) else { return Config::default() };
        if t.parse::<toml::Table>().is_err() {
            // A slip made by hand would otherwise be lost for good with the next change.
            let _ = std::fs::copy(path, path.with_extension("broken.toml"));
        }
        Config::parse(&t)
    }
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let text = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
        crate::store::write_atomic(path, text.as_bytes())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_question_goes_with_the_address_only_where_it_arrives() {
        assert_eq!(Chi::ChatGpt.pagina("quanto è 1&1"), ("https://chatgpt.com/?q=quanto%20%C3%A8%201%261".into(), false));
        assert_eq!(Chi::Gemini.pagina("ciao"), ("https://gemini.google.com/app".into(), true));
        assert!(Chi::DuckAi.pagina(&"a".repeat(2000)).1);
    }
    #[test]
    fn the_cards_of_start_change_places_and_are_never_both_empty() {
        use Scheda::*;
        assert_eq!(Start::put([Youtube, Consumi], 1, Film), [Youtube, Film]);
        assert_eq!(Start::put([Youtube, Consumi], 1, Youtube), [Consumi, Youtube]);
        assert_eq!(Start::put([Youtube, Consumi], 0, Vuota), [Vuota, Consumi]);
        assert_eq!(Start::put([Vuota, Consumi], 1, Vuota), [Vuota, Consumi]);
        // The empty place goes where the card came from.
        assert_eq!(Start::put([Vuota, Consumi], 0, Consumi), [Consumi, Vuota]);
        let c = Config::parse("[start]\ncards = [\"film\", \"siti\"]");
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()).start.cards, Some([Film, Siti]));
        assert_eq!(Config::parse("[start]\ncards = [\"film\", \"film\"]").start.cards, None);
        assert_eq!(Config::parse("").start.cards, None);
    }
    #[test]
    fn middle_click_keeps_the_old_default_and_remembers_the_choice() {
        let mut c = Config::parse("[bar]\nmagnify = false");
        assert!(!c.bar.middle_click_closes);
        c.bar.middle_click_closes = true;
        let saved = Config::parse(&toml::to_string_pretty(&c).unwrap());
        assert!(saved.bar.middle_click_closes);
        assert!(!saved.bar.magnify);
    }

    #[test]
    fn round_trip() {
        let mut c = Config::default();
        c.bar.icons.insert("app".into(), "C:\\x.png".into());
        c.weather.town = Some(Town { name: "Łódź".into(), region: "PL".into(), lat: 51.7, lon: 19.4 });
        c.bar.pins = Some(vec!["a".into()]);
        assert!(!Config::parse("[bar]\nall_screens = false").bar.floating_panels);
        c.bar.floating_panels = true;
        assert!(!c.bar.order.contains(&Island::ShowDesktop));
        c.bar.order.push(Island::ShowDesktop);
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
    }

    #[test]
    fn tray_pins_keep_their_order_and_their_place_on_the_bar() {
        let mut c = Config::parse("[bar]\norder = [\"status\", \"pill\", \"apps\"]");
        assert!(c.bar.tray_pins.is_empty() && !c.bar.order.contains(&Island::Tray));
        c.bar.toggle_tray_pin("app:chat:1");
        c.bar.toggle_tray_pin("guid:2222");
        assert_eq!(c.bar.tray_pins, ["app:chat:1", "guid:2222"]);
        assert!(c.bar.order.windows(2).any(|pair| pair == [Island::Tray, Island::Status]));
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.tray_pins, ["guid:2222"]);
        c.bar.order.rotate_left(1);
        c.repair();
        c.bar.toggle_tray_pin("guid:2222");
        c.bar.toggle_tray_pin("app:chat:1");
        assert_eq!(c.bar.order.last(), Some(&Island::Tray));
        assert_eq!(c.bar.order.iter().filter(|i| **i == Island::Tray).count(), 1);
    }
    #[test]
    fn a_program_has_the_voice_that_was_chosen() {
        let mut c = Config::parse("[alerts]\nmuted = [\"old\"]\n[alerts.apps.\"a.b!App\"]\nname = \"A\"\nvoice = \"speak\"\n");
        assert_eq!((c.alerts.voice("a.b!App"), c.alerts.voice("new")), (Voice::Speak, Voice::Mute));
        // On a new computer nobody has chosen yet, and what was silent in an older version stays so.
        assert_eq!(Config::parse("").alerts.voice("new"), Voice::Speak);
        let old = Config::parse("[alerts]\nmuted = [\"old\"]\n").alerts;
        assert_eq!((old.voice("old"), old.voice("new")), (Voice::Mute, Voice::Speak));
        c.alerts.apps.insert(r"{1A}\x\y.exe".into(), Sender { name: "Y".into(), voice: Voice::Count });
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()).alerts, c.alerts);
    }
    #[test]
    fn the_clock_of_an_older_version_keeps_its_place() {
        use Island::*;
        let mut c = Config::parse("[bar]\norder = [\"status\", \"apps\", \"cpu\", \"pill\"]\n[alerts]\nin_pill = false\ncodes = false\n");
        assert_eq!(c.bar.order, [Status, Pill, Apps, Cpu, Clock]);
        assert!(c.alerts.in_pill && c.alerts.codes);
        // That happens once: what is switched off afterwards stays off.
        c.alerts.in_pill = false;
        assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
        c.bar.order = vec![Pill, Cpu, Status, Apps, Clock];
        c.repair();
        assert_eq!(c.bar.order, [Cpu, Status, Pill, Apps, Clock]);
    }
    #[test]
    fn languages_round_trip() {
        for lang in ["auto", "en", "pl", "ru"] {
            let c = Config::parse(&format!("[general]\nlanguage = \"{lang}\"\n"));
            assert_eq!(Config::parse(&toml::to_string_pretty(&c).unwrap()), c);
            assert_eq!(c.general.language, lang);
        }
        assert_eq!(Config::parse("[general]\nlanguage = \"unknown\"\n").general.language, "auto");
    }
    #[test]
    fn one_bad_value_costs_one_value() {
        let c = Config::parse("[look]\ntint = \"lots\"\nglass = \"solid\"\n[general]\nname = \"Ola\"\nsize = \"gigantic\"\n[bar]\norder = [\"cpu\", \"cpu\"]\n");
        assert_eq!((c.look.glass, c.look.tint, c.general.name.as_str(), c.general.size), (Glass::Solid, 0.62, "Ola", Size::Normal));
        for must in [Island::Pill, Island::Apps, Island::Status, Island::Clock] {
            assert_eq!(c.bar.order.iter().filter(|i| **i == must).count(), 1);
        }
        assert_eq!(Config::parse("not toml ["), Config::default());
    }
    #[test]
    fn limits_count_down_unless_told_otherwise() {
        let ai = |s: &str| Config::parse(s).ai;
        assert_eq!((ai("").shown(0.25), ai("[ai]\ncount = \"used\"\n").shown(0.25)), (0.75, 0.25));
    }
    #[test]
    fn a_broken_file_is_kept() {
        let p = std::env::temp_dir().join(format!("smooth-{}.toml", std::process::id()));
        std::fs::write(&p, "[look\ntint = 0.5").unwrap();
        assert_eq!(Config::load(&p), Config::default());
        let copy = p.with_extension("broken.toml");
        assert_eq!(std::fs::read_to_string(&copy).unwrap(), "[look\ntint = 0.5");
        let _ = (std::fs::remove_file(p), std::fs::remove_file(copy));
    }
    #[test]
    fn values_are_clamped() {
        let c = Config::parse("[look]\ntint = 9.0\naccent = \"red\"\n[alerts]\nseconds = 0\n");
        assert_eq!((c.look.tint, c.look.accent.as_str(), c.alerts.seconds), (0.95, "", 2));
        assert_eq!(Config::parse("[look]\naccent = \"windows\"\n").look.accent, "windows");
    }
}
