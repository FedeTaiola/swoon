//! The sea and the sun on the page of volume and light: they follow what is set by springs, and the waves swell
//! only while something moves. At rest nothing runs.
use crate::app::App;
use crate::state::{Quick, What};
use crate::views::{quick, topic};
use smooth_motion::{Animated, Spring};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Arc;
use std::time::Instant;

/// How it looks at this moment.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Look {
    /// How high the sea and the sun stand, from 0 to 1.
    pub level: [f32; 2],
    /// How much each is stirred, from 0 to 1.
    pub push: [f32; 2],
    pub phase: f32,
}
pub struct Tide {
    at: [Animated; 2],
    pub look: Look,
    last: Instant,
}
impl Tide {
    pub fn new(look: Look, now: Instant) -> Self {
        Tide { at: look.level.map(Animated::new), look, last: now }
    }
    pub fn go(&mut self, to: [f32; 2], spring: Option<Spring>, now: Instant) {
        for (a, to) in self.at.iter_mut().zip(to) {
            if a.target() != to {
                a.go(now, to, spring);
            }
        }
    }
    /// The next picture of it. Says whether another one is needed.
    pub fn step(&mut self, now: Instant) -> bool {
        let dt = (now - self.last).as_secs_f32().min(0.05);
        self.last = now;
        for (i, a) in self.at.iter().enumerate() {
            let (v, speed) = a.at(now);
            self.look.level[i] = v.clamp(0.0, 1.0);
            let p = &mut self.look.push[i];
            *p += ((speed.abs() * 0.8).min(1.0) - *p) * (1.0 - (-dt * 7.0).exp());
        }
        self.look.phase += dt * 9.0 * self.look.push[0].max(self.look.push[1]);
        let moves = self.at.iter().any(|a| !a.settled(now)) || self.look.push.iter().any(|p| *p > 0.01);
        if !moves {
            (self.look.level, self.look.push) = (self.at.map(|a| a.target()), [0.0; 2]);
        }
        moves
    }
}
/// One that runs, with the thread that asks for its pictures.
pub struct Run(Tide, Arc<AtomicBool>);
impl Drop for Run {
    fn drop(&mut self) {
        self.1.store(false, Relaxed);
    }
}

impl App {
    /// Before every painting: does it stand where it should?
    pub fn tide(&mut self) {
        let Some(ctx) = self.stage().filter(|_| self.panel() == Some(&What::Quick(Quick::Sound))) else {
            (self.tide, self.st.tide) = (None, None);
            return;
        };
        let to = quick::tides(&self.st, ctx);
        let now = Instant::now();
        // The page has just opened: both rise from the ground.
        let (look, spring) = self.st.tide.map_or((Look::default(), self.motion.panel()), |l| (l, self.motion.follow()));
        self.st.tide = Some(look);
        if self.tide.is_none() {
            if look.level == to {
                return;
            }
            let on = Arc::new(AtomicBool::new(true));
            self.frames("tide", on.clone());
            self.tide = Some(Run(Tide::new(look, now), on));
        }
        if let Some(run) = &mut self.tide {
            run.0.go(to, spring, now);
        }
    }
    pub fn tide_frame(&mut self) {
        let Some(run) = &mut self.tide else { return };
        let moves = run.0.step(Instant::now());
        self.st.tide = Some(run.0.look);
        if !moves {
            self.tide = None;
        }
        self.dirty |= topic::TIDE;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;
    #[test]
    fn it_arrives_swells_on_the_way_and_comes_to_rest() {
        let start = Instant::now();
        let spring = smooth_motion::Motion::default().follow();
        let mut t = Tide::new(Look::default(), start);
        t.go([0.62, 0.7], spring, start);
        let (mut most, mut jump, mut n) = (0f32, 0f32, 0);
        loop {
            n += 1;
            let was = t.look;
            let moves = t.step(start + Duration::from_millis(16 * n));
            most = most.max(t.look.push[0]);
            jump = jump.max((t.look.level[0] - was.level[0]).abs());
            assert!(n < 300, "it never rests");
            if !moves {
                break;
            }
        }
        assert_eq!((t.look.level, t.look.push), ([0.62, 0.7], [0.0; 2]));
        assert!(most > 0.2 && jump < 0.3, "{most} {jump}");
    }
}
