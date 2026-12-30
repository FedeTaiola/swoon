//! Films the real shell without a window anybody sees. `SCRIPT` is a file of steps, `FILM` the video, `WALL` the picture behind.
//! Beside the video goes `<FILM>.json`: where the pointer was in every frame, and whether it was pressed.
use super::*;
use crate::state::*;
use crate::views::{quick, topic};
use smooth_compose::glass::ui_color;
use smooth_core::color::Color;
use smooth_core::config::{Card, Span};
use smooth_core::edit::TextBox;
use smooth_motion::Animated;
use smooth_platform as os;
use std::io::Write;
use windows::Graphics::Capture::*;
use windows::Graphics::DirectX::Direct3D11::IDirect3DDevice;
use windows::Graphics::DirectX::DirectXPixelFormat;
use windows::Graphics::SizeInt32;
use windows::Win32::Foundation::HMODULE;
use windows::Win32::Graphics::Direct3D::*;
use windows::Win32::Graphics::Direct3D11::*;
use windows::Win32::Graphics::Dxgi::IDXGIDevice;
use windows::Win32::System::WinRT::Direct3D11::*;
use windows::Win32::System::WinRT::*;
use windows::Win32::UI::WindowsAndMessaging::*;
use windows_numerics::Vector2;

const FPS: f64 = 30.0;
type Deck = ([Animated; 5], [[Animated; 5]; 5]);

struct Film {
    st: State,
    o: Overlay,
    shown: Shown,
    motion: Motion,
    dirty: u32,
    mouse: [Animated; 2],
    glide: Option<((f32, f32), (f32, f32), Instant, f32)>,
    hover: Option<(Slot, Option<Place>)>,
    down: bool,
    deck: Option<Deck>,
    from: Option<([f32; 5], f32, Card)>,
    volume: Option<(f32, f32, Instant, f32)>,
    /// The box of the speed test, and its needle.
    dial: Option<(Animated, Animated)>,
    tide: Option<crate::tide::Tide>,
    /// The sea behind it all, which never stands still, and its three colours.
    mare: Layer,
    onde: Vec<Color>,
    pool: Direct3D11CaptureFramePool,
    dev: ID3D11Device,
    dc: ID3D11DeviceContext,
    pix: Vec<u8>,
    size: (u32, u32),
    next: Instant,
    out: Option<std::sync::mpsc::SyncSender<(std::sync::Arc<Vec<u8>>, u32)>>,
    late: u32,
    most: u32,
    track: Vec<(f32, f32, bool)>,
    began: Instant,
}

