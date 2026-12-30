//! Settings. Each page is a list of rows; every change applies at once.
use super::bar::{limit, utc};
use super::trova::due;
use super::welcome::mark;
use crate::state::*;
use crate::ui::*;
use crate::foto::{Fai, Lavoro};
use smooth_core::config::*;
use smooth_core::foto::{Taglio, ABOVE, CARD_H};
use smooth_core::i18n::{plural, tr};
use smooth_core::release::Version;
use smooth_core::usage::seats;
use smooth_core::{rect, Rect};
use std::rc::Rc;

pub const W: f32 = 880.0;
pub const H: f32 = 620.0;
/// The top, by which the window is dragged, and the part of it that belongs to the two buttons.
pub const CAPTION: f32 = 58.0;
pub const BUTTONS: f32 = 104.0;
const NAV: f32 = 216.0;
const ROW_PAD: f32 = 16.0;
const ROW_RADIUS: f32 = 14.0;

fn page(p: Page) -> (char, &'static str) {
    match p {
        Page::You => (g::PERSON, due("Nome e foto", "Name and photo")),
        Page::General => (g::SETTINGS, tr("General")),
        Page::Look => (g::BRUSH, tr("Appearance")),
        Page::Bar => (g::APPS, tr("Bar")),
        Page::Search => (g::SEARCH, tr("Start and search")),
        Page::Alerts => (g::BELL, tr("Notifications")),
        Page::Keys => (g::KEYBOARD, tr("Shortcuts")),
        Page::Ai => (g::BOLT, due("Assistente", "Assistant")),
        Page::Feeds => (g::GLOBE, tr("Weather, accounts")),
        Page::Privacy => (g::SHIELD, tr("Privacy")),
        Page::Help => (g::HELP, due("Aiuto", "Help")),
        Page::About => (g::INFO, tr("About")),
    }
}

pub fn draw(ui: &mut Ui, p: Page) {
    let c = ui.c;
    let mut a = ui.p.area();
    let mut nav = a.cut_left(NAV).inset(12.0, 14.0);
    let mut top = nav.cut_top(46.0);
    top.cut_left(8.0);
    mark(ui, top.cut_left(22.0).center(20.0, 20.0));
    top.cut_left(10.0);
    ui.text(smooth_core::APP, top, 15.0, 600, c.text);
    nav.cut_top(6.0);
    for x in Page::ALL {
        let r = nav.cut_top(40.0).inset(0.0, 1.5);
        let on = x == p;
        let (gl, name) = page(x);
        if on {
            ui.out.ring = Some((r, 12.0));
        }
        ui.spot(r, name, 12.0, Act::Open(What::Settings(x))).role = Role::Radio(on);
        let mut q = r.inset(11.0, 0.0);
        ui.p.icon(gl, q.cut_left(18.0), 15.0, if on { c.accent } else { c.dim });
        q.cut_left(11.0);
        ui.text(name, q, 13.0, if on { 600 } else { 400 }, c.text);
        if x == Page::About && ui.st.update.newer().is_some() {
            ui.p.circle(r.right() - 14.0, r.cy(), 3.5, c.accent);
        }
    }
    ui.p.fill(rect(a.x, a.y + 16.0, 1.0, a.h - 32.0), 0.0, c.line);
    let mut a = a.inset(26.0, 16.0);
    let mut head = a.cut_top(42.0);
    ui.icon_button(head.cut_right(34.0).center(32.0, 32.0), g::CLOSE, tr("Close"), Act::Close);
    ui.icon_button(head.cut_right(38.0).center(32.0, 32.0), g::MINIMIZE, due("Riduci a icona", "Minimise"), Act::Minimize);
    ui.text(page(p).1, head, 20.0, 600, c.text);
    a.cut_top(8.0);
    // Measure the page by laying it out without painting.
    let h = {
        let mut l = List { ui, a: rect(0.0, 0.0, a.w, 1e5), dry: true };
        rows(&mut l, p);
        1e5 - l.a.h
    };
    ui.out.body = Some((a, h + 12.0));
}

pub fn body(ui: &mut Ui, p: Page) {
    let a = ui.p.area();
    rows(&mut List { ui, a, dry: false }, p);
}

pub struct List<'u, 'a, 'p> {
    pub ui: &'u mut Ui<'a, 'p>,
    a: Rect,
    dry: bool,
}

type Pick<'x> = (&'x str, bool, Change);

