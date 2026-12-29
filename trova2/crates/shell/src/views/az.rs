//! Jumping to a letter in «All apps»: the letters that have an app stand at the right, barely seen. Near the
//! pointer they rise like a wave, the one under it large and blue; pressing or dragging takes the list there.
//! The letters are sprites, so the springs of the compositor carry them (`follow`).
use crate::state::*;
use crate::ui::*;
use smooth_core::{rect, Rect};

/// What the pointer is doing with the letters.
#[derive(Default)]
pub struct Az {
    /// Where the pointer or the keys are, from the top of the letters; none when the wave is down.
    pub y: Option<f32>,
    /// The button is down.
    pub held: bool,
    /// The letter whose apps stand out while the others give way.
    pub letter: Option<char>,
}

/// The size of a letter at rest.
const BOX: (f32, f32) = (16.0, 18.0);

/// The letter an app stands under: accents count as none, digits and signs share one.
pub fn letter(name: &str) -> char {
    match name.trim_start().chars().next().map(smooth_core::search::fold) {
        Some(c) if c.is_alphabetic() => c.to_uppercase().next().unwrap_or(c),
        _ => '#',
    }
}
/// The letters there are, in the order of the apps, each with the place of its first app.
pub fn letters<'a>(names: impl Iterator<Item = &'a str>) -> Vec<(char, usize)> {
    let mut out: Vec<(char, usize)> = vec![];
    for (i, n) in names.enumerate() {
        let l = letter(n);
        if !out.iter().any(|o| o.0 == l) {
            out.push((l, i));
        }
    }
    out
}
/// Which of `n` letters is at this height of a column `h` high.
pub fn at(n: usize, h: f32, y: f32) -> usize {
    ((y / (h / n.max(1) as f32)).floor().max(0.0) as usize).min(n.saturating_sub(1))
}
/// How far a letter rises for a pointer so far from it: 1 under it.
fn wave(d: f32) -> f32 {
    (-(d / 36.0).powi(2)).exp()
}

/// How far a tile `n` places from the first one of the letter has got, when the whole has got to `v`: near ones first.
pub fn cascade(v: f32, n: usize) -> f32 {
    let late = n.min(12) as f32 / 12.0 * 0.5;
    ((v - late) / (1.0 - late)).max(0.0)
}

/// The letters in the column `r`, as they stand for where the pointer is.
pub fn sprites(st: &State, r: Rect, all: &[(char, usize)]) -> Vec<Sprite> {
    let step = r.h / all.len().max(1) as f32;
    let chosen = st.az.y.map(|y| at(all.len(), r.h, y));
    all.iter()
        .enumerate()
        .map(|(i, &(l, _))| {
            let alt = (i as f32 + 0.5) * step;
            let d = st.az.y.map(|y| alt - y);
            let g = d.map_or(0.0, wave);
            let mine = chosen == Some(i);
            let k = 1.0 + if mine { 1.1 + if st.az.held { 0.35 } else { 0.0 } } else { 0.45 } * g;
            let (right, cy) = (r.right() - 8.0 - 20.0 * g, r.y + alt + 24.0 * d.unwrap_or(0.0) / 36.0 * g);
            let alpha = 0.55 + 0.45 * (g * 1.4).min(1.0);
            Sprite { key: format!("az:{l}"), r: rect(right - BOX.0, cy - BOX.1 / 2.0, BOX.0, BOX.1), draw: Drawn::Az(l, mine, k, alpha), magnify: false, tilt: 0.0 }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_near_ones_go_first_and_all_arrive() {
        assert!(cascade(0.4, 0) > cascade(0.4, 5) && cascade(0.4, 5) > cascade(0.4, 12));
        assert_eq!((cascade(0.0, 3), cascade(1.0, 0), cascade(1.0, 40)), (0.0, 1.0, 1.0));
    }
    #[test]
    fn only_the_letters_that_have_an_app() {
        let names = ["7-Zip", "Ärger", "Audacity", "Calcolatrice", "calendario", "Écran", "微信"];
        assert_eq!(letters(names.into_iter()), [('#', 0), ('A', 1), ('C', 3), ('E', 5), ('微', 6)]);
        assert_eq!((at(4, 100.0, -5.0), at(4, 100.0, 26.0), at(4, 100.0, 500.0), at(0, 100.0, 3.0)), (0, 1, 3, 0));
    }
}
