//! The words of what is playing, from lrclib.net: asked only once they are switched on and somebody reads them.
use crate::app::{App, Tick};
use crate::jobs::{self, Msg};
use crate::state::{Quick, What};
use crate::views::topic;
use smooth_core::lyrics::{self, Line};
use smooth_motion::Animated;
use smooth_platform::util::thread;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Arc;
use std::time::{Duration, Instant};
use windows::Win32::Graphics::Dwm::DwmFlush;

/// What the opened music card shows besides the songs.
#[derive(Default)]
pub struct Words {
    /// The words are chosen instead of what comes next.
    pub tab: bool,
    /// The song they belong to.
    pub song: String,
    /// `None` while they are on their way, or when asking did not work.
    pub lines: Option<Vec<Line>>,
    pub failed: bool,
    /// Which line stands in the middle, on its way to the one that is sung.
    pub at: f32,
}

/// The lines gliding to their place.
pub struct Glide {
    at: Animated,
    alive: Arc<AtomicBool>,
}
impl Drop for Glide {
    fn drop(&mut self) {
        self.alive.store(false, Relaxed);
    }
}

impl App {
    /// Look at what is playing, and where it is.
    pub fn words(&mut self) {
        let open = self.panel() == Some(&What::Quick(Quick::Music)) && self.st.words.tab && self.st.cfg.general.lyrics;
        let Some(t) = self.st.track.as_ref().filter(|_| open) else {
            self.cancel(Tick::Words);
            self.glide = None;
            return;
        };
        let song = format!("{}\n{}", t.title, t.artist);
        let (now, playing, url) = (t.now(), t.playing, lyrics::address(&t.title, &t.artist, t.duration));
        if song != self.st.words.song {
            let w = &mut self.st.words;
            (w.song, w.lines, w.failed, w.at) = (song.clone(), None, false, 0.0);
            self.glide = None;
            match url {
                Some(url) => jobs::words(&self.link, song, url, t.duration),
                None => self.st.words.lines = Some(vec![]),
            }
            self.dirty |= topic::MEDIA | topic::VIEW;
        }
        let Some(lines) = &self.st.words.lines else { return };
        let to = lyrics::line_at(lines, now).unwrap_or(0) as f32;
        let next = lines.iter().find(|l| l.at > now).filter(|_| playing);
        match next {
            Some(l) => {
                let ms = ((l.at - now) * 1000.0) as u64 + 5;
                self.cancel(Tick::Words);
                self.after(Tick::Words, ms);
            }
            None => self.cancel(Tick::Words),
        }
        if self.glide.as_ref().map_or(self.st.words.at, |g| g.at.target()) != to {
            let spring = self.motion.follow();
            let from = self.st.words.at;
            let g = self.glide.get_or_insert_with(|| {
                let alive = Arc::new(AtomicBool::new(true));
                let (link, on) = (self.link.clone(), alive.clone());
                thread("words frames", move || {
                    while on.load(Relaxed) {
                        if unsafe { DwmFlush() }.is_err() {
                            std::thread::sleep(Duration::from_millis(8));
                        }
                        link.send(Msg::Frame);
                    }
                });
                Glide { at: Animated::new(from), alive }
            });
            g.at.go(Instant::now(), to, spring);
            self.words_frame();
        }
    }
    pub fn words_frame(&mut self) {
        let Some(g) = &self.glide else { return };
        let now = Instant::now();
        self.st.words.at = g.at.value(now);
        if g.at.settled(now) {
            self.glide = None;
        }
        self.dirty |= topic::VIEW;
    }
    pub fn words_came(&mut self, song: String, lines: Option<Vec<Line>>) {
        if song == self.st.words.song {
            (self.st.words.failed, self.st.words.lines) = (lines.is_none(), lines);
            self.dirty |= topic::VIEW;
            self.words();
        }
    }
}