impl List<'_, '_, '_> {
    pub fn section(&mut self, s: &str) {
        self.a.cut_top(8.0);
        let r = self.a.cut_top(28.0);
        if !self.dry {
            self.ui.text(s, r.inset(4.0, 0.0), 12.5, 600, self.ui.c.dim);
        }
    }
    /// Inline controls use the padded content area. A switch uses the entire card.
    pub fn row(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        self.card(title, sub, ctl).map(|r| r.inset(ROW_PAD, 0.0))
    }
    fn card(&mut self, title: &str, sub: &str, ctl: f32) -> Option<Rect> {
        let r = self.a.cut_top(if sub.is_empty() { 50.0 } else { 62.0 }).inset(0.0, 3.0);
        if self.dry {
            return None;
        }
        let c = self.ui.c;
        self.ui.p.fill(r, ROW_RADIUS, c.card);
        let q = r.inset(ROW_PAD, 0.0);
        let w = q.w - ctl - 14.0;
        if sub.is_empty() {
            self.ui.text(title, rect(q.x, q.y, w, q.h), 13.5, 400, c.text);
        } else {
            self.ui.text(title, rect(q.x, q.y + 9.0, w, 20.0), 13.5, 400, c.text);
            self.ui.text(sub, rect(q.x, q.y + 29.0, w, 18.0), 12.0, 400, c.faint);
        }
        Some(r)
    }
    fn toggle(&mut self, title: &str, sub: &str, on: bool, f: fn(&mut Config)) {
        self.switch(title, sub, on, Act::Set(Rc::new(f)));
    }
    fn switch(&mut self, title: &str, sub: &str, on: bool, act: Act) {
        if let Some(r) = self.card(title, sub, 44.0) {
            self.ui.toggle(r, ROW_PAD, ROW_RADIUS, on, title, act);
        }
    }
    fn pick(&mut self, title: &str, sub: &str, items: &[Pick]) {
        self.choose(title, sub, &items.iter().map(|(l, on, f)| (l.to_string(), *on, Act::Set(f.clone()))).collect::<Vec<_>>());
    }
    fn choose(&mut self, title: &str, sub: &str, items: &[(String, bool, Act)]) {
        let w = items.iter().map(|i| self.ui.p.measure(&i.0, 12.5, 600)).fold(0.0, f32::max) + 26.0;
        let w = (w * items.len() as f32).min((self.a.w - 2.0 * ROW_PAD) * 0.62);
        let Some(q) = self.row(title, sub, w) else { return };
        let r = rect(q.right() - w, q.cy() - 17.0, w, 34.0);
        let from = self.ui.out.spots.len();
        self.ui.segments(r, items);
        // Whoever cannot see the row hears which one it is.
        self.ui.out.spots[from..].iter_mut().for_each(|s| s.detail = title.into());
    }
    /// A choice among many, which opens as a menu under the pointer.
    fn select(&mut self, title: &str, sub: &str, label: &str, widest: f32, menu: Menu) {
        let w = (widest + 52.0).min((self.a.w - 2.0 * ROW_PAD) * 0.5);
        let Some(q) = self.row(title, sub, w) else { return };
        let r = rect(q.right() - w, q.cy() - 16.0, w, 32.0);
        self.ui.p.icon(g::DOWN, rect(r.right() - 30.0, r.y, 20.0, r.h), 12.0, self.ui.c.dim);
        self.ui.button(r.inset(0.0, 0.0), None, label, Kind::Normal, Act::Open(What::Menu(menu))).detail = title.into();
    }
    pub fn button(&mut self, title: &str, sub: &str, label: &str, act: Act) {
        let w = self.ui.p.measure(label, 13.0, 600) + 32.0;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.button(rect(q.right() - w, q.cy() - 16.0, w, 32.0), None, label, Kind::Normal, act).detail =
                [title, sub].iter().filter(|s| !s.is_empty()).map(|s| s.to_string()).collect::<Vec<_>>().join(", ");
        }
    }
    /// Several in a row, the first at the left.
    fn buttons(&mut self, title: &str, items: &[(&str, Act)]) {
        self.pair(title, "", items);
    }
    pub fn pair(&mut self, title: &str, sub: &str, items: &[(&str, Act)]) {
        let wide: Vec<f32> = items.iter().map(|i| self.ui.p.measure(i.0, 13.0, 600) + 32.0).collect();
        let w = wide.iter().sum::<f32>() + 8.0 * (items.len() - 1) as f32;
        let Some(q) = self.row(title, sub, w) else { return };
        let mut x = q.right() - w;
        for ((label, act), w) in items.iter().zip(wide) {
            self.ui.button(rect(x, q.cy() - 16.0, w, 32.0), None, label, Kind::Normal, act.clone()).detail = title.into();
            x += w + 8.0;
        }
    }
    fn field(&mut self, title: &str, sub: &str, f: Field, hint: &str) {
        let w = (self.a.w - 2.0 * ROW_PAD) * 0.36;
        if let Some(q) = self.row(title, sub, w) {
            self.ui.field(rect(q.right() - w, q.cy() - 17.0, w, 34.0), f, hint, None, 13.0);
            if let Some(s) = self.ui.out.spots.last_mut() {
                s.detail = title.into();
            }
        }
    }
    /// A field as wide as the page.
    pub fn wide(&mut self, f: Field, hint: &str) {
        let r = self.a.cut_top(56.0).inset(0.0, 6.0);
        if !self.dry {
            self.ui.field(r, f, hint, Some(g::SEARCH), 14.0);
        }
    }
    pub fn note(&mut self, s: &str) {
        let w = self.a.w - 8.0;
        let h = self.ui.p.shared().measure(s, 12.5, 400, Some(w)).1;
        let r = self.a.cut_top(h + 12.0);
        if !self.dry {
            self.ui.para(s, rect(r.x + 4.0, r.y + 4.0, w, h), 12.5, self.ui.c.dim);
        }
    }
}

macro_rules! picks {
    ($cur:expr, $a:ident . $b:ident; $($label:expr => $val:expr),+ $(,)?) => {
        &[$(($label, $cur == $val, Rc::new(|c: &mut Config| c.$a.$b = $val) as Change)),+]
    };
}

/// In a word, and in a few.
pub fn voice(v: Voice) -> (&'static str, &'static str) {
    match v {
        Voice::Speak => (due("Parla", "Speaks"), due("Parla nel companion", "Speaks in the pill")),
        Voice::Count => (due("Numerino", "Number"), due("Solo il numerino", "Only a number")),
        Voice::Mute => (due("Muta", "Mute"), due("Muta", "Mute")),
    }
}
pub fn island_name(i: Island) -> &'static str {
    match i {
        Island::Status => tr("Quick settings"),
        Island::Clock => super::trova::due("Orologio", "Clock"),
        Island::Tray => tr("Tray icons"),
        Island::Pill => tr("Pill"),
        Island::Apps => tr("Apps"),
        Island::Memory => tr("Memory"),
        Island::Cpu => tr("Processor"),
        Island::Disk => tr("Disks"),
        Island::Network => tr("Network"),
        Island::Ai => tr("AI limits"),
        Island::Github => "GitHub",
        Island::ScreenTime => tr("Screen time"),
        Island::Wallpaper => tr("Wallpaper"),
        Island::ShowDesktop => tr("Show desktop"),
    }
}

