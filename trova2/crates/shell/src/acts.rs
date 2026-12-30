//! Doing what was asked for.
use crate::app::{App, Tick};
use crate::jobs;
use crate::overlay::{floats, grows_from, Slot};
use crate::state::*;
use crate::surface::{Poke, STEP};
use crate::views::topic;
use crate::views::trova::due;
use smooth_core::config::{Chi, Scheda};
use smooth_core::edit::TextBox;
use smooth_core::i18n::tr;
use smooth_core::removal::Remove;
use smooth_core::stash::StashKind;
use smooth_core::store::{OwnEvent, Todo};
use smooth_core::{quickadd, rect, Rect};
use smooth_platform::{apps, audio, clipboard, media, net, notify, power, taskbar, tray, util, wallpaper, wins};
use std::time::{Duration, Instant};
use windows::Win32::Foundation::RECT;

/// Where an action was started.
#[derive(Clone, Copy)]
pub struct At {
    pub monitor: isize,
    pub slot: Slot,
    pub from: Rect,
    pub x: f32,
    pub y: f32,
}

impl App {
    pub fn show_desktop(&mut self) {
        self.close(false);
        if !taskbar::toggle_desktop() {
            self.fail(tr("Show desktop"), tr("That did not work"));
        }
    }
    pub fn act(&mut self, a: Act, at: At) {
        self.comp_momento(&a, at.slot);
        // A menu is gone once something was chosen from it.
        if at.slot == Slot::Menu {
            self.close_menu();
        }
        match a {
            Act::None | Act::Slide(_) => {}
            Act::Photo(f) => self.photo_do(f),
            Act::Open(What::Menu(m)) => {
                // A menu of the bar has nothing to do with the panel that is open next to it.
                if matches!(at.slot, Slot::Bar(i) if self.panel().is_some_and(|p| grows_from(&self.st, p) != Some(i))) {
                    self.close(false);
                }
                self.open_menu(What::Menu(m), at.monitor, at.x, at.y)
            }
            // It must not take the keyboard from whatever the screenshot is for.
            Act::Open(What::Shot) => self.open_soft(What::Shot, at.monitor, at.from),
            Act::Open(w) => {
                let from = matches!(w, What::Windows(_)).then_some(at.from);
                self.open(w, Some(at.monitor), from)
            }
            Act::Toggle(w) => {
                if self.is_open(&w, at.monitor) && !self.soft {
                    self.close(true)
                } else {
                    let from = (floats(&self.st, &w) || matches!(w, What::Widget(smooth_core::config::Island::Apps))).then_some(at.from);
                    self.open(w, Some(at.monitor), from)
                }
            }
            Act::Close if self.shown.window.as_ref().is_some_and(|p| p.monitor == at.monitor) => self.shut(at.monitor),
            Act::Close => self.close(true),
            Act::Minimize => wins::minimize(at.monitor),

            Act::App(id) => self.app(&id, at.monitor),
            Act::Windows(id) => self.open(What::Windows(id), Some(at.monitor), Some(at.from)),
            Act::Launch(id) => self.launch(id, false),
            Act::Admin(id) => self.launch(id, true),
            Act::NewWindow(id) => self.launch(id, false),
            Act::Pin(id) => {
                let mut v = self.st.pins().to_vec();
                if !v.contains(&id) {
                    v.push(id);
                }
                self.set(|c| c.bar.pins = Some(v));
            }
            Act::Unpin(id) => {
                let mut v = self.st.pins().to_vec();
                v.retain(|p| *p != id);
                self.set(|c| c.bar.pins = Some(v));
            }
            Act::StartPin(id, on) => {
                let mut v = crate::views::start::pinned(&self.st);
                v.retain(|p| *p != id);
                if on {
                    if v.len() >= crate::views::start::MINE {
                        let due = crate::views::trova::due;
                        self.say(due("Aggiunta a Le tue app", "Added to Your apps"), due("È in Tutte le app: a sinistra è pieno", "It is in All apps: the left is full"));
                    }
                    v.push(id);
                }
                self.set(|c| c.bar.start_pins = Some(v));
            }
            Act::StartPlace(id, to) => {
                let mut v = crate::views::start::pinned(&self.st);
                if let Some(from) = v.iter().position(|p| *p == id) {
                    smooth_core::layout::move_item(&mut v, from, to);
                    self.set(|c| c.bar.start_pins = Some(v));
                }
            }
            Act::Uninstall(id) => {
                self.expect();
                self.close(false);
                if let Some(a) = self.st.app(&id).cloned() {
                    if matches!(a.remove, Remove::Package(_)) {
                        self.say(&tr("Uninstalling {}").replace("{}", &a.name), "");
                    }
                    jobs::uninstall(&self.link, a);
                }
            }
            Act::HideApp(id) => self.set(|c| c.bar.hidden_apps.push(id)),
            Act::ChooseIcon(id) => {
                self.close(false);
                jobs::choose_icon(&self.link, id);
            }
            Act::ResetIcon(id) => self.set(|c| {
                c.bar.icons.remove(&id);
            }),
            Act::CloseApp(id) => {
                for h in self.windows_of(&id, at.monitor) {
                    wins::close(h);
                }
            }
            Act::EndTask(id) => {
                let mut pids: Vec<u32> = self.st.wins.iter().filter(|w| self.st.owner.get(&w.hwnd) == Some(&id)).map(|w| w.pid).collect();
                pids.sort_unstable();
                pids.dedup();
                let failed = pids.into_iter().filter(|p| !wins::end_task(*p)).count();
                if failed > 0 {
                    self.fail(tr("Windows did not allow it"), &self.st.app_name(&id));
                }
            }
            Act::EndProcess(pid) => {
                if !wins::end_task(pid) {
                    self.fail(tr("Windows did not allow it"), "");
                }
            }
            Act::Window(h) => {
                self.close(false);
                wins::activate(h);
            }
            Act::ShowDesktop => self.show_desktop(),
            Act::CloseWindow(h) => {
                wins::close(h);
                self.st.wins.retain(|x| x.hwnd != h);
                self.st.switch.retain(|x| *x != h);
                self.switch_all.retain(|x| *x != h);
                self.st.selected = self.st.selected.min(self.st.switch.len().saturating_sub(1));
                self.dirty |= topic::ALL;
                self.after(Tick::Windows, 200);
            }

            Act::Media(c) => {
                if c == media::Cmd::Toggle {
                    // Do not wait for the player to answer.
                    if let Some(t) = &mut self.st.track {
                        (t.position, t.at, t.playing) = (t.now(), Instant::now(), !t.playing);
                        self.dirty |= topic::MEDIA;
                    }
                }
                let _ = self.to.media.send(c);
            }
            Act::Timer(s) => self.timer(s, false),
            Act::Focus => self.timer(self.st.cfg.home.focus_minutes * 60, true),
            Act::TimerPause => {
                if let Some(t) = &mut self.st.timer {
                    match t.paused.take() {
                        Some(left) => t.ends = Instant::now() + left,
                        None => t.paused = Some(t.left()),
                    }
                }
                self.cancel(Tick::Second);
                self.dirty |= topic::TIMER;
            }
            Act::TimerMore(s) => {
                if let Some(t) = &mut self.st.timer {
                    let more = Duration::from_secs(s as u64);
                    (t.total, t.ends, t.paused) = (t.total + s, t.ends + more, t.paused.map(|p| p + more));
                }
                self.cancel(Tick::Second);
                self.dirty |= topic::TIMER;
            }
            Act::TimerStop => {
                self.st.timer = None;
                self.cancel(Tick::Second);
                self.dirty |= topic::TIMER;
            }

            Act::Tab(t) => {
                self.set_field(None);
                self.st.tab = t;
                self.dirty |= topic::VIEW;
            }
            Act::Event(key) => {
                self.set_field(None);
                self.st.unfold.one(&key, self.motion.panel(), Instant::now());
                self.later(Tick::Frame, 0);
            }
            Act::Phrase => {
                self.st.unfold.one(crate::views::home::PHRASE, self.motion.panel(), Instant::now());
                let open = self.st.unfold.open(crate::views::home::PHRASE);
                self.set_field(open.then_some(Field::Agenda));
                self.later(Tick::Frame, 0);
            }
            Act::SkyDay(i) => {
                self.st.sky_day = i;
                self.dirty |= topic::VIEW;
            }
            Act::Hour(h) => {
                self.st.hour = Some(h);
                self.dirty |= topic::VIEW;
            }
            Act::WeekView(on) => {
                (self.st.week_view, self.st.saved) = (on, None);
                self.dirty |= topic::VIEW;
            }
            Act::SaveWeek => self.save_week(),
            Act::Paste(id) => self.paste(id),
            Act::StashCopy(id) => self.copy_item(id),
            Act::Sort(s) => self.sort_clips(s),
            Act::Edit(p) => self.draw_on(p),
            Act::StashPin(id) => {
                if let Some(i) = self.st.stash.items.iter_mut().find(|i| i.id == id) {
                    i.pinned ^= true;
                }
                self.forget_pictures(vec![]);
            }
            Act::StashDelete(id) => {
                let gone = self.st.stash.remove(id);
                self.forget_pictures(gone);
            }
            Act::StashClear => {
                let gone = self.st.stash.clear();
                self.forget_pictures(gone);
            }
            Act::TodoDone(i) => {
                if let Some(t) = self.st.todos.get_mut(i) {
                    t.done ^= true;
                }
                self.todos_changed();
            }
            Act::TodoDelete(i) => {
                if i < self.st.todos.len() {
                    self.st.todos.remove(i);
                }
                self.todos_changed();
            }
            Act::NoteOpen(id) => {
                let note = self.st.notes.iter().find(|n| n.id == id).or(self.st.reading.as_ref().filter(|n| n.id == id)).or(self.st.toast.as_ref().map(|t| &t.note)).cloned();
                self.dismiss(id);
                match note {
                    Some(notify::Note { link: Some(l), .. }) => self.act(Act::Url(l), at),
                    Some(n) if !n.aumid.is_empty() => self.show(&self.st.sender(&n)),
                    _ => {}
                }
                self.done_reading();
            }
            Act::NoteDismiss(id) => {
                self.dismiss(id);
                self.done_reading();
            }
            Act::Voice(app, v) => self.set(|c| c.alerts.apps.entry(app).or_default().voice = v),
            // Pressed again it means: no, keep them.
            Act::NotesClear => {
                if self.st.clearing.take().is_some() {
                    self.cancel(Tick::Clear);
                } else {
                    let t = Duration::from_secs(5);
                    self.st.clearing = Some(Instant::now() + t);
                    self.after(Tick::Clear, t.as_millis() as u64);
                }
                self.dirty |= topic::NOTES;
            }
            Act::Comp(c) => self.comp(c, at),
            Act::NotNow(id) => {
                self.non_ora(id);
                if matches!(self.panel(), Some(What::Assist(_))) {
                    self.close(true);
                }
            }
            Act::CopyCode => {
                if let Some(c) = self.st.code.clone() {
                    if self.copy(&c.digits) {
                        self.st.code = Some(Code { copied: true, until: Instant::now() + Duration::from_millis(1800), ..c });
                        self.dirty |= topic::PILL;
                    }
                }
            }

            Act::Day(d) => {
                self.st.day = d;
                self.weeks_to_day();
            }
            Act::Pick(d) => {
                self.st.picked = (self.st.picked != Some(d)).then_some(d);
                self.st.tab = Tab::Day;
                self.dirty |= topic::VIEW;
            }
            Act::Today => {
                (self.st.day, self.st.picked) = (self.st.today(), None);
                self.weeks_to_day();
            }
            Act::Unfold(app) => {
                if !self.st.unfolded.remove(&app) {
                    self.st.unfolded.insert(app);
                }
                self.dirty |= topic::VIEW;
            }
            Act::Collect => {
                self.collecting = Some(Instant::now() + Duration::from_secs(600));
                self.act(Act::Url("https://calendar.google.com/calendar/r/settings".into()), at);
            }
            Act::Pacchetto(w) => {
                self.st.vuole = w;
                self.dirty |= topic::VIEW;
            }
            Act::Tinta(id) => self.calendario(id, |v, i| {
                use crate::personal::COLORS;
                let l = &mut v[i].look;
                l.color = COLORS[COLORS.iter().position(|c| *c == l.color).map_or(0, |n| (n + 1) % COLORS.len())];
            }),
            Act::DiAltri(id, si) => self.calendario(id, |v, i| v[i].look.others = si),
            // By the keyboard; the pointer drags it.
            Act::Prendi(id) => self.calendario(id, |v, i| v.swap(i, i.saturating_sub(1))),
            Act::ViaCalendario(id) => {
                self.set(|c| c.feeds.calendars.retain(|u| crate::personal::number(u) != id));
                crate::personal::drop_link(id);
                // The copy of what it said goes too.
                let _ = std::fs::remove_file(util::data_dir().join("calendars").join(format!("{id:016x}.ics")));
                self.calendario(id, |v, i| drop(v.remove(i)));
                self.later(Tick::Calendars, 0);
            }
            Act::ViaVoce => {
                let _ = smooth_platform::detta::togli();
                crate::aggiunte::guarda(&mut self.st);
                self.dirty |= topic::VIEW;
            }
            Act::Copia => self.copia_salva(),
            Act::Riprendi => self.copia_riprendi(),
            Act::DaCapo => self.da_capo(),
            Act::ComEra => self.com_era(),
            Act::Spiega => {
                self.st.spiega ^= true;
                self.dirty |= topic::VIEW;
            }
            Act::BastaCosi => {
                self.st.spiega = false;
                self.set(|c| c.search.partly = true);
                self.dirty |= topic::VIEW;
            }
            Act::Comincia => {
                let v: Vec<_> = crate::aggiunte::TUTTE.into_iter().filter(|x| self.st.vuole[*x as usize]).collect();
                self.aggiungi(&v);
                // Marked here: «Apri Start» replaces this panel without closing it.
                self.set(|c| c.general.welcomed = true);
                self.open(What::Welcome(crate::views::welcome::FINE), Some(at.monitor), None);
            }
            Act::Aggiungi(x) => self.aggiungi(&[x]),
            Act::Vetrina(x) => {
                if self.panel() != Some(&What::Start) {
                    self.act(Act::Open(What::Start), at);
                }
                (self.st.vetrina, self.st.all_apps) = (x, false);
                self.set_field(if x.is_none() { Some(Field::Search) } else { None });
                self.dirty |= topic::VIEW;
            }
            Act::Scheda(x) => {
                let Some(n) = self.st.vetrina else { return };
                let v = smooth_core::config::Start::put(crate::views::schede::scelte(&self.st), n as usize, x);
                self.set(|c| c.start.cards = Some(v));
            }
            Act::Sito(n) => self.set(|c| {
                if n < c.start.sites.len() {
                    c.start.sites.remove(n);
                }
            }),
            Act::Chiedi(chi, q) => {
                let (url, incolla) = chi.pagina(&q);
                if incolla && !q.is_empty() && self.copy(&q) {
                    self.say(due("Domanda copiata", "Question copied"), due("Incollala nella pagina con Ctrl+V", "Paste it in the page with Ctrl+V"));
                }
                self.act(Act::Url(url), at);
            }
            Act::Kind(k) => {
                (self.st.finder.kind, self.st.finder.moved) = (k, false);
                self.search_again();
            }
            Act::When(n) => {
                self.st.finder.when = n;
                self.search_again();
            }
            Act::Order(n) => {
                self.st.finder.order = n;
                self.search_again();
            }
            Act::System => {
                self.st.finder.system ^= true;
                self.search_again();
            }
            Act::AllApps => {
                self.st.all_apps ^= true;
                self.st.drafts.insert(Field::Search, TextBox::default());
                self.dirty |= topic::VIEW | topic::EDIT;
            }
            Act::Goto(p) => {
                let to = self.st.dialog;
                self.close(false);
                util::thread("dialog", move || {
                    if !smooth_platform::dialog::go(to, &p) {
                        util::open(&p);
                    }
                });
            }
            Act::Terminal(dir) => {
                self.expect();
                self.close(false);
                util::thread("open", move || {
                    use std::os::windows::process::CommandExt;
                    const NEW_CONSOLE: u32 = 0x10;
                    let _ = std::process::Command::new("powershell.exe").arg("-NoExit").current_dir(dir).creation_flags(NEW_CONSOLE).spawn();
                });
            }
            Act::Disconnected => {
                if crate::personal::forget_links() {
                    self.st.linked = !self.st.cfg.feeds.calendars.is_empty();
                    self.st.events.clear();
                    self.st.tab = Tab::Day;
                    self.later(Tick::Calendars, 0);
                }
                self.dirty |= topic::AGENDA | topic::VIEW;
            }
            Act::EventDelete(i) => {
                if i < self.st.own.len() {
                    self.st.own.remove(i);
                }
                self.events_changed();
            }
            Act::Field(f) => self.set_field(Some(f)),
            Act::Submit(f) => self.submit(f),
            Act::Result(i) => {
                if let Some(h) = self.st.results.get(i).cloned() {
                    self.remember_hit(&h);
                    self.act(h.act, at);
                }
            }

            Act::Session(s) => {
                self.close(false);
                self.save();
                match s {
                    Session::Lock => util::session::lock(),
                    Session::Sleep => util::session::sleep(),
                    Session::SignOut => util::session::sign_out(),
                    Session::Restart => util::session::restart(),
                    Session::ShutDown => util::session::shut_down(),
                }
            }

            Act::Wifi(on) => {
                self.st.net.wifi = Some(on);
                let _ = self.to.net.send(net::Cmd::WifiPower(on));
                if on {
                    self.after(Tick::Rescan, 0);
                }
                self.dirty |= topic::NET;
            }
            Act::RefreshWifi => self.after(Tick::Rescan, 0),
            Act::Bluetooth(on) => {
                self.st.net.bluetooth = Some(on);
                let _ = self.to.net.send(net::Cmd::BluetoothPower(on));
                self.dirty |= topic::NET;
            }
            Act::Connect(ssid, ask) => {
                if ask {
                    self.st.drafts.insert(Field::WifiPassword, TextBox::default());
                    self.st.wifi_ask = Some(ssid);
                    self.set_field(Some(Field::WifiPassword));
                    self.dirty |= topic::VIEW;
                } else {
                    self.st.wifi_ask = None;
                    let _ = self.to.net.send(net::Cmd::Connect(ssid, None));
                }
            }
            Act::Speed(true) => self.speed_start(),
            Act::Speed(false) => self.speed_stop(),
            Act::Headset(device, connect) => {
                self.st.net.ask(device, connect);
                let _ = self.to.net.send(net::Cmd::Headset(device, connect));
                self.dirty |= topic::NET;
            }
            Act::Eject(number) => {
                if let Some(d) = self.st.drives.iter().find(|d| d.number == number) {
                    crate::jobs::eject(&self.link, d.clone());
                    self.st.ejected.retain(|(n, _)| *n != number);
                    self.st.ejected.push((number, None));
                    self.dirty |= topic::STATS;
                }
            }
            Act::Words(on) => {
                self.st.words.tab = on;
                self.words();
                self.dirty |= topic::VIEW;
            }
            Act::Lyrics(on) => {
                self.set(|c| c.general.lyrics = on);
                // Asked anew, also for the song that was already looked for.
                self.st.words.song.clear();
                self.words();
                self.dirty |= topic::VIEW;
            }
            Act::SeekTo(ms) => {
                let at = ms as f64 / 1000.0;
                if let Some(t) = &mut self.st.track {
                    (t.position, t.at) = (at, std::time::Instant::now());
                    let _ = self.to.media.send(smooth_platform::media::Cmd::Seek(at));
                }
                self.words();
                self.dirty |= topic::VIEW;
            }
            Act::Disconnect => {
                let _ = self.to.net.send(net::Cmd::Disconnect);
            }
            Act::Output(id) => {
                self.st.sound.device.clone_from(&id);
                let _ = self.to.audio.send(audio::Cmd::Device(id));
                self.dirty |= topic::SOUND;
            }
            Act::Mixer => {
                self.st.mixer ^= true;
                let _ = self.to.audio.send(audio::Cmd::Watch(self.st.mixer));
                self.dirty |= topic::SOUND;
            }
            Act::Mute => {
                self.st.sound.muted ^= true;
                let _ = self.to.audio.send(audio::Cmd::ToggleMute);
                self.dirty |= topic::SOUND;
            }
            Act::MuteApp(exe, on) => {
                for s in self.st.sound.sessions.iter_mut().filter(|s| s.exe == exe) {
                    s.muted = on;
                }
                let _ = self.to.audio.send(audio::Cmd::SessionMute(exe, on));
                self.dirty |= topic::SOUND;
            }
            Act::Size(card, span) => self.resize_card(card, span),
            Act::Mode(m) => {
                self.st.mode = Some(m);
                let _ = self.to.power.send(power::Pick::Mode(m));
                self.dirty |= topic::POWER;
            }
            Act::Plan(id) => {
                self.st.plans.iter_mut().for_each(|p| p.active = p.id == id);
                let _ = self.to.power.send(power::Pick::Plan(id));
                self.dirty |= topic::POWER;
            }

            Act::Tray(i) => {
                let again = self.tray_click.take().is_some_and(|(k, t)| k == i && t.elapsed() < tray::double_click_time());
                if !again {
                    self.tray_click = Some((i, Instant::now()));
                    self.later(Tick::TrayClick, tray::double_click_time().as_millis() as u64);
                }
                self.tray_icon(i, at, if again { tray::Click::Double } else { tray::Click::Left });
            }
            Act::TrayMenu(i) => self.tray_icon(i, at, tray::Click::Right),

            Act::EndBehind(exe) => {
                let link = self.link.clone();
                util::thread("close", move || {
                    let done = smooth_platform::behind::close(&exe);
                    link.send(jobs::Msg::Switches(smooth_platform::switches::read(), done));
                });
            }
            Act::Switch(s, on) => {
                // Shown at once; the answer sets it right.
                self.st.switches.put(s, on);
                self.dirty |= topic::POWER;
                let link = self.link.clone();
                util::thread("switch", move || {
                    let done = smooth_platform::switches::set(s, on);
                    link.send(jobs::Msg::Switches(smooth_platform::switches::read(), done));
                });
            }
            Act::Saver(on) => {
                if on && self.st.battery.is_some_and(|b| b.plugged) {
                    // Windows saves only on battery.
                    return self.say(due("Risparmio energetico", "Energy saver"), due("Si accende quando stacchi il caricatore", "It starts once the charger is unplugged"));
                }
                if let Some(b) = &mut self.st.battery {
                    b.saver = on;
                }
                self.dirty |= topic::POWER;
                let link = self.link.clone();
                util::thread("saver", move || {
                    smooth_platform::switches::set_saver(on);
                    link.send(jobs::Msg::Saver(()));
                });
            }
            Act::Theme(light) => util::thread("theme", move || smooth_platform::switches::set_theme(light)),
            Act::Skip(n) => {
                for _ in 0..n {
                    let _ = self.to.media.send(media::Cmd::Next);
                }
            }
            Act::Spotify => {
                self.close(false);
                crate::spotify::connect(&self.link);
            }

            Act::Wallpaper(p) => util::thread("set wallpaper", move || {
                wallpaper::set(&p);
            }),
            Act::ScreenDay(d) => {
                self.st.screen_day = d.clamp(-59, 0);
                (self.st.hour, self.st.saved) = (None, None);
                self.dirty |= topic::VIEW | topic::SCREEN;
            }
            Act::Url(u) => {
                self.expect();
                self.close(false);
                let shot = u.starts_with("ms-screenclip:");
                util::thread("open", move || {
                    if shot {
                        // Our own panel should not be in the picture.
                        std::thread::sleep(Duration::from_millis(350));
                    }
                    util::open(&u);
                });
            }
            Act::Reveal(p) => {
                self.expect();
                self.close(false);
                util::thread("open", move || util::reveal(&p));
            }
            Act::Copy(t) => {
                if self.copy(&t) {
                    self.close(true);
                    self.say(tr("Copied"), &t);
                }
            }
            Act::Town(t) => {
                self.st.drafts.insert(Field::Town, TextBox::default());
                self.set_field(None);
                self.set(|c| c.weather.town = Some(t));
            }
            Act::Set(f) => self.set(|c| f(c)),
            Act::Autostart(on) => {
                if let Err(e) = crate::install::set_autostart(on) {
                    self.fail(tr("That did not work"), &e.message());
                }
                self.st.autostart = crate::install::autostart();
                self.dirty |= topic::VIEW;
            }
            Act::Claude(to) => {
                let done = if to == Claude::Code { crate::install::claude_setup() } else { crate::install::claude_undo() };
                match &done {
                    Ok(()) if to == Claude::Code => self.say("Claude Code", tr("Connected. The limits appear after its next answer.")),
                    Ok(()) => {}
                    Err(e) => self.fail(tr("That did not work"), e),
                }
                if done.is_ok() || to == Claude::Off {
                    self.set(|c| c.ai.claude = to != Claude::Off);
                }
                self.after(Tick::Limits, 0);
                self.st.claude_ready = crate::install::claude_ready();
                self.dirty |= topic::VIEW | topic::LIMITS;
            }
            Act::Update => {
                if let (Some(r), false) = (self.st.update.newer().cloned(), self.st.update.busy()) {
                    self.st.update.stage = Stage::Fetching(0.0);
                    self.dirty |= topic::UPDATE;
                    crate::update::fetch(&self.link, r, self.run.trial);
                    // Where it can be seen coming.
                    if self.panel() != Some(&What::Update) {
                        self.open(What::Update, Some(at.monitor), None);
                    }
                }
            }
            Act::LookForUpdate => {
                if !self.st.update.busy() {
                    self.st.update.stage = Stage::Looking;
                    self.dirty |= topic::UPDATE;
                    crate::update::look(&self.link);
                }
            }
            Act::GoBack => {
                if !self.st.update.busy() {
                    self.st.update.stage = Stage::Ready;
                    self.dirty |= topic::UPDATE;
                    self.go_back();
                }
            }
            Act::ColorPicker => {
                self.close(false);
                crate::pick::colour(&self.link);
            }
            Act::Quit => self.quit(),
            Act::RestartExplorer => util::thread("explorer", || {
                let mut pids: Vec<u32> = taskbar::explorer_bars().into_iter().map(wins::pid).collect();
                pids.dedup();
                for p in pids {
                    wins::end(p);
                }
                // Windows usually starts it again by itself.
                std::thread::sleep(Duration::from_secs(3));
                if taskbar::explorer_bars().is_empty() {
                    util::run("explorer.exe", "", false);
                }
            }),
        }
    }

