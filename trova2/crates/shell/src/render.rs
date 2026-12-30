//! Draws any view into a file, without touching the screen: `smooth --render home out.png`.
//! Used to look at the interface while working on it, and for the pictures in the docs.
use crate::state::*;
use crate::ui::*;
use crate::{layout, views};
use smooth_compose::{Bitmap, Gfx, Painter};
use smooth_core::color::{rgb, Color, Palette};
use smooth_core::config::{Card, Config, Island, Sender, Span, Voice};
use smooth_core::date::Date;
use smooth_core::edit::TextBox;
use smooth_core::foto::Taglio;
use smooth_core::feeds::{Sky, Town, Weather};
use smooth_core::i18n::tr;
use smooth_core::ics::Event;
use smooth_core::release::{Note, Release, Version};
use smooth_core::removal::{Entry, Remove};
use smooth_core::stash::{Picture, Sort, StashKind};
use smooth_core::store::{OwnEvent, Todo};
use smooth_core::tasks::Task;
use smooth_core::usage::{Plan, Window};
use smooth_core::{rect, Rect};
use smooth_platform as os;
use smooth_platform::image::Pixels;
use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::core::Result;
use windows::Win32::System::WinRT::*;

/// `what out.png [light] [en|pl|ru|…] [screen=1280x720] [scale=1.5] [desktop] [apps=12] [wall=picture.jpg] [accent=#rrggbb]`
/// With an accent the picture is used as it is, so that several views can be put back into one scene.
pub fn run(args: &[String]) -> Result<()> {
    unsafe {
        RoInitialize(RO_INIT_SINGLETHREADED)?;
        let _queue = CreateDispatcherQueueController(DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA })?;
        let has = |f: &str| args.iter().any(|a| a == f);
        let val = |f: &str| args.iter().find_map(|a| a.strip_prefix(f)?.strip_prefix('='));
        smooth_core::i18n::set_language(args.iter().find(|a| smooth_core::i18n::find(a).is_some()).map_or("en", |a| a.as_str()));
        let gfx = Gfx::new()?;
        gfx.shared.set_locale(smooth_core::i18n::tag());
        gfx.shared.set_family(&Config::default().look.font);
        let scale: f32 = val("scale").and_then(|s| s.parse().ok()).unwrap_or(1.0);
        let mut st = demo(!has("light"), val("wall"), val("accent").and_then(Color::parse));
        let screen = val("screen").and_then(|s| s.split_once('x')).and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))).unwrap_or((1920.0, 1080.0));
        // Another photo, `none` for none, and how it is cut: `foto=me.jpg taglio=tondo zoom=1.6`.
        if let Some(f) = val("foto") {
            st.photo = os::image::load_photo(f, crate::foto::LATO).ok().map(|p| Bitmap::new(p.w, p.h, p.bgra));
            st.no_photo = st.photo.is_none();
        }
        st.cfg.photo.taglio = match val("taglio") {
            Some("tondo") => Taglio::Tondo,
            Some("riquadro") => Taglio::Riquadro,
            _ => Taglio::Sagoma,
        };
        st.cfg.photo.zoom = val("zoom").and_then(|z| z.parse().ok()).unwrap_or(1.0);
        // As whoever has neither Claude Code nor Everything sees it.
        if has("senza") {
            (st.claude_there, st.claude, st.found.claude, st.finder.silent) = (false, None, false, true);
        }
        if has("desktop") {
            // A computer without battery, on a cable, with a screen that Windows cannot dim.
            (st.battery, st.net.wireless, st.net.wifi) = (None, false, None);
            st.screens.clear();
        }
        if let Some(n) = val("apps").and_then(|n| n.parse().ok()) {
            st.tasks = st.tasks.iter().cycle().take(n).cloned().collect();
        }
        // The cards of the left panel from top to bottom, 0 small, 1 medium, 2 large: `cards=10212`.
        for (c, s) in Card::ALL.iter().zip(val("cards").unwrap_or("").chars().filter_map(|s| s.to_digit(3))) {
            st.cfg.bar.resize(*c, Span::ALL[s as usize]);
        }
        let name = args.first().map_or("bar", |s| s.as_str());
        if name == "layers" {
            let dir = std::path::PathBuf::from(args.get(1).map_or(".", |s| s.as_str()));
            let names: Vec<_> = args[2.min(args.len())..].iter().filter(|a| *a != "light" && smooth_core::i18n::find(a).is_none() && !a.contains('=')).collect();
            // Sharp enough to be seen from up close.
            crate::icons::SIZE.store(256, std::sync::atomic::Ordering::Relaxed);
            let picture = |f: &str| val(f).and_then(|p| os::image::load(p, 512).ok()).map(|p| Bitmap::new(p.w, p.h, p.bgra));
            let mut icons = std::collections::HashMap::from([("Notes".to_string(), picture("icon"))]);
            icons.insert(format!("{}{}", crate::icons::FACE, val("face").unwrap_or("")), picture("face"));
            let staged = || {
                let mut st = demo(!has("light"), None, val("accent").and_then(Color::parse));
                // What the clock says: `ora=21:40`.
                if let Some((h, m)) = val("ora").and_then(|o| o.split_once(':')).and_then(|(h, m)| Some((h.parse::<i64>().ok()?, m.parse::<i64>().ok()?))) {
                    st.now = st.today().at((h * 60 + m) as _);
                }
                st.notes[0].face = val("face").map(|f| smooth_core::toast::Face { path: f.into(), round: true });
                if let Some(p) = val("cover").and_then(|p| os::image::load(p, 640).ok()) {
                    let tint = smooth_core::color::accent(&p.rgba());
                    st.cover = Some((Arc::new(p.clone()), Bitmap::new(p.w, p.h, p.bgra), tint));
                }
                st
            };
            return layers(&gfx, staged, icons, &dir, &names, scale);
        }
        let Some(list) = pick(&mut st, name) else {
            eprintln!("unknown view: {name}");
            std::process::exit(2);
        };
        st.fill = views::quick::fill(&st);
        let out = args.get(1).cloned().unwrap_or("out.png".into());
        // The first pass finds out which pictures are needed.
        for _ in 0..2 {
            gfx.shared.cut();
            let (w, h, px) = paint(&gfx, &st, &list, scale, screen)?;
            let wanted: Vec<String> = st.wanted.borrow_mut().drain().collect();
            for k in wanted {
                let i = crate::icons::load(&k, None).map(|p| Bitmap::new(p.w, p.h, p.bgra));
                st.icons.borrow_mut().insert(k, i);
            }
            os::image::save_png(std::path::Path::new(&out), &Pixels { w, h, bgra: px })?;
        }
        for s in gfx.shared.cut() {
            eprintln!("does not fit: {s}");
        }
        Ok(())
    }
}