fn rows(l: &mut List, p: Page) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    match p {
        Page::You => you(l),
        Page::General => {
            l.section(tr("Basics"));
            let all = smooth_core::i18n::locales();
            let label = smooth_core::i18n::find(&cfg.general.language).map_or(tr("Auto"), |l| l.name());
            let widest = all.iter().map(|l| l.name()).chain([tr("Auto")]).map(|n| l.ui.p.measure(n, 13.0, 600)).fold(0.0, f32::max);
            l.select(tr("Language"), "", label, widest, Menu::Language);
            l.pick(tr("Size"), "", picks!(cfg.general.size, general.size; tr("Small") => Size::Small, tr("Normal") => Size::Normal, tr("Large") => Size::Large, tr("Larger") => Size::Larger));
            l.pick(tr("Clock"), "", picks!(cfg.general.clock, general.clock; tr("Automatic") => Clock::Auto, tr("24 h") => Clock::H24, tr("12 h") => Clock::H12));
            l.toggle(tr("Week starts on Monday"), "", cfg.general.week_starts_monday, |c| c.general.week_starts_monday ^= true);
            l.section("Windows");
            l.switch(tr("Start with Windows"), "", st.autostart, Act::Autostart(!st.autostart));
            l.toggle(tr("Replace the taskbar"), tr("The Windows taskbar hides while this runs"), cfg.general.replace_taskbar, |c| c.general.replace_taskbar ^= true);
            l.toggle(tr("Step aside for games"), tr("Hides the bar in full-screen games. Win and Alt+Tab follow your shortcut settings"), cfg.games.step_aside, |c| c.games.step_aside ^= true);
        }
        Page::Look => {
            l.section(tr("Glass"));
            l.pick(tr("Theme"), "", picks!(cfg.look.theme, look.theme; tr("Dark") => Theme::Dark, tr("Light") => Theme::Light, tr("Like Windows") => Theme::Auto));
            l.pick(
                tr("Background"),
                tr("Live blurs what is behind; wallpaper costs less"),
                picks!(cfg.look.glass, look.glass; tr("Live") => Glass::Live, tr("Wallpaper") => Glass::Wallpaper, tr("Solid") => Glass::Solid),
            );
            if let Some(q) = l.row(tr("Tint"), tr("How strongly the glass is coloured"), 230.0) {
                let r = rect(q.right() - 220.0, q.cy() - 15.0, 220.0, 30.0);
                l.ui.slider(r, (cfg.look.tint - 0.3) / 0.65, None, tr("Tint"), Slide::Tint);
            }
            accent(l);
            l.field(tr("Typeface"), tr("Name of an installed font; empty for the system one"), Field::Font, "Segoe UI");
            l.section(tr("Motion"));
            l.pick(tr("Character"), "", picks!(cfg.look.style, look.style; tr("Springy") => MotionStyle::Springy, tr("Calm") => MotionStyle::Calm));
            l.pick(tr("Speed"), "", picks!(cfg.look.speed, look.speed; tr("Relaxed") => MotionSpeed::Relaxed, tr("Normal") => MotionSpeed::Normal, tr("Snappy") => MotionSpeed::Snappy));
            l.toggle(tr("Colour from the album cover"), due("Nell'anteprima di una finestra ridotta a icona che ha la musica", "In the preview of a minimised window with music"), cfg.look.album_colour, |c| c.look.album_colour ^= true);
            if !st.look.animations {
                l.note(tr("Animation effects are switched off in Windows, so everything appears at once here too."));
            }
        }
        Page::Bar => {
            l.section(tr("Position"));
            l.pick(tr("Place on the screen"), "", picks!(cfg.bar.edge, bar.edge; tr("Bottom") => Edge::Bottom, tr("Top") => Edge::Top));
            l.toggle(tr("On every screen"), "", cfg.bar.all_screens, |c| c.bar.all_screens ^= true);
            if cfg.bar.all_screens {
                l.pick(
                    tr("Open apps"),
                    tr("On the bar of each screen"),
                    picks!(cfg.bar.apps_on, bar.apps_on; tr("All") => AppsOn::Everywhere, tr("All on main") => AppsOn::MainAndOwn, tr("Only its own") => AppsOn::Own),
                );
            }
            l.toggle(tr("Floating panels"), tr("Open panels without moving the icons on the bar"), cfg.bar.floating_panels, |c| c.bar.floating_panels ^= true);
            l.pick(
                tr("Hide by itself"),
                tr("Touch the screen edge to bring it back"),
                picks!(cfg.bar.hide, bar.hide; tr("Never") => Hide::Never, tr("When in the way") => Hide::Covered, tr("Always") => Hide::Always),
            );
            match cfg.bar.hide {
                Hide::Never => l.toggle(tr("Keep space for the bar"), tr("Maximised windows end above it"), cfg.bar.reserve_space, |c| c.bar.reserve_space ^= true),
                Hide::Covered => l.note(tr("The bar leaves while a window reaches it. The pill still comes out for notifications, codes and the volume.")),
                Hide::Always => l.note(tr("The pill still comes out for notifications, codes and the volume.")),
            }
            l.section(tr("Islands"));
            l.note(tr("Drag islands along the bar to arrange them."));
            l.button(tr("Tray icons"), "", tr("Choose"), Act::Open(What::Quick(Quick::Tray)));
            for i in Island::ALL.iter().copied().filter(|i| !i.fixed() && *i != Island::Tray) {
                let on = cfg.bar.order.contains(&i);
                l.switch(island_name(i), "", on, Act::Set(Rc::new(move |c| if on { c.bar.order.retain(|x| *x != i) } else { c.bar.order.push(i) })));
            }
            if cfg.bar.order.contains(&Island::Disk) {
                l.pick(tr("On the disk island"), "", picks!(cfg.bar.disk, bar.disk; tr("Free space") => DiskShows::Free, tr("Activity") => DiskShows::Activity));
            }
            l.section(tr("Apps"));
            l.toggle(tr("Middle-click to close an app"), tr("Closes all its windows instead of opening a new one"), cfg.bar.middle_click_closes, |c| c.bar.middle_click_closes ^= true);
            if let Some(q) = l.row(tr("App icon size"), "", 250.0) {
                let size = cfg.bar.icon_size;
                let slider = rect(q.right() - 198.0, q.cy() - 14.0, 132.0, 28.0);
                let range = Bar::ICON_SIZE_MAX - Bar::ICON_SIZE_MIN;
                l.ui.slider(slider, (size - Bar::ICON_SIZE_MIN) / range, None, tr("App icon size"), Slide::IconSize);
                let color = l.ui.c.text;
                l.ui.right(&format!("{} px", size as u32), rect(q.right() - 58.0, q.y, 58.0, q.h), 12.5, 400, color);
            }
            l.toggle(tr("Magnify icons"), "", cfg.bar.magnify, |c| c.bar.magnify ^= true);
            l.toggle(tr("Show names while pointing"), due("Per le app chiuse; quelle aperte mostrano le finestre", "For closed apps; open ones show their windows"), cfg.bar.labels, |c| c.bar.labels ^= true);
            l.toggle(due("Comandi della musica nelle anteprime", "Music controls in previews"), due("Passando sull'icona di un'app che suona", "When pointing at the icon of an app that plays"), cfg.home.media, |c| c.home.media ^= true);
            for id in &cfg.bar.hidden_apps {
                let k = id.clone();
                l.button(&st.app_name(id), tr("Hidden from the bar"), tr("Show again"), Act::Set(Rc::new(move |c| c.bar.hidden_apps.retain(|x| *x != k))));
            }
        }
        Page::Search => {
            l.section("Start");
            l.button(due("Le due card in basso", "The two cards at the bottom"), due("Si apre Start e scegli lì cosa mettere", "Start opens and you choose there"), due("Personalizza", "Customise"), Act::Vetrina(Some(0)));
            l.section(tr("Search"));
            l.pick(
                tr("Search the web with"),
                "",
                picks!(cfg.search.engine, search.engine; "Google" => Engine::Google, "DuckDuckGo" => Engine::DuckDuckGo, "Bing" => Engine::Bing, "Brave" => Engine::Brave),
            );
            l.toggle(tr("Find files"), due("Con Everything; se è spento, con l'indice di Windows", "With Everything; when it is off, with the index of Windows"), cfg.search.files, |c| c.search.files ^= true);
            l.pick(
                due("Durata di «Focus»", "Length of “Focus”"),
                due("Scrivi «focus» in Start: un timer senza notifiche", "Type “focus” in Start: a timer without notifications"),
                picks!(cfg.home.focus_minutes, home.focus_minutes; "15" => 15, "25" => 25, "45" => 45, "60" => 60, "90" => 90),
            );
            l.section(tr("Good to know"));
            l.note(tr("Type a sum to calculate it, “timer 10” to start a timer, “yt”, “gh”, “wiki” or “maps” and a few words to search there."));
        }
        Page::Alerts => {
            l.section(due("Chi può parlarti", "Who may speak to you"));
            l.note(due(
                "Parla: nel companion e con il numerino. Numerino: solo un numero sull'icona nella barra. Muta: solo nell'elenco. Codici, chiamate e sveglie passano sempre.",
                "Speaks: in the pill and with a number. Number: only a number on its icon in the bar. Mute: only in the list. Codes, calls and alarms always come through.",
            ));
            l.pick(due("Un'app nuova", "A new app"), due("Finché non scegli tu", "Until you choose"), picks!(cfg.alerts.others, alerts.others; voice(Voice::Speak).0 => Voice::Speak, voice(Voice::Count).0 => Voice::Count, voice(Voice::Mute).0 => Voice::Mute));
            let mut apps: Vec<_> = cfg.alerts.apps.iter().map(|(id, s)| (id, if s.name.is_empty() { st.app_name(id) } else { s.name.clone() }, s.voice)).collect();
            // Those that were chosen come first.
            apps.sort_by_key(|(_, name, v)| (*v == Voice::Mute, name.to_lowercase()));
            for (id, name, now) in apps {
                let n = st.notes.iter().filter(|n| n.aumid == *id).count();
                let sub = if n > 0 { format!("{n} {}", due("nell'elenco", "in the list")) } else { String::new() };
                l.choose(&name, &sub, &Voice::ALL.iter().rev().map(|v| (voice(*v).0.to_string(), *v == now, Act::Voice(id.clone(), *v))).collect::<Vec<_>>());
            }
            l.button(due("Notifiche di Windows", "Windows notifications"), "", tr("Open settings"), Act::Url("ms-settings:notifications".into()));
            l.section(due("Come arrivano", "How they arrive"));
            l.toggle(tr("Do not disturb"), tr("New ones wait quietly in the home panel"), cfg.alerts.do_not_disturb, |c| c.alerts.do_not_disturb ^= true);
            l.toggle(due("Mostra nel pannello destro", "Show in the right panel"), due("La campanella con l'elenco, e Win+N", "The bell with the list, and Win+N"), cfg.home.notifications, |c| c.home.notifications ^= true);
            l.toggle(tr("Show in the pill"), "", cfg.alerts.in_pill, |c| c.alerts.in_pill ^= true);
            l.pick(tr("For how long"), "", picks!(cfg.alerts.seconds, alerts.seconds; tr("4 s") => 4, tr("6 s") => 6, tr("10 s") => 10, tr("20 s") => 20));
            l.toggle(tr("Offer login codes"), tr("A code from a message is one click from the clipboard"), cfg.alerts.codes, |c| c.alerts.codes ^= true);
            l.toggle(due("Eventi in arrivo", "Events about to begin"), due("Da 15 minuti prima", "From 15 minutes before"), cfg.alerts.events, |c| c.alerts.events ^= true);
            l.toggle(tr("Screenshots"), tr("They wait in the pill for a moment, to be dragged where you need them"), cfg.alerts.shots, |c| c.alerts.shots ^= true);
            l.toggle(due("File scaricati", "Downloads"), due("A scaricamento finito li ritrovi con Win + V", "When complete they are there with Win + V"), cfg.alerts.downloads, |c| c.alerts.downloads ^= true);
            l.section("T3 Code");
            l.pick(
                tr("Agents"),
                if st.found.t3.is_some() { due("L'icona si accende se uno ti aspetta", "Its icon lights up when one waits for you") } else { tr("T3 Code is not on this computer") },
                picks!(cfg.alerts.agents, alerts.agents; tr("Off") => Agents::Off, tr("When needed") => Agents::Needed),
            );
            if st.notes_denied {
                l.button(tr("Windows is not sharing notifications"), tr("Allow access in Windows settings"), tr("Open settings"), Act::Url("ms-settings:privacy-notifications".into()));
            }
        }
        Page::Keys => {
            l.section(tr("Taken over from Windows"));
            let keys = format!("{}, Win+C ({})", tr("Start, Win+1–9, Win+A, Win+N, Win+B, Win+S"), due("l'assistente", "the assistant"));
            l.toggle(tr("Windows key"), &keys, cfg.general.win_key, |c| c.general.win_key ^= true);
            l.toggle("Alt+Tab", tr("Live window switcher; type to filter, Del closes"), cfg.general.alt_tab, |c| c.general.alt_tab ^= true);
            l.toggle(tr("Volume keys"), tr("The pill shows the volume instead of the Windows bubble"), cfg.general.media_keys, |c| c.general.media_keys ^= true);
            l.toggle(
                "Win+V",
                if cfg.feeds.clipboard { tr("What you copied, with pictures and a search") } else { tr("Needs “Remember what I copy”, under Privacy") },
                cfg.general.clips_key,
                |c| c.general.clips_key ^= true,
            );
            l.section(tr("All shortcuts"));
            for (k, t) in [
                ("Win", tr("Start and search")),
                ("Win + 1…9", tr("Open or switch to an app on the bar")),
                ("Win + Shift + 1…9", tr("New window of that app")),
                ("Win + C", due("Assistente", "Assistant")),
                ("Win + A", tr("Quick settings")),
                ("Win + N", tr("Notifications")),
                ("Win + B", tr("Apps in the background")),
                ("Win + V", tr("What you copied")),
                ("Win + Ctrl + V", tr("Sound")),
                ("Alt + Tab", tr("Switch windows")),
                ("Ctrl + ↵", tr("Open a result as administrator")),
                ("Esc", tr("Close")),
            ] {
                if let Some(q) = l.row(t, "", 190.0) {
                    let w = l.ui.p.measure(k, 12.5, 600) + 20.0;
                    let r = rect(q.right() - w, q.cy() - 13.0, w, 26.0);
                    l.ui.p.fill(r, 8.0, l.ui.c.track);
                    l.ui.center(k, r, 12.5, 600, l.ui.c.dim);
                }
            }
            l.note(tr("While a window that runs as administrator is in front, Windows keeps these keys to itself."));
        }
        Page::Ai => {
            let ora = Chi::scelto(cfg.ai.ask, st.claude_there);
            // One of them answers: a button to choose it, not a switch, which would look as if several could be on.
            let uno = |l: &mut List, chi: Chi, sub: &str| {
                if ora == chi {
                    if let Some(q) = l.row(chi.nome(), sub, 90.0) {
                        l.ui.right(due("In uso", "In use"), q, 13.0, 600, l.ui.c.accent);
                    }
                } else {
                    l.button(chi.nome(), sub, tr("Choose"), Act::Set(Rc::new(move |c| c.ai.ask = Some(chi))));
                }
            };
            l.section(due("Risponde dentro il companion", "Answers inside the companion"));
            if st.claude_there {
                uno(l, Chi::ClaudeCode, due("Serve un abbonamento a Claude", "Needs a Claude subscription"));
            } else {
                l.button("Claude Code", due("Non è su questo PC. Serve un abbonamento a Claude", "Not on this PC. Needs a Claude subscription"), due("Cos'è", "What it is"), Act::Url("https://claude.com/claude-code".into()));
            }
            l.section(due("Si apre nel browser", "Opens in the browser"));
            uno(l, Chi::DuckAi, due("Gratis, senza account. La domanda arriva già scritta", "Free, no account. The question arrives written"));
            uno(l, Chi::ChatGpt, due("La domanda arriva già scritta", "The question arrives written"));
            for chi in [Chi::Gemini, Chi::Copilot, Chi::Claude] {
                uno(l, chi, due("La domanda la incolli tu", "You paste the question"));
            }
            l.section(tr("Where the numbers come from"));
            match st.found.t3 {
                Some(n) => {
                    let sub = format!("{} {}", tr("Found:"), plural(n as u64, "account with limits", "accounts with limits"));
                    l.toggle("T3 Code", &sub, cfg.ai.t3, |c| c.ai.t3 ^= true)
                }
                None => {
                    l.row("T3 Code", tr("Not on this PC. It knows the limits of all accounts you use in it"), 0.0);
                }
            }
            let (now, sub) = match (cfg.ai.claude, st.claude_ready, st.found.claude) {
                (true, true, _) => (Claude::Code, tr("Connected: limits update while you use it")),
                (true, _, true) => (Claude::App, tr("Also tells when they start over")),
                (false, _, true) => (Claude::Off, tr("Nothing is read")),
                _ => (Claude::Off, tr("Reads your limits from Claude Code, never your account")),
            };
            let mut ways = vec![(tr("Off"), Claude::Off), (tr("App"), Claude::App), ("Claude Code", Claude::Code)];
            ways.retain(|w| w.1 != Claude::App || st.found.claude);
            l.choose("Claude", sub, &ways.into_iter().map(|(n, c)| (n.to_string(), now == c, Act::Claude(c))).collect::<Vec<_>>());
            l.toggle("Codex", tr("Reads what it writes down on this PC"), cfg.ai.codex, |c| c.ai.codex ^= true);
            for (i, s) in cfg.ai.sources.iter().enumerate() {
                let name = if s.starts_with("https://") { short_url(s) } else { smooth_platform::util::file_stem(s) };
                let sub = match st.found.own.get(i) {
                    Some(0) => tr("No limits in there").to_string(),
                    Some(n) => plural(*n as u64, "account with limits", "accounts with limits"),
                    None => String::new(),
                };
                let gone = s.clone();
                l.button(&name, &sub, tr("Remove"), Act::Set(Rc::new(move |c| c.ai.sources.retain(|x| *x != gone))));
            }
            l.field(tr("Something else"), tr("A JSON file or an https:// address"), Field::Limits, "C:\\…\\limits.json");
            l.button(tr("Example of such a file"), tr("Any program or script can write one"), tr("Copy"), Act::Copy(EXAMPLE.into()));
            if !st.accounts.is_empty() {
                l.section(tr("Accounts"));
                for (p, seat) in st.accounts.iter().zip(seats(&cfg.ai, &st.accounts)) {
                    let used = p.main(cfg.ai.number, utc(st)).map_or(String::new(), |w| limit(&cfg.ai, w.used));
                    let sub = if p.maker == p.name { used } else { format!("{}, {used}", p.maker) };
                    let to = |s: Seat| -> Change {
                        let id = p.id.clone();
                        Rc::new(move |c: &mut Config| {
                            c.ai.accounts.insert(id.clone(), s);
                        })
                    };
                    l.pick(&p.name, &sub, &[(tr("On the bar"), Seat::Bar), (tr("In the panel"), Seat::Panel), (tr("Hidden"), Seat::Hidden)].map(|(n, s)| (n, seat == s, to(s))));
                }
            }
            l.section(tr("On the bar"));
            l.pick(
                tr("How much to show"),
                tr("A click always shows everything"),
                picks!(cfg.ai.detail, ai.detail; tr("Only rings") => Detail::Rings, tr("Numbers") => Detail::Numbers, tr("Names too") => Detail::Names),
            );
            l.pick(tr("Numbers and rings show"), "", picks!(cfg.ai.count, ai.count; tr("What is left") => Count::Left, tr("What is used") => Count::Used));
            l.pick(tr("Which limit"), "", picks!(cfg.ai.number, ai.number; tr("The most used") => Number::Fullest, tr("Session") => Number::Session, tr("Week") => Number::Week));
            let on = cfg.bar.order.contains(&Island::Ai);
            l.switch(tr("Show this island"), "", on, Act::Set(Rc::new(move |c| if on { c.bar.order.retain(|x| *x != Island::Ai) } else { c.bar.order.push(Island::Ai) })));
            l.section(tr("Notifications"));
            l.toggle(tr("Tell me about my limits"), tr("When one is nearly used up, and when it is back"), cfg.ai.warn, |c| c.ai.warn ^= true);
        }
        Page::Feeds => {
            l.section(tr("Weather"));
            match &cfg.weather.town {
                Some(t) => l.button(&t.name, &t.region, tr("Remove"), Act::Set(Rc::new(|c| c.weather.town = None))),
                None => {
                    l.field(tr("Town"), due("Se non ne scegli una vale la posizione di Windows", "Without one the location of Windows is used"), Field::Town, tr("Search for a town"));
                    for t in st.towns.iter().take(6) {
                        l.button(&t.name, &t.region, tr("Choose"), Act::Town(t.clone()));
                    }
                }
            }
            l.pick(tr("Units"), "", picks!(cfg.weather.units, weather.units; "°C" => Units::Celsius, "°F" => Units::Fahrenheit));
            l.section(tr("Calendars"));
            calendari(l);
            l.field(tr("Add a calendar"), tr("Private .ics address from Google, Outlook or Apple"), Field::Calendar, "https://…");
            l.button(due("Dove trovo l'indirizzo?", "Where is that address?"), due("Google lo chiama «indirizzo segreto in formato iCal»", "Google calls it the “secret address in iCal format”"), due("Mostra", "Show"), Act::Url("https://support.google.com/calendar/answer/37648".into()));
            l.section(tr("Accounts"));
            l.field("GitHub", tr("Shows public contributions of this user"), Field::Github, tr("User name"));
            l.field(due("Rinnovo di Claude", "Claude renews"), due("Il giorno del mese. Compare nella card di Start", "The day of the month. Shown on the card of Start"), Field::Rinnovo, due("Per esempio 9", "For example 9"));
        }
        Page::Privacy => {
            l.section(tr("What stays here"));
            l.note(tr("There is no account and no tracking. Notes, clipboard and screen time live in one folder on this PC and are never sent anywhere."));
            l.note(tr("Login codes are forgotten when Swoon closes, unless you pin one. Notifications are only read while the home panel, the pill or login codes need them."));
            l.toggle(tr("Remember what I copy"), tr("Passwords from password managers are always skipped"), cfg.feeds.clipboard, |c| c.feeds.clipboard ^= true);
            l.section(tr("What goes online"));
            l.note(due(
                "Il meteo viene da Open-Meteo; se non scegli una città, la posizione arrotondata va a BigDataCloud per saperne il nome. Solo se li colleghi: calendari, Spotify, contributi GitHub, indirizzi dei limiti AI. Quello che chiedi al companion e il PC non sa va a Claude Code, se c'è, e lui può cercare sul web; con la domanda vanno quelle di prima e le sue risposte, finché la pagina è aperta. Un testo copiato parte solo se gli chiedi di quello che hai copiato. Aprendo Start, Claude Code, se c'è, chiede quanto ne hai usato. Una volta al giorno chiede a GitHub se c'è una versione nuova, senza mandare niente di tuo: si spegne in Info. Everything e la voce si scaricano solo se li vuoi. Le ricerche si aprono nel browser.",
                "Weather comes from Open-Meteo; unless you choose a town, your rounded location goes to BigDataCloud to learn its name. Only if you connect them: calendars, Spotify, GitHub contributions, addresses of AI limits. What you ask the companion and this PC does not know goes to Claude Code, if it is there, and it may search the web; along with a question go the ones before it and its answers, while the page is open. A copied text leaves only if you ask about what you copied. When Start opens, Claude Code, if it is there, asks how much of it is used. Once a day it asks GitHub for a new version and sends nothing of yours: turn that off under About. Everything and the voice are fetched only if you want them. Web searches open in your browser.",
            ));
            l.button(tr("Your data"), "", tr("Open folder"), Act::Url(smooth_platform::util::data_dir().to_string_lossy().into_owned()));
        }
        Page::Help => super::aiuto::draw(l),
        Page::About => {
            l.section(smooth_core::APP);
            let u = &st.update;
            let title = format!("{} {}", tr("Version"), Version::own());
            match (&u.stage, u.newer()) {
                (Stage::Fetching(_) | Stage::Ready, _) => drop(l.row(&title, tr("Fetching the new version"), 0.0)),
                (_, Some(r)) => l.button(&title, &tr("Swoon {} is here").replace("{}", &r.version.to_string()), tr("See what is new"), Act::Open(What::Update)),
                (Stage::Looking, _) => drop(l.row(&title, tr("Looking for a new version…"), 0.0)),
                (Stage::Failed(e), _) => l.button(&title, e, due("Cerca ora", "Look now"), Act::LookForUpdate),
                _ => {
                    let when = u.looked.map(|t| st.today().days() - smooth_core::date::Date::of(t).days());
                    let sub = match when {
                        Some(0) => due("È l'ultima. Cercata oggi", "The newest. Looked today").to_string(),
                        Some(1) => due("È l'ultima. Cercata ieri", "The newest. Looked yesterday").to_string(),
                        Some(n) => due("Cercata {} giorni fa", "Looked {} days ago").replace("{}", &n.to_string()),
                        None => due("Non ho ancora cercato", "Not looked yet").to_string(),
                    };
                    l.button(&title, &sub, due("Cerca ora", "Look now"), Act::LookForUpdate)
                }
            }
            let now = cfg.general.updates;
            l.pick(due("Aggiornamenti", "Updates"), due("Chiede a GitHub una volta al giorno", "Asks GitHub once a day"), picks!(now, general.updates;
                due("Da soli", "By themselves") => Updates::Auto,
                due("Avvisami", "Tell me") => Updates::Tell,
                due("Mai", "Never") => Updates::Never
            ));
            if let Some(v) = u.before.as_ref().filter(|_| !u.busy()) {
                l.button(due("Torna alla versione di prima", "Go back to the version before"), &due("Era la {}. Le tue cose restano", "It was {}. Your things stay").replace("{}", v), due("Torna", "Go back"), Act::GoBack);
            }
            l.button(due("Novità di ogni versione", "What is new in each version"), "", due("Leggi", "Read"), Act::Url(RELEASES.into()));
            l.note(tr("Free software under the GPL 3.0 licence. An independent project, not connected with Microsoft."));
            l.button(tr("Quit"), tr("The Windows taskbar comes back at once"), tr("Quit"), Act::Quit);
        }
    }
}