    fn windows_of(&self, id: &str, monitor: isize) -> Vec<isize> {
        self.st.windows_on(id, monitor).iter().map(|w| w.hwnd).collect()
    }
    /// A click on an app: start it, bring it forward, put it away, or go to its next window.
    fn app(&mut self, id: &str, monitor: isize) {
        let w = self.windows_of(id, monitor);
        let front = w.iter().position(|h| *h == self.st.active);
        let away = front.is_some_and(|i| self.st.wins.iter().any(|x| x.hwnd == w[i] && x.minimized));
        let Some(first) = w.first().copied() else {
            return self.launch(id.to_string(), false);
        };
        match front.filter(|_| !away) {
            Some(i) if w.len() == 1 => {
                self.close(false);
                self.poke(id, Poke::Dip);
                wins::minimize(w[i]);
            }
            Some(_) => {
                self.close(false);
                self.poke(id, Poke::Hop(STEP));
                // The one at the very back comes next, so clicking again goes through all of them.
                wins::activate(*w.last().unwrap());
            }
            None => {
                self.close(false);
                self.poke(id, Poke::Hop(STEP));
                wins::activate(first);
            }
        }
    }
    /// A click on something an app said: bring it forward. Unlike a click on its icon, this never puts it away.
    fn show(&mut self, id: &str) {
        // On whatever screen it is.
        let all: Vec<isize> = self.st.wins.iter().filter(|w| self.st.owner.get(&w.hwnd).is_some_and(|o| o == id)).map(|w| w.hwnd).collect();
        let Some(w) = smooth_core::tasks::to_show(&all, self.st.active) else {
            return self.launch(id.to_string(), false);
        };
        self.close(false);
        self.poke(id, Poke::Hop(STEP));
        wins::activate(w);
    }
    /// Bring the month of the chosen day into the calendar.
    fn weeks_to_day(&mut self) {
        self.dirty |= topic::VIEW;
        let y = crate::views::home::week_y(&self.st, self.st.day);
        if let Some((n, slot)) = self.front() {
            let _ = self.screens[n].with(&self.st, self.motion, slot, |cx, s| {
                let what = s.what.clone();
                s.page.turn_weeks(cx, &what, 0.0, Some(y))
            });
        }
    }
    fn launch(&mut self, id: String, admin: bool) {
        self.expect();
        self.close(false);
        self.starts(&id);
        util::thread("launch", move || {
            apps::launch(&id, admin);
        });
    }
    /// Change one of the calendars. From then on the settings say how all of them look.
    pub fn calendario(&mut self, id: u64, f: impl FnOnce(&mut Vec<crate::personal::Calendario>, usize)) {
        let Some(i) = self.st.calendars.iter().position(|c| c.look.id == id) else { return };
        f(&mut self.st.calendars, i);
        let looks = self.st.calendars.iter().map(|c| c.look.clone()).collect();
        self.set(|c| c.feeds.looks = looks);
        self.dirty |= topic::VIEW;
    }
    pub fn timer(&mut self, secs: i64, focus: bool) {
        self.st.timer = Some(Timer { total: secs, ends: Instant::now() + Duration::from_secs(secs.max(1) as u64), paused: None, focus });
        self.cancel(Tick::Second);
        self.dirty |= topic::TIMER;
        match self.panel() {
            Some(What::Start) => self.close(true),
            Some(What::Assist(_)) => self.open(What::Assist(Assist::Timer), None, None),
            _ => {}
        }
    }
    /// The pill was open on a notification that has been dealt with.
    fn done_reading(&mut self) {
        if self.panel() == Some(&What::Assist(Assist::Note)) {
            self.close(true);
        }
    }
    fn dismiss(&mut self, id: u32) {
        if id != 0 {
            self.to.notes(notify::Cmd::Remove(id));
            self.st.notes.retain(|n| n.id != id);
        }
        if self.st.toast.as_ref().is_some_and(|t| t.note.id == id) {
            self.st.toast = None;
        }
        self.dirty |= topic::NOTES;
    }
    fn tray_icon(&mut self, i: usize, at: At, c: tray::Click) {
        // Keyboard users can have their pointer on an entirely different monitor.
        if let (Some(t), Some(screen)) = (self.st.tray.get(i).cloned(), self.screen(at.monitor)) {
            let point = |x: f32, y: f32| (screen.m.x + (x * screen.scale).round() as i32, screen.m.y + (y * screen.scale).round() as i32);
            let (x, y) = point(at.x, at.y);
            let ((left, top), (right, bottom)) = (point(at.from.x, at.from.y), point(at.from.right(), at.from.bottom()));
            // Some programs open their menu with the left button too.
            if c == tray::Click::Right || self.shown.panel.is_none() {
                self.begin_tray_menu(screen.input, t.hwnd, tray::owner_pid(&t));
            }
            tray::click(&t, c, x, y, RECT { left, top, right, bottom });
        }
    }
    pub fn copy(&self, t: &str) -> bool {
        // Automatic checks leave the user's clipboard alone.
        if self.run.hands_off {
            return true;
        }
        clipboard::write(self.link_host(), &clipboard::Clip::Text(t.into()))
    }
    fn todos_changed(&mut self) {
        self.unsaved.todos = true;
        self.after(Tick::Save, 500);
        self.dirty |= topic::LISTS;
    }
    fn events_changed(&mut self) {
        self.unsaved.own = true;
        self.after(Tick::Save, 500);
        self.dirty |= topic::AGENDA;
    }