fn fake_files(st: &mut State) {
    let now = os::util::now();
    let f = |name: &str, folder: &str, days: i64, size| os::everything::Found { name: name.into(), folder: folder.into(), is_folder: size == 0, size, changed: now - days * 86400 };
    st.finder.all = vec![
        f("Note di viaggio.docx", r"C:\Users\Public\Documents", 1, 48_200),
        f("Norme di sicurezza.pdf", r"C:\Users\Public\Documents", 20, 1_900_000),
        f("Nord Europa", r"C:\Users\Public\Pictures", 90, 0),
        f("notte.jpg", r"C:\Users\Public\Pictures", 200, 3_400_000),
        f("normalize.css", r"C:\Users\Public\sito", 40, 6_100),
    ];
    (st.finder.total, st.finder.elsewhere) = (182, 4210);
}

fn pick(st: &mut State, name: &str) -> Option<Vec<What>> {
    let page = |s: &str| Page::ALL.into_iter().find(|p| format!("{p:?}").to_lowercase() == s);
    let island = |s: &str| Island::ALL.iter().copied().find(|i| format!("{i:?}").to_lowercase() == s);
    Some(vec![match name {
        "bar" | "bar-full" | "bar-use" => {
            st.joined = name != "bar";
            if name == "bar-use" {
                (st.in_use.microphone, st.in_use.camera) = (vec!["Notes".into()], vec!["Notes".into()]);
            }
            st.code = None;
            return Some(vec![]);
        }
        "home" => What::Home,
        "home-quiet" => {
            st.cfg.home.notifications = false;
            What::Home
        }
        "home-event" | "home-add" => {
            if let Some(e) = st.events.iter_mut().filter(|e| !e.all_day && e.end > st.now).min_by_key(|e| e.start) {
                (e.place, e.link) = ("Via di esempio 3".into(), Some("https://meet.google.com/abc-defg-hij".into()));
            }
            let key = st.events.iter().filter(|e| !e.all_day && e.end > st.now).min_by_key(|e| e.start).map(|e| format!("ev:{}|{}", e.start, e.title));
            if name == "home-add" {
                st.unfold.go(crate::views::home::PHRASE, 1.0, None, Instant::now());
                st.drafts.insert(Field::Agenda, TextBox::new("Dentista giovedì alle 15"));
                st.field = Some(Field::Agenda);
            } else if let Some(k) = key {
                st.unfold.go(&k, 1.0, None, Instant::now());
            }
            What::Home
        }
        "sky-day" => {
            (st.tab, st.sky_day) = (Tab::Sky, 2);
            What::Home
        }
        "month" => {
            st.picked = Some(st.day.add(3));
            What::Home
        }
        "sky" => {
            st.tab = Tab::Sky;
            What::Home
        }
        "link" => {
            st.tab = Tab::Link;
            What::Home
        }
        "notes" => {
            st.tab = Tab::Notes;
            What::Home
        }
        "start" => What::Start,
        // Any two cards, and while one chooses: `start-carte sinistra=film destra=siti vetrina`.
        "start-carte" => {
            use smooth_core::config::Scheda;
            let args: Vec<String> = std::env::args().collect();
            let quale = |k: &str| Scheda::ALL.iter().copied().find(|x| args.iter().any(|a| a.strip_prefix(k).is_some_and(|v| v == format!("{x:?}").to_lowercase())));
            st.cfg.start.cards = Some([quale("sinistra=").unwrap_or(Scheda::Youtube), quale("destra=").unwrap_or(Scheda::Consumi)]);
            st.cfg.start.sites = vec!["https://www.ansa.it/".into(), "https://github.com/".into()];
            st.vetrina = args.iter().any(|a| a == "vetrina").then_some(1);
            What::Start
        }
        "start-six" | "all-mine" => {
            let n = if name == "all-mine" { 7 } else { 6 };
            st.cfg.bar.start_pins = Some(st.apps.iter().cycle().map(|a| a.id.clone()).take(n).collect());
            st.all_apps = n == 7;
            What::Start
        }
        "all" => {
            st.all_apps = true;
            What::Start
        }
        "search" | "search-parte" => {
            (st.aggiunte[0], st.spiega) = if name == "search" { (crate::aggiunte::Arrivo::Pronta, false) } else { (Default::default(), true) };
            st.drafts.insert(Field::Search, TextBox::new("no"));
            st.field = Some(Field::Search);
            fake_files(st);
            (st.results, st.counts) = crate::search::look(st, "no");
            What::Start
        }
        "search-days" => {
            st.drafts.insert(Field::Search, TextBox::new("31/12 - oggi"));
            st.field = Some(Field::Search);
            (st.results, st.counts) = crate::search::look(st, "31/12 - oggi");
            st.selected = 0;
            What::Start
        }
        // The wave of the letters as it stands while one is pressed.
        "all-letters" => {
            st.all_apps = true;
            // As many as on a real computer, in the order they are read in.
            for n in ["Audacity", "Blender", "Discord", "Foto", "Gimp", "Impostazioni", "Krita", "Lettore", "Obs Studio", "Posta", "Registratore", "Spotify", "Steam", "Visual Studio Code", "Word", "Xbox", "Zoom"] {
                st.apps.push(smooth_platform::apps::App { id: n.into(), name: n.into(), ..Default::default() });
            }
            st.apps.sort_by_key(|a| a.name.to_lowercase());
            let all = crate::views::start::letters(st);
            let (h, i) = (crate::views::start::LETTERS_H, all.len() / 2);
            (st.az.y, st.az.held, st.az.letter) = (Some((i as f32 + 0.5) * h / all.len().max(1) as f32), true, all.get(i).map(|x| x.0));
            st.unfold.go("az", 1.0, None, Instant::now());
            What::Start
        }
        "code" => What::Code,
        "update" | "updating" | "updated" | "stuck" => {
            st.update = new_version(name != "updated");
            match name {
                "updating" => st.update.stage = Stage::Fetching(0.46),
                "stuck" => st.update.stage = Stage::Failed(tr("What arrived is not what was published").into()),
                _ => {}
            }
            What::Update
        }
        "clips" | "clips-pictures" | "clips-search" | "clips-empty" | "shot" | "pill-shot" | "clips-qr" | "clips-text" | "shot-text" => {
            copy(st);
            if name.ends_with("pictures") {
                st.sort = Sort::Pictures;
            }
            if name.ends_with("search") {
                st.drafts.insert(Field::Clips, TextBox::new("the"));
            }
            if name.ends_with("empty") {
                st.stash = Default::default();
            }
            st.field = Some(Field::Clips);
            st.clips = st.stash.find(st.draft(Field::Clips), st.sort);
            st.selected = st.newest();
            if matches!(name, "clips-qr" | "clips-text" | "shot-text") {
                let want = |k: &StashKind| if name == "clips-qr" { matches!(k, StashKind::Text(t) if t.starts_with("http")) } else { matches!(k, StashKind::Image(_)) };
                st.texts = st.stash.items.iter().filter_map(|i| Some((i.face()?.to_string(), "Teorema di Rolle".to_string()))).collect();
                st.selected = st.clips.iter().position(|id| st.stash.get(*id).is_some_and(|i| want(&i.kind))).unwrap_or(0);
            }
            match name {
                "shot" | "shot-text" => What::Shot,
                "pill-shot" => {
                    (st.track, st.code) = (None, None);
                    What::Island(Island::Pill)
                }
                _ => What::Clips,
            }
        }
        "about" => {
            st.update = new_version(true);
            What::Settings(Page::About)
        }
        "newer" => {
            st.update = new_version(true);
            What::Home
        }
        "switcher" => What::Switcher,
        "windows" => What::Windows("Notes".into()),
        "media-preview" | "media-paused" => {
            let id = "MSEdge";
            st.players.push(os::media::Player { key: 1, app: id.into(), playing: name == "media-preview", can_play_pause: true, can_prev: true, can_next: true });
            st.owner.insert(401, id.into());
            st.wins.push(os::wins::Win { hwnd: 401, title: "Northern Lights – The Quiet Hours".into(), aumid: id.into(), exe: String::new(), pid: 1, minimized: true, monitor: 1 });
            What::Windows(id.into())
        }
        "carried" => What::Carried(61),
        "quick" => What::Quick(Quick::Main),
        "music" => What::Quick(Quick::Music),
        "sizes" => What::Quick(Quick::Sizes),
        "silence" => {
            (st.track, st.cover, st.soft) = (None, None, None);
            (st.heard, st.queue) = (vec![], vec![]);
            What::Quick(Quick::Main)
        }
        "tray-quick" | "tray-pins" | "tray-bar" => {
            for (id, label) in [
                ("Microsoft.Windows.Explorer", "Explorer"),
                (r"C:\Windows\System32\notepad.exe", "Notepad"),
                (r"C:\Windows\System32\Taskmgr.exe", "Task Manager"),
                ("MSEdge", "Microsoft Edge"),
                (r"C:\Windows\System32\SnippingTool.exe", "Snipping Tool"),
                (r"C:\Windows\System32\mstsc.exe", "Remote Desktop"),
            ] {
                let Some(p) = crate::icons::load(id, None) else { continue };
                let i = st.tray.len();
                st.icons.borrow_mut().insert(format!("tray:{i}"), Some(Bitmap::new(p.w, p.h, p.bgra.clone())));
                let mut icon = os::tray::Icon::default();
                icon.tip = label.into();
                icon.pin_key = id.into();
                icon.image = Some(Arc::new(p));
                st.tray.push(icon);
                st.behind.push(Some(os::behind::Behind { exe: id.into(), name: label.into(), what: "Programma in background".into(), memory: (1 + i as u64) * 90 << 20, needed: i == 3, part_of_windows: false }));
                if matches!(i, 0 | 2 | 3) {
                    st.cfg.bar.toggle_tray_pin(id);
                }
            }
            match name {
                "tray-bar" => {
                    st.cfg.bar.order.retain(|i| !matches!(i, Island::Wallpaper | Island::Github | Island::Ai));
                    st.tasks.retain(|t| matches!(t.id.as_str(), "Microsoft.Windows.Explorer" | "MSEdge" | "Notes"));
                    st.code = None;
                    return Some(vec![]);
                }
                "tray-quick" => What::Quick(Quick::Main),
                _ => What::Quick(Quick::Tray),
            }
        }
        "wifi" | "wifi-refreshing" => {
            st.net.scanning = name == "wifi-refreshing";
            What::Quick(Quick::Wifi)
        }
        "bluetooth" => What::Quick(Quick::Bluetooth),
        "mixer" | "mixer-empty" => {
            st.mixer = true;
            if name == "mixer-empty" {
                st.sound.sessions.clear();
            }
            What::Quick(Quick::Main)
        }
        "wifi-speed" | "wifi-speed-half" | "wifi-result" => {
            st.speed.height = 112.0;
            if name != "wifi-result" {
                let r = crate::speed::Reading { phase: crate::speed::Phase::Down, ping: 18, down: 41.6, up: 0.0 };
                (st.speed.reading, st.speed.height, st.speed.needle) = (Some(r), if name == "wifi-speed" { 330.0 } else { 235.0 }, 41.6);
            } else {
                let r = crate::speed::Reading { phase: crate::speed::Phase::Done, ping: 18, down: 41.6, up: 12.4 };
                st.speed.result = Some((st.net.name.clone(), r));
            }
            What::Quick(Quick::Wifi)
        }
        "power-disks" => {
            use smooth_platform::stats::Disk;
            let disk = |letter, label: &str, free: u64, total: u64| Disk { letter, label: label.into(), free: free << 30, total: total << 30, busy: 0.0 };
            st.stats.disks = vec![disk('C', "", 88, 476), disk('D', "Data", 40, 931)];
            st.drives = vec![smooth_platform::drives::Drive { number: 2, disks: vec![disk('E', "Stick", 12, 32)] }];
            let now = Instant::now();
            for s in 0..=30u64 {
                let t = now.checked_sub(Duration::from_secs(60 - s * 2)).unwrap_or(now);
                crate::views::power::keep(&mut st.minute, t, 0.25 + 0.2 * (s as f32 * 0.4).sin().abs(), 0.55 + 0.02 * (s as f32 * 0.2).sin());
            }
            What::Quick(Quick::Power)
        }
        "words" | "words-off" => {
            use smooth_core::lyrics::Line;
            st.words.tab = true;
            st.cfg.general.lyrics = name == "words";
            let text = ["La sera arriva piano", "sopra i tetti di città", "accendo solo una luce", "e il resto resta là", "Se passi, fai un cenno", "la porta è aperta già"];
            st.words.lines = Some(text.iter().enumerate().map(|(i, t)| Line { at: 20.0 * i as f64, text: t.to_string() }).collect());
            st.words.at = 2.0;
            What::Quick(Quick::Music)
        }
        "bar-progress" => {
            use smooth_platform::tray::{Pace, Progress};
            let windows: Vec<isize> = st.wins.iter().map(|w| w.hwnd).collect();
            st.progress = windows.iter().zip([(64, Pace::Going), (30, Pace::Paused), (80, Pace::Failed)]).map(|(w, (percent, pace))| (*w, Progress { percent, pace })).collect();
            return Some(vec![]);
        }
        "downloaded" => {
            let note = smooth_platform::notify::Note { id: 0, app: smooth_core::APP.into(), aumid: String::new(), title: "dispensa.pdf".into(), body: "Scaricato · 2,1 MB".into(), at: 0, face: None, link: Some("C:\\dispensa.pdf".into()), insists: false };
            st.reading = Some(note);
            What::Assist(Assist::Note)
        }
        "sound" => What::Quick(Quick::Sound),
        "sound-low" | "sound-full" | "sound-mute" => {
            let v = if name == "sound-low" { 0.0 } else { 1.0 };
            (st.sound.volume, st.sound.muted) = (v, name == "sound-mute");
            st.screens.iter_mut().for_each(|s| s.level = v);
            if name == "sound-full" {
                let one = st.sound.devices[1].clone();
                st.sound.devices.extend((0..3).map(|i| os::audio::Device { id: format!("{i}"), name: format!("HDMI {i}"), ..one.clone() }));
            }
            What::Quick(Quick::Sound)
        }
        "power" => What::Quick(Quick::Power),
        "weather" => What::Weather,
        "menu" => What::Menu(Menu::App("Notes".into())),
        "menu-start" => What::Menu(Menu::StartApp("Notes".into())),
        "menu-tools" => What::Menu(Menu::Tools),
        "menu-language" => What::Menu(Menu::Language),
        "menu-uninstall" => What::Menu(Menu::Uninstall("Notes".into())),
        "tip" => What::Tip("Visual Studio Code".into()),
        "welcome0" => What::Welcome(0),
        "welcome1" => What::Welcome(1),
        "welcome2" => What::Welcome(2),
        "welcome3" => {
            use crate::aggiunte::Arrivo;
            (st.vuole, st.aggiunte) = ([true, true], [Arrivo::Guasto(crate::views::trova::due("Manca il tuo permesso", "It needs your permission")), Arrivo::Scarica(0.4)]);
            What::Welcome(3)
        }
        _ => match name.split_once('-') {
            Some(("settings", p)) => What::Settings(page(p)?),
            Some(("widget", i)) => What::Widget(island(i)?),
            Some(("assist", a)) if a.starts_with("voce-") => {
                crate::voce::finta(st, &a[5..])?;
                What::Assist(Assist::Rest)
            }
            Some(("assist", a)) => {
                (st.reading, st.disk) = (st.notes.first().cloned(), Some((88 << 30, 476 << 30)));
                What::Assist(match a {
                    "rest" => Assist::Rest,
                    a if crate::compagno::finta(st, a).is_some() => if matches!(a, "puntini" | "pioggia") { Assist::Punto } else { Assist::Rest },
                    "timer" => {
                        st.timer = Some(Timer { total: 1500, ends: Instant::now() + Duration::from_secs(1112), paused: None, focus: false });
                        Assist::Timer
                    }
                    "volume" => Assist::Volume,
                    "next" => Assist::Next,
                    "note" => Assist::Note,
                    "screen" => Assist::Screen,
                    "day" | "week" => {
                        let day = st.today();
                        for (h, m) in [(8, 25), (9, 45), (10, 58), (11, 40), (12, 8), (13, 15), (14, 50), (15, 60), (16, 35), (17, 22), (18, 12)] {
                            st.screen.add_at(day, h, if h < 13 { "Notepad" } else { "Calculator" }, m * 60);
                        }
                        st.week_view = a == "week";
                        Assist::Screen
                    }
                    _ => return None,
                })
            }
            Some(("pill", mode)) => {
                if mode != "music" {
                    st.track = None;
                }
                let soon = Instant::now() + Duration::from_secs(60);
                match mode {
                    "toast" => st.toast = st.notes.first().map(|n| Toast { note: n.clone(), until: soon, to: To::Sender, failed: false }),
                    "code" => {}
                    "idle" => {}
                    "copied" => st.code = st.code.take().map(|c| Code { copied: true, ..c }),
                    "failed" => st.toast = st.notes.first().map(|n| Toast { note: n.clone(), until: soon, to: To::Sender, failed: true }),
                    "two" => {
                        st.timer = Some(Timer { total: 1500, ends: Instant::now() + Duration::from_secs(1112), paused: None, focus: false });
                        st.toast = st.notes.first().map(|n| Toast { note: n.clone(), until: soon, to: To::Sender, failed: false });
                    }
                    "volume" => st.volume_until = Some(soon),
                    "timer" => st.timer = Some(Timer { total: 1500, ends: Instant::now() + Duration::from_secs(1112), paused: None, focus: true }),
                    _ => {}
                }
                if mode != "next" {
                    (st.events, st.own) = (vec![], vec![]);
                }
                if !matches!(mode, "code" | "copied") {
                    st.code = None;
                }
                if mode == "next" {
                    st.events[0].start = st.now + 720;
                }
                if matches!(mode, "puntini" | "pioggia" | "scena") {
                    crate::compagno::finta(st, mode);
                    (st.comp.sole, st.comp.fino) = (mode == "scena", Some(soon));
                }
                What::Island(Island::Pill)
            }
            _ => return None,
        },
    }])
}

