//! What the companion answers by itself: from the calendar, the screen time, the disk, the battery, the weather and the
//! limits of Claude, all of it on this computer already.
use super::carta::{Mezzo, Piede};
use super::idea::Idea;
use super::trova::due;
use crate::state::*;
use crate::ui::bytes;
use smooth_core::chiedi::{Domanda, Periodo};
use smooth_core::date::{minutes, Date};
use smooth_core::i18n::{capital, plural, span, weekday};
use smooth_core::quando::intende;

/// «Ask something else», on every answer.
pub fn altro() -> (&'static str, Act) {
    (due("Chiedi altro", "Ask something else"), Act::Comp(crate::compagno::Cosa::Lascia))
}
fn carta(title: String, sub: String, number: bool, fonte: &str) -> Idea {
    Idea { id: "risposta".into(), title, sub, number, no: Some(altro()), piede: Piede::Fonte(fonte.into()), ..Default::default() }
}
fn quando(day: Date, oggi: Date) -> String {
    match day.days() - oggi.days() {
        0 => due("oggi", "today").into(),
        1 => due("domani", "tomorrow").into(),
        _ => weekday(day.weekday()).to_string(),
    }
}
/// `None`: this computer does not know, for all that the question sounded like it.
pub fn risposta(st: &State, d: &Domanda) -> Option<Idea> {
    let oggi = st.today();
    let qui = |da: &str| format!("{da}, {}", due("qui sul PC", "here on the PC"));
    Some(match d {
        Domanda::Impegni(day) => {
            // What is over by now is of no interest.
            let v: Vec<_> = st.agenda(*day).into_iter().filter(|e| *day != oggi || e.1.max(e.0 + 1) > st.now).collect();
            let riga = |e: &(i64, i64, String, String, Option<usize>)| if e.0 <= day.at(0) { e.2.clone() } else { format!("{} {}", st.clock(minutes(e.0)), e.2) };
            let title = match v.len() {
                0 => due("Niente {}", "Nothing {}").replace("{}", &quando(*day, oggi)),
                1 => due("Una cosa {}", "One thing {}").replace("{}", &quando(*day, oggi)),
                n => due("{n} cose {}", "{n} things {}").replace("{n}", &n.to_string()).replace("{}", &quando(*day, oggi)),
            };
            let sub = if v.is_empty() { due("Il calendario è libero", "The calendar is free").to_string() } else { riga(&v[0]) };
            let resto = v.iter().skip(1).take(4).map(riga).collect::<Vec<_>>().join("\n");
            let mut c = carta(title, sub, false, &qui(due("Dal calendario", "From the calendar")));
            if !resto.is_empty() {
                c.mezzo = Mezzo::Testo(resto, None);
            }
            c
        }
        Domanda::Tempo(app, periodo) => {
            let nome = |id: &str| st.app_name(id);
            let conta = |da: Date, a: Date| -> i64 {
                (da.days()..=a.days())
                    .filter_map(|n| st.screen.days.get(&Date::from_days(n).key()))
                    .flatten()
                    .filter(|(id, _)| app.as_ref().is_none_or(|x| intende(x, &nome(id))))
                    .map(|x| *x.1)
                    .sum()
            };
            if let Some(x) = app {
                // Never seen here: then that was not what was meant.
                if !st.screen.days.values().flatten().any(|(id, _)| intende(x, &nome(id))) && !st.apps.iter().any(|a| intende(x, &a.name)) {
                    return None;
                }
            }
            let lunedi = oggi.add(-(oggi.weekday() as i64));
            let (secs, detto) = match periodo {
                Periodo::Oggi => (conta(oggi, oggi), due("oggi", "today").to_string()),
                Periodo::Ieri => (conta(oggi.add(-1), oggi.add(-1)), due("ieri", "yesterday").to_string()),
                Periodo::Settimana => {
                    let (ora, prima) = (conta(lunedi, oggi), conta(lunedi.add(-7), oggi.add(-7)));
                    let detto = match ora - prima {
                        _ if prima < 600 => due("da lunedì", "since Monday").to_string(),
                        d if d.abs() < 600 => due("come la settimana scorsa a quest'ora", "about as much as last week").into(),
                        d if d > 0 => due("{} più della settimana scorsa", "{} more than last week").replace("{}", &span(d)),
                        d => due("{} meno della settimana scorsa", "{} less than last week").replace("{}", &span(-d)),
                    };
                    (ora, detto)
                }
            };
            let cosa = app.as_ref().map_or(due("al PC", "at the PC").to_string(), |a| a.clone());
            carta(span(secs), capital(&format!("{cosa}, {detto}")), true, &qui(due("Dal tempo al PC", "From the screen time")))
        }
        Domanda::Spazio => {
            let (free, total) = st.disk?;
            carta(bytes(free), due("liberi su {}", "free of {}").replace("{}", &bytes(total)), true, &qui(due("Dal disco di Windows", "From the disk of Windows")))
        }
        Domanda::Batteria => {
            let fonte = qui(due("Dalla batteria", "From the battery"));
            match st.battery {
                None => carta(due("Qui non c'è batteria", "No battery here").into(), due("Il PC va solo a corrente", "This PC runs on the mains").into(), false, &fonte),
                Some(b) => {
                    let sub = match (b.plugged, b.minutes) {
                        (true, _) if b.charging => due("in carica", "charging").to_string(),
                        (true, _) => due("con la presa attaccata", "plugged in").into(),
                        (_, Some(m)) => due("ne hai ancora per {}", "good for another {}").replace("{}", &span(m as i64 * 60)),
                        _ => due("a batteria", "on battery").into(),
                    };
                    carta(smooth_core::i18n::percent(b.percent), sub, true, &fonte)
                }
            }
        }
        Domanda::Meteo(day) => {
            let w = st.weather.as_ref()?;
            let fonte = format!("{} {}", due("Dal meteo di", "From the weather of"), w.place);
            let gradi = |t: f32| format!("{}°", t.round() as i64);
            let (_, low, high, sky) = w.days.iter().find(|d| d.0 == *day)?;
            let cielo = super::home::phrase(*sky, true);
            let picco = w.hours.iter().map(|h| h.3 as i64).max().unwrap_or(0);
            let pioggia = if *day == oggi && picco >= 40 { format!(", {} {}%", due("pioggia fino al", "rain up to"), picco) } else { String::new() };
            let title = if *day == oggi { gradi(w.temp) } else { gradi(*high) };
            carta(title, capital(&format!("{}: {cielo}, {} / {}{pioggia}", quando(*day, oggi), gradi(*low), gradi(*high))), true, &fonte)
        }
        Domanda::Claude => {
            let u = st.claude.as_ref()?;
            let (hours, week) = (u.hours, u.week);
            let fine = |t: Option<i64>| t.map_or(String::new(), |t| format!(", {} {}", due("riparte alle", "back at"), st.clock(minutes(t))));
            let (n, t) = hours.or(week)?;
            let sub = match (hours, week) {
                (Some(_), Some((w, _))) => format!("{} {w}%{}", due("usato ora, in settimana", "used now, this week"), fine(t)),
                (Some(_), None) => format!("{}{}", due("usato ora", "used now"), fine(t)),
                _ => due("usato questa settimana", "used this week").into(),
            };
            carta(smooth_core::i18n::percent(n), sub, true, due("Da Claude Code, l'ultima volta che l'ho letto", "From Claude Code, as last read"))
        }
    })
}
/// It is for somebody else: may Claude have it? Says what leaves the computer.
pub fn chiede_claude(domanda: &str, testo: Option<String>) -> Idea {
    let breve = |s: &str| {
        let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
        if s.chars().count() > 90 { s.chars().take(90).collect::<String>() + "…" } else { s }
    };
    let esce = match &testo {
        Some(t) => format!("{}\n«{}»\n{}: «{}»", due("Escono dal PC la domanda", "The question leaves the PC"), breve(domanda), due("e questo testo", "and this text"), breve(t)),
        None => format!("{}\n«{}»", due("Esce dal PC solo la domanda:", "Only the question leaves the PC:"), breve(domanda)),
    };
    Idea {
        id: "claude?".into(),
        title: due("Lo chiedo a Claude?", "Shall I ask Claude?").into(),
        sub: due("Usa il tuo abbonamento", "It uses your subscription").into(),
        yes: (due("Chiedi", "Ask"), Act::Comp(crate::compagno::Cosa::Claude(domanda.into(), testo))),
        no: Some((due("No", "No"), Act::Comp(crate::compagno::Cosa::Lascia))),
        mezzo: Mezzo::Testo(esce, None),
        ..Default::default()
    }
}
/// How many notifications came while nobody was to be disturbed, and from whom.
pub fn arrivate(v: &[String]) -> String {
    let mut chi: Vec<&str> = vec![];
    v.iter().for_each(|n| if !chi.contains(&n.as_str()) { chi.push(n) });
    match v.len() {
        0 => due("Nessuna notifica nel frattempo", "No notifications meanwhile").into(),
        1 => format!("{} {}", due("È arrivata una notifica:", "One notification came:"), chi[0]),
        n if smooth_core::i18n::language_code() == "it" => format!("Sono arrivate {n} notifiche: {}", chi.join(", ")),
        n => format!("{}: {}", plural(n as u64, "notification", "notifications"), chi.join(", ")),
    }
}

