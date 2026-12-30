//! What typing in Start finds.
use crate::state::*;
use crate::ui::g;
use crate::views::trova::due;
use smooth_core::finder::{self, KINDS};
use smooth_core::i18n::tr;
use smooth_core::removal::Remove;
use smooth_core::i18n::{capital, long_date};
use smooth_core::{calc, daycount, quickadd, search};
use smooth_platform::everything::Found;

/// Pages of Windows settings people look for, with words they might type.
const PAGES: &[(&str, &str, char)] = &[
    ("Display", "ms-settings:display", g::SCREEN),
    ("Sound", "ms-settings:sound", g::SPEAKER),
    ("Bluetooth and devices", "ms-settings:bluetooth", g::BLUETOOTH),
    ("Wi-Fi", "ms-settings:network-wifi", g::WIFI[4]),
    ("Network and internet", "ms-settings:network", g::NETWORK),
    ("Wallpaper", "ms-settings:personalization-background", g::PICTURE),
    ("Colours", "ms-settings:personalization-colors", g::BRUSH),
    ("Installed apps", "ms-settings:appsfeatures", g::APPS),
    ("Default apps", "ms-settings:defaultapps", g::APPS),
    ("Startup apps", "ms-settings:startupapps", g::APPS),
    ("Windows Update", "ms-settings:windowsupdate", g::RESTART),
    ("Power and sleep", "ms-settings:powersleep", g::POWER),
    ("Storage", "ms-settings:storagesense", g::DISK),
    ("Mouse", "ms-settings:mousetouchpad", g::SETTINGS),
    ("Keyboard", "ms-settings:easeofaccess-keyboard", g::KEYBOARD),
    ("Language and region", "ms-settings:regionlanguage", g::GLOBE),
    ("Date and time", "ms-settings:dateandtime", g::CLOCK),
    ("Printers and scanners", "ms-settings:printers", g::FILE),
    ("Accounts", "ms-settings:yourinfo", g::PERSON),
    ("Privacy and security", "ms-settings:privacy", g::SHIELD),
    ("Windows Security", "windowsdefender:", g::SHIELD),
    ("Night light", "ms-settings:nightlight", g::NIGHT),
    ("Taskbar", "ms-settings:taskbar", g::APPS),
    ("About this PC", "ms-settings:about", g::INFO),
];

