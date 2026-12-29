//! Joins the dots: battery, weather, calendar and Windows each know a part, and only together they are news. Every rule
//! says which two it has put together. Where a part is missing nothing is said.
use super::carta::Piede;
use super::idea::Idea;
use super::trova::due;
use crate::compagno::Cosa;
use crate::state::*;
use crate::ui::g;
use smooth_core::date::minutes;
use smooth_core::feeds::Sky;
use smooth_core::i18n::span;

const HOUR: i64 = 3600;

pub fn puntino(st: &State) -> Option<Idea> {
    [presa, pioggia, riavvio].into_iter().filter_map(|f| f(st)).find(|i| st.cfg.alerts.not_now.get(&i.id) != Some(&st.today()))
}
/// What begins today from now on and has a time: start, end, title, place.
fn prossimi(st: &State) -> impl Iterator<Item = (i64, i64, String, String)> {
    let now = st.now;
    st.agenda(st.today()).into_iter().filter(move |e| e.0 >= now - 600 && minutes(e.0) != 0).map(|e| (e.0, e.1, e.2, e.3))
}
fn tra(st: &State, start: i64) -> String {
    match (start - st.now + 59) / 60 {
        m if m > 0 => due("Tra {}", "In {}").replace("{}", &span(m * 60)),
        _ => due("Adesso", "Now").into(),
    }
}
/// The battery, by what Windows expects of it, is empty before the next thing in the calendar ends.
fn presa(st: &State) -> Option<Idea> {
    let b = st.battery.filter(|b| !b.plugged)?;
    let resta = b.minutes? as i64;
    // Only the very next one: who knows whether there is a socket in between.
    let (start, end, title, _) = prossimi(st).next().filter(|e| e.0 - st.now <= 2 * HOUR)?;
    let dura = (end - start) / 60;
    if dura < 20 || resta >= dura {
        return None;
    }
    Some(Idea {
        id: format!("presa{start}"),
        title: span(resta * 60),
        sub: due("di batteria, e {} dura {n}", "of battery, and {} takes {n}").replace("{}", &title).replace("{n}", &span(dura * 60)),
        number: true,
        // In time to do something about it, and not at once.
        yes: (due("Ricordami la presa", "Remind me to plug in"), Act::Comp(Cosa::Presa((start - 20 * 60).max(st.now + 5 * 60), title))),
        piede: Piede::Perche([(g::BATTERY[(b.percent / 10).min(10) as usize], due("batteria", "battery")), (g::CALENDAR, due("calendario", "calendar"))]),
        forte: Some((g::BATTERY[2], due("Windows stima meno batteria di quanto dura l'impegno nel calendario.", "Windows expects less battery than the event in the calendar takes.").into())),
        ..Default::default()
    })
}
/// It is dry now and will rain when somebody has to go somewhere.
fn pioggia(st: &State) -> Option<Idea> {
    let w = st.weather.as_ref()?;
    let bagna = |h: &(u8, f32, Sky, f32)| h.3 >= 60.0 || matches!(h.2, Sky::Rain | Sky::Storm);
    // The first hour is the one the forecast was made in.
    let da = w.hours.first()?.0 as i64 * 60;
    let prima = st.now - (minutes(st.now) - da).rem_euclid(1440) * 60;
    let prima = prima - prima.rem_euclid(60);
    let ore: Vec<(i64, bool)> = w.hours.iter().enumerate().map(|(i, h)| (prima + i as i64 * HOUR, bagna(h))).collect();
    // An old forecast, or it is wet already and anybody can see that.
    if st.now - prima >= 3 * HOUR || ore.iter().any(|o| o.1 && o.0 <= st.now && st.now < o.0 + HOUR) {
        return None;
    }
    let (inizia, start, title) = prossimi(st).filter(|e| e.0 > st.now && !e.3.contains("://")).find_map(|(start, _, title, place)| {
        let va = !place.is_empty() || start - st.now <= HOUR;
        // It has to be raining on the way there.
        let via = ore.iter().any(|o| o.1 && o.0 < start && start - 1 < o.0 + HOUR);
        let inizia = ore.iter().find(|o| o.1 && o.0 > st.now && o.0 < start)?.0;
        (va && via && start - inizia <= 2 * HOUR && start - st.now <= 5 * HOUR).then_some((inizia, start, title))
    })?;
    let id = format!("pioggia{start}");
    Some(Idea {
        title: st.clock(minutes(inizia)),
        sub: due("inizia a piovere. Alle {t} hai {}", "it starts to rain. At {t} there is {}").replace("{t}", &st.clock(minutes(start))).replace("{}", &title),
        number: true,
        yes: (due("Va bene", "All right"), Act::NotNow(id.clone())),
        no: Some(("", Act::None)),
        piede: Piede::Perche([(g::CALENDAR, due("calendario", "calendar")), (g::CLOUD, due("meteo", "weather"))]),
        forte: Some((g::CLOUD, due("Il meteo dà pioggia poco prima di un impegno nel calendario.", "The forecast has rain shortly before an event in the calendar.").into())),
        id,
        ..Default::default()
    })
}
/// Windows waits to start again, and something is about to begin.
fn riavvio(st: &State) -> Option<Idea> {
    let (start, _, title, _) = prossimi(st).next().filter(|e| st.comp.riavvio && e.0 > st.now && e.0 - st.now <= 3 * HOUR)?;
    Some(Idea {
        id: format!("riavvio{start}"),
        title: due("Windows vuole riavviarsi", "Windows wants to restart").into(),
        sub: due("{t} hai {}", "{t} there is {}").replace("{t}", &tra(st, start)).replace("{}", &title),
        yes: (due("Scegli quando", "Choose when"), Act::Url("ms-settings:windowsupdate-restartoptions".into())),
        piede: Piede::Perche([(g::RESTART, "Windows"), (g::CALENDAR, due("calendario", "calendar"))]),
        forte: Some((g::RESTART, due("Un aggiornamento aspetta il riavvio e c'è un impegno vicino.", "An update waits for a restart and something is about to begin.").into())),
        ..Default::default()
    })
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use smooth_core::config::Config;
    use smooth_core::date::Date;
    use smooth_core::feeds::Weather;
    use smooth_core::ics::Event;
    use smooth_platform::power::Battery;

    pub fn alle(ora: i64, min: i64) -> State {
        let look = smooth_platform::util::SystemLook { dark: true, transparency: true, animations: true, h24: true, language: "en", accent: None };
        let mut st = State::new(Config::default(), look);
        st.now = Date::new(2026, 12, 29).at(ora * 60 + min);
        st
    }
    fn evento(st: &mut State, tra_min: i64, dura: i64, place: &str) {
        let start = st.now + tra_min * 60;
        st.events = vec![Event { title: "Lezione".into(), place: place.into(), start, end: start + dura * 60, ..Default::default() }];
    }
    fn dice(st: &State) -> Option<(String, String)> {
        puntino(st).map(|i| (i.title, i.sub))
    }
    #[test]
    fn la_batteria_non_basta_per_la_lezione() {
        let mut st = alle(9, 0);
        evento(&mut st, 40, 120, "");
        let b = Battery { percent: 30, charging: false, plugged: false, saver: false, minutes: Some(50) };
        assert!(dice(&st).is_none(), "no battery");
        st.battery = Some(b);
        assert_eq!(dice(&st), Some(("50m".into(), "of battery, and Lezione takes 2h".into())));
        for giusta in [Battery { plugged: true, ..b }, Battery { minutes: None, ..b }, Battery { minutes: Some(121), ..b }] {
            st.battery = Some(giusta);
            assert!(dice(&st).is_none(), "{giusta:?}");
        }
        st.battery = Some(b);
        evento(&mut st, 180, 120, "");
        assert!(dice(&st).is_none(), "too far away");
        st.events.clear();
        assert!(dice(&st).is_none());
    }
    #[test]
    fn piove_prima_di_uscire() {
        let mut st = alle(16, 29);
        evento(&mut st, 91, 60, "Palestra");
        let ore = |piove: &[u8]| (16..23).map(|h| (h, 8.0, if piove.contains(&h) { Sky::Rain } else { Sky::Cloudy }, 0.0)).collect();
        let tempo = |hours| Weather { temp: 8.0, feels: 8.0, wind: 0.0, humidity: 0.0, sky: Sky::Cloudy, day: true, hours, days: vec![], week: vec![], uv: None, air: None, sun: vec![], place: String::new() };
        assert!(dice(&st).is_none(), "no weather");
        st.weather = Some(tempo(ore(&[17, 18])));
        assert_eq!(dice(&st), Some(("17:00".into(), "it starts to rain. At 18:00 there is Lezione".into())));
        for altre in [&[][..], &[19], &[16, 17, 18]] {
            st.weather = Some(tempo(ore(altre)));
            assert!(dice(&st).is_none(), "{altre:?}");
        }
        st.weather = Some(tempo(ore(&[17, 18])));
        evento(&mut st, 91, 60, "");
        assert!(dice(&st).is_none(), "nowhere to go");
        evento(&mut st, 91, 60, "https://meet.example.com/x");
        assert!(dice(&st).is_none(), "from home");
        evento(&mut st, 91, 60, "Palestra");
        st.now += 4 * HOUR;
        assert!(dice(&st).is_none(), "an old forecast");
    }
    #[test]
    fn windows_vuole_riavviarsi_prima_di_una_riunione() {
        let mut st = alle(9, 0);
        evento(&mut st, 40, 30, "");
        assert!(dice(&st).is_none());
        st.comp.riavvio = true;
        assert_eq!(dice(&st), Some(("Windows wants to restart".into(), "In 40m there is Lezione".into())));
        let i = puntino(&st).unwrap();
        st.cfg.alerts.not_now.insert(i.id, st.today());
        assert!(dice(&st).is_none(), "put off");
        st.cfg.alerts.not_now.clear();
        st.events.clear();
        assert!(dice(&st).is_none(), "nothing near");
    }
}