impl Film {
    fn at(&self) -> (f32, f32) {
        let now = Instant::now();
        (self.mouse[0].value(now), self.mouse[1].value(now))
    }
    /// The pointer as the shell sees it: the same steps as in `input.rs`.
    fn point(&mut self) {
        let (x, y) = self.at();
        let hit = self.o.hit(&self.st, x, y);
        let apps = matches!(hit, Some((Slot::Bar(Island::Apps), _)));
        if hit == self.hover {
            if apps {
                self.o.lens_to(x);
            }
            return;
        }
        let was = std::mem::replace(&mut self.hover, hit);
        if let Some((slot, _)) = was.filter(|w| hit.is_none_or(|h| h.0 != w.0)) {
            self.o.with(&self.st, self.motion, slot, |cx, s| s.page.hover(cx, None).unwrap());
            if let Slot::Bar(i) = slot {
                self.o.lift(&self.st, i, false, self.motion);
            }
            if slot == Slot::Bar(Island::Apps) {
                self.o.magnify(None, self.motion);
            }
        }
        if let Some((slot, place)) = hit {
            self.o.with(&self.st, self.motion, slot, |cx, s| s.page.hover(cx, place).unwrap());
            if let (Slot::Bar(i), true) = (slot, was.is_none_or(|w| w.0 != slot)) {
                self.o.lift(&self.st, i, true, self.motion);
            }
            if apps && !matches!(was, Some((Slot::Bar(Island::Apps), _))) {
                self.o.magnify(Some(x), self.motion);
            }
        }
    }
    fn cards(&mut self) {
        let Some((h, look)) = &mut self.deck else { return };
        let now = Instant::now();
        let to = match self.from {
            Some((from, y0, card)) => {
                let y = self.mouse[1].value(now);
                let more = if quick::by_its_foot(card) { y - y0 } else { y0 - y };
                let to = quick::hold(&self.st, self.o.ctx, from, card, from[card as usize] + more);
                self.st.held = Some((card, quick::nearest(&self.st, self.o.ctx, card, to[card as usize])));
                to
            }
            None => quick::heights(&self.st, &self.st.cfg.bar, self.o.ctx),
        };
        for (i, a) in h.iter_mut().enumerate() {
            if self.from.is_some() {
                a.set(to[i]);
            } else if a.target() != to[i] {
                a.go(now, to[i], self.motion.panel());
            }
            for (a, to) in look[i].iter_mut().zip(quick::look(&self.st, Card::ALL[i], to[i])) {
                if a.target() != to {
                    a.go(now, to, self.motion.follow());
                }
            }
        }
        self.st.deck = Some((h.map(|a| a.value(now)), look.map(|l| l.map(|a| a.value(now)))));
        if self.from.is_none() && h.iter().chain(look.iter().flatten()).all(|a| a.settled(now)) {
            (self.deck, self.st.deck, self.st.held) = (None, None, None);
        }
        self.dirty |= topic::VIEW;
    }
    fn step(&mut self) -> Result<()> {
        unsafe {
            let mut m = MSG::default();
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                DispatchMessageW(&m);
            }
        }
        let now = Instant::now();
        if let Some((a, b, t, ms)) = self.glide {
            let t = (t.elapsed().as_secs_f32() * 1000.0 / ms).min(1.0);
            let e = if t < 0.5 { 4.0 * t * t * t } else { 1.0 - (2.0 - 2.0 * t).powi(3) / 2.0 };
            self.mouse[0].set(a.0 + (b.0 - a.0) * e);
            self.mouse[1].set(a.1 + (b.1 - a.1) * e);
            if t >= 1.0 {
                self.glide = None;
            }
        }
        if let Some((a, b, t, ms)) = self.volume {
            let t = (t.elapsed().as_secs_f32() * 1000.0 / ms).min(1.0);
            self.st.sound.volume = a + (b - a) * (t * t * (3.0 - 2.0 * t));
            // As in `input.rs`: on its own page only the sea moves.
            self.dirty |= if self.tide.is_some() { topic::TIDE } else { topic::SOUND };
            if t >= 1.0 {
                self.volume = None;
            }
        }
        self.cards();
        if self.st.comp.mostra.is_some_and(|t| t.elapsed().as_millis() < 2600) {
            self.dirty |= topic::PILL;
        }
        if self.st.unfold.moving(now) {
            self.dirty |= topic::VIEW;
        }
        if let Some((h, needle)) = &self.dial {
            (self.st.speed.height, self.st.speed.needle) = (h.value(now), needle.value(now));
            self.dirty |= topic::VIEW;
            if self.st.speed.reading.is_none() && h.settled(now) {
                self.dial = None;
            }
        }
        if matches!(self.shown.panel.as_ref().map(|p| &p.what), Some(What::Quick(Quick::Sound))) {
            let to = quick::tides(&self.st, self.o.ctx);
            let spring = if self.st.tide.is_none() { self.motion.panel() } else { self.motion.follow() };
            let t = self.tide.get_or_insert_with(|| crate::tide::Tide::new(Default::default(), now));
            t.go(to, spring, now);
            let moves = t.step(now);
            if moves || self.st.tide != Some(t.look) {
                self.dirty |= topic::TIDE;
            }
            self.st.tide = Some(t.look);
        } else {
            (self.tide, self.st.tide) = (None, None);
        }
        if self.dirty != 0 {
            let d = std::mem::take(&mut self.dirty);
            let t = Instant::now(); self.o.refresh(&self.st, self.motion, &self.shown, d)?; if std::env::var("TEMPI").is_ok() { eprintln!("ridisegno {:.1} ms?", t.elapsed().as_secs_f32() * 1000.0); }
            let wanted: Vec<String> = self.st.wanted.borrow_mut().drain().collect();
            for k in wanted {
                let i = crate::icons::load(&k, None).map(|p| Bitmap::new(p.w, p.h, p.bgra));
                self.st.icons.borrow_mut().insert(k, i);
                self.dirty = topic::ALL;
            }
        }
        self.point();
        self.o.tick(now);
        if now >= self.next {
            self.sea()?;
        }
        if now >= self.next {
            // A frame that comes late stands for those it has missed: time in the film is the time there was.
            let mut n = 0;
            while self.next <= now {
                self.next += Duration::from_secs_f64(1.0 / FPS);
                n += 1;
            }
            (self.late, self.most) = (self.late + n - 1, self.most.max(n));
            // The bars of the music, as if somebody were playing.
            let t = self.began.elapsed().as_secs_f32();
            if self.st.track.as_ref().is_some_and(|t| t.playing) {
                self.o.levels(&std::array::from_fn(|i| (0.55 + 0.3 * (t * (6.1 + i as f32 * 1.7) + i as f32).sin() + 0.15 * (t * 13.0 + i as f32 * 2.0).sin()).clamp(0.1, 1.0)), Duration::from_millis(60));
            }
            let mut last = None;
            while let Ok(f) = self.pool.TryGetNextFrame() {
                last = Some(f);
            }
            if let Some(f) = last {
                let tex: ID3D11Texture2D = unsafe { f.Surface()?.cast::<IDirect3DDxgiInterfaceAccess>()?.GetInterface()? };
                let mut desc = D3D11_TEXTURE2D_DESC::default();
                unsafe { tex.GetDesc(&mut desc) };
                (desc.Usage, desc.BindFlags, desc.CPUAccessFlags, desc.MiscFlags) = (D3D11_USAGE_STAGING, 0, D3D11_CPU_ACCESS_READ.0 as u32, 0);
                let (mut copy, mut m) = (None, D3D11_MAPPED_SUBRESOURCE::default());
                unsafe {
                    self.dev.CreateTexture2D(&desc, None, Some(&mut copy))?;
                    let copy = copy.unwrap();
                    self.dc.CopyResource(&copy, &tex);
                    self.dc.Map(&copy, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
                    self.pix.clear();
                    for y in 0..self.size.1.min(desc.Height) {
                        self.pix.extend_from_slice(std::slice::from_raw_parts((m.pData as *const u8).add((y * m.RowPitch) as usize), self.size.0 as usize * 4));
                    }
                    self.dc.Unmap(&copy, 0);
                }
            }
            if let Some(o) = &mut self.out {
                if !self.pix.is_empty() {
                    o.send((std::sync::Arc::new(self.pix.clone()), n)).unwrap();
                    let (x, y) = self.at();
                    for _ in 0..n {
                        self.track.push((x * self.o.scale, y * self.o.scale, self.down));
                    }
                }
            }
        }
        std::thread::sleep(Duration::from_millis(2));
        Ok(())
    }
    /// Three waves as in `docs/immagini.py`, on their way.
    fn sea(&self) -> Result<()> {
        let (w, h, t) = (self.size.0 as f32, self.size.1 as f32, self.began.elapsed().as_secs_f32());
        // Half the pixels are enough for something so large and calm, and no frame is lost.
        self.mare.stretch()?;
        self.mare.paint(w, h, 0.5, |p| {
            for (n, col) in self.onde.iter().enumerate() {
                let i = n as f32;
                let top = h * (0.5 + 0.16 * i);
                let go = t * [0.32, -0.42, 0.52][n];
                let mut d = format!("M0,{h}");
                for s in 0..=120 {
                    let x = s as f32 / 120.0;
                    d += &format!(" L{:.1},{:.2}", x * w, top + h * 0.075 * (x * (5.2 + i) + 1.9 * i + go).sin() + h * 0.026 * (x * 11.0 + i - go * 1.4).sin());
                }
                d += &format!(" L{w},{h} Z");
                let r = rect(0.0, top - h * 0.12, w, h * 0.62 - h * 0.16 * i);
                p.inside_path(p.area(), &d, || p.fill_gradient(r, 0.0, &[(0.0, col.mix(Color::parse("#4CC2FF").unwrap(), 0.16)), (1.0, col.mix(Color::BLACK, 0.28))], false));
            }
        })?;
        self.mare.visual.SetSize(Vector2 { X: w, Y: h })
    }
    fn wait(&mut self, ms: u64) -> Result<()> {
        let t = Instant::now();
        while t.elapsed() < Duration::from_millis(ms) {
            self.step()?;
        }
        Ok(())
    }
    /// `0.5,0.9` of the screen, or the beginning of what a place is called; `Volume@0.8` is further along it.
    fn find(&self, name: &str) -> (f32, f32) {
        if let Some((x, y)) = name.split_once(',').and_then(|(x, y)| Some((x.parse::<f32>().ok()?, y.parse::<f32>().ok()?))) {
            return (x * self.o.ctx.w, y * self.o.ctx.h);
        }
        let (name, along) = name.split_once('@').map_or((name, 0.5), |(n, a)| (n, a.parse().unwrap()));
        let name = name.replace('_', " ");
        let mut all = vec![];
        let slots = [Slot::Pop, Slot::Bar(Island::Status), Slot::Bar(Island::Apps), Slot::Bar(Island::Clock), Slot::Bar(Island::Pill)];
        for (s, f) in slots.iter().filter_map(|s| Some((*s, self.o.surface(*s)?))) {
            for (i, p) in f.page.out.spots.iter().enumerate() {
                if let Some((_, r)) = self.o.spot(s, Place::Chrome(i)) {
                    if p.label.starts_with(&name) {
                        return (r.x + r.w * along, r.cy());
                    }
                    all.push(p.label.clone());
                }
            }
        }
        panic!("{name}? {all:?}");
    }
    fn what(name: &str) -> What {
        match name {
            "quick" => What::Quick(Quick::Main),
            "sound" => What::Quick(Quick::Sound),
            "wifi" => What::Quick(Quick::Wifi),
            "bluetooth" => What::Quick(Quick::Bluetooth),
            "music" => What::Quick(Quick::Music),
            "power" => What::Quick(Quick::Power),
            "tray" => What::Quick(Quick::Tray),
            "sizes" => What::Quick(Quick::Sizes),
            "home" => What::Home,
            "start" => What::Start,
            "clips" => What::Clips,
            "assist" => What::Assist(Assist::Rest),
            "note" => What::Assist(Assist::Note),
            "next" => What::Assist(Assist::Next),
            "timer" => What::Assist(Assist::Timer),
            "level" => What::Assist(Assist::Volume),
            "punto" => What::Assist(Assist::Punto),
            "shot" => What::Shot,
            w if w.starts_with("welcome") => What::Welcome(w[7..].parse().unwrap()),
            _ => panic!("{name}?"),
        }
    }
    fn click(&mut self) -> Result<()> {
        self.down = true;
        self.wait(90)?;
        self.down = false;
        Ok(())
    }
    fn play(&mut self, script: &str) -> Result<()> {
        for line in script.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
            let w: Vec<&str> = line.split_whitespace().collect();
            match w[0] {
                "wait" => self.wait(w[1].parse().unwrap())?,
                "to" => {
                    let (to, ms) = (self.find(w[1]), w[2].parse::<f32>().unwrap());
                    self.glide = Some((self.at(), to, Instant::now(), ms));
                    self.wait(ms as u64 + 20)?;
                }
                "open" => {
                    self.click()?;
                    let what = Self::what(w[1]);
                    if matches!(what, What::Quick(_)) && !matches!(self.shown.panel.as_ref().map(|p| &p.what), Some(What::Quick(_))) {
                        self.st.fill = quick::fill(&self.st);
                    }
                    if what == What::Start {
                        self.st.field = Some(Field::Search);
                    }
                    self.st.reading = self.st.toast.as_ref().map(|t| t.note.clone());
                    let i = panel_owner(&what).unwrap_or(Island::Apps);
                    let from = self.o.island(i).unwrap();
                    self.shown.panel = Some(Panel { what, monitor: self.o.m.id, from });
                    self.dirty |= topic::VIEW;
                }
                "close" => {
                    if w.get(1).is_none() {
                        self.click()?;
                    }
                    self.shown.panel = None;
                    self.st.field = None;
                    self.dirty |= topic::VIEW;
                }
                "click" => self.click()?,
                // comp chiedi_piove_domani?   as in `--render`; alone: enough of it
                "comp" => {
                    let c = &mut self.st.comp;
                    (c.carta, c.domanda, c.voce, self.st.field) = (None, None, None, None);
                    if w.len() < 2 {
                        c.filo.clear();
                        c.aperta = None;
                    }
                    if let Some(n) = w.get(1) {
                        crate::compagno::finta(&mut self.st, &n.replace('_', " ")).unwrap();
                        self.st.comp.mostra = Some(Instant::now());
                    }
                    self.dirty |= topic::PILL;
                }
                // voce attesa   what is heard, as in `--render`; `voce scrivi`: the keyboard
                "voce" => {
                    let c = &mut self.st.comp;
                    (c.carta, c.domanda, c.aperta) = (None, None, None);
                    crate::voce::finta(&mut self.st, w[1]).unwrap();
                    self.dirty |= topic::PILL;
                }
                "light" => {
                    let v: f32 = w[1].parse().unwrap();
                    let was = self.st.screens[0].level;
                    let (ms, dy): (f32, f32) = (w[2].parse().unwrap(), w[3].parse().unwrap());
                    let (x, y) = self.at();
                    self.down = true;
                    self.glide = Some(((x, y), (x, y + dy), Instant::now(), ms));
                    let t = Instant::now();
                    while t.elapsed().as_secs_f32() * 1000.0 < ms {
                        let k = t.elapsed().as_secs_f32() * 1000.0 / ms;
                        self.st.screens.iter_mut().for_each(|s| s.level = was + (v - was) * k * k * (3.0 - 2.0 * k));
                        self.dirty |= topic::TIDE;
                        self.step()?;
                    }
                    self.st.screens.iter_mut().for_each(|s| s.level = v);
                    self.down = false;
                }
                "volume" => {
                    let ms: f32 = w[2].parse().unwrap();
                    self.down = true;
                    self.volume = Some((self.st.sound.volume, w[1].parse().unwrap(), Instant::now(), ms));
                    let (x, y) = self.at();
                    // The knob stays under the pointer.
                    let dx: f32 = w.get(3).map_or(0.0, |d| d.parse().unwrap());
                    self.glide = Some(((x, y), (x + dx, y + w.get(4).map_or(0.0, |d| d.parse::<f32>().unwrap())), Instant::now(), ms));
                    self.wait(ms as u64 + 30)?;
                    self.down = false;
                }
                "type" => {
                    let mut said = String::new();
                    for c in w[1].replace('_', " ").chars() {
                        said.push(c);
                        self.st.drafts.insert(Field::Search, TextBox::new(&said));
                        (self.st.results, self.st.counts) = crate::search::look(&self.st, &said);
                        self.st.selected = 0;
                        self.dirty = topic::ALL;
                        self.wait(150)?;
                    }
                }
                "down" => {
                    self.st.selected += 1;
                    self.dirty = topic::ALL;
                }
                "clear" => {
                    self.st.drafts.remove(&Field::Search);
                    (self.st.results, self.st.counts) = Default::default();
                    self.dirty = topic::ALL;
                }
                "wifi" => {
                    self.st.net.wifi = Some(w[1] == "on");
                    self.st.net.online = w[1] == "on";
                    self.dirty |= topic::NET;
                }
                "bt" => {
                    self.st.net.bluetooth = Some(w[1] == "on");
                    self.dirty |= topic::NET;
                }
                // drag <card> <dy> <ms>
                "drag" => {
                    let card = Card::ALL[w[1].parse::<usize>().unwrap()];
                    let h = quick::heights(&self.st, &self.st.cfg.bar, self.o.ctx);
                    self.deck = Some((h.map(Animated::new), std::array::from_fn(|i| quick::look(&self.st, Card::ALL[i], h[i]).map(Animated::new))));
                    let (x, y) = self.at();
                    self.down = true;
                    self.from = Some((h, y, card));
                    self.wait(120)?;
                    let ms: f32 = w[3].parse().unwrap();
                    self.glide = Some(((x, y), (x, y + w[2].parse::<f32>().unwrap()), Instant::now(), ms));
                    self.wait(ms as u64 + 150)?;
                    self.from = None;
                    self.down = false;
                    if let Some((c, s)) = self.st.held {
                        self.st.cfg.bar.resize(c, s);
                    }
                }
                // The companion says something by itself.
                "say" => {
                    let d = crate::render::demo(true, None, None);
                    (self.st.track, self.st.events, self.st.own, self.st.code) = (d.track, d.events, d.own, d.code);
                    (self.st.toast, self.st.timer, self.st.agents, self.st.disk, self.st.volume_until) = (None, None, None, None, None); self.st.in_use = Default::default();
                    (self.st.comp, self.st.shot) = (Default::default(), None);
                    crate::render::pick(&mut self.st, w[1]);
                    self.dirty = topic::ALL;
                }
                "weeks" => {
                    let by: f32 = w[1].parse().unwrap();
                    self.o.with(&self.st, self.motion, Slot::Bar(Island::Clock), |cx, s| s.page.turn_weeks(cx, &What::Home, by, None).unwrap());
                }
                "size" => self.st.cfg.bar.resize(Card::ALL[w[1].parse::<usize>().unwrap()], Span::ALL[w[2].parse::<usize>().unwrap()]),
                // All the apps, then a letter of them by its place among the others, 0 to 1.
                "apps" => {
                    self.st.all_apps = true;
                    self.dirty |= topic::ALL;
                }
                // The cards of Start to choose from, or back.
                "galleria" => {
                    self.st.vetrina = w.get(1).is_none().then_some(1);
                    self.dirty |= topic::VIEW;
                }
                // Ways to complete it, in the welcome; and how far what was chosen has come.
                "pacchetto" => {
                    self.st.vuole = [w[1] != "0", w[1] == "2"];
                    self.dirty |= topic::VIEW;
                }
                "arriva" => {
                    let v: f32 = w[1].parse().unwrap();
                    self.st.aggiunte = [(v * 3.0).min(1.0), v].map(crate::aggiunte::Arrivo::Scarica);
                    self.dirty |= topic::VIEW;
                }
                "letter" => {
                    let all = crate::views::start::letters(&self.st);
                    let h = crate::views::start::LETTERS_H;
                    let y = w[1].parse::<f32>().unwrap() * h;
                    let (l, first) = all[crate::views::az::at(all.len(), h, y)];
                    (self.st.az.y, self.st.az.letter) = (Some(y), Some(l));
                    self.st.unfold.go("az", 1.0, self.motion.panel(), Instant::now());
                    let to = crate::views::start::letter_y(&self.st, first) - 100.0;
                    self.o.with(&self.st, self.motion, Slot::Pop, |cx, s| {
                        s.page.jump(cx, &What::Start, to).unwrap();
                        s.page.letters(cx).unwrap()
                    });
                }
                "letters-end" => {
                    self.st.az.y = None;
                    self.st.unfold.go("az", 0.0, self.motion.panel(), Instant::now());
                    self.o.with(&self.st, self.motion, Slot::Pop, |cx, s| s.page.letters(cx).unwrap());
                }
                "event" => {
                    let name = w[1].to_string();
                    let key = crate::views::home::key(self.st.events.iter().find(|e| e.title.starts_with(&name)).unwrap());
                    self.st.unfold.one(&key, self.motion.panel(), Instant::now());
                }
                "test" => {
                    use crate::speed::{Phase, Reading};
                    let v: f32 = w[1].parse().unwrap();
                    let now = Instant::now();
                    let (h, n) = self.dial.get_or_insert_with(|| (Animated::new(crate::views::speed::REST), Animated::new(0.0)));
                    if v > 0.0 {
                        self.st.speed.reading = Some(Reading { phase: Phase::Down, ping: 18, down: v, up: 0.0 });
                        n.go(now, v, self.motion.follow());
                    } else {
                        self.st.speed.last = self.st.speed.reading.take();
                        n.go(now, 0.0, self.motion.panel());
                    }
                    h.go(now, if v > 0.0 { crate::views::speed::FULL } else { crate::views::speed::REST }, self.motion.panel());
                }
                "quiet" => {
                    (self.st.toast, self.st.code, self.st.timer, self.st.agents, self.st.disk, self.st.volume_until) = (None, None, None, None, None, None);
                    self.st.events = crate::render::demo(true, None, None).events;
                    (self.st.comp, self.st.shot) = (Default::default(), None);
                    self.dirty = topic::ALL;
                }
                _ => panic!("{line}?"),
            }
        }
        Ok(())
    }
}