#[cfg(test)]
mod tests {
    use super::super::puntini::tests::alle;
    use super::*;
    use smooth_core::store::OwnEvent;
    #[test]
    fn risponde_dai_dati_del_pc() {
        let mut st = alle(12, 0);
        let oggi = st.today();
        let dice = |st: &State, t: &str| smooth_core::chiedi::leggi(t, st.today()).and_then(|d| risposta(st, &d)).map(|i| (i.title, i.sub));
        let s = |a: &str, b: &str| Some((a.to_string(), b.to_string()));
        assert_eq!(dice(&st, "cosa ho domani?"), s("Nothing tomorrow", "The calendar is free"));
        st.own = vec![OwnEvent { title: "Lezione".into(), start: oggi.add(1).at(510) }, OwnEvent { title: "Finita".into(), start: oggi.at(480) }];
        assert_eq!(dice(&st, "cosa ho domani?"), s("One thing tomorrow", "8:30 Lezione"));
        assert_eq!(dice(&st, "impegni di oggi"), s("Nothing today", "The calendar is free"), "that one is over");
        st.names.insert("dv".into(), "DaVinci Resolve".into());
        st.screen.add(oggi, "dv", 7200);
        st.screen.add(oggi, "web", 600);
        st.screen.add(oggi.add(-7), "dv", 3600);
        assert_eq!(dice(&st, "quanto montaggio questa settimana?"), s("2h", "Montaggio, 1h more than last week"));
        assert_eq!(dice(&st, "quante ore al pc oggi"), s("2h 10m", "At the PC, today"));
        assert_eq!(dice(&st, "quanto pesa la luna"), None, "that is not an app");
        for t in ["quanto spazio ho", "che tempo fa", "quanto claude mi resta"] {
            assert_eq!(dice(&st, t), None, "not known yet");
        }
        assert_eq!(dice(&st, "batteria").unwrap().0, "No battery here");
    }
    #[test]
    fn dice_chi_ha_scritto() {
        assert_eq!(arrivate(&[]), "No notifications meanwhile");
        assert_eq!(arrivate(&["Olek".into()]), "One notification came: Olek");
        assert!(arrivate(&["Olek".into(), "Olek".into(), "Mail".into()]).ends_with(": Olek, Mail"));
    }
}