/// The same for Italian, with the tools of Windows: name, what to open, other words.
const PAGINE: [(&str, &str, &str); 43] = [
    ("Wi-Fi", "ms-settings:network-wifi", "rete internet wireless"),
    ("Bluetooth e dispositivi", "ms-settings:bluetooth", "cuffie mouse"),
    ("Schermo", "ms-settings:display", "monitor risoluzione scala luminosita display"),
    ("Luce notturna", "ms-settings:nightlight", "night light"),
    ("Audio", "ms-settings:sound", "suono volume microfono casse"),
    ("Notifiche", "ms-settings:notifications", "avvisi non disturbare"),
    ("Alimentazione e batteria", "ms-settings:powersleep", "energia sospensione standby power"),
    ("Archiviazione", "ms-settings:storagesense", "spazio disco pulizia storage"),
    ("Multitasking", "ms-settings:multitasking", "finestre snap desktop"),
    ("Attivazione", "ms-settings:activation", "licenza"),
    ("Informazioni sul PC", "ms-settings:about", "sistema specifiche ram processore about"),
    ("Stampanti e scanner", "ms-settings:printers", "printer stampa"),
    ("Mouse", "ms-settings:mousetouchpad", "puntatore"),
    ("Touchpad", "ms-settings:devices-touchpad", "gesti"),
    ("Tastiera e lingua", "ms-settings:regionlanguage", "keyboard layout"),
    ("Sfondo", "ms-settings:personalization-background", "wallpaper desktop"),
    ("Colori e tema", "ms-settings:colors", "scuro chiaro dark"),
    ("Barra delle applicazioni", "ms-settings:taskbar", "taskbar"),
    ("App installate", "ms-settings:appsfeatures", "disinstalla uninstall programmi"),
    ("App predefinite", "ms-settings:defaultapps", "default"),
    ("App all'avvio", "ms-settings:startupapps", "startup esecuzione automatica"),
    ("Data e ora", "ms-settings:dateandtime", "orologio fuso"),
    ("Account", "ms-settings:yourinfo", "utente profilo"),
    ("Opzioni di accesso", "ms-settings:signinoptions", "password pin impronta hello"),
    ("Privacy e sicurezza", "ms-settings:privacy", "permessi"),
    ("Posizione", "ms-settings:privacy-location", "gps"),
    ("Windows Update", "ms-settings:windowsupdate", "aggiornamenti aggiorna"),
    ("Ripristino", "ms-settings:recovery", "reset"),
    ("Accessibilità", "ms-settings:easeofaccess", "testo grande"),
    ("VPN", "ms-settings:network-vpn", "rete"),
    ("Proxy", "ms-settings:network-proxy", "rete"),
    ("Hotspot", "ms-settings:network-mobilehotspot", "tethering"),
    ("Sicurezza di Windows", "windowsdefender:", "antivirus defender firewall"),
    ("Gestione dispositivi", "devmgmt.msc", "driver device manager"),
    ("Gestione disco", "diskmgmt.msc", "partizioni disk"),
    ("Servizi", "services.msc", "services"),
    ("Utilità di pianificazione", "taskschd.msc", "task scheduler"),
    ("Visualizzatore eventi", "eventvwr.msc", "event viewer log"),
    ("Pannello di controllo", "control.exe", "control panel"),
    ("Variabili d'ambiente", "rundll32.exe sysdm.cpl,EditEnvironmentVariables", "path environment"),
    ("Informazioni di sistema", "msinfo32.exe", "system information"),
    ("Connessioni di rete", "ncpa.cpl", "schede ethernet adattatori"),
    ("Programmi e funzionalità", "appwiz.cpl", "disinstalla"),
];

/// Apps go by this in the list of what is opened often, which the first Trova keeps too.
pub const SHELL: &str = r"shell:AppsFolder\";
/// The titles over the results: the kinds of `finder`, then what only belongs here.
pub const GROUPS: [(&str, &str); 12] = {
    let mut v = [("", ""); 12];
    let mut i = 0;
    while i < KINDS.len() {
        v[i] = (KINDS[i].0, KINDS[i].1);
        i += 1;
    }
    v[COMMANDS] = ("Comandi", "Commands");
    v[WINDOWS] = ("Finestre aperte", "Open windows");
    v[ELSEWHERE] = ("Cerca altrove", "Search elsewhere");
    v
};
const COMMANDS: usize = 9;
const WINDOWS: usize = 10;
const ELSEWHERE: usize = 11;

fn hit(title: &str, sub: &str, icon: IconRef, kind: &'static str, act: Act, score: i32) -> Hit {
    Hit { title: title.into(), sub: sub.into(), icon, act, kind, more: vec![], score, group: COMMANDS, changed: 0, size: 0, key: String::new() }
}

