//! The speed test of the Wi-Fi card: it runs only when asked, and only while that card is open.
use crate::app::App;
use crate::jobs::Msg;
use crate::state::{Quick, What};
use crate::views::speed::{FULL, REST};
use crate::views::topic;
use smooth_motion::Animated;
pub use smooth_platform::speed::{Phase, Reading};
use smooth_platform::util::thread;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::Win32::Graphics::Dwm::DwmFlush;

/// What the card shows.
#[derive(Default)]
pub struct Speed {
    /// Of the measure that runs.
    pub reading: Option<Reading>,
    /// What the dial still says while its box shuts.
    pub last: Option<Reading>,
    /// Of the one that is finished, and of which network.
    pub result: Option<(String, Reading)>,
    pub failed: bool,
    /// How high the box is by now, and where the needle stands, in Mbit/s.
    pub height: f32,
    pub needle: f32,
}

/// What moves while something does.
pub struct Run {
    stop: Arc<AtomicBool>,
    frames: Arc<AtomicBool>,
    height: Animated,
    needle: Animated,
    net: String,
}
impl Drop for Run {
    fn drop(&mut self) {
        self.stop.store(true, Relaxed);
        self.frames.store(false, Relaxed);
    }
}

impl App {
    pub fn speed_start(&mut self) {
        let stop = Arc::new(AtomicBool::new(false));
        let frames = Arc::new(AtomicBool::new(true));
        let (link, s) = (self.link.clone(), stop.clone());
        thread("speed", move || smooth_platform::speed::run(&s.clone(), |r| {
            if !s.load(Relaxed) {
                link.send(Msg::Speed(r));
            }
        }));
        let now = Instant::now();
        let mut height = Animated::new(self.st.speed.height.max(REST));
        height.go(now, FULL, self.motion.panel());
        self.st.speed = Speed { reading: Some(Reading::default()), height: height.value(now), ..Default::default() };
        self.speed = Some(Run { stop, frames: frames.clone(), height, needle: Animated::new(0.0), net: self.st.net.name.clone() });
        self.frames("speed frames", frames);
        self.dirty |= topic::VIEW;
    }
    /// Once in every picture on the screen, as long as something moves.
    pub fn frames(&self, name: &'static str, on: Arc<AtomicBool>) {
        let link = self.link.clone();
        thread(name, move || {
            while on.load(Relaxed) {
                if unsafe { DwmFlush() }.is_err() {
                    std::thread::sleep(Duration::from_millis(8));
                }
                link.send(Msg::Frame);
            }
        });
    }
    /// Somebody stopped it: nothing of it stays.
    pub fn speed_stop(&mut self) {
        let Some(run) = &mut self.speed else { return };
        run.stop.store(true, Relaxed);
        self.st.speed.last = self.st.speed.reading.take();
        self.speed_close();
    }
    fn speed_close(&mut self) {
        let spring = self.motion.panel();
        let Some(run) = &mut self.speed else { return };
        run.height.go(Instant::now(), REST, spring);
        run.needle.go(Instant::now(), 0.0, spring);
        self.dirty |= topic::VIEW;
    }
    pub fn speed_read(&mut self, r: Reading) {
        if self.panel() != Some(&What::Quick(Quick::Wifi)) || self.speed.as_ref().is_some_and(|run| run.net != self.st.net.name) {
            // Nobody is looking, or it would be of two networks.
            (self.speed, self.st.speed) = (None, Speed::default());
            return;
        }
        let spring = self.motion.follow();
        // One that was stopped may still have a word on its way.
        let Some(run) = self.speed.as_mut().filter(|run| !run.stop.load(Relaxed)) else { return };
        match r.phase {
            Phase::Done | Phase::Failed => {
                let net = run.net.clone();
                self.st.speed.last = self.st.speed.reading.take();
                self.st.speed.failed = r.phase == Phase::Failed;
                self.st.speed.result = (r.phase == Phase::Done).then_some((net, r));
                self.speed_close();
            }
            _ => {
                run.needle.go(Instant::now(), if r.phase == Phase::Up { r.up } else { r.down }, spring);
                self.st.speed.reading = Some(r);
                self.dirty |= topic::VIEW;
            }
        }
    }
    pub fn speed_frame(&mut self) {
        let Some(run) = &self.speed else { return };
        let now = Instant::now();
        (self.st.speed.height, self.st.speed.needle) = (run.height.value(now), run.needle.value(now));
        // Kept while it measures, gone once the box is shut and at rest.
        if self.st.speed.reading.is_none() && run.height.settled(now) {
            (self.speed, self.st.speed.last) = (None, None);
        }
        self.dirty |= topic::VIEW;
    }
}