/// How high the row of a calendar is.
pub const CALENDARIO: f32 = 50.0;
/// Each calendar with its colour and whose it is. Dragged up and down, the first counts most.
fn calendari(l: &mut List) {
    let st = l.ui.st;
    let v = &st.calendars;
    if v.is_empty() {
        return;
    }
    let a = l.a.cut_top(v.len() as f32 * CALENDARIO);
    // One alone has no order to change.
    let grip = if v.len() > 1 { 20.0 } else { 0.0 };
    if v.len() > 1 {
        l.note(due("I tuoi impegni stanno in cima, quelli di altri sotto. Per cambiare l'ordine prendi una riga dai puntini e trascinala.", "Your events stand first, those of others below. To change the order take a row by its dots and drag it."));
    }
    if l.dry {
        return;
    }
    let c = l.ui.c;
    // The one in the hand is painted over the others.
    let hand = |id: u64| st.preso.filter(|p| p.0 == id);
    let mut order: Vec<usize> = (0..v.len()).collect();
    order.sort_by_key(|i| hand(v[*i].look.id).is_some());
    for i in order {
        let (x, id) = (&v[i], v[i].look.id);
        let off = hand(id).map_or_else(|| st.unfold.value(&format!("cal+{id}")) - st.unfold.value(&format!("cal-{id}")), |p| p.1);
        let r = rect(a.x, a.y + (i as f32 + off) * CALENDARIO, a.w, CALENDARIO).inset(0.0, 3.0);
        l.ui.p.fill(r, ROW_RADIUS, if hand(id).is_some() { c.raised } else { c.card });
        let name = if x.name.is_empty() { cfg_name(st, id) } else { x.name.clone() };
        let q = r.inset(ROW_PAD, 0.0);
        l.ui.text(&name, rect(q.x + 34.0 + grip, q.y, q.w - 34.0 - grip - 230.0, q.h), 13.5, 400, c.text);
        l.ui.spot(r, &format!("{name}, {}", due("trascina per cambiare ordine", "drag to change the order")), ROW_RADIUS, Act::Prendi(id));
        if grip > 0.0 {
            let color = if hand(id).is_some() { c.accent } else { c.dim };
            for n in 0..6 {
                l.ui.p.circle(q.x + 1.0 + (n % 2) as f32 * 6.0, r.cy() + ((n / 2) as f32 - 1.0) * 6.0, 1.5, color);
            }
        }
        let dot = rect(q.x - 6.0 + grip, r.cy() - 16.0, 32.0, 32.0);
        l.ui.p.circle(dot.cx(), dot.cy(), 9.0, smooth_core::color::rgb(x.look.color));
        l.ui.spot(dot, &format!("{}: {name}", due("Cambia colore", "Change the colour")), 16.0, Act::Tinta(id)).tip = Some(due("Cambia colore", "Change the colour").into());
        l.ui.icon_button(rect(q.right() - 30.0, r.cy() - 15.0, 30.0, 30.0), g::DELETE, tr("Remove"), Act::ViaCalendario(id));
        let from = l.ui.out.spots.len();
        l.ui.segments(rect(q.right() - 214.0, r.cy() - 16.0, 176.0, 32.0), &[(due("Miei", "Mine").into(), !x.look.others, Act::DiAltri(id, false)), (due("Di altri", "Others'").into(), x.look.others, Act::DiAltri(id, true))]);
        l.ui.out.spots[from..].iter_mut().for_each(|s| s.detail = name.clone());
    }
}
/// A calendar that has not said its name.
fn cfg_name(st: &State, id: u64) -> String {
    st.cfg.feeds.calendars.iter().find(|u| crate::personal::number(u) == id).map_or_else(|| due("Calendario", "Calendar").into(), |u| short_url(u))
}