#[test]
fn cinema() -> Result<()> {
    let env = |k: &str| std::env::var(k).ok();
    let _q = unsafe {
        RoInitialize(RO_INIT_SINGLETHREADED)?;
        CreateDispatcherQueueController(DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA })?
    };
    crate::win::register()?;
    smooth_core::i18n::set_language("it");
    crate::icons::SIZE.store(128, std::sync::atomic::Ordering::Relaxed);
    let gfx = Gfx::new()?;
    gfx.shared.set_locale(smooth_core::i18n::tag());
    gfx.shared.set_family(&smooth_core::config::Config::default().look.font);
    let script = std::fs::read_to_string(env("SCRIPT").unwrap()).unwrap();
    let dark = env("LIGHT").is_none();
    let wall = env("WALL").unwrap();
    let k: f32 = env("SCALE").and_then(|s| s.parse().ok()).unwrap_or(1.25);
    let full = os::image::load(&wall, 4096).unwrap();
    let (w, h) = (full.w, full.h);
    let onde: Vec<Color> = env("ONDE").unwrap().split(',').map(|c| Color::parse(&format!("#{c}")).unwrap()).collect();
    let mut small = os::image::load(&env("VETRO").unwrap(), w / 8).unwrap();
    small.blur(9);
    let small = Bitmap::new(small.w, small.h, small.bgra);
    let mut icons: std::collections::HashMap<String, Option<Rc<Bitmap>>> = Default::default();
    // The first time nobody films: it finds out which pictures are needed.
    for real in [false, true] {
        let mut st = crate::render::demo(dark, None, Color::parse(if dark { "#4cc2ff" } else { "#0067c0" }));
        crate::render::pick(&mut st, "search");
        st.drafts.clear();
        (st.field, st.code) = (None, None);
        (st.results, st.counts) = Default::default();
        if let Some(n) = env("STAGE") {
            crate::render::pick(&mut st, &n);
        }
        for (c, s) in Card::ALL.iter().zip(env("CARDS").unwrap_or_default().chars().filter_map(|s| s.to_digit(3))) {
            st.cfg.bar.resize(*c, Span::ALL[s as usize]);
        }
        if env("TIDY").is_some() {
            (st.track, st.battery) = (None, st.battery);
        }
        st.icons.borrow_mut().extend(std::mem::take(&mut icons));
        if env("STAGE").as_deref() == Some("tray-quick") {
            for i in [0, 2, 3] {
                let id = st.tray[i].pin_key.clone();
                st.cfg.bar.toggle_tray_pin(&id);
            }
        }
        let motion = Motion::default();
        let m = Monitor { id: 1, name: String::new(), x: 0, y: 0, w: w as i32, h: h as i32, scale: k, primary: true };
        let (show, input) = crate::win::pair(0, 0, w as i32, h as i32)?;
        let mut o = Overlay::inside(&gfx, &st, &m, k, show, input)?;
        o.restyle(&st, motion, false, Some(&small))?;
        // Out of the window and in front of the camera.
        let c = &gfx.compositor;
        let root = c.CreateSpriteVisual()?;
        root.SetSize(Vector2 { X: w as f32, Y: h as f32 })?;
        root.SetBrush(&c.CreateColorBrushWithColor(ui_color(smooth_core::color::rgb(0)))?)?;
        let back = gfx.layer()?;
        let pic = Bitmap::new(full.w, full.h, full.bgra.clone());
        back.paint(w as f32, h as f32, 1.0, |p| p.image(&pic, p.area(), 0.0, 1.0))?;
        let behind = c.CreateSpriteVisual()?;
        behind.SetSize(Vector2 { X: w as f32, Y: h as f32 })?;
        behind.SetBrush(back.brush())?;
        root.Children()?.InsertAtBottom(&behind)?;
        let mare = gfx.layer()?;
        root.Children()?.InsertAbove(&mare.visual, &behind)?;
        let parent = o.bars.Parent()?;
        for v in [&o.bars, &o.panels] {
            parent.Children()?.Remove(v)?;
            root.Children()?.InsertAtTop(v)?;
        }
        let (mut dev, mut dc) = (None, None);
        unsafe { D3D11CreateDevice(None, D3D_DRIVER_TYPE_HARDWARE, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut dev), None, Some(&mut dc))? };
        let (dev, dc) = (dev.unwrap(), dc.unwrap());
        let d: IDirect3DDevice = unsafe { CreateDirect3D11DeviceFromDXGIDevice(&dev.cast::<IDXGIDevice>()?)? }.cast()?;
        let item = GraphicsCaptureItem::CreateFromVisual(&root.cast::<Visual>()?)?;
        let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(&d, DirectXPixelFormat::B8G8R8A8UIntNormalized, 3, SizeInt32 { Width: w as i32, Height: h as i32 })?;
        let session = pool.CreateCaptureSession(&item)?;
        session.StartCapture()?;
        let now = Instant::now();
        let start = env("MOUSE").and_then(|m| m.split_once(',').map(|(x, y)| (x.parse::<f32>().unwrap(), y.parse::<f32>().unwrap()))).unwrap_or((0.62, 0.55));
        let mut f = Film {
            mouse: [Animated::new(start.0 * o.ctx.w), Animated::new(start.1 * o.ctx.h)],
            st, o, motion, pool, dev, dc,
            shown: Shown::default(),
            dirty: topic::ALL,
            glide: None, hover: None, down: false, deck: None, from: None, volume: None, dial: None, tide: None, mare, onde: onde.clone(),
            pix: vec![], size: (w, h), next: now, out: None, late: 0, most: 0, track: vec![], began: now,
        };
        if let Some(n) = env("OPEN") {
            f.st.fill = quick::fill(&f.st);
            let (what, id) = (Film::what(&n), f.o.m.id);
            f.shown.panel = Some(Panel { what, monitor: id, from: Rect::default() });
        }
        f.wait(1500)?;
        let film = env("FILM").unwrap();
        let mut ff = None;
        if real {
            let mut p = std::process::Command::new("ffmpeg")
                .args(["-y", "-v", "error", "-f", "rawvideo", "-pix_fmt", "bgra", "-s", &format!("{w}x{h}"), "-r", "30", "-i", "-", "-c:v", "libx264rgb", "-preset", "ultrafast", "-qp", "6", &film])
                .stdin(std::process::Stdio::piped())
                .spawn()
                .unwrap();
            let mut to = p.stdin.take().unwrap();
            let (send, get) = std::sync::mpsc::sync_channel::<(std::sync::Arc<Vec<u8>>, u32)>(40);
            let t = std::thread::spawn(move || {
                for (b, n) in get {
                    for _ in 0..n {
                        to.write_all(&b).unwrap();
                    }
                }
            });
            f.out = Some(send);
            (f.late, f.most) = (0, 0);
            ff = Some((p, t));
            f.next = Instant::now();
        }
        f.play(&script)?;
        f.out = None;
        if let Some((mut p, t)) = ff {
            t.join().unwrap();
            assert!(p.wait().unwrap().success());
            std::fs::write(format!("{film}.json"), serde_json::to_string(&f.track).unwrap()).unwrap();
            println!("{} fotogrammi, saltati {}, di fila {}", f.track.len(), f.late, f.most);
        }
        session.Close()?;
        icons = std::mem::take(&mut *f.st.icons.borrow_mut());
    }
    Ok(())
}

