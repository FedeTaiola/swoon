//! What opens in place, or fades, by a spring: each thing has a name and a value from 0 to 1. The list it
//! stands in is painted anew for every step (`Tick::Frame`), and only while something moves.
use smooth_motion::{Animated, Spring};
use std::time::Instant;

#[derive(Default)]
pub struct Unfold(Vec<(String, Animated)>);

impl Unfold {
    pub fn go(&mut self, key: &str, to: f32, spring: Option<Spring>, now: Instant) {
        let n = self.0.iter().position(|x| x.0 == key).unwrap_or_else(|| {
            self.0.push((key.into(), Animated::new(0.0)));
            self.0.len() - 1
        });
        self.0[n].1.go(now, to, spring);
    }
    /// Open this one, or close it if it is open. Of those whose names begin with `ev:` only one is open.
    pub fn one(&mut self, key: &str, spring: Option<Spring>, now: Instant) {
        let to = if self.open(key) { 0.0 } else { 1.0 };
        for (_, a) in self.0.iter_mut().filter(|x| x.0.starts_with("ev:")) {
            a.go(now, 0.0, spring);
        }
        self.go(key, to, spring, now);
    }
    /// Where it is headed.
    pub fn open(&self, key: &str) -> bool {
        self.0.iter().any(|x| x.0 == key && x.1.target() > 0.0)
    }
    pub fn value(&self, key: &str) -> f32 {
        self.0.iter().find(|x| x.0 == key).map_or(0.0, |x| x.1.value(Instant::now()).max(0.0))
    }
    pub fn moving(&self, now: Instant) -> bool {
        self.0.iter().any(|x| !x.1.settled(now))
    }
    pub fn tidy(&mut self, now: Instant) {
        self.0.retain(|x| x.1.target() > 0.0 || !x.1.settled(now));
    }
    pub fn clear(&mut self) {
        self.0.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_event_is_open_at_a_time() {
        let (mut u, now) = (Unfold::default(), Instant::now());
        u.go("az", 1.0, None, now);
        u.one("ev:a", None, now);
        u.one("ev:b", None, now);
        assert_eq!((u.open("ev:a"), u.open("ev:b"), u.open("az")), (false, true, true));
        u.one("ev:b", None, now);
        u.tidy(now);
        assert_eq!((u.open("ev:b"), u.value("az")), (false, 1.0));
    }
}