/// Somebody has been copying for a while; the pictures are the ones Windows comes with.
fn copy(st: &mut State) {
    let utc = os::util::now();
    let mut put = |k, ago, p| {
        st.stash.push(k, utc - ago, p);
    };
    let mut at = 86400 * 3;
    for (i, name) in [
        "Screen\\img105",
        "Wallpaper\\ThemeB\\img25",
        "Wallpaper\\ThemeC\\img30",
        "Screen\\img104",
        "Wallpaper\\ThemeD\\img33",
        "Wallpaper\\ThemeA\\img21",
        "Wallpaper\\Windows\\img19",
        "Screen\\img101",
    ]
    .into_iter()
    .enumerate()
    {
        let path = format!("C:\\Windows\\Web\\{name}.jpg");
        if let Ok(Pixels { w, h, .. }) = os::image::load(&path, 4096) {
            let bytes = std::fs::metadata(&path).map_or(0, |m| m.len());
            put(StashKind::Image(path), at, Some(Picture { w, h, bytes, shot: i % 2 == 1 }));
            at /= 3;
        }
    }
    put(StashKind::Text("#2f7cf6".into()), 400, None);
    put(
        StashKind::Text("The harbour office opens at eight. Bring the blue folder and both sets of keys, and ask for the tide table at the desk.\n\nThe boat leaves from the second pier.".into()),
        200,
        None,
    );
    put(StashKind::Files(vec![r"C:\Windows\notepad.exe".into(), r"C:\Windows\win.ini".into()]), 120, None);
    put(StashKind::Text("https://www.rust-lang.org/learn".into()), 50, None);
    if let Some(i) = st.stash.items.iter().find(|i| i.shot()) {
        st.shot = Some(Shot { id: i.id, until: Instant::now() + Duration::from_secs(60), away: false });
    }
}