/// The sea of the companion in each of its moods, close up: `FILM` is a folder.
#[test]
fn moods() -> Result<()> {
    use smooth_compose::sea::{Mood, Sea};
    let _q = unsafe {
        RoInitialize(RO_INIT_SINGLETHREADED)?;
        CreateDispatcherQueueController(DispatcherQueueOptions { dwSize: size_of::<DispatcherQueueOptions>() as u32, threadType: DQTYPE_THREAD_CURRENT, apartmentType: DQTAT_COM_STA })?
    };
    let gfx = Gfx::new()?;
    let c = &gfx.compositor;
    let (n, side, k) = (3u32, 29.0f32, 12.0f32);
    let px = (side * k) as u32;
    let root = c.CreateSpriteVisual()?;
    root.SetSize(Vector2 { X: (px * n) as f32, Y: px as f32 })?;
    let mut seas = vec![];
    for i in 0..n {
        let sea = Sea::new(&gfx, side, side, k, Mood::Calm)?;
        sea.root.SetOffset(windows_numerics::Vector3 { X: (i * px) as f32, Y: 0.0, Z: 0.0 })?;
        root.Children()?.InsertAtTop(&sea.root)?;
        seas.push(sea);
    }
    let (mut dev, mut dc) = (None, None);
    unsafe { D3D11CreateDevice(None, D3D_DRIVER_TYPE_HARDWARE, HMODULE::default(), D3D11_CREATE_DEVICE_BGRA_SUPPORT, None, D3D11_SDK_VERSION, Some(&mut dev), None, Some(&mut dc))? };
    let (dev, dc) = (dev.unwrap(), dc.unwrap());
    let d: IDirect3DDevice = unsafe { CreateDirect3D11DeviceFromDXGIDevice(&dev.cast::<IDXGIDevice>()?)? }.cast()?;
    let item = GraphicsCaptureItem::CreateFromVisual(&root.cast::<Visual>()?)?;
    let pool = Direct3D11CaptureFramePool::CreateFreeThreaded(&d, DirectXPixelFormat::B8G8R8A8UIntNormalized, 3, SizeInt32 { Width: (px * n) as i32, Height: px as i32 })?;
    let session = pool.CreateCaptureSession(&item)?;
    session.StartCapture()?;
    let mut p = std::process::Command::new("ffmpeg")
        .args(["-y", "-v", "error", "-f", "rawvideo", "-pix_fmt", "bgra", "-s", &format!("{}x{px}", px * n), "-r", "30", "-i", "-", "-c:v", "libx264rgb", "-preset", "ultrafast", "-qp", "6", &std::env::var("FILM").unwrap()])
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut out = p.stdin.take().unwrap();
    let mut pix = vec![];
    // Moves, at which moment: `None` is the pointer coming near, then going away.
    let moods = [Mood::Calm, Mood::Sole, Mood::Soon(9)];
    let (began, mut next, mut done) = (Instant::now(), Instant::now(), 0);
    while began.elapsed() < Duration::from_millis(6500) {
        unsafe {
            let mut m = MSG::default();
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                DispatchMessageW(&m);
            }
        }
        let ms = began.elapsed().as_millis();
        let steps: [(u128, &dyn Fn(&mut Sea, Mood) -> Result<()>); 4] = [
            (600, &|s, m| if m == Mood::Calm { s.rise(true, true) } else { s.mood(m, true) }),
            (3600, &|s, m| if m == Mood::Calm { s.rise(false, true) } else { Ok(()) }),
            (4600, &|s, m| if m == Mood::Calm { Ok(()) } else { s.mood(Mood::Calm, true) }),
            (99999, &|_, _| Ok(())),
        ];
        if ms >= steps[done].0 {
            for (s, m) in seas.iter_mut().zip(moods) {
                (steps[done].1)(s, m)?;
            }
            done += 1;
        }
        if Instant::now() >= next {
            next += Duration::from_secs_f64(1.0 / 30.0);
            let mut last = None;
            while let Ok(f) = pool.TryGetNextFrame() {
                last = Some(f);
            }
            if let Some(f) = last {
                let tex: ID3D11Texture2D = unsafe { f.Surface()?.cast::<IDirect3DDxgiInterfaceAccess>()?.GetInterface()? };
                let mut desc = D3D11_TEXTURE2D_DESC::default();
                unsafe { tex.GetDesc(&mut desc) };
                (desc.Usage, desc.BindFlags, desc.CPUAccessFlags, desc.MiscFlags) = (D3D11_USAGE_STAGING, 0, D3D11_CPU_ACCESS_READ.0 as u32, 0);
                let (mut copy, mut m) = (None, D3D11_MAPPED_SUBRESOURCE::default());
                unsafe {
                    dev.CreateTexture2D(&desc, None, Some(&mut copy))?;
                    let copy = copy.unwrap();
                    dc.CopyResource(&copy, &tex);
                    dc.Map(&copy, 0, D3D11_MAP_READ, 0, Some(&mut m))?;
                    pix.clear();
                    for y in 0..px {
                        pix.extend_from_slice(std::slice::from_raw_parts((m.pData as *const u8).add((y * m.RowPitch) as usize), (px * n) as usize * 4));
                    }
                    dc.Unmap(&copy, 0);
                }
            }
            if !pix.is_empty() {
                out.write_all(&pix).unwrap();
            }
        }
        std::thread::sleep(Duration::from_millis(2));
    }
    drop(out);
    assert!(p.wait().unwrap().success());
    Ok(())
}