    /// Enter in a field, or the button next to it.
    /// The week of the day on show as a picture in Pictures, 1080 by 1920.
    fn save_week(&mut self) {
        use crate::views::giornata::{poster, Week, POSTER};
        let day = self.st.today().add(self.st.screen_day);
        let week = Week::of(&self.st.screen, day, self.st.cfg.general.week_starts_monday);
        let app = week.top.as_ref().map_or_else(String::new, |t| self.st.app_name(&t.0));
        let (w, h) = (POSTER.0 as u32 * 3, POSTER.1 as u32 * 3);
        match self.gfx.offscreen(w, h, 3.0, |p| poster(p, rect(0.0, 0.0, POSTER.0, POSTER.1), &week, &app)) {
            Ok(bgra) => {
                let name = format!("Swoon {} {}.png", due("settimana", "week"), week.first.key());
                crate::jobs::save_picture(&self.link, name, smooth_platform::image::Pixels { w, h, bgra });
            }
            Err(_) => {
                self.st.saved = Some(false);
                self.dirty |= topic::VIEW;
            }
        }
    }
    pub fn submit(&mut self, f: Field) {
        let text = self.st.draft(f).trim().to_string();
        let clear = |a: &mut App| {
            a.st.drafts.insert(f, TextBox::default());
            a.dirty |= topic::EDIT;
        };
        match f {
            Field::Search | Field::Filter | Field::Clips => {}
            Field::Chiedi => {
                clear(self);
                self.comp_chiede(&text);
            }
            Field::Sito => match smooth_core::search::as_url(&text) {
                Some(u) => {
                    clear(self);
                    self.set(|c| {
                        if !c.start.sites.contains(&u) && c.start.sites.len() < smooth_core::config::Start::SITES {
                            c.start.sites.push(u)
                        }
                    });
                    self.set_field(None);
                }
                None if text.is_empty() => self.set_field(Some(f)),
                None => self.fail(due("Non è un indirizzo", "That is not an address"), due("Scrivilo così: ansa.it", "Write it like this: bbc.com")),
            },
            Field::Carta(n) => {
                let q = text.trim().to_string();
                if q.is_empty() {
                    self.set_field(Some(f));
                } else {
                    clear(self);
                    let e = smooth_core::search::encode(&q);
                    let it = smooth_core::i18n::language_code() == "it";
                    let to = match crate::views::schede::scelte(&self.st)[n as usize % 2] {
                        Scheda::Youtube => Act::Url(crate::search::youtube(&q)),
                        Scheda::Film => Act::Url(format!("https://www.justwatch.com/{}?q={e}", if it { "it/cerca" } else { "us/search" })),
                        Scheda::Google => Act::Url(format!("https://drive.google.com/drive/search?q={e}")),
                        Scheda::Chiedi => Act::Chiedi(self.st.cfg.ai.ask.filter(|c| *c != Chi::ClaudeCode).unwrap_or_default(), q),
                        // It goes on in the search of Start, among the folders.
                        Scheda::Cartelle => {
                            self.st.drafts.insert(Field::Search, TextBox::new(&q));
                            self.set_field(Some(Field::Search));
                            Act::Kind(smooth_core::finder::FOLDERS)
                        }
                        _ => Act::Url(self.st.cfg.search.engine.url(&q)),
                    };
                    self.act(to, self.keyboard());
                }
            }
            // Swoon only reads the calendars: Google Calendar opens with everything filled in.
            Field::Agenda => {
                let today = self.st.today();
                let Some(e) = quickadd::parse(&text, today, self.st.picked.unwrap_or(today)) else { return };
                clear(self);
                self.act(Act::Url(quickadd::google(&e)), self.keyboard());
            }
            Field::Todo => {
                let today = self.st.today();
                let Some(e) = quickadd::parse(&text, today, today) else { return };
                let day = e.day;
                match (f, e.minutes) {
                    (Field::Todo, None) => {
                        self.st.comp.conta("todo", today);
                        self.st.todos.push(Todo { text: e.title, done: false, day });
                        self.todos_changed();
                    }
                    (_, m) => {
                        self.st.own.push(OwnEvent { title: e.title, start: day.at(m.unwrap_or(0)) });
                        self.events_changed();
                        self.st.day = day;
                    }
                }
                clear(self);
            }
            Field::Timer => {
                if let Some(s) = quickadd::duration(&text) {
                    clear(self);
                    self.set_field(None);
                    self.timer(s, false);
                }
            }
            Field::WifiPassword => {
                if let Some(ssid) = self.st.wifi_ask.take() {
                    let _ = self.to.net.send(net::Cmd::Connect(ssid, Some(self.st.draft(f).to_string())));
                }
                clear(self);
                self.set_field(None);
                self.dirty |= topic::VIEW;
            }
            Field::Town => {
                if let Some(t) = self.st.towns.first().cloned() {
                    clear(self);
                    self.set_field(None);
                    self.set(|c| c.weather.town = Some(t));
                }
            }
            Field::Calendar => {
                let url = text.replacen("webcal://", "https://", 1);
                if url.starts_with("http://") {
                    self.fail(tr("Only addresses that start with https:// work"), "");
                } else if url.starts_with("https://") {
                    clear(self);
                    self.set_field(None);
                    self.set(|c| {
                        if !c.feeds.calendars.contains(&url) {
                            c.feeds.calendars.push(url)
                        }
                    });
                }
            }
            Field::Limits => {
                // Explorer copies paths in quotes.
                let from = text.trim().trim_matches('"').to_string();
                if from.starts_with("http://") {
                    self.fail(tr("Only addresses that start with https:// work"), "");
                } else if from.starts_with("https://") || std::path::Path::new(&from).is_file() {
                    clear(self);
                    self.set_field(None);
                    self.set(|c| {
                        if !c.ai.sources.contains(&from) {
                            c.ai.sources.push(from)
                        }
                    });
                } else if !from.is_empty() {
                    self.fail(tr("There is no such file"), &from);
                }
            }
            Field::Name | Field::Font | Field::Github | Field::Rinnovo | Field::Aiuto => self.set_field(None),
        }
    }
    /// Fields that hold a setting take effect when they are left.
    pub fn commit_field(&mut self) {
        let Some(f) = self.st.field else { return };
        let t = self.st.draft(f).trim().to_string();
        match f {
            Field::Name => self.set(|c| c.general.name = t),
            Field::Font => self.set(|c| c.look.font = t),
            // «9», «9 giugno», «09/06»: the day of the month comes first.
            Field::Rinnovo => {
                let day = t.split(|c: char| !c.is_ascii_digit()).find(|p| !p.is_empty()).and_then(|p| p.parse::<u8>().ok()).filter(|d| (1..=31).contains(d));
                if t.is_empty() || day.is_some() {
                    self.set(|c| c.ai.renews = day.unwrap_or(0));
                }
            }
            Field::Github => {
                // A pasted address of the profile is fine too.
                let name = t.trim_end_matches('/').rsplit(['/', '@']).next().unwrap_or("").to_string();
                self.set(|c| c.feeds.github = name)
            }
            _ => {}
        }
    }

    /// The colour under the pointer, and the click that takes it.
    pub fn picked(&mut self, p: Option<(smooth_core::color::Color, i32, i32, bool)>) {
        self.shown.picker = None;
        self.dirty |= topic::VIEW;
        let Some((c, x, y, taken)) = p else { return };
        let hex = c.hex();
        if taken {
            self.copy(&hex);
            self.keep(StashKind::Text(hex.clone()));
            self.say(tr("Copied"), &hex);
        } else {
            self.cursor_tip(hex, x, y);
        }
    }

    /// To-dos ticked off before today have done their duty.
    pub fn tidy(&mut self) {
        let today = self.st.today();
        self.st.todos.retain(|t| !(t.done && t.day < today));
        let old = self.st.now - 90 * 86400;
        self.st.own.retain(|e| e.start > old);
    }
}