/// The parts of views, each in a file of its own and without the glass, for putting them together elsewhere.
/// `layers.json` says where everything goes. A view can have a value: `pill-volume:0.4`, `search:timer 10`.
fn layers(gfx: &Rc<Gfx>, demo: impl Fn() -> State, mut icons: std::collections::HashMap<String, Option<Rc<Bitmap>>>, dir: &std::path::Path, names: &[&String], scale: f32) -> Result<()> {
    let _ = std::fs::create_dir_all(dir);
    let sh = &gfx.shared;
    let four = |r: Rect| serde_json::json!([r.x, r.y, r.w, r.h]);
    let hex = |c: Color| serde_json::json!([c.r, c.g, c.b, c.a]);
    let mut all = serde_json::Map::new();
    for (n, full) in names.iter().enumerate() {
        let (name, value) = full.split_once(':').unwrap_or((full, ""));
        let mut st = demo();
        let Some(list) = pick(&mut st, name) else {
            eprintln!("unknown view: {name}");
            continue;
        };
        let number = value.parse::<f32>().ok();
        match (name, number) {
            ("pill-volume", Some(v)) => st.sound.volume = v,
            ("pill-timer", Some(v)) => st.timer = Some(Timer { total: 600, ends: Instant::now(), paused: None, focus: false }).map(|t| Timer { ends: t.ends + Duration::from_secs_f32(v), ..t }),
            ("switcher", Some(v)) => {
                st.selected = v as usize;
                st.switch.truncate(6);
            }
            ("search", _) if !value.is_empty() => {
                st.drafts.insert(Field::Search, TextBox::new(value));
                (st.results, st.counts) = crate::search::look(&st, value);
                st.selected = 0;
            }
            _ => {}
        }
        let mut ctx = Ctx { apps: 10, monitor: 1, w: 1920.0, h: 1080.0 };
        let whole = list.is_empty();
        let parts: Vec<(What, Rect)> = if whole {
            layout::islands(&st, sh, &mut ctx, None).into_iter().map(|(i, r)| (What::Island(i), r)).collect()
        } else {
            let s = views::size(&st, sh, ctx, &list[0]);
            vec![(list[0].clone(), rect(0.0, 0.0, s.0, s.1))]
        };
        for (what, r) in parts {
            let key = match &what {
                What::Island(i) if whole => format!("{full}/{}", format!("{i:?}").to_lowercase()),
                _ => full.to_string(),
            };
            let file = |k: &str| format!("{n}{}{k}.png", if whole { key.rsplit('/').next().unwrap_or("") } else { "" });
            let mut out = Out::default();
            // Twice: the first time finds out which pictures are needed.
            for _ in 0..2 {
                st.icons.borrow_mut().extend(icons.clone());
                let (w, h) = ((r.w * scale).ceil() as u32, (r.h * scale).ceil() as u32);
                let bgra = gfx.offscreen(w, h, scale, |p| {
                    p.inner(rect(0.0, 0.0, r.w, r.h), |p| {
                        let mut ui = Ui::new(p, &st, ctx);
                        views::draw(&mut ui, &what);
                        out = ui.out;
                    });
                    if let Some((a, h)) = out.body {
                        p.clip(a);
                        p.inner(rect(a.x, a.y, a.w, h), |p| views::body(&mut Ui::new(p, &st, ctx), &what));
                        p.unclip();
                    }
                })?;
                os::image::save_png(&dir.join(file("")), &Pixels { w, h, bgra })?;
                for k in st.wanted.borrow_mut().drain() {
                    icons.entry(k.clone()).or_insert_with(|| crate::icons::load(&k, None).map(|p| Bitmap::new(p.w, p.h, p.bgra)));
                }
            }
            let mut sprites = vec![];
            for (i, s) in out.sprites.iter().enumerate() {
                let (w, h) = ((s.r.w * scale * 1.5).ceil() as u32, (s.r.h * scale * 1.5).ceil() as u32);
                let bgra = gfx.offscreen(w, h, scale * 1.5, |p| draw_sprite(p, &st.pal, &s.draw, p.area()))?;
                let name = file(&format!("-{i}"));
                os::image::save_png(&dir.join(&name), &Pixels { w, h, bgra })?;
                sprites.push(serde_json::json!({ "key": s.key, "at": four(s.r), "file": name }));
            }
            let view = serde_json::json!({
                "file": file(""), "at": four(r), "radius": views::radius(&what), "sprites": sprites,
                "ring": out.ring.map(|(r, q)| serde_json::json!([r.x, r.y, r.w, r.h, q])),
                "wave": out.wave.map(|(r, c)| serde_json::json!({ "at": four(r), "colour": hex(c) })),
                "caret": out.caret.map(four),
                "windows": out.thumbs.iter().map(|(h, r)| serde_json::json!({ "id": h, "at": four(*r) })).collect::<Vec<_>>(),
                "spots": out.spots.iter().map(|s| serde_json::json!({ "name": s.label, "at": four(s.r) })).collect::<Vec<_>>(),
            });
            all.insert(key, view);
        }
        let p = &st.pal;
        all.insert("palette".into(), serde_json::json!({ "accent": hex(p.accent), "text": hex(p.text), "dim": hex(p.dim), "rim": hex(p.rim), "top": hex(p.tint.0), "bottom": hex(p.tint.1) }));
    }
    let _ = std::fs::write(dir.join("layers.json"), serde_json::Value::Object(all).to_string());
    Ok(())
}