pub fn app_hit(st: &State, id: &str, score: i32) -> Hit {
    let key = st.cfg.bar.icons.get(id).cloned().unwrap_or(id.into());
    let game = id.starts_with("steam:");
    let mut h = hit(&st.app_name(id), "", IconRef::App(key), if game { tr("Game") } else { tr("App") }, Act::Launch(id.into()), score);
    h.more = with_app(st, id).concat();
    h.group = finder::APPS;
    h.key = format!("{SHELL}{id}");
    h
}
/// Where the program of an app is.
pub fn place(st: &State, id: &str) -> Option<(char, &'static str, Act)> {
    let a = st.app(id);
    let act = match a {
        // A pinned program goes by its path.
        None if id.contains(":\\") => Act::Reveal(id.into()),
        Some(a) if a.target.contains(":\\") => Act::Reveal(a.target.clone()),
        Some(a) if !a.place.is_empty() => Act::Url(a.place.clone()),
        _ => return None,
    };
    Some((g::FOLDER, tr("Open file location"), act))
}
/// What else can be done with an app: to run it, to have it at hand, to be rid of it.
pub fn with_app(st: &State, id: &str) -> [Vec<(char, &'static str, Act)>; 3] {
    let mut run = vec![];
    if !id.starts_with("steam:") {
        run.push((g::SHIELD, tr("Run as administrator"), Act::Admin(id.into())));
    }
    run.extend(place(st, id));
    if let Some((family, _)) = id.split_once('!') {
        run.push((g::SETTINGS, tr("App settings"), Act::Url(format!("ms-settings:appsfeatures-app?{family}"))));
    }
    let mut v = vec![];
    let start = crate::views::start::pinned(st).iter().any(|p| p == id);
    v.push(if start { (g::UNPIN, tr("Unpin from Start"), Act::StartPin(id.into(), false)) } else { (g::PIN, tr("Pin to Start"), Act::StartPin(id.into(), true)) });
    let bar = st.pins().iter().any(|p| p == id);
    v.push(if bar { (g::UNPIN, tr("Unpin from the bar"), Act::Unpin(id.into())) } else { (g::PIN, tr("Pin to the bar"), Act::Pin(id.into())) });
    let gone = match st.app(id).map_or(&Remove::No, |a| &a.remove) {
        Remove::No => vec![],
        // Steam asks by itself, and the list of Windows has a button of its own.
        Remove::Steam(_) => vec![(g::DELETE, tr("Uninstall…"), Act::Uninstall(id.into()))],
        Remove::List => vec![(g::DELETE, tr("Uninstall…"), Act::Url("ms-settings:appsfeatures".into()))],
        Remove::Package(_) | Remove::Entry(_) => vec![(g::DELETE, tr("Uninstall…"), Act::Open(What::Menu(Menu::Uninstall(id.into()))))],
    };
    [run, v, gone]
}
/// After something was pinned or unpinned, with the results still on the screen.
pub fn pins_changed(st: &mut State) {
    let more: Vec<_> = st.results.iter().map(|h| if let Act::Launch(id) = &h.act { Some(with_app(st, id).concat()) } else { None }).collect();
    for (h, more) in st.results.iter_mut().zip(more) {
        h.more = more.unwrap_or(std::mem::take(&mut h.more));
    }
}
/// The folder something is in, short.
pub fn folder_of(path: &str) -> String {
    let dir = std::path::Path::new(path).parent().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    match std::env::var("USERPROFILE").ok().and_then(|h| Some((dir.get(..h.len())?.eq_ignore_ascii_case(&h), h.len()))) {
        Some((true, n)) => format!("~{}", &dir[n..]),
        _ => dir,
    }
}
fn file_hit(f: &Found, dialog: bool, score: i32) -> Hit {
    let p = f.path();
    let act = if dialog { Act::Goto(p.clone()) } else { Act::Url(p.clone()) };
    let mut h = hit(&f.name, &folder_of(&p), IconRef::File(p.clone()), if f.is_folder { tr("Folder") } else { tr("File") }, act, score);
    let place = if f.is_folder { p.clone() } else { f.folder.clone() };
    h.more = vec![
        (g::FOLDER, tr("Show in folder"), Act::Reveal(p.clone())),
        (g::COPY, tr("Copy the path"), Act::Copy(p.clone())),
        ('\u{E756}', due("Terminale qui", "Terminal here"), Act::Terminal(place)),
    ];
    (h.group, h.changed, h.size, h.key) = (finder::kind(&f.name, f.is_folder), f.changed, f.size, p);
    h
}
/// How well one of the user's files fits, from 0.
fn rate_file(f: &Found, q: &str, now: i64) -> i32 {
    match finder::rate(&f.name, q, "", "") {
        // Written for Everything itself (`ext:`, `*.pdf`): it knows best.
        0 if q.contains([':', '*', '"', '\\', '|', '<']) => 20,
        0 => 0,
        n => {
            let days = (now - f.changed) / 86400;
            let new = [(2, 8), (14, 5), (60, 2)].iter().find(|x| days < x.0).map_or(0, |x| x.1);
            n + new + if f.is_folder { 4 } else { 0 } - if finder::technical(&f.folder) { 30 } else { 0 }
        }
    }
}

/// Everything that fits, best first in its kind, and how much there is of each kind.
pub fn look(st: &State, query: &str) -> (Vec<Hit>, [usize; 9]) {
    let q = query.trim();
    let mut counts = [0; 9];
    if q.is_empty() {
        return (vec![], counts);
    }
    let (f, dialog) = (&st.finder, st.dialog != 0);
    let now = crate::views::bar::utc(st);
    let mut v = vec![];
    // In a window to save something no app is of use.
    if !dialog {
        let stem = |t: &str| std::path::Path::new(t).file_stem().map(|s| s.to_string_lossy().to_lowercase()).unwrap_or_default();
        let mut apps: Vec<(&str, i32)> = st
            .apps
            .iter()
            .map(|a| {
                let exe = stem(&a.target);
                (a.id.as_str(), finder::rate(&a.name, q, if exe.is_empty() { "?" } else { &exe }, &finder::words(&a.name, &exe)).max(finder::abbreviated(&a.name, q)))
            })
            .collect();
        if apps.iter().all(|a| a.1 == 0) {
            for (a, x) in st.apps.iter().zip(&mut apps) {
                x.1 = if finder::nearly(&a.name, q) { 30 } else { 0 };
            }
        }
        let pins = crate::views::start::pinned(st);
        for (id, s) in apps.into_iter().filter(|a| a.1 > 0) {
            // Something already open or pinned is more likely to be meant.
            let known = if pins.iter().any(|p| p == id) { 6 } else { 0 } + if st.tasks.iter().any(|t| t.id == id) { 4 } else { 0 };
            v.push(app_hit(st, id, s + 12 + known));
        }
        let mut page = |name: &str, url: &str, glyph: char, s: i32| {
            if s > 0 {
                let sub = if url.starts_with("ms-settings") { tr("Windows settings") } else { due("Strumento di Windows", "Windows tool") };
                let mut h = hit(name, sub, IconRef::Glyph(glyph), tr("Settings"), Act::Url(url.into()), s);
                (h.group, h.key) = (finder::SETTINGS, url.into());
                v.push(h);
            }
        };
        if smooth_core::i18n::language_code() == "it" {
            PAGINE.iter().for_each(|p| page(p.0, p.1, g::SETTINGS, finder::rate(p.0, q, "", p.2)));
        } else {
            PAGES.iter().for_each(|p| page(tr(p.0), p.1, p.2, finder::rate(tr(p.0), q, "", "").max(finder::rate(p.0, q, "", ""))));
        }
        for (name, glyph, act) in commands() {
            let s = finder::rate(tr(name), q, "", "").max(finder::rate(name, q, "", ""));
            if s >= 50 {
                v.push(hit(tr(name), smooth_core::APP, IconRef::Glyph(glyph), tr("Command"), act, s - 5));
            }
        }
        for w in st.wins.iter().filter(|_| q.chars().count() >= 3) {
            let s = finder::rate(&w.title, q, "", "");
            if s >= 60 {
                let id = st.owner.get(&w.hwnd).cloned().unwrap_or_default();
                let mut h = hit(&w.title, &st.app_name(&id), IconRef::App(id), tr("Open window"), Act::Window(w.hwnd), s - 40);
                h.group = WINDOWS;
                v.push(h);
            }
        }
    }
    v.extend(f.said.iter().map(|x| file_hit(x, dialog, 58)));
    v.extend(f.named.iter().chain(&f.all).map(|x| (x, rate_file(x, q, now))).filter(|x| x.1 > 0).map(|(x, s)| file_hit(x, dialog, s)));
    for h in &mut v {
        if !h.key.is_empty() {
            h.score += st.habits.bonus(&h.key, q, now);
        }
    }
    sort(&mut v);
    let mut seen = std::collections::HashSet::new();
    v.retain(|h| h.key.is_empty() || seen.insert(h.key.to_lowercase()));
    v.iter().for_each(|h| if let Some(n) = counts.get_mut(h.group) { *n += 1 });
    if f.order == 1 {
        v.sort_by_key(|h| std::cmp::Reverse(h.changed));
    } else if f.order == 2 {
        v.sort_by_key(|h| finder::plain(&h.title));
    }
    if f.kind != finder::ALL {
        v.retain(|h| h.group == f.kind);
        v.truncate(200);
        return (v, counts);
    }
    let mut out = answers(q);
    // The best one leads, whatever it is.
    if out.is_empty() {
        if let Some(i) = v.iter().enumerate().max_by_key(|(i, h)| (h.score, std::cmp::Reverse(*i))).map(|x| x.0) {
            out.push(v.remove(i));
        }
    }
    let mut groups: Vec<(i32, usize)> = (0..GROUPS.len()).filter_map(|k| Some((v.iter().filter(|h| h.group == k).map(|h| h.score).max()?, k))).collect();
    // Apps before all, then by how well the first of each fits.
    groups.sort_by_key(|(s, k)| std::cmp::Reverse(s + match *k { finder::APPS => 1000, finder::OTHER => -30, finder::CODE => -12, _ => 0 }));
    let few = groups.len() < 4;
    for (_, k) in groups {
        let many = match k { finder::APPS => 4, finder::SETTINGS | COMMANDS | WINDOWS => 3, _ if few => 6, _ => 4 };
        let mut left = many;
        v.retain(|h| h.group != k || { left -= 1; left >= 0 } && { out.push(h.clone()); true });
    }
    let web = |title: String, glyph, url| Hit { group: ELSEWHERE, ..hit(&title, due("Nel browser", "In the browser"), IconRef::Glyph(glyph), tr("Web"), Act::Url(url), 0) };
    let e = st.cfg.search.engine;
    out.push(web(due("Cerca «{}» sul web", "Search the web for “{}”").replace("{}", q), g::GLOBE, e.url(q)));
    out.push(web(due("Cerca «{}» su YouTube", "Search YouTube for “{}”").replace("{}", q), '\u{E714}', youtube(q)));
    if f.elsewhere > 0 {
        let t = if f.system { due("Nascondi {} risultati nei file di sistema", "Hide {} results in system files") } else { due("Mostra {} risultati nei file di sistema", "Show {} results in system files") };
        let mut h = hit(&t.replace("{}", &f.elsewhere.to_string()), due("Windows, programmi, cartelle tecniche", "Windows, programs, technical folders"), IconRef::Glyph('\u{E7B8}'), "", Act::System, 0);
        h.group = ELSEWHERE;
        out.push(h);
        if f.system {
            out.extend(f.hidden.iter().map(|x| Hit { group: ELSEWHERE, ..file_hit(x, dialog, 0) }));
        }
    }
    (out, counts)
}
pub fn youtube(q: &str) -> String {
    format!("https://www.youtube.com/results?search_query={}", search::encode(q.trim()))
}
/// What can be answered instead of found.
fn answers(q: &str) -> Vec<Hit> {
    if let Some(x) = calc::eval(q, smooth_platform::util::decimal_comma()) {
        let s = calc::show(x);
        return vec![hit(&s, due("Invio copia il risultato", "Enter copies the result"), IconRef::Glyph(g::CALC), tr("Result"), Act::Copy(s.replace(' ', "")), 1000)];
    }
    let today = smooth_core::date::Date::of(smooth_platform::util::local_now());
    if let Some(c) = daycount::eval(q, today) {
        let said = |d: smooth_core::date::Date| format!("{} {}", long_date(d), d.y);
        let (title, sub, copy) = match c {
            daycount::Count::Days { from, to, n } => (format!("{}{}", if n < 0 { "−" } else { "" }, smooth_core::i18n::plural(n.unsigned_abs(), "day", "days")), due("da {} a {}", "from {} to {}").replacen("{}", &said(from), 1).replacen("{}", &said(to), 1), n.to_string()),
            daycount::Count::Day(d) => {
                let n = d.days() - today.days();
                let far = smooth_core::i18n::plural(n.unsigned_abs(), "day", "days");
                let sub = if n < 0 { due("{} prima di oggi", "{} before today") } else { due("{} dopo oggi", "{} after today") }.replace("{}", &far);
                (capital(&said(d)), sub, said(d))
            }
        };
        return vec![hit(&title, &sub, IconRef::Glyph(g::CALENDAR), tr("Result"), Act::Copy(copy), 1000)];
    }
    if let Some(s) = quickadd::timer(q) {
        return vec![hit(&format!("{} {}", tr("Timer"), smooth_core::i18n::exact(s)), "", IconRef::Glyph(g::TIMER), tr("Command"), Act::Timer(s), 990)];
    }
    if let Some((name, url)) = search::shortcut(q) {
        let rest: Vec<&str> = q.split_whitespace().skip(1).collect();
        return vec![hit(&format!("{}: {}", name, rest.join(" ")), "", IconRef::Glyph(g::GLOBE), tr("Web"), Act::Url(url), 950)];
    }
    search::as_url(q).map(|u| hit(q, tr("Open in the browser"), IconRef::Glyph(g::GLOBE), tr("Web"), Act::Url(u), 940)).into_iter().collect()
}
fn commands() -> [(&'static str, char, Act); 15] {
    [
        (due("Aiuto", "Help"), g::HELP, Act::Open(What::Settings(Page::Help))),
        (due("Cambia le card di Start", "Change the cards of Start"), g::APPS, Act::Vetrina(Some(0))),
        (due("Nome e foto", "Name and photo"), g::PERSON, Act::Open(What::Settings(Page::You))),
        ("Settings", g::SETTINGS, Act::Open(What::Settings(Page::General))),
        ("Lock", g::LOCK, Act::Session(Session::Lock)),
        ("Sleep", g::MOON, Act::Session(Session::Sleep)),
        ("Restart", g::RESTART, Act::Session(Session::Restart)),
        ("Shut down", g::POWER, Act::Session(Session::ShutDown)),
        ("Sign out", g::SIGN_OUT, Act::Session(Session::SignOut)),
        ("Focus", g::FOCUS, Act::Focus),
        ("Quick settings", g::SETTINGS, Act::Open(What::Quick(Quick::Main))),
        ("Screenshot", g::PICTURE, Act::Url("ms-screenclip:".into())),
        ("Clipboard", g::STASH, Act::Open(What::Clips)),
        ("Colour picker", g::PICKER, Act::ColorPicker),
        ("Task Manager", g::SPEED, Act::Url("taskmgr.exe".into())),
    ]
}
fn sort(v: &mut [Hit]) {
    v.sort_by(|a, b| b.score.cmp(&a.score).then(b.changed.cmp(&a.changed)).then(a.title.len().cmp(&b.title.len())));
}

#[cfg(test)]
mod tests {
    use super::*;
    fn state() -> State {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Default::default(), look);
        st.apps = ["Notepad", "Notion", "Steam", "Calculator"].iter().map(|n| smooth_platform::apps::App { id: n.to_lowercase(), name: n.to_string(), ..Default::default() }).collect();
        st
    }
    #[test]
    fn the_obvious_answer_comes_first() {
        let st = state();
        let first = |q: &str| look(&st, q).0[0].title.clone();
        assert_eq!(first("notep"), "Notepad");
        assert_eq!(first("2+2*3"), "8");
        assert_eq!(first("timer 10"), "Timer 10m");
        assert_eq!(first("таймер 10"), "Timer 10m");
        assert_eq!(first("таймер 1ч 30м"), "Timer 1h 30m");
        assert_eq!(first("yt lofi beats"), "YouTube: lofi beats");
        assert_eq!(first("rust-lang.org"), "rust-lang.org");
        assert_eq!(first("shut"), "Shut down");
        assert!(first("how tall is the eiffel tower").contains("eiffel"));
        assert!(look(&st, "  ").0.is_empty());
    }
    #[test]
    fn pinning_from_the_results_can_be_taken_back() {
        let mut st = state();
        st.results = look(&st, "notep").0;
        let can = |st: &State, on: bool| st.results[0].more.iter().any(|m| matches!(&m.2, Act::StartPin(id, x) if id == "notepad" && *x == on));
        assert!(can(&st, true) && !can(&st, false));
        st.cfg.bar.start_pins = Some(vec!["notepad".into()]);
        pins_changed(&mut st);
        assert!(can(&st, false) && !can(&st, true));
        assert!(st.results.iter().filter(|h| !matches!(h.act, Act::Launch(_))).all(|h| h.more.is_empty()));
    }
    #[test]
    fn an_app_can_be_found_and_removed() {
        let mut st = state();
        let what = |st: &State, id: &str| with_app(st, id).concat().iter().map(|m| m.1).collect::<Vec<_>>();
        let (at, off) = ("Open file location", "Uninstall…");
        assert!(![at, off].iter().any(|t| what(&st, "notepad").contains(t)));
        (st.apps[0].target, st.apps[0].remove) = (r"C:\Notes\n.exe".into(), Remove::Entry(Default::default()));
        assert!([at, off].iter().all(|t| what(&st, "notepad").contains(t)));
        // Nothing goes without a question.
        assert!(with_app(&st, "notepad")[2].iter().all(|m| matches!(&m.2, Act::Open(What::Menu(Menu::Uninstall(id))) if id == "notepad")));
        (st.apps[1].id, st.apps[1].place) = ("Notion_x!App".into(), r"C:\Apps\Notion".into());
        assert!([at, "App settings"].iter().all(|t| what(&st, "Notion_x!App").contains(t)));
        assert!(what(&st, r"D:\tool.exe").contains(&at));
    }
    /// Reads the sources, so that no text of the interface is forgotten.
    #[test]
    fn everything_has_a_translation() {
        fn walk(dir: &std::path::Path, out: &mut Vec<String>) {
            for f in std::fs::read_dir(dir).unwrap().flatten() {
                if f.path().is_dir() {
                    walk(&f.path(), out);
                } else if f.path().extension().is_some_and(|e| e == "rs") {
                    let s = std::fs::read_to_string(f.path()).unwrap();
                    out.extend(s.split("tr(\"").skip(1).filter_map(|t| Some(t[..t.find("\")")?].to_string())));
                }
            }
        }
        let mut all: Vec<String> = PAGES.iter().map(|p| p.0.to_string()).collect();
        walk(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src"), &mut all);
        all.retain(|t| !t.contains("\").skip"));
        assert!(all.len() > 300);
        let missing: Vec<_> = all.iter().filter(|t| !smooth_core::i18n::known(t)).collect();
        assert!(missing.is_empty(), "{missing:?}");
    }
    #[test]
    fn the_web_is_always_an_option() {
        assert!(look(&state(), "zzzz").0.iter().any(|h| matches!(&h.act, Act::Url(u) if u.contains("zzzz"))));
    }
    #[test]
    fn my_files_stand_in_their_groups_and_habits_lift_them() {
        let mut st = state();
        let f = |n: &str| Found { name: n.into(), folder: r"C:\Carte".into(), changed: 1_700_000_000, ..Default::default() };
        st.finder.all = vec![f("notes one.pdf"), f("notes two.pdf"), f("notes.rs")];
        let (v, counts) = look(&st, "notes");
        assert_eq!((v[0].title.as_str(), counts[3], counts[finder::CODE]), ("notes.rs", 2, 1));
        st.habits.add(r"C:\Carte\notes two.pdf", "notes", crate::views::bar::utc(&st));
        assert_eq!(look(&st, "notes").0[0].title, "notes two.pdf");
        st.finder.kind = 3;
        assert!(look(&st, "notes").0.iter().all(|h| h.title.ends_with(".pdf")));
        // In a window to save something only places count, and they are gone to.
        (st.finder.kind, st.dialog) = (0, 1);
        assert!(matches!(look(&st, "not").0[0].act, Act::Goto(_)));
    }
}