/// The card of Start as it is, and what can be done to the photo on it.
fn you(l: &mut List) {
    let st = l.ui.st;
    l.section(due("Come appare in Start", "How it looks in Start"));
    // A person reaches out above the card.
    l.a.cut_top(ABOVE);
    let r = l.a.cut_top(CARD_H);
    let there = st.photo.is_some();
    let choose = Act::Photo(Fai::File(Lavoro::Scegli));
    if !l.dry {
        super::start::cover(l.ui, r);
        let hold = crate::foto::hold(r);
        if there {
            let s = l.ui.spot(hold, due("La foto: frecce per spostarla, più e meno per la grandezza", "The photo: arrows move it, plus and minus change its size"), 18.0, Act::Photo(Fai::Inquadra));
            s.glow = None;
        } else {
            l.ui.spot(hold, due("Scegli una foto", "Choose a photo"), 18.0, choose.clone());
        }
    }
    l.a.cut_top(4.0);
    if !there {
        l.button(due("La tua foto", "Your photo"), due("Sceglila, o trascinala qui da una cartella", "Choose it, or drag it here from a folder"), due("Scegli una foto", "Choose a photo"), choose);
    } else {
        l.note(due("Trascina la foto per spostarla. Con la rotellina la ingrandisci, lì dov'è il mouse.", "Drag the photo to move it. The wheel brings it closer, there where the pointer is."));
        l.a.cut_top(4.0);
        let f = st.cfg.photo;
        if let Some(q) = l.row(due("Grandezza", "Size"), "", 290.0) {
            let color = l.ui.c.text;
            l.ui.slider(rect(q.right() - 280.0, q.cy() - 14.0, 214.0, 28.0), f.level(), None, due("Grandezza", "Size"), Slide::Photo);
            l.ui.right(&format!("{}%", (f.zoom * 100.0).round()), rect(q.right() - 58.0, q.y, 58.0, q.h), 12.5, 400, color);
        }
        let cut = |n: &str, t| (n.to_string(), f.taglio == t, Act::Photo(Fai::Taglia(t)));
        l.choose(
            due("Taglio", "Cut"),
            due("Sagoma: per foto senza sfondo", "Cut-out: without a background"),
            &[cut(due("Tondo", "Round"), Taglio::Tondo), cut(due("Riquadro", "Square"), Taglio::Riquadro), cut(due("Sagoma", "Cut-out"), Taglio::Sagoma)],
        );
        l.buttons(due("Raddrizza", "Straighten"), &[
            (due("Gira", "Turn"), Act::Photo(Fai::File(Lavoro::Gira(6)))),
            (due("Specchia", "Mirror"), Act::Photo(Fai::File(Lavoro::Gira(2)))),
            (due("Rimetti al centro", "Centre again"), Act::Photo(Fai::Centra)),
        ]);
        l.buttons(due("La tua foto", "Your photo"), &[(due("Cambia", "Change"), choose), (tr("Remove"), Act::Photo(Fai::File(Lavoro::Togli)))]);
        if f.taglio == Taglio::Sagoma {
            l.note(due("Per togliere lo sfondo: apri la foto in Paint, «Rimuovi sfondo», e salvala in PNG.", "To remove the background: open the photo in Paint, “Remove background”, and save it as PNG."));
        }
    }
    l.field(tr("What to call you"), "", Field::Name, st.name());
}

