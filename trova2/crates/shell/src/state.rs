//! Everything the interface can show, and everything it can ask for.
use smooth_compose::Bitmap;
use smooth_core::agents::Agent;
use smooth_core::color::{Color, Palette};
use smooth_core::config::{AppsOn, Config, Island, Voice};
use smooth_core::date::{minutes, Date};
use smooth_core::edit::TextBox;
use smooth_core::feeds::{Town, Weather};
use smooth_core::ics::Event;
use smooth_core::release::{Release, Version};
use smooth_core::stash::{Sort, Stash};
use smooth_core::store::{OwnEvent, ScreenTime, Todo};
use smooth_core::tasks::Task;
use smooth_core::usage::Plan;
use smooth_platform as os;
use smooth_platform::image::Pixels;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Something that can be shown in a piece of glass.
#[derive(Clone, Debug, PartialEq)]
pub enum What {
    Island(Island),
    Home,
    Start,
    Code,
    /// The pill, opened: more about one thing.
    Assist(Assist),
    /// What was copied, to choose from.
    Clips,
    /// The screenshot that was just taken.
    Shot,
    /// A new version, and what is new in it.
    Update,
    Switcher,
    Quick(Quick),
    Widget(Island),
    Weather,
    /// The windows of one app.
    Windows(String),
    /// One of them, taken from there by the pointer.
    Carried(isize),
    Menu(Menu),
    Tip(String),
    Settings(Page),
    Welcome(u8),
}

/// What the pill can be opened on. Codes and screenshots have panels of their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Assist {
    Rest,
    Timer,
    Volume,
    Next,
    Note,
    /// Two things put together, see `views::puntini`.
    Punto,
    Screen,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quick {
    Main,
    Music,
    Wifi,
    Bluetooth,
    /// Volume and light with all that belongs to them.
    Sound,
    /// The computer: battery, processor, memory.
    Power,
    /// Programs in the background.
    Tray,
    /// Where the cards get their sizes.
    Sizes,
}

