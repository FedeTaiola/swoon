//! A page of the companion. Under the sun there is one of three kinds of news, under a pill that has widened what it was
//! about. Plain rules on what is on this computer already; nobody is asked, nothing is sent.
use super::carta::Mezzo;
use super::trova::due;
use crate::state::*;
use crate::ui::g;
use smooth_compose::sea::Mood;

#[derive(Clone, Default)]
pub struct Idea {
    pub id: String,
    /// A word in the sky.
    pub sopra: &'static str,
    pub title: String,
    pub sub: String,
    /// The title is a number, and that is the news.
    pub number: bool,
    /// Its button; without a word there is none.
    pub yes: (&'static str, Act),
    /// The other button, where it is not «not now».
    pub no: Option<(&'static str, Act)>,
    pub mood: Mood,
    pub mezzo: Mezzo,
    pub piede: Piede,
    /// Its sign in the pill.
    pub segno: Option<char>,
}
/// Whose words they are.
#[derive(Clone, Default)]
pub enum Piede {
    #[default]
    Niente,
    Fonte(String),
    /// Claude has said it, in these words.
    Claude(String),
}

/// What the sun has risen for: the first that is true and was not seen today.
pub fn idea(st: &State) -> Option<Idea> {
    let all: [fn(&State) -> Option<Idea>; 3] = [crate::compagno::scena, versione, super::sapevi::consiglio];
    all.into_iter().filter_map(|f| f(st)).find(|i| st.cfg.alerts.not_now.get(&i.id) != Some(&st.today()))
}
/// There is a newer Swoon, and what it brings. Put off, it is told again tomorrow.
pub fn versione(st: &State) -> Option<Idea> {
    use smooth_core::release::Note;
    let u = &st.update;
    let r = u.newer().filter(|r| !u.busy() && u.refused != Some(r.version))?;
    // What a line of the notes begins with, up to where it explains itself.
    let breve = |t: &str| t.split_inclusive(['.', ':']).next().unwrap_or(t).trim_end_matches([':', '.']).to_string();
    let v: Vec<_> = r.notes.iter().filter_map(|n| if let Note::Item(t) = n { Some(breve(t)) } else { None }).filter(|t| t.chars().count() <= 34).zip([g::SUN, g::CHECK, g::BRUSH]).map(|(t, s)| (s, t)).collect();
    Some(Idea {
        id: "versione".into(),
        sopra: due("Novità", "News"),
        title: due("È uscito Swoon {}", "Swoon {} is out").replace("{}", &r.version.to_string()),
        yes: (due("Aggiorna", "Update"), Act::Update),
        mezzo: if v.is_empty() { Mezzo::Niente } else { Mezzo::Novita(v) },
        mood: Mood::Novita,
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::super::puntini::tests::alle;
    use super::*;
    #[test]
    fn the_sun_rises_for_news_and_only_once_a_day() {
        let mut st = alle(9, 0);
        assert!(idea(&st).is_none(), "nothing has happened: night");
        st.update = crate::render::new_version(true);
        let i = idea(&st).unwrap();
        assert_eq!((i.id.as_str(), i.mood), ("versione", Mood::Novita));
        assert!(matches!(&i.mezzo, Mezzo::Novita(v) if v.len() <= 3));
        st.cfg.alerts.not_now.insert(i.id, st.today());
        assert!(idea(&st).is_none(), "seen: the sun sets");
        st.now += 86400;
        assert!(idea(&st).is_some());
        st.update.refused = st.update.newer().map(|r| r.version);
        assert!(idea(&st).is_none(), "not one that did not start here");
    }
}