const RELEASES: &str = "https://github.com/FedeTaiola/swoon/releases";
/// Limits from anywhere, in the format of `usage::own`.
const EXAMPLE: &str = r#"{"name": "Budget", "windows": [{"label": "Tokens", "used": 40, "of": 200, "resets_at": "2027-02-01", "minutes": 43200}]}"#;

fn accent(l: &mut List) {
    let st = l.ui.st;
    let cur = st.cfg.look.accent.clone();
    let Some(q) = l.row(tr("Accent"), super::trova::due("S è la tavolozza di Swoon", "S is Swoon's own palette"), 321.0) else { return };
    let c = l.ui.c;
    let choices = ["", "windows", "#7aa2f7", "#a78bfa", "#f472b6", "#fb7185", "#fb923c", "#facc15", "#4ade80", "#2dd4bf"];
    let mut x = q.right();
    for hex in choices.iter().rev() {
        let r = rect(x - 28.0, q.cy() - 13.0, 26.0, 26.0);
        x -= 31.0;
        let letter = match *hex {
            "" => "S",
            "windows" => "W",
            _ => "",
        };
        let own = st.look.accent.filter(|_| *hex == "windows").map(|c| smooth_core::color::readable(smooth_core::color::rgb(c)));
        let col = own.or(smooth_core::color::Color::parse(hex)).unwrap_or(smooth_core::tavolozza::AZZURRO);
        l.ui.p.circle(r.cx(), r.cy(), 10.0, col);
        if !letter.is_empty() {
            l.ui.center(letter, r, 11.0, 600, smooth_core::color::rgb(0x101014));
        }
        if *hex == cur {
            l.ui.p.ring(r.cx(), r.cy(), 12.6, 1.8, 1.0, c.text, c.text);
        }
        let v = hex.to_string();
        let name = match *hex {
            "" => "Swoon",
            "windows" => tr("As in Windows"),
            _ => hex,
        };
        l.ui.spot(r, name, 13.0, Act::Set(Rc::new(move |c| c.look.accent = v.clone()))).role = Role::Radio(*hex == cur);
    }
}