pub fn new_version(newer: bool) -> Update {
    let own = Version::own();
    let item = |t: &str| Note::Item(t.into());
    let notes = vec![
        Note::Head("New".into()),
        item("Swoon updates itself: the pill tells when there is a new version, one click brings it."),
        item("Windows can be moved to another screen by dragging their preview."),
        Note::Head("Better".into()),
        item("Alt+Tab lays windows out wider than tall."),
        item("Notifications show the picture of whoever wrote."),
    ];
    let version = if newer { Version(own.0, own.1 + 1, 0) } else { own };
    let release = Release { version, notes, url: String::new(), api: String::new(), size: 1, sum: String::new(), page: String::new() };
    Update { release: Some(release), stage: Stage::Rest, looked: Some(Date::new(2026, 5, 14).at(16 * 60)), refused: None, before: Some("1.2.0".into()) }
}

fn glass(p: &mut Painter, st: &State, r: Rect, radius: f32) {
    for i in (1..=14).rev() {
        let g = i as f32 * 1.6;
        p.fill(rect(r.x - g, r.y - g + 5.0, r.w + 2.0 * g, r.h + 2.0 * g), radius + g, Color::BLACK.alpha(if st.pal.dark { 0.018 } else { 0.007 }));
    }
    p.fill_gradient(r, radius, &[(0.0, st.pal.tint.0), (1.0, st.pal.tint.1)], false);
    p.stroke(r, radius, 1.0, st.pal.rim);
}