/// One that was played, or comes next.
#[derive(Clone)]
pub struct Song {
    pub title: String,
    pub artist: String,
    pub cover: Option<Rc<Bitmap>>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Menu {
    App(String),
    StartApp(String),
    /// Asks first: many uninstallers do not.
    Uninstall(String),
    File(String),
    Bar,
    Power,
    /// The tools of Windows, then the ways to turn it off.
    Tools,
    /// The languages to choose from.
    Language,
    Stash(u64),
    /// A program that may have nothing but its icon in the notification area.
    Tray(Option<u32>, String),
    /// Asks before a program in the background is closed.
    Behind(String),
    /// What the notifications of a program may do.
    Voice(String),
    /// What to search for: since when, and in which order.
    When,
    Order,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    /// Name and photo.
    You,
    General,
    Look,
    Bar,
    Search,
    Alerts,
    Keys,
    Ai,
    Feeds,
    Privacy,
    Help,
    About,
}
impl Page {
    pub const ALL: [Page; 12] = [Page::You, Page::General, Page::Look, Page::Bar, Page::Search, Page::Alerts, Page::Keys, Page::Ai, Page::Feeds, Page::Privacy, Page::Help, Page::About];
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Day,
    Notes,
    Sky,
    /// How to connect the calendars.
    Link,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Field {
    Search,
    Todo,
    Agenda,
    Timer,
    WifiPassword,
    Town,
    Github,
    Rinnovo,
    Aiuto,
    Calendar,
    /// A file or address with limits.
    Limits,
    Name,
    Font,
    Filter,
    /// The search in what was copied.
    Clips,
    /// The search of a card of Start: 0 at the left, 1 at the right.
    Carta(u8),
    /// The address of one's own site, for Start.
    Sito,
    /// What the companion is asked.
    Chiedi,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Slide {
    Volume,
    Brightness(isize),
    App(String),
    Seek,
    /// The letters at the side of «All apps».
    Letters,
    Tint,
    IconSize,
    /// How large the photo in Start is.
    Photo,
    /// The size of a card of the left panel.
    Card(smooth_core::config::Card),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Session {
    Lock,
    Sleep,
    SignOut,
    Restart,
    ShutDown,
}

/// A change to the settings.
pub type Change = Rc<dyn Fn(&mut Config)>;

/// Which programs of Claude tell its limits. Claude Code has to be connected; the app is read as well then.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Claude {
    Off,
    App,
    Code,
}

/// What happens when something is clicked.
#[derive(Clone, Default)]
pub enum Act {
    #[default]
    None,
    /// The size of a card of the left panel.
    Size(smooth_core::config::Card, smooth_core::config::Span),
    Open(What),
    Toggle(What),
    Close,
    /// The window of the settings goes to the bar.
    Minimize,
    App(String),
    Windows(String),
    Launch(String),
    Admin(String),
    NewWindow(String),
    Pin(String),
    Unpin(String),
    StartPin(String, bool),
    /// Give a pinned app this place among them.
    StartPlace(String, usize),
    Uninstall(String),
    HideApp(String),
    ChooseIcon(String),
    ResetIcon(String),
    CloseApp(String),
    EndTask(String),
    EndProcess(u32),
    Window(isize),
    ShowDesktop,
    CloseWindow(isize),
    Media(os::media::Cmd),
    Timer(i64),
    Focus,
    TimerPause,
    /// So many seconds longer.
    TimerMore(i64),
    TimerStop,
    Tab(Tab),
    /// Open or close what is under an event.
    Event(String),
    /// Open or close the box that takes a new event as a phrase.
    Phrase,
    SkyDay(usize),
    Hour(u8),
    WeekView(bool),
    SaveWeek,
    /// Copy it and put it where the user was writing.
    Paste(u64),
    StashCopy(u64),
    StashPin(u64),
    StashDelete(u64),
    StashClear,
    Sort(Sort),
    /// Draw on a picture.
    Edit(String),
    TodoDone(usize),
    TodoDelete(usize),
    NoteOpen(u32),
    /// Show a thread of T3 Code.
    NoteDismiss(u32),
    /// Hear no more of the program that sent this one.
    Voice(String, Voice),
    NotesClear,
    CopyCode,
    /// No more of this proposal of the companion today.
    NotNow(String),
    Comp(crate::compagno::Cosa),
    /// Show its month.
    Day(Date),
    /// Its events, or no longer.
    Pick(Date),
    Today,
    /// Take the addresses of calendars from the clipboard for a while.
    Collect,
    Disconnected,
    Unfold(String),
    /// The search: which kind, since when, in which order, and files of the system.
    Kind(usize),
    When(usize),
    Order(usize),
    System,
    AllApps,
    /// Choose the card for this place of Start, or be done with it.
    Vetrina(Option<u8>),
    /// Ask GitHub now; go back to the version before.
    LookForUpdate,
    GoBack,
    /// In the welcome: which additions are wanted.
    Pacchetto([bool; 2]),
    Spiega,
    ViaVoce,
    /// Save a copy of the settings, take one back, start over, undo that.
    Copia,
    Riprendi,
    DaCapo,
    ComEra,
    /// The next colour; of others or mine; away with it; one place up.
    Tinta(u64),
    DiAltri(u64, bool),
    ViaCalendario(u64),
    Prendi(u64),
    BastaCosi,
    /// Bring in what is wanted; everything was chosen.
    Comincia,
    Aggiungi(crate::aggiunte::Cosa),
    Scheda(smooth_core::config::Scheda),
    /// No longer one of my sites.
    Sito(usize),
    /// Open the page of an assistant, with this question.
    Chiedi(smooth_core::config::Chi, String),
    /// Take the window that saves or opens something to this place.
    Goto(String),
    Terminal(String),
    EventDelete(usize),
    Field(Field),
    Submit(Field),
    Slide(Slide),
    Photo(crate::foto::Fai),
    Result(usize),
    Session(Session),
    Wifi(bool),
    RefreshWifi,
    Bluetooth(bool),
    Connect(String, bool),
    Disconnect,
    /// Show the words of the song instead of what comes next.
    Words(bool),
    /// The yes or no to asking lrclib.net for them.
    Lyrics(bool),
    /// Take the song to this many milliseconds.
    SeekTo(u32),
    /// Let go of what can be pulled out, by its number.
    Eject(u32),
    /// Connect or let go what makes sound over Bluetooth.
    Headset(u128, bool),
    /// Start the speed test, or stop it.
    Speed(bool),
    Output(String),
    Mixer,
    Mute,
    MuteApp(String, bool),
    Mode(os::power::Mode),
    Plan(u128),
    Tray(usize),
    TrayMenu(usize),
    /// Close a program in the background.
    EndBehind(String),
    Switch(os::switches::Switch, bool),
    /// The energy saver.
    Saver(bool),
    /// Light for the whole of Windows, or dark.
    Theme(bool),
    /// So many songs further.
    Skip(usize),
    /// Connect it.
    Spotify,
    Wallpaper(String),
    ScreenDay(i64),
    Url(String),
    Reveal(String),
    Copy(String),
    Town(Town),
    Set(Change),
    Autostart(bool),
    Claude(Claude),
    /// Ask for a new version now.
    Update,
    ColorPicker,
    Quit,
    RestartExplorer,
}

#[derive(Clone, Debug, PartialEq)]
pub enum IconRef {
    Glyph(char),
    App(String),
    File(String),
}

#[derive(Clone)]
pub struct Hit {
    pub title: String,
    pub sub: String,
    pub icon: IconRef,
    pub act: Act,
    pub kind: &'static str,
    /// Further things to do: glyph, name, action.
    pub more: Vec<(char, &'static str, Act)>,
    pub score: i32,
    /// Which of `search::GROUPS`.
    pub group: usize,
    /// Of a file: when it was changed, in UTC, and its bytes.
    pub changed: i64,
    pub size: u64,
    /// What it is called among the things opened often.
    pub key: String,
}
/// What was asked of the disks, and what they said.
#[derive(Default)]
pub struct Finder {
    /// Which of `finder::KINDS`, `start::WHEN` and `start::ORDER`.
    pub kind: usize,
    pub when: usize,
    pub order: usize,
    /// Whether files of the system are listed too.
    pub system: bool,
    /// Somebody chose one: what arrives later does not change that.
    pub moved: bool,
    pub named: Vec<os::everything::Found>,
    pub all: Vec<os::everything::Found>,
    pub said: Vec<os::everything::Found>,
    pub hidden: Vec<os::everything::Found>,
    pub total: u32,
    pub elsewhere: u32,
    /// Nobody answered.
    pub silent: bool,
}

#[derive(Clone, Debug)]
pub struct Timer {
    pub total: i64,
    pub ends: Instant,
    pub paused: Option<Duration>,
    pub focus: bool,
}
impl Timer {
    pub fn left(&self) -> Duration {
        self.paused.unwrap_or_else(|| self.ends.saturating_duration_since(Instant::now()))
    }
}

/// Something the pill says for a few seconds.
#[derive(Clone, Debug)]
pub struct Toast {
    pub note: os::notify::Note,
    pub until: Instant,
    /// Where a click leads.
    pub to: To,
    /// It tells that something did not work.
    pub failed: bool,
}
/// The time without a break after another look: five minutes away, or a computer that slept, end it.
pub fn streak(so_far: i64, since_last: i64, idle: i64) -> i64 {
    if idle >= 300 || since_last > 300 { 0 } else { so_far + since_last.max(0) }
}
#[derive(Clone, Debug, PartialEq)]
pub enum To {
    /// Whoever sent it.
    Sender,
    /// What is left of an AI account.
    Limits,
    Update,
}

/// What is known about new versions.
#[derive(Clone, Debug, Default)]
pub struct Update {
    /// The newest one, which may be the one that is running.
    pub release: Option<Release>,
    pub stage: Stage,
    /// When GitHub answered last, in local time.
    pub looked: Option<i64>,
    /// One that is not offered: it did not start here, or somebody went back from it.
    pub refused: Option<Version>,
    /// The version there is to go back to.
    pub before: Option<String>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Stage {
    #[default]
    Rest,
    Looking,
    Fetching(f32),
    /// In place; this copy is about to end.
    Ready,
    Failed(String),
}
impl Update {
    /// A version newer than this one.
    pub fn newer(&self) -> Option<&Release> {
        self.release.as_ref().filter(|r| r.version > Version::own())
    }
    pub fn busy(&self) -> bool {
        matches!(self.stage, Stage::Fetching(_) | Stage::Ready)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Code {
    pub digits: String,
    pub from: String,
    pub copied: bool,
    pub until: Instant,
}

/// A screenshot the pill has on offer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shot {
    pub id: u64,
    pub until: Instant,
    /// Its picture is still on the way there.
    pub away: bool,
}

/// What the pill is showing while closed; the first that applies.
#[derive(Clone, Debug, PartialEq)]
pub enum Pill {
    Volume,
    Toast,
    Shot,
    Code,
    Timer,
    /// When it starts, and its title.
    Next(i64, String),
    /// The companion has put two things together.
    Punto,
    Idle,
}

pub struct State {
    pub cfg: Config,
    pub look: os::util::SystemLook,
    pub pal: Palette,
    /// Taken from the wallpaper.
    pub accent: Color,
    /// Local time in seconds.
    pub now: i64,
    pub user: String,

    pub apps: Vec<os::apps::App>,
    pub wins: Vec<os::wins::Win>,
    /// Window → app id.
    pub owner: HashMap<isize, String>,
    pub names: HashMap<String, String>,
    pub active: isize,
    pub attention: HashSet<isize>,
    pub tasks: Vec<Task>,
    pub order: Vec<String>,
    pub taskbar_pins: Vec<String>,
    /// The same pins as Windows keeps them.
    pub shortcuts: Vec<smooth_core::tasks::Shortcut>,
    pub icons: RefCell<HashMap<String, Option<Rc<Bitmap>>>>,
    pub wanted: RefCell<HashSet<String>>,
    /// The words read in pictures, by path, and the pictures that are being looked at. Empty: no words, or not yet.
    pub texts: HashMap<String, String>,
    pub to_read: RefCell<HashSet<String>>,

    /// The sea and the sun of the volume while their page is open; without it they stand still where they are set.
    pub tide: Option<crate::tide::Look>,
    pub track: Option<os::media::Track>,
    pub players: Vec<os::media::Player>,
    pub cover: Option<(Arc<Pixels>, Rc<Bitmap>, Option<Color>)>,
    /// The cover blurred, for behind it.
    pub soft: Option<Rc<Bitmap>>,
    /// What was playing before since we are here, the last one first.
    pub heard: Vec<Song>,
    /// The same as Spotify tells it, and what comes next.
    pub played: Vec<Song>,
    pub queue: Vec<Song>,
    pub spotify: crate::spotify::Linked,
    pub levels: [f32; os::audio::BANDS],
    /// How high the cards of the left panel are while their sizes change.
    pub deck: Option<([f32; 5], [crate::views::quick::Look; 5])>,
    /// The card that is held, and the size it would get now.
    pub held: Option<(smooth_core::config::Card, smooth_core::config::Span)>,
    /// How many rows its cards have something for, see `quick::fill`.
    pub fill: [usize; 5],
    /// How many apps were last seen playing.
    pub sounded: usize,
    pub sound: os::audio::Sound,
    pub mixer: bool,
    pub net: os::net::Net,
    pub reach: os::probe::Reach,
    /// For pictures: the bar as it is under a maximised window.
    pub joined: bool,
    pub battery: Option<os::power::Battery>,
    pub switches: os::switches::Switches,
    pub screens: Vec<os::power::Screen>,
    pub mode: Option<os::power::Mode>,
    pub plans: Vec<os::power::Plan>,
    pub in_use: os::privacy::InUse,

    pub stats: os::stats::Stats,
    pub cpu: VecDeque<f32>,
    pub traffic: VecDeque<(f32, f32)>,
    /// How far programs are with copies and downloads, by window.
    pub progress: HashMap<isize, os::tray::Progress>,
    pub words: crate::words::Words,
    /// Processor and memory of the last minute, gathered while their card is open.
    pub minute: VecDeque<(Instant, f32, f32)>,
    pub drives: Vec<os::drives::Drive>,
    /// Those asked to let go: by number, and whether they have, once known.
    pub ejected: Vec<(u32, Option<bool>)>,
    pub speed: crate::speed::Speed,
    pub top: Vec<os::stats::Process>,

    pub notes: Vec<os::notify::Note>,
    /// The numbers programs want on their icons, by the id they send notifications with.
    pub badges: Vec<(String, u32)>,
    pub notes_denied: bool,
    pub toast: Option<Toast>,
    /// The threads of T3 Code, once they are known.
    pub agents: Option<Vec<Agent>>,
    pub code: Option<Code>,
    pub shot: Option<Shot>,
    pub volume_until: Option<Instant>,
    /// The notification the pill was opened on; it stays while the toast goes.
    pub reading: Option<os::notify::Note>,
    /// What is free on the disk of Windows, and all of it.
    pub disk: Option<(u64, u64)>,
    /// Which of the greetings it is; it goes on with every opening.
    pub hello: usize,
    pub comp: crate::compagno::Compagno,
    pub tray: Vec<os::tray::Icon>,
    /// The programs of these icons, once somebody wants to know.
    pub behind: Vec<Option<os::behind::Behind>>,

    pub weather: Option<Weather>,
    pub towns: Vec<Town>,
    pub events: Vec<Event>,
    pub own: Vec<OwnEvent>,
    pub todos: Vec<Todo>,
    pub stash: Stash,
    pub screen: ScreenTime,
    pub accounts: Vec<Plan>,
    pub found: crate::jobs::Found,
    pub github: Vec<(Date, u8, u32)>,
    pub update: Update,
    pub wallpaper: Option<Rc<Bitmap>>,
    pub wallpapers: Vec<String>,
    /// Documents opened last: name, path, when.
    pub recent: Vec<(String, String, i64)>,
    /// How many seconds somebody has been here without a break.
    pub streak: i64,
    pub timer: Option<Timer>,

    // The interface itself.
    pub tab: Tab,
    /// The month on show, by one of its days.
    pub day: Date,
    /// The day whose events are listed, instead of what comes next.
    pub picked: Option<Date>,
    /// The event or the box for a new one that is open, and what else fades by a spring.
    pub unfold: crate::unfold::Unfold,
    /// The day of the week whose hours the weather shows; 0 is the next hours.
    pub sky_day: usize,
    /// The jump to a letter in «All apps».
    pub az: crate::views::az::Az,
    /// When all notifications go, unless somebody thinks again.
    pub clearing: Option<Instant>,
    /// Programs with all of their notifications on show.
    pub unfolded: HashSet<String>,
    pub who: crate::personal::Personal,
    /// There are calendars to read, and they have been read.
    pub linked: bool,
    pub events_read: bool,
    pub photo: Option<Rc<Bitmap>>,
    /// There is none, and that is not only because it has not been read yet.
    pub no_photo: bool,
    pub photo_moves: crate::foto::Mossa,
    pub claude: Option<crate::claude::Use>,
    pub claude_there: bool,
    pub asking_claude: bool,
    /// Start shows all apps instead of its first page.
    pub all_apps: bool,
    /// Which card of Start is being chosen.
    pub vetrina: Option<u8>,
    /// Everything and the voice: how far they are, and whether the welcome is to bring them in.
    pub aggiunte: [crate::aggiunte::Arrivo; 2],
    pub vuole: [bool; 2],
    /// In the search: why not every file is found, in the place of the details.
    pub spiega: bool,
    /// What Windows does not allow, by `aiuto::PERMESSI`; Windows and the screens in a line each.
    pub negati: Vec<usize>,
    pub macchina: String,
    /// The settings before they were reset, as long as this runs.
    pub prima: Option<Box<Config>>,
    /// In the order they count.
    pub calendars: Vec<crate::personal::Calendario>,
    /// The one that is being dragged in the settings, and how far it is from its row.
    pub preso: Option<(u64, f32)>,
    pub finder: Finder,
    pub counts: [usize; 9],
    /// What is opened from Start and how often; what is clicked, as the first Trova counted it.
    pub habits: smooth_core::finder::Habits,
    pub clicks: smooth_core::finder::Habits,
    /// The window «Save» or «Open» that Start was called from.
    pub dialog: isize,
    pub drafts: BTreeMap<Field, TextBox>,
    pub field: Option<Field>,
    pub results: Vec<Hit>,
    /// What the list of copied things shows, and which part of them.
    pub clips: Vec<u64>,
    pub sort: Sort,
    /// Which of them, in search, in that list and in the switcher.
    pub selected: usize,
    pub screen_day: i64,
    /// The hour of that day the sun stands on; none is the fullest one.
    pub hour: Option<u8>,
    /// The week instead of the day, and whether its picture was saved.
    pub week_view: bool,
    pub saved: Option<bool>,
    pub wifi_ask: Option<String>,
    pub switch: Vec<isize>,
    pub monitor: isize,
    /// The main one of the screens with a bar.
    pub main: isize,
    pub claude_ready: bool,
    pub autostart: bool,
}

impl State {
    pub fn new(cfg: Config, look: os::util::SystemLook) -> State {
        let accent = smooth_core::tavolozza::AZZURRO;
        let now = os::util::local_now();
        State {
            pal: Palette::new(true, accent, cfg.look.tint),
            cfg,
            look,
            accent,
            now,
            user: String::new(),
            apps: vec![],
            wins: vec![],
            owner: Default::default(),
            names: Default::default(),
            active: 0,
            attention: Default::default(),
            agents: None,
            tasks: vec![],
            order: vec![],
            taskbar_pins: vec![],
            shortcuts: vec![],
            icons: Default::default(),
            wanted: Default::default(),
            texts: Default::default(),
            to_read: Default::default(),
            tide: None,
            track: None,
            players: vec![],
            cover: None,
            soft: None,
            heard: vec![],
            played: vec![],
            queue: vec![],
            spotify: Default::default(),
            levels: Default::default(),
            deck: None,
            held: None,
            fill: [2, 3, 3, 6, 3],
            sounded: 3,
            sound: Default::default(),
            mixer: false,
            net: Default::default(),
            reach: Default::default(),
            joined: false,
            battery: None,
            switches: Default::default(),
            screens: vec![],
            mode: None,
            plans: vec![],
            in_use: Default::default(),
            stats: Default::default(),
            cpu: Default::default(),
            traffic: Default::default(),
            progress: Default::default(),
            words: Default::default(),
            minute: Default::default(),
            drives: Default::default(),
            ejected: Default::default(),
            speed: Default::default(),
            top: vec![],
            notes: vec![],
            badges: vec![],
            notes_denied: false,
            toast: None,
            code: None,
            shot: None,
            volume_until: None,
            reading: None,
            disk: None,
            hello: (now / 60) as usize,
            comp: Default::default(),
            tray: vec![],
            behind: vec![],
            weather: None,
            towns: vec![],
            events: vec![],
            own: vec![],
            todos: vec![],
            stash: Default::default(),
            screen: Default::default(),
            accounts: vec![],
            found: Default::default(),
            github: vec![],
            update: Update::default(),
            wallpaper: None,
            wallpapers: vec![],
            recent: vec![],
            streak: 0,
            timer: None,
            tab: Tab::Day,
            picked: None,
            unfold: Default::default(),
            sky_day: 0,
            az: Default::default(),
            clearing: None,
            unfolded: Default::default(),
            who: Default::default(),
            linked: false,
            events_read: false,
            photo: None,
            no_photo: false,
            photo_moves: Default::default(),
            claude: None,
            claude_there: false,
            asking_claude: false,
            all_apps: false,
            vetrina: None,
            aggiunte: Default::default(),
            vuole: [true, false],
            spiega: false,
            negati: vec![],
            macchina: String::new(),
            prima: None,
            calendars: vec![],
            preso: None,
            finder: Default::default(),
            counts: [0; 9],
            habits: Default::default(),
            clicks: Default::default(),
            dialog: 0,
            day: Date::of(now),
            drafts: Default::default(),
            field: None,
            results: vec![],
            clips: vec![],
            sort: Sort::All,
            selected: 0,
            screen_day: 0,
            hour: None,
            week_view: false,
            saved: None,
            wifi_ask: None,
            switch: vec![],
            monitor: 0,
            main: 0,
            claude_ready: false,
            autostart: false,
        }
    }
    /// What to call the user: as chosen in the settings, or as the first Trova knew them, or as Windows does.
    pub fn name(&self) -> &str {
        [self.cfg.general.name.as_str(), &self.who.name, self.user.split(' ').next().unwrap_or("")].into_iter().find(|n| !n.is_empty()).unwrap_or("")
    }
    /// Any day Claude was paid.
    pub fn renewal(&self) -> Option<Date> {
        Some(self.cfg.ai.renews).filter(|d| *d > 0).map(|d| Date::new(2026, 1, d)).or(self.who.renewal)
    }
    pub fn today(&self) -> Date {
        Date::of(self.now)
    }
    pub fn h24(&self) -> bool {
        use smooth_core::config::Clock;
        match self.cfg.general.clock {
            Clock::Auto => self.look.h24,
            Clock::H24 => true,
            Clock::H12 => false,
        }
    }
    pub fn clock(&self, minutes: i64) -> String {
        smooth_core::date::clock(minutes, self.h24())
    }
    pub fn draft(&self, f: Field) -> &str {
        self.drafts.get(&f).map_or("", |t| t.text.as_str())
    }
    /// Which of the listed clips to begin with: the one copied last. Those kept for good stand above
    /// it. In a search the best is always the first.
    pub fn newest(&self) -> usize {
        let kept = |id: &u64| self.stash.get(*id).is_some_and(|i| i.pinned);
        self.clips.iter().position(|id| !kept(id)).filter(|_| self.draft(Field::Clips).trim().is_empty()).unwrap_or(0)
    }
    /// The picture for an app or file, or nothing yet; a missing one is asked for.
    pub fn icon(&self, key: &str) -> Option<Rc<Bitmap>> {
        let icons = self.icons.borrow();
        match icons.get(key) {
            Some(i) => i.clone(),
            None => {
                self.wanted.borrow_mut().insert(key.to_string());
                None
            }
        }
    }
    /// The app behind a notification. Some programs send theirs under a name of their own.
    pub fn sender(&self, n: &os::notify::Note) -> String {
        self.sent_by(&n.aumid, &n.app)
    }
    fn sent_by(&self, id: &str, name: &str) -> String {
        let under = |a: &str| id.strip_prefix(a).is_some_and(|r| r.starts_with('.'));
        let app = self.apps.iter().find(|a| a.id == *id).or_else(|| self.apps.iter().filter(|a| under(&a.id)).max_by_key(|a| a.id.len()));
        app.or_else(|| self.apps.iter().find(|a| !name.is_empty() && a.name == *name)).map_or(id, |a| &a.id).into()
    }
    /// The number on the icon of an app: its own if it has one, or else how many notifications wait.
    pub fn count(&self, app: &str) -> u32 {
        let counts = |id: &str, name: &str| self.cfg.alerts.voice(id) != Voice::Mute && self.sent_by(id, name) == app;
        let own: Vec<u32> = self.badges.iter().filter(|b| counts(&b.0, "")).map(|b| b.1).collect();
        if own.is_empty() {
            self.notes.iter().filter(|n| counts(&n.aumid, &n.app)).count() as u32
        } else {
            own.iter().sum()
        }
    }
    /// The program behind an icon near the clock.
    pub fn behind(&self, icon: usize) -> Option<&os::behind::Behind> {
        self.behind.get(icon)?.as_ref()
    }
    pub fn app_name(&self, id: &str) -> String {
        if let Some(a) = self.app(id) {
            return a.name.clone();
        }
        self.names.get(id).cloned().unwrap_or_else(|| os::util::file_stem(id))
    }
    pub fn app(&self, id: &str) -> Option<&os::apps::App> {
        self.apps.iter().find(|a| a.id == id)
    }
    pub fn pins(&self) -> &[String] {
        self.cfg.bar.pins.as_deref().unwrap_or(&self.taskbar_pins)
    }
    /// Whether the bar of a screen leaves out what is on the others.
    fn own_only(&self, monitor: isize) -> bool {
        let b = &self.cfg.bar;
        b.all_screens && (b.apps_on == AppsOn::Own || b.apps_on == AppsOn::MainAndOwn && monitor != self.main)
    }
    /// The app buttons of one screen.
    pub fn tasks_on(&self, monitor: isize) -> Vec<Task> {
        if !self.own_only(monitor) {
            return self.tasks.clone();
        }
        smooth_core::tasks::only(&self.tasks, monitor == self.main, |h| self.wins.iter().any(|w| w.hwnd == h && w.monitor == monitor))
    }
    /// The windows an app button of that screen stands for, front to back. If they are all elsewhere, those.
    pub fn windows_on(&self, id: &str, monitor: isize) -> Vec<&os::wins::Win> {
        let all: Vec<_> = self.wins.iter().filter(|w| self.owner.get(&w.hwnd).is_some_and(|o| o == id)).collect();
        let own: Vec<_> = all.iter().copied().filter(|w| w.monitor == monitor).collect();
        if own.is_empty() || !self.own_only(monitor) {
            all
        } else {
            own
        }
    }
    pub fn pill(&self) -> Pill {
        let now = Instant::now();
        let toast = self.toast.as_ref().map(|t| t.until).filter(|t| *t > now);
        let shot = self.shot.map(|s| s.until).filter(|t| *t > now);
        if self.volume_until.is_some_and(|t| t > now) {
            Pill::Volume
        } else if shot.is_some() && shot > toast {
            // Of these two whichever came last.
            Pill::Shot
        } else if toast.is_some() {
            Pill::Toast
        } else if self.code.as_ref().is_some_and(|c| c.until > now) {
            Pill::Code
        } else if self.timer.is_some() {
            Pill::Timer
        } else if let Some((start, title)) = self.next_event().filter(|_| self.cfg.alerts.events) {
            Pill::Next(start, title.into())
        } else if self.comp.forte.is_some() && self.comp.fino.is_some_and(|t| t > now) {
            Pill::Punto
        } else {
            Pill::Idle
        }
    }
    /// Less than a tenth is left.
    pub fn disk_full(&self) -> bool {
        self.disk.is_some_and(|(free, total)| free < total / 10)
    }
    /// The timer goes on beside whatever else the pill has to say.
    pub fn second_timer(&self) -> Option<&Timer> {
        self.timer.as_ref().filter(|_| matches!(self.pill(), Pill::Toast | Pill::Shot | Pill::Code))
    }
    /// T3 Code, if it is installed.
    pub fn t3(&self) -> Option<&os::apps::App> {
        self.apps.iter().find(|a| a.name.starts_with("T3 Code"))
    }
    /// Does a program want the user?
    pub fn alert(&self, t: &Task) -> bool {
        t.windows.iter().any(|w| self.attention.contains(w)) || !t.windows.is_empty() && self.t3().is_some_and(|a| a.id == t.id) && self.agents.iter().flatten().any(|a| a.phase.waits())
    }
    /// The first event starting within a quarter of an hour, own ones included.
    pub fn next_event(&self) -> Option<(i64, &str)> {
        let events = self.events.iter().filter(|e| !e.all_day).map(|e| (e.start, e.title.as_str()));
        // Without a time they are kept at midnight.
        let own = self.own.iter().filter(|e| minutes(e.start) != 0).map(|e| (e.start, e.title.as_str()));
        let via = |t: i64| self.cfg.alerts.not_now.contains_key(&format!("{}{t}", crate::views::assist::PRESTO));
        events.chain(own).filter(|e| (self.now - 300..=self.now + 900).contains(&e.0) && !via(e.0)).min_by_key(|e| e.0)
    }
    /// Events of one day, own ones included, in order: start, end, title, place, index of an own event.
    pub fn agenda(&self, day: Date) -> Vec<(i64, i64, String, String, Option<usize>)> {
        let (a, b) = (day.at(0), day.add(1).at(0));
        let mut v: Vec<_> = self
            .events
            .iter()
            .filter(|e| e.start < b && e.end.max(e.start + 1) > a)
            .map(|e| (if e.all_day { a } else { e.start }, if e.all_day { b } else { e.end }, e.title.clone(), e.place.clone(), None))
            .collect();
        v.extend(self.own.iter().enumerate().filter(|(_, e)| e.start >= a && e.start < b).map(|(i, e)| (e.start, e.start, e.title.clone(), String::new(), Some(i))));
        v.sort_by(|a, b| a.0.cmp(&b.0).then(a.2.cmp(&b.2)));
        v
    }
    pub fn unread(&self) -> usize {
        self.notes.len()
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    pub fn toast(st: &mut State, title: &str) {
        let note = os::notify::Note { id: 1, app: "Mail".into(), aumid: "mail".into(), title: title.into(), body: title.into(), at: 0, face: None, link: None, insists: false };
        st.toast = Some(Toast { note, until: Instant::now() + Duration::from_secs(60), to: To::Sender, failed: false });
    }
    #[test]
    fn a_chosen_program_has_a_number_on_its_icon() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        toast(&mut st, "x");
        st.notes = vec![st.toast.take().unwrap().note];
        st.cfg.alerts.others = Voice::Mute;
        assert_eq!(st.count("mail"), 0, "not chosen yet");
        st.cfg.alerts.apps.entry("mail".into()).or_default().voice = Voice::Count;
        assert_eq!(st.count("mail"), 1);
        st.badges = vec![("mail".into(), 4), ("other".into(), 9)];
        assert_eq!((st.count("mail"), st.count("other")), (4, 0));
        st.badges[0].1 = 0;
        assert_eq!(st.count("mail"), 0, "read elsewhere");
    }
    #[test]
    fn the_name_chosen_in_the_settings_wins() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        st.user = "Ada Lovelace".into();
        assert_eq!(st.name(), "Ada");
        st.who.name = "Countess".into();
        assert_eq!(st.name(), "Countess");
        st.cfg.general.name = "Lady A".into();
        assert_eq!(st.name(), "Lady A");
    }
    #[test]
    fn a_second_screen_shows_what_is_on_it() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        st.main = 1;
        for (hwnd, id, monitor) in [(10, "a", 1), (11, "a", 2), (12, "b", 1)] {
            st.wins.push(os::wins::Win { hwnd, title: "x".into(), aumid: id.into(), exe: String::new(), pid: 1, minimized: false, monitor });
            st.owner.insert(hwnd, id.into());
        }
        let task = |id: &str, windows: &[isize], pinned| Task { id: id.into(), windows: windows.to_vec(), pinned };
        st.tasks = vec![task("pin", &[], true), task("a", &[10, 11], false), task("b", &[12], false)];
        let shown = |st: &State, m| st.tasks_on(m).iter().map(|t| format!("{}{}", t.id, t.windows.len())).collect::<Vec<_>>().join(" ");
        let windows = |st: &State, id, m| st.windows_on(id, m).iter().map(|w| w.hwnd).collect::<Vec<_>>();
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a2 b1".into(), "pin0 a2 b1".into()));
        st.cfg.bar.apps_on = AppsOn::MainAndOwn;
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a2 b1".into(), "a1".into()));
        assert_eq!((windows(&st, "a", 1), windows(&st, "a", 2)), (vec![10, 11], vec![11]));
        assert_eq!(windows(&st, "b", 2), [12], "better the one elsewhere than a second one");
        st.cfg.bar.apps_on = AppsOn::Own;
        assert_eq!((shown(&st, 1), shown(&st, 2)), ("pin0 a1 b1".into(), "a1".into()));
        // With a single bar nothing may go missing.
        st.cfg.bar.all_screens = false;
        assert_eq!(shown(&st, 1), "pin0 a2 b1");
    }
    #[test]
    fn a_break_ends_the_streak() {
        assert_eq!((streak(100, 60, 10), streak(100, 60, 299), streak(100, 60, 300), streak(100, 4000, 0), streak(100, -5, 0)), (160, 160, 0, 0, 100));
    }
    #[test]
    fn a_holiday_lasts_all_day() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let d = Date::new(2026, 12, 24);
        st.events = vec![Event { title: "Holiday".into(), place: String::new(), start: d.at(0), end: d.add(2).at(0), all_day: true, ..Default::default() }];
        for day in [d, d.add(1)] {
            let v = st.agenda(day);
            assert_eq!((v.len(), v[0].0, v[0].1), (1, day.at(0), day.add(1).at(0)));
        }
        assert!(st.agenda(d.add(2)).is_empty());
    }
    #[test]
    fn the_pill_says_the_most_pressing_thing_first() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let soon = Instant::now() + Duration::from_secs(60);
        assert_eq!(st.pill(), Pill::Idle);
        st.now = Date::new(2026, 12, 24).at(600);
        st.own = vec![OwnEvent { title: "Dentist".into(), start: st.now + 600 }];
        st.comp.forte = Some(Default::default());
        assert_eq!(st.pill(), Pill::Next(st.now + 600, "Dentist".into()));
        st.cfg.alerts.not_now.insert(format!("soon{}", st.now + 600), st.today());
        assert_eq!(st.pill(), Pill::Idle, "put off, and the other one has been said");
        st.comp.fino = Some(soon);
        assert_eq!(st.pill(), Pill::Punto);
        st.timer = Some(Timer { total: 60, ends: soon, paused: None, focus: false });
        assert!(st.pill() == Pill::Timer && st.second_timer().is_none(), "once is enough");
        st.code = Some(Code { digits: "482913".into(), from: String::new(), copied: false, until: soon });
        assert!(st.pill() == Pill::Code && st.second_timer().is_some());
        st.shot = Some(Shot { id: 1, until: soon, away: false });
        assert_eq!(st.pill(), Pill::Shot);
        st.volume_until = Some(soon);
        assert!(st.pill() == Pill::Volume && st.second_timer().is_none());
    }
    #[test]
    fn the_pill_shows_events_of_your_own() {
        let mut st = State::new(Config::default(), os::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None });
        let d = Date::new(2026, 12, 24);
        let own = |title: &str, start| OwnEvent { title: title.into(), start };
        st.now = d.at(14 * 60 + 40);
        assert_eq!(st.pill(), Pill::Idle);
        st.own = vec![own("Later", d.at(16 * 60)), own("Dentist", d.at(15 * 60))];
        assert_eq!(st.pill(), Pill::Idle, "too early");
        st.now = d.at(14 * 60 + 45);
        assert_eq!(st.pill(), Pill::Next(d.at(15 * 60), "Dentist".into()));
        st.cfg.alerts.events = false;
        assert_eq!(st.pill(), Pill::Idle, "not wanted");
        st.cfg.alerts.events = true;
        st.events = vec![Event { title: "Call".into(), place: String::new(), start: d.at(14 * 60 + 45), end: d.at(15 * 60), all_day: false, ..Default::default() }];
        assert_eq!(st.pill(), Pill::Next(d.at(14 * 60 + 45), "Call".into()));
        // One without a time is kept at midnight, and does not start then.
        st.now = d.at(23 * 60 + 50);
        st.own = vec![own("Birthday", d.add(1).at(0))];
        assert_eq!(st.next_event(), None);
    }
}