fn short_url(u: &str) -> String {
    let host = u.split("//").nth(1).unwrap_or(u).split('/').next().unwrap_or(u);
    format!("{host}/…")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn sources(dir: &Path, out: &mut Vec<String>) {
        for f in std::fs::read_dir(dir).unwrap().flatten().map(|f| f.path()) {
            let name = f.file_name().unwrap().to_string_lossy().into_owned();
            // These only show or change settings, or make examples.
            if f.is_dir() {
                sources(&f, out);
            } else if name.ends_with(".rs") && !["settings.rs", "welcome.rs", "render.rs", "config.rs"].contains(&name.as_str()) {
                let s = std::fs::read_to_string(&f).unwrap().replace('\r', "");
                out.push(s.replace("pub mod tests", "mod tests").split("#[cfg(test)]\nmod tests").next().unwrap().to_string());
            }
        }
    }
    /// Whether this source looks at `section.field`, and does not only write to it.
    fn reads(src: &str, section: &str, field: &str) -> bool {
        let word = |c: char| c.is_alphanumeric() || c == '_';
        let mut owners: Vec<String> = ["cfg", "c"].iter().map(|o| format!("{o}.{section}")).collect();
        // Short names, as in `let g = &self.st.cfg.general;`.
        let end = format!("cfg.{section};");
        owners.extend(src.lines().filter(|l| l.ends_with(&end)).filter_map(|l| Some(l.trim().strip_prefix("let ")?.split(" = &").next()?.to_string())));
        if section == "ai" && (src.contains("&Ai") || src.contains("config::Ai")) {
            owners.extend(["cfg".into(), "ai".into()]);
        }
        // The photo works out by itself where it goes.
        if section == "photo" && src.contains("impl Foto") {
            owners.push("self".into());
        }
        const WRITES: [&str; 7] = ["^=", ".push(", ".retain(", ".insert(", ".entry(", ".remove(", ".clear("];
        owners.iter().map(|o| format!("{o}.{field}")).any(|what| {
            src.match_indices(&what).any(|(i, _)| {
                let after = &src[i + what.len()..];
                let then = after.trim_start();
                let writes = WRITES.iter().any(|w| then.starts_with(w)) || then.starts_with('=') && !then.starts_with("==") && !then.starts_with("=>");
                !src[..i].ends_with(word) && !after.starts_with(word) && !writes
            })
        })
    }
    /// Reads the sources: a switch that nothing obeys must not come back.
    #[test]
    fn every_setting_is_obeyed_somewhere() {
        let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut all = vec![];
        sources(&src, &mut all);
        sources(&src.join("../../core/src"), &mut all);
        let cfg = serde_json::to_value(Config::default()).unwrap();
        let fields: Vec<_> = cfg.as_object().unwrap().iter().flat_map(|(s, v)| v.as_object().unwrap().keys().map(move |f| (s, f))).collect();
        assert!(fields.len() > 50);
        let idle: Vec<_> = fields.iter().filter(|(s, f)| !all.iter().any(|t| reads(t, s, f))).map(|(s, f)| format!("{s}.{f}")).collect();
        assert!(idle.is_empty(), "nothing obeys {idle:?}");
    }
    #[test]
    fn a_setting_only_written_is_not_obeyed() {
        assert!(!reads("self.set(|c| c.home.timer = true); c.home.timer ^= true; st.home.timer_on", "home", "timer"));
        assert!(reads("if st.cfg.home.timer {", "home", "timer") && reads("if cfg.home.timer == x", "home", "timer"));
        assert!(reads("let g = &st.cfg.home;\nif g.timer {", "home", "timer"));
    }
}