/// One view the way the compositor would show it.
pub fn view(p: &mut Painter, st: &State, ctx: Ctx, w: &What, r: Rect) -> Out {
    let mut out = Out::default();
    p.inner(r, |p| {
        // The sea lies under the page: it is asked for first, and painted before the rest.
        p.clip(Rect::default());
        let mut ui = Ui::new(p, st, ctx);
        views::draw(&mut ui, w);
        let sotto: Vec<_> = ui.out.sprites.into_iter().filter(|s| s.heads()).collect();
        p.unclip();
        for s in &sotto {
            p.inside(rect(0.0, 0.0, r.w, r.h), views::radius(w), || draw_sprite(p, &st.pal, &s.draw, s.r));
        }
        let mut ui = Ui::new(p, st, ctx);
        if matches!(w, What::Quick(q) if views::quick::fills(*q) && *q != Quick::Music) {
            let r = ui.p.area().inset(views::trova::PAD, views::trova::PAD);
            views::trova::card(&mut ui, r);
        }
        views::draw(&mut ui, w);
        if ui.out.hinge.is_some() {
            views::more(&mut ui, w);
        }
        out = ui.out;
        if let Some((r, word, stays)) = out.grip {
            crate::surface::grip(p, &st.pal, if stays { r } else { crate::surface::line(r) }, if stays { word } else { "" }, stays);
        }
        if let Some((r, q)) = out.ring {
            p.stroke(r, q, 2.0, st.pal.accent);
        }
        if let Some((r, h)) = out.body {
            p.clip(r);
            // With `fondo`, to look at the lower part of a long page.
            let y = if std::env::args().any(|a| a == "fondo") { (h - r.h).max(0.0) } else { 0.0 };
            p.inner(rect(r.x, r.y - y, r.w, h), |p| {
                let mut ui = Ui::new(p, st, ctx);
                views::body(&mut ui, w);
                let o = ui.out;
                if let Some((r, q)) = o.ring {
                    p.stroke(r, q, 2.0, st.pal.accent);
                }
                if let Some(c) = o.caret {
                    p.fill(c, 0.8, st.pal.accent);
                }
            });
            p.unclip();
        }
        for s in &out.sprites {
            if !s.heads() {
                draw_sprite(p, &st.pal, &s.draw, s.r);
            }
        }
        if let Some((r, c)) = out.wave {
            for i in 0..5 {
                let h = r.h * [0.45, 0.8, 1.0, 0.6, 0.3][i];
                p.fill(rect(r.x + i as f32 * 5.6, r.cy() - h / 2.0, 3.4, h), 1.7, c);
            }
        }
        if let Some((r, t, s)) = &out.marquee {
            p.text(t, *r, *s);
        }
        if let Some(r) = out.caret {
            p.fill(r, 0.8, st.pal.accent);
        }
        for (_, r) in &out.thumbs {
            p.fill_gradient(*r, 9.0, &[(0.0, rgb(0x2b3350)), (1.0, rgb(0x10131f))], false);
        }
        if let Some((r, h, y)) = out.grid {
            p.clip(r);
            p.inner(rect(r.x, r.y - y, r.w, h), |p| views::home::weeks(&mut Ui::new(p, st, ctx)));
            p.unclip();
        }
    });
    out
}
fn paint(gfx: &Rc<Gfx>, st: &State, list: &[What], scale: f32, screen: (f32, f32)) -> Result<(u32, u32, Vec<u8>)> {
    let sh = &gfx.shared;
    let mut ctx = Ctx { apps: 10, monitor: 1, w: screen.0, h: screen.1 };
    let (w, h) = match list.first() {
        None => (screen.0, 130.0),
        Some(x) => {
            let s = views::size(st, sh, ctx, x);
            (s.0 + 80.0, s.1 + 80.0)
        }
    };
    let (pw, ph) = ((w * scale) as u32, (h * scale) as u32);
    let px = gfx.offscreen(pw, ph, scale, |p| {
        match &st.wallpaper {
            Some(b) => p.image(b, p.area(), 0.0, 1.0),
            None => p.fill_gradient(p.area(), 0.0, &[(0.0, rgb(0x3a4a7a)), (1.0, rgb(0xb0688c))], true),
        }
        match list.first() {
            None => {
                let all = layout::islands(st, sh, &mut ctx, None);
                if st.joined {
                    glass(p, st, layout::plate(st, ctx).offset(0.0, h - ctx.h), layout::PLATE_CORNER);
                }
                for (i, r) in all {
                    let r = r.offset(0.0, h - ctx.h);
                    let what = What::Island(i);
                    if !st.joined && !(i == Island::Pill && st.pill() == Pill::Idle) {
                        glass(p, st, r, views::radius(&what));
                    }
                    if st.joined && i == Island::Apps {
                        p.fill(layout::thread(r), 0.0, st.pal.text.alpha(0.35));
                    }
                    view(p, st, ctx, &what, r);
                }
            }
            Some(x) => {
                let r = rect(40.0, 40.0, w - 80.0, h - 80.0);
                glass(p, st, r, views::radius(x));
                view(p, st, ctx, x, r);
            }
        }
    })?;
    Ok((pw, ph, px))
}

/// A made-up day, so that every view has something to show.
fn demo(dark: bool, wall: Option<&str>, accent: Option<Color>) -> State {
    let mut cfg = Config::default();
    cfg.general.name = "Ada".into();
    cfg.weather.town = Some(Town { name: "Kraków".into(), region: "Małopolskie, Polska".into(), lat: 50.0, lon: 20.0 });
    cfg.feeds.github = "ada".into();
    cfg.bar.hidden_apps = vec!["Hidden".into()];
    for (id, name, voice) in [("MSEdge", "Mail", Voice::Speak), ("Microsoft.WindowsNotepad_8wekyb3d8bbwe!App", "Calendar", Voice::Count), ("news", "News", Voice::Mute), ("shop", "Shop", Voice::Mute)] {
        cfg.alerts.apps.insert(id.into(), Sender { name: name.into(), voice });
    }
    let mut st = State::new(cfg, os::util::SystemLook { dark, transparency: true, animations: true, h24: true, language: "en", accent: None });
    let day = Date::new(2026, 5, 14);
    (st.now, st.day) = (day.at(16 * 60 + 29), day);
    st.user = "Ada Nowak".into();
    let picture = match wall {
        Some(f) => os::image::load(f, if accent.is_some() { 4096 } else { 480 }).ok(),
        None => None,
    };
    if let (None, Some(a)) = (&picture, accent) {
        st.accent = a;
        st.cfg.bar.order.retain(|i| *i != Island::Wallpaper);
    }
    if let Some(mut p) = picture {
        match accent {
            Some(a) => {
                st.accent = a;
                st.cfg.bar.order.retain(|i| *i != Island::Wallpaper);
            }
            None => {
                st.accent = smooth_core::color::accent(&p.rgba()).unwrap_or(st.accent);
                p.blur(9);
            }
        }
        st.wallpaper = Some(Bitmap::new(p.w, p.h, p.bgra));
    }
    st.pal = Palette::new(dark, st.accent, st.cfg.look.tint);
    let app = |id: &str, name: &str, t: &str| os::apps::App { id: id.into(), name: name.into(), target: t.into(), ..Default::default() };
    st.apps = vec![
        app("Microsoft.Windows.Explorer", "Explorer", ""),
        app("Microsoft.WindowsNotepad_8wekyb3d8bbwe!App", "Notepad", ""),
        app("Microsoft.WindowsCalculator_8wekyb3d8bbwe!App", "Calculator", ""),
        app("Microsoft.Paint_8wekyb3d8bbwe!App", "Paint", ""),
        app("Microsoft.WindowsTerminal_8wekyb3d8bbwe!App", "Terminal", ""),
        app("MSEdge", "Microsoft Edge", ""),
        app("Notes", "Notes", ""),
        app("windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel", "Settings", ""),
    ];
    let notes = &mut st.apps[6];
    (notes.target, notes.remove) = (r"C:\Program Files\Notes\notes.exe".into(), Remove::Entry(Entry { name: "Notes".into(), ..Default::default() }));
    let ids: Vec<String> = st.apps.iter().map(|a| a.id.clone()).collect();
    st.taskbar_pins = ids[..5].to_vec();
    st.tasks = ids
        .iter()
        .enumerate()
        .map(|(i, id)| Task { id: id.clone(), windows: if i % 2 == 0 { (0..1 + i as isize / 3).map(|k| (i * 10) as isize + k + 1).collect() } else { vec![] }, pinned: i < 5 })
        .collect();
    for t in &st.tasks {
        for w in &t.windows {
            st.owner.insert(*w, t.id.clone());
            let title = match w {
                1 => "Pictures",
                21 => "Calculator",
                41 => "cargo build",
                42 => "~/projects",
                61 => "Packing list",
                62 => "Recipes",
                _ => "Ideas for the garden",
            };
            st.wins.push(os::wins::Win { hwnd: *w, title: title.into(), aumid: t.id.clone(), exe: String::new(), pid: 1, minimized: w % 4 == 3, monitor: 1 });
        }
    }
    st.active = 21;
    st.attention.insert(61);
    st.switch = st.wins.iter().map(|w| w.hwnd).collect();
    st.selected = 1;
    let mut cover = vec![];
    for y in 0..96u32 {
        for x in 0..96u32 {
            let d = ((x as f32 - 60.0).hypot(y as f32 - 38.0) / 26.0).min(1.0);
            cover.extend_from_slice(&[(150.0 - 70.0 * d) as u8, (120.0 + 60.0 * (1.0 - d)) as u8, (240.0 - 60.0 * d - y as f32 * 0.6) as u8, 255]);
        }
    }
    let cover = Arc::new(Pixels { w: 96, h: 96, bgra: cover });
    let tint = smooth_core::color::accent(&cover.rgba());
    st.cover = Some((cover.clone(), Bitmap::new(96, 96, cover.bgra.clone()), tint));
    let mut soft = cover.shrink(32, 32);
    soft.blur(3);
    st.soft = Some(Bitmap::new(32, 32, soft.bgra));
    let song = |title: &str, artist: &str| Song { title: title.into(), artist: artist.into(), cover: None };
    st.heard = vec![song("Paper Boats", "Ola Nowak"), song("Slow Trains", "The Quiet Hours")];
    st.queue = vec![song("Lanterns", "Marta Lis"), song("North Pier", "The Quiet Hours")];
    st.spotify = crate::spotify::Linked { ready: true, linked: true };
    st.track = Some(os::media::Track {
        app: "MSEdge".into(),
        title: "Northern Lights".into(),
        artist: "The Quiet Hours".into(),
        cover: Some(cover),
        playing: true,
        position: 83.0,
        duration: 214.0,
        at: Instant::now(),
        can_next: true,
        can_prev: true,
        can_seek: true,
        sources: 2,
    });
    let dev = |id: &str, name: &str, h| os::audio::Device { id: id.into(), name: name.into(), headphones: h };
    let ses = |exe: &str, volume, muted| os::audio::Session { exe: exe.into(), volume, muted, playing: true };
    st.sound = os::audio::Sound {
        volume: 0.62,
        muted: false,
        device: "a".into(),
        devices: vec![dev("a", "Headphones", true), dev("b", "Desk speakers", false)],
        sessions: vec![ses(r"C:\Windows\explorer.exe", 0.8, false), ses(r"C:\Windows\notepad.exe", 0.4, true), ses("", 0.5, false)],
    };
    let wifi = |s: &str, signal, secure, known, connected| os::net::Wifi { ssid: s.into(), signal, secure, known, connected, profile: String::new() };
    let bt = |n: &str, connected, battery| {
        use smooth_core::bluetooth::DeviceKind::*;
        let kind = match n.chars().next() {
            Some('H' | 'C') => Headphones,
            Some('M') => Mouse,
            Some('K') => Keyboard,
            _ => Speaker,
        };
        os::net::Bluetooth { name: n.into(), connected, battery, kind, container: n.len() as u128, audio: matches!(kind, Headphones | Speaker) }
    };
    st.net = os::net::Net {
        online: true,
        name: "Lighthouse".into(),
        wireless: true,
        bars: 3,
        wifi: Some(true),
        scanning: false,
        bluetooth: Some(true),
        networks: vec![wifi("Lighthouse", 90, true, true, true), wifi("Harbour Guest", 70, false, false, false), wifi("Library", 40, true, false, false)],
        blocked: false,
        failed: Some("Harbour Guest".into()),
        asked: vec![],
        devices: vec![bt("Headphones", true, Some(80)), bt("Keyboard", false, None)],
    };
    st.wifi_ask = Some("Library".into());
    st.battery = Some(os::power::Battery { percent: 78, charging: false, plugged: false, saver: false, minutes: Some(312) });
    st.screens = vec![os::power::Screen { monitor: 1, level: 0.7 }];
    st.mode = Some(os::power::Mode::Balanced);
    st.plans = vec![os::power::Plan { id: 1, name: "Balanced".into(), active: true }, os::power::Plan { id: 2, name: "High performance".into(), active: false }];
    const GB: u64 = 1 << 30;
    let disk = |letter, label: &str, free, total, busy| os::stats::Disk { letter, label: label.into(), free: free * GB, total: total * GB, busy };
    st.stats = os::stats::Stats { cpu: 0.41, mem_used: 27 * GB, mem_total: 32 * GB, disks: vec![disk('C', "", 296, 953, 0.23), disk('D', "Games", 120, 1862, 0.04)], down: 1.4e6, up: 9.2e4 };
    st.cpu = (0..60).map(|i| 0.25 + 0.2 * (i as f32 * 0.35).sin().abs() + if i % 13 == 0 { 0.25 } else { 0.0 }).collect();
    st.traffic = (0..60).map(|i| (6e5 + 5e5 * (i as f32 * 0.3).sin(), 1e5 + 8e4 * (i as f32 * 0.5).cos())).collect();
    st.top = [("explorer", 0.12, 900), ("notepad", 0.06, 420), ("regedit", 0.02, 300), ("write", 0.01, 210), ("hh", 0.01, 120), ("splwow64", 0.0, 80)]
        .iter()
        .map(|p| os::stats::Process { exe: format!(r"C:\Windows\{}.exe", p.0), cpu: p.1, memory: p.2 << 20 })
        .collect();
    let utc = os::util::now();
    let note = |id, app: &str, aumid: &str, title: &str, body: &str, ago| os::notify::Note {
        id,
        app: app.into(),
        aumid: aumid.into(),
        title: title.into(),
        body: body.into(),
        at: utc - ago,
        face: None,
        link: None,
        insists: false,
    };
    st.notes = vec![
        note(1, "Mail", "MSEdge", "Olek Kowal", "Are we still on for tomorrow? I can bring the prints.", 240),
        note(2, "Calendar", "Microsoft.WindowsNotepad_8wekyb3d8bbwe!App", "Design review", "Starts in 15 minutes in the small room", 3000),
    ];
    st.code = Some(Code { digits: "482913".into(), from: "Messages".into(), copied: false, until: Instant::now() + Duration::from_secs(60) });
    for (t, k) in [
        (500, StashKind::Text("https://www.rust-lang.org/learn".into())),
        (90, StashKind::Files(vec![r"C:\Windows\notepad.exe".into(), "b".into()])),
        (40, StashKind::Text("Meet at the north entrance, 13:00".into())),
        (5, StashKind::Code { code: "482913".into(), from: "Messages".into() }),
    ] {
        st.stash.push(k, utc - t, None);
    }
    st.stash.items[1].pinned = true;
    st.todos = [("Send the invoice", false), ("Water the plants", false), ("Book train tickets", true)].iter().map(|t| Todo { text: t.0.into(), done: t.1, day }).collect();
    let ev = |t: &str, d: i64, from: i64, len: i64, color: u32| Event { title: t.into(), start: day.add(d).at(from), end: day.add(d).at(from + len), all_day: len % 1440 == 0, color, ..Default::default() };
    st.events = vec![
        ev("Riunione di progetto", 0, 1020, 60, 0x4050b5),
        ev("Cena in famiglia", 0, 1200, 120, 0x33b679),
        ev("Palestra", 1, 1080, 60, 0xf4711f),
        ev("Consegna relazione", 2, 0, 1440, 0x4050b5),
        ev("Vacanza in montagna", 5, 0, 4320, 0xf6bf26),
        ev("Dentista", 7, 570, 30, 0x33b679),
    ];
    st.linked = true;
    st.who.name = "Ada".into();
    st.macchina = "Windows 26200\nSchermo: 1920×1080 125%".into();
    st.negati = vec![0];
    st.calendars = [("Università", 0x3f51b5, false), ("Famiglia", 0x33b679, false), ("Festività", 0xf4511e, true)]
        .into_iter()
        .zip(1..)
        .map(|((n, color, others), id)| crate::personal::Calendario { name: n.into(), look: smooth_core::config::Aspetto { id, color, others } })
        .collect();
    st.who.renewal = Some(Date::new(day.y, 3, 9));
    st.photo = os::image::load(&crate::personal::photo().to_string_lossy(), 640).ok().map(|p| Bitmap::new(p.w, p.h, p.bgra));
    st.claude_there = true;
    st.claude = Some(crate::claude::Use { hours: Some((34, Some(st.now + 7200))), week: Some((58, Some(st.now + 3 * 86400))), read: utc - 120 });
    st.events_read = true;
    st.own = vec![OwnEvent { title: "Call the bank".into(), start: day.at(17 * 60 + 30) }];
    st.weather = Some(Weather {
        temp: 17.0,
        feels: 15.4,
        wind: 14.0,
        humidity: 62.0,
        sky: Sky::Partly,
        day: true,
        hours: (0..24).map(|i| (((16 + i) % 24) as u8, 17.0 - i as f32 * 0.4, if i % 5 == 3 { Sky::Rain } else { Sky::Partly }, i as f32 * 7.0 % 60.0)).collect(),
        days: (0..7).map(|i| (day.add(i), 6.0 + i as f32, 15.0 + (i % 3) as f32 * 2.0, [Sky::Partly, Sky::Rain, Sky::Clear][i as usize % 3])).collect(),
        week: (0..7).map(|d| (0..24).map(|h| (h as u8, 9.0 + d as f32 + 7.0 * ((h as f32 - 8.0) / 24.0 * std::f32::consts::TAU).sin(), Sky::Partly, ((d * 31 + h * 3) % 80) as f32)).collect()).collect(),
        uv: Some(4.6),
        air: Some(18.0),
        sun: vec![(478, 1001), (478, 1002)],
        place: "Torino".into(),
    });
    let win = |label: &str, used, left, length| Window { label: label.into(), used, resets_at: utc + left, length };
    let plan = |id: &str, name: &str, maker: &str, windows, ago| Plan { id: id.into(), name: name.into(), maker: maker.into(), windows, seen: utc - ago, spare: 0 };
    st.accounts = vec![
        plan("claude", "Claude", "Claude", vec![win("", 58.0, 7200, 18000), win("", 34.0, 4 * 86400, 7 * 86400)], 0),
        plan("codex", "Codex", "Codex", vec![win("", 81.0, 9000, 18000), win("", 61.0, 2 * 86400, 7 * 86400)], 4000),
    ];
    st.found = crate::jobs::Found { t3: Some(2), claude: true, ..Default::default() };
    st.github = (0..200).map(|i| (day.add(i - 199), [0, 2, 1, 3, 4, 0, 1][(i * i) as usize % 7], (i * i) as u32 % 7 * 2)).map(|(d, l, n)| (d, l, if l == 0 { 0 } else { n.max(1) })).collect();
    for d in 0..7 {
        for (i, a) in ids.iter().enumerate().take(5) {
            st.screen.add(day.add(-d), a, 900 * (5 - i as i64) + d * 700);
        }
    }
    st.recent = vec![("Relazione.docx".into(), r"C:\Users\Public\Documents\Relazione.docx".into(), day.add(-1).at(1290))];
    st.wallpapers = os::wallpaper::choices(12);
    st.towns = vec![];
    st
}

#[cfg(test)]
mod tests {
    use super::*;
    use smooth_compose::sea::{Mood, Sea};
    use windows::core::Interface;

    /// Pictures only show it at rest; this lets the compositor move it, round and wide.
    #[test]
    fn the_sea_can_do_everything_in_both_shapes() -> Result<()> {
        let _queue = unsafe {
            RoInitialize(RO_INIT_SINGLETHREADED)?;
            CreateDispatcherQueueController(DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA })?
        };
        let gfx = Gfx::new()?;
        for (w, h) in [(29.0, 29.0), (300.0, 104.0)] {
            let mut sea = Sea::new(&gfx, w, h, 1.5, Mood::Calm)?;
            // Once the wide one ran over the greeting below it.
            if w > h {
                let cut = sea.root.Children()?.into_iter().next().unwrap();
                assert!(cut.Clip()?.cast::<windows::UI::Composition::InsetClip>().is_ok());
                assert!((cut.Offset()?.Y + cut.Size()?.Y - h * 1.5).abs() < 0.01);
            }
            sea.sorge(h)?;
            for m in [Mood::Sole, Mood::Soon(20), Mood::Soon(9), Mood::Tempo(40), Mood::Volume(90), Mood::Volume(10), Mood::Vuoto, Mood::Calm] {
                sea.mood(m, true)?;
                sea.rise(true, true)?;
                sea.rise(false, true)?;
            }
        }
        Ok(())
    }
}
