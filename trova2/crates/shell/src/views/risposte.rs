//! What the companion answers by itself: from the calendar, the screen time, the disk, the battery, the weather and the
//! limits of Claude, all of it on this computer already. The first line is the answer to what was asked; the picture
//! below shows why. Below: how a conversation is laid out, with the words of the user in bubbles on the right and those
//! of the companion beside its sun.
use super::assist::{mark, parla_scrivi, tasto, BUTTON, PAD, W};
use super::carta::Mezzo;
use super::figure::{altezza, figura, Figura, Riga};
use super::idea::{Idea, Piede};
use super::trova::due;
use crate::compagno::Cosa;
use crate::state::*;
use crate::ui::*;
use smooth_compose::painter::Shared;
use smooth_compose::sea::{Mood, Voce};
use smooth_core::chiedi::{Cielo, Domanda, Parte, Periodo};
use smooth_core::color::{Color, Palette};
use smooth_core::config::Chi;
use smooth_core::date::{minutes, Date};
use smooth_core::feeds::Sky;
use smooth_core::i18n::{capital, long_date, percent, span, weekday};
use smooth_core::quando::intende;
use smooth_core::tavolozza::*;
use smooth_core::{rect, Rect};

/// From this chance on it is said to rain.
pub const PIOVE: f32 = 40.0;
/// So many things of a day are shown.
const RIGHE: usize = 5;

/// No second button.
pub fn niente() -> (&'static str, Act) {
    ("", Act::None)
}
fn carta(title: String, sub: String, figure: Vec<Figura>) -> Idea {
    Idea { id: "risposta".into(), title, sub, no: Some(niente()), mezzo: Mezzo::Figure(figure), ..Default::default() }
}
fn quando(day: Date, oggi: Date) -> String {
    match day.days() - oggi.days() {
        0 => due("oggi", "today").into(),
        1 => due("domani", "tomorrow").into(),
        _ => weekday(day.weekday()).to_string(),
    }
}
fn it() -> bool {
    smooth_core::i18n::language_code() == "it"
}
/// `the 66%`: in Italian the article hangs on the number.
fn il(n: i64) -> String {
    match n {
        _ if !it() => percent(n),
        0 => "lo 0%".into(),
        1 | 8 | 11 | 80..=89 => format!("l'{}", percent(n)),
        _ => format!("il {}", percent(n)),
    }
}
fn al(n: i64) -> String {
    match il(n) {
        s if !it() => s,
        s if s.starts_with("il ") => s.replacen("il ", "al ", 1),
        s => format!("al{s}"),
    }
}
/// `dalle 14`, `dall'1`; and `alle`, `verso le`.
fn ora(st: &State, prima: [&str; 3], h: u8) -> String {
    let t = st.clock(h as i64 % 24 * 60).replace(":00", "");
    match h % 24 {
        _ if !it() => format!("{} {t}", prima[2]),
        1 | 13 if t.starts_with("1 ") || t == "1" => format!("{}{t}", prima[1]),
        _ => format!("{} {t}", prima[0]),
    }
}
const DALLE: [&str; 3] = ["dalle", "dall'", "from"];
const ALLE: [&str; 3] = ["alle", "all'", "to"];
const VERSO: [&str; 3] = ["verso le", "verso l'", "around"];

// The calendar.

struct Cosa1 {
    da: i64,
    a: i64,
    tutto: bool,
    titolo: String,
    posto: String,
    col: Color,
}
fn cose(st: &State, day: Date) -> Vec<Cosa1> {
    let (a, b) = (day.at(0), day.add(1).at(0));
    let mut v: Vec<Cosa1> = st
        .events
        .iter()
        .filter(|e| e.start < b && e.end.max(e.start + 1) > a)
        .map(|e| Cosa1 { da: e.start.max(a), a: e.end, tutto: e.all_day || e.start < a && e.end >= b, titolo: e.title.clone(), posto: e.place.clone(), col: if e.color == 0 { AZZURRO } else { smooth_core::color::rgb(e.color) } })
        .collect();
    v.extend(st.own.iter().filter(|e| e.start >= a && e.start < b).map(|e| Cosa1 { da: e.start, a: e.start, tutto: false, titolo: e.title.clone(), posto: String::new(), col: AZZURRO }));
    v.sort_by(|x, y| (!x.tutto, x.da, &x.titolo).cmp(&(!y.tutto, y.da, &y.titolo)));
    // What is over by now is of no interest.
    v.retain(|e| day != st.today() || e.tutto || e.a.max(e.da + 1) > st.now);
    v
}
fn righe(st: &State, v: &[Cosa1], day: Date, cerca: Option<&str>) -> Vec<Riga> {
    let mut fine = i64::MAX;
    v.iter()
        .map(|e| {
            let fino = if e.tutto {
                due("tutto il giorno", "all day").to_string()
            } else if e.a <= e.da {
                String::new()
            } else if e.a > day.add(1).at(0) {
                due("fino a {}", "until {}").replace("{}", weekday(Date::of(e.a).weekday()))
            } else {
                due("fino alle {}", "until {}").replace("{}", &st.clock(minutes(e.a)))
            };
            // An address of a call says nothing.
            let posto = if e.posto.contains("://") { "" } else { e.posto.split(['\n', ',']).next().unwrap_or("").trim() };
            let sotto = [posto, &fino].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ");
            let ore = if e.tutto || fine == i64::MAX { 0 } else { (e.da - fine) / 3600 };
            if !e.tutto {
                fine = e.a.max(e.da).max(if fine == i64::MAX { 0 } else { fine });
            }
            Riga { ora: if e.tutto { String::new() } else { st.clock(minutes(e.da)) }, titolo: e.titolo.clone(), sotto: capital(&sotto), col: e.col, spenta: cerca.is_some_and(|c| !trova(c, e)), libere: if ore >= 2 { ore } else { 0 } }
        })
        .collect()
}
fn trova(cerca: &str, e: &Cosa1) -> bool {
    intende(cerca, &e.titolo) || intende(cerca, &e.posto)
}
fn alle(st: &State, e: &Cosa1) -> String {
    due("alle {}", "at {}").replace("{}", &st.clock(minutes(e.da)))
}
fn impegni(st: &State, d: &Domanda, day: Date, cerca: Option<&str>) -> Idea {
    let (oggi, v) = (st.today(), cose(st, day));
    let data = capital(&long_date(day));
    let giorni = Figura::Giorni(day, |g, _| Domanda::Impegni(g, None), Box::new(d.clone()));
    // A day as full as this is better seen in the calendar.
    let mostra = |v: Vec<Riga>| {
        let resto = v.len().saturating_sub(RIGHE);
        let mut f = vec![Figura::Giornata(v.into_iter().take(RIGHE).collect())];
        if resto > 0 {
            f.push(Figura::Scelte(vec![(if resto == 1 { due("E un'altra", "And one more").into() } else { due("E altre {}", "And {} more").replace("{}", &resto.to_string()) }, Act::Open(What::Home))]));
        }
        f
    };
    if let Some(cerca) = cerca {
        let mut f = mostra(righe(st, &v, day, Some(cerca)));
        return match v.iter().find(|e| trova(cerca, e)) {
            Some(e) => {
                let title = if e.tutto { due("Sì, tutto il giorno", "Yes, all day").into() } else { format!("{} {}", due("Sì,", "Yes,"), alle(st, e)) };
                carta(title, data, f)
            }
            None => {
                // The calendar may call it something else: the day is there to look at.
                f = mostra(righe(st, &v, day, None));
                let sub = if v.is_empty() { due("Il calendario è libero", "The calendar is free").to_string() } else { due("Ecco cosa c'è {}", "This is what there is {}").replace("{}", &quando(day, oggi)) };
                if v.is_empty() {
                    f = vec![giorni];
                }
                carta(due("«{}» non la trovo", "I cannot find “{}”").replace("{}", cerca), sub, f)
            }
        };
    }
    let prima = v.iter().find(|e| !e.tutto);
    let quante = match v.len() {
        1 => due("Una cosa", "One thing").to_string(),
        n if it() && (2..=5).contains(&n) => ["Due", "Tre", "Quattro", "Cinque"][n - 2].to_string() + " cose",
        n => due("{} cose", "{} things").replace("{}", &n.to_string()),
    };
    match prima {
        _ if v.is_empty() => {
            let poi = (1..14).map(|n| day.add(n)).find_map(|g| Some((g, cose(st, g).into_iter().next()?)));
            let title = if day == oggi { due("Niente per oggi", "Nothing left today") } else { due("Giornata libera", "A free day") }.to_string();
            match poi {
                Some((g, e)) => carta(title, due("La prossima cosa è {}", "The next thing is {}").replace("{}", &if g.days() - oggi.days() < 7 { quando(g, oggi) } else { long_date(g) }), vec![Figura::Giornata(righe(st, &[e], g, None)), giorni]),
                None => carta(title, data, vec![giorni]),
            }
        }
        Some(e) => {
            let da = if v.len() == 1 { alle(st, e) } else { due("dalle {}", "from {}").replace("{}", &st.clock(minutes(e.da))) };
            let fine = v.iter().filter(|e| !e.tutto).map(|e| e.a).max().filter(|a| v.len() > 1 && *a > e.da && *a < day.add(1).at(0));
            let sub = fine.map_or(data.clone(), |a| format!("{data}, {}", due("finisci alle {}", "done at {}").replace("{}", &st.clock(minutes(a)))));
            let mut f = mostra(righe(st, &v, day, None));
            f.push(giorni);
            carta(format!("{quante}, {da}"), sub, f)
        }
        None => {
            let mut f = mostra(righe(st, &v, day, None));
            f.push(giorni);
            carta(format!("{quante}, {}", due("tutto il giorno", "all day")), data, f)
        }
    }
}

// The weather.

/// When it rains, in words. `v`: hour after hour.
fn piove(st: &State, v: &[(u8, f32)]) -> Option<String> {
    let bagna = |x: &(u8, f32)| x.1 >= PIOVE;
    let (a, b) = (v.iter().position(bagna)?, v.iter().rposition(bagna)?);
    let asciutte = v[a..=b].iter().filter(|x| !bagna(x)).count();
    Some(match () {
        _ if a == 0 && b + 1 == v.len() && asciutte == 0 => due("per tutto il tempo", "all the time").into(),
        _ if a == b => ora(st, VERSO, v[a].0),
        _ if asciutte > 0 => format!("{} {}", due("a tratti", "now and then"), ora(st, DALLE, v[a].0)),
        _ if b + 1 == v.len() => format!("{}{}", ora(st, DALLE, v[a].0), due(" in poi", " on")),
        _ => format!("{} {}", ora(st, DALLE, v[a].0), ora(st, ALLE, v[b].0 + 1)),
    })
}
fn meteo(st: &State, d: &Domanda, day: Date, cosa: Cielo, parte: Parte) -> Option<Idea> {
    let w = st.weather.as_ref()?;
    let oggi = st.today();
    let i = w.days.iter().position(|d| d.0 == day)?;
    let (_, low, high, sky) = w.days[i];
    // Today counts from now on; of another day the night is left out unless asked for.
    let ore: Vec<_> = if day == oggi {
        let v: Vec<_> = w.hours.iter().skip_while(|h| !parte.ha(h.0)).take_while(|h| parte.ha(h.0)).copied().collect();
        v.into_iter().take(12).collect()
    } else {
        w.week.get(i).into_iter().flatten().filter(|h| parte.ha(h.0) && (h.0 >= 6 || parte == Parte::Notte)).copied().collect()
    };
    let pioggia: Vec<(u8, f32)> = ore.iter().map(|h| (h.0, h.3)).collect();
    let picco = pioggia.iter().copied().fold((0, 0.0), |m: (u8, f32), x| if x.1 > m.1 { x } else { m });
    let gradi = |t: f32| format!("{}°", t.round() as i64);
    let detto = match parte {
        Parte::Tutto => quando(day, oggi),
        p => {
            let n = match p {
                Parte::Mattina => due("mattina", "morning"),
                Parte::Pomeriggio => due("pomeriggio", "afternoon"),
                Parte::Sera => due("sera", "evening"),
                _ => due("notte", "night"),
            };
            format!("{} {n}", quando(day, oggi))
        }
    };
    let detto = capital(&detto);
    let bagna = piove(st, &pioggia);
    let cielo = super::home::phrase(sky, true);
    let giorni = || Figura::Giorni(day, |g, d| if let Domanda::Meteo(_, c, _) = d { Domanda::Meteo(g, *c, Parte::Tutto) } else { d.clone() }, Box::new(d.clone()));
    let curva = || Figura::Gradi(ore.iter().map(|h| (h.0, h.1)).collect(), sky);
    let quanto = due("fino {}", "up to {}").replace("{}", &al(picco.1.round() as i64));
    // Two hours at least make a picture.
    let barre = |mut f: Vec<Figura>| {
        if pioggia.len() > 1 {
            f.insert(0, Figura::Pioggia(pioggia.clone()));
        }
        f
    };
    Some(match cosa {
        Cielo::Piove | Cielo::Ombrello => {
            let ombrello = cosa == Cielo::Ombrello;
            let f = barre(if parte == Parte::Tutto { vec![giorni()] } else { vec![] });
            let forse = format!("{detto}, {} {}", due("al massimo", "at most"), percent(picco.1.round() as i64));
            match bagna {
                Some(q) if ombrello => carta(due("Sì, portalo", "Yes, take it").into(), format!("{} {q}, {quanto}", due("Piove", "Rain")), f),
                Some(q) => carta(format!("{} {q}", due("Sì,", "Yes,")), format!("{detto}, {} {quanto}", due("pioggia", "rain")), f),
                None if pioggia.is_empty() && matches!(sky, Sky::Rain | Sky::Storm) => carta(due("Sì, è prevista", "Yes, it is forecast").into(), detto, f),
                None if picco.1 >= 20.0 => carta(if ombrello { due("Meglio averlo", "Better take it") } else { due("Probabilmente no", "Probably not") }.into(), format!("{forse}, {}", ora(st, VERSO, picco.0)), f),
                None => carta(if ombrello { due("No, lascialo a casa", "No, leave it at home") } else { due("No, resta asciutto", "No, it stays dry") }.into(), forse, f),
            }
        }
        Cielo::Neve => {
            let neve: Vec<(u8, f32)> = ore.iter().map(|h| (h.0, if h.2 == Sky::Snow { 100.0 } else { 0.0 })).collect();
            let title = match piove(st, &neve) {
                Some(q) => format!("{} {q}", due("Sì,", "Yes,")),
                None if ore.is_empty() && sky == Sky::Snow => due("Sì, è prevista", "Yes, it is forecast").into(),
                None => due("No, niente neve", "No, no snow").to_string(),
            };
            carta(title, format!("{detto}, {} {} {} {}", due("da", "from"), gradi(low), due("a", "to"), gradi(high)), if ore.len() > 1 { vec![curva(), giorni()] } else { vec![giorni()] })
        }
        Cielo::Tempo => {
            let (title, sub) = if day == oggi {
                (gradi(w.temp), format!("{}{}", super::home::phrase(w.sky, w.day), bagna.map_or(String::new(), |q| format!(". {} {q}", due("Piove", "Rain")))))
            } else {
                // Rain says more than the word for the sky.
                let cielo = bagna.map_or_else(|| format!(": {}", cielo.to_lowercase()), |q| format!(" {} {q}", due("piove", "rain")));
                (gradi(high), format!("{detto}{cielo}, {} {}", due("minima", "low"), gradi(low)))
            };
            let f = if ore.len() > 1 { vec![Figura::Gradi(ore.iter().map(|h| (h.0, h.1)).collect(), if day == oggi { w.sky } else { sky })] } else { vec![] };
            Idea { number: true, ..carta(title, sub, f) }
        }
    })
}

// The time at the computer.

fn tempo(st: &State, app: Option<&str>, periodo: Periodo) -> Option<Idea> {
    let oggi = st.today();
    let nome = |id: &str| st.app_name(id);
    let conta = |da: Date, a: Date| -> i64 {
        (da.days()..=a.days())
            .filter_map(|n| st.screen.days.get(&Date::from_days(n).key()))
            .flatten()
            .filter(|(id, _)| app.is_none_or(|x| intende(x, &nome(id))))
            .map(|x| *x.1)
            .sum()
    };
    if let Some(x) = app {
        // Never seen here: then that was not what was meant.
        if !st.screen.days.values().flatten().any(|(id, _)| intende(x, &nome(id))) && !st.apps.iter().any(|a| intende(x, &a.name)) {
            return None;
        }
    }
    // Its own name where only one is meant, or else the word that was used: «montaggio».
    let chi = app.map(|x| {
        let mut v: Vec<String> = st.screen.days.values().flatten().map(|(id, _)| nome(id)).filter(|n| intende(x, n)).collect();
        v.sort();
        v.dedup();
        if v.len() == 1 && smooth_core::quando::piano(&v[0]).contains(&smooth_core::quando::piano(x)) { v.remove(0) } else { capital(x) }
    });
    let lunedi = oggi.add(-(oggi.weekday() as i64));
    let giorno = |d: Date| conta(d, d);
    let settimana = || Figura::Settimana(std::array::from_fn(|i| giorno(lunedi.add(i as i64))), std::array::from_fn(|i| giorno(lunedi.add(i as i64 - 7))));
    let (day, altro) = if periodo == Periodo::Ieri { (oggi.add(-1), oggi) } else { (oggi, oggi.add(-1)) };
    let (secs, sub) = match periodo {
        Periodo::Settimana => {
            let (ora, prima) = (conta(lunedi, oggi), conta(lunedi.add(-7), oggi.add(-7)));
            let detto = match ora - prima {
                _ if prima < 600 => due("da lunedì", "since Monday").to_string(),
                d if d.abs() < 600 => due("come la scorsa", "about as much as last week").into(),
                d if d > 0 => due("{} più della scorsa", "{} more than last week").replace("{}", &span(d)),
                d => due("{} meno della scorsa", "{} less than last week").replace("{}", &span(-d)),
            };
            (ora, chi.as_ref().map_or(capital(&detto), |c| format!("{c}, {detto}")))
        }
        _ => {
            let top = st.screen.top(day, 1);
            let sub = match (&chi, top.first()) {
                (None, Some((id, _))) => due("Più di tutto {}", "Mostly {}").replace("{}", &nome(id)),
                (None, None) => String::new(),
                (Some(c), _) => {
                    let s = giorno(altro);
                    let s = if s < 60 { due("niente", "nothing").into() } else { span(s) };
                    let q = capital(&quando(altro, oggi)).replace(&capital(weekday(altro.weekday())), due("Ieri", "Yesterday"));
                    if giorno(day) < 60 { format!("{q} {s}") } else { format!("{c}. {q} {s}") }
                }
            };
            (giorno(day), sub)
        }
    };
    if secs < 60 {
        let quando = match periodo {
            Periodo::Oggi => due("oggi", "today"),
            Periodo::Ieri => due("ieri", "yesterday"),
            Periodo::Settimana => due("questa settimana", "this week"),
        };
        let title = format!("{} {} {quando}", due("Niente", "No"), chi.as_deref().unwrap_or(due("PC", "PC")));
        return Some(carta(title, if periodo == Periodo::Settimana { String::new() } else { sub }, vec![settimana()]));
    }
    let figura = if app.is_some() || periodo == Periodo::Settimana {
        settimana()
    } else {
        let v = st.screen.top(day, 4);
        let most = v.first().map_or(1, |a| a.1.max(1)) as f32;
        Figura::Barre(v.iter().filter(|a| a.1 >= 60).map(|(id, s)| (nome(id), span(*s), *s as f32 / most)).collect())
    };
    Some(Idea { number: true, ..carta(span(secs), sub, vec![figura]) })
}

// The computer.

/// `88 GB`, not `88,0 GB`.
fn tondi(n: u64) -> String {
    bytes(n).replace(",0 ", " ").replace(".0 ", " ")
}
/// How much is recorded in a second: a good film in Full HD, sound included.
const AL_SECONDO: u64 = 2_500_000;
fn spazio(st: &State, pieno: bool) -> Option<Idea> {
    let (free, total) = st.disk?;
    let poco = st.disk_full();
    let title = match (pieno, poco) {
        (true, true) => due("Quasi, restano {}", "Nearly, {} are left"),
        (true, false) => due("No, restano {}", "No, {} are left"),
        _ => due("{} liberi", "{} free"),
    };
    let min = (free / AL_SECONDO / 60) as i64;
    let video = match min / 60 {
        0 => due("{} minuti", "{} minutes").replace("{}", &min.to_string()),
        1 => due("un'ora", "one hour").into(),
        h => due("{} ore", "{} hours").replace("{}", &h.to_string()),
    };
    let usati = total.saturating_sub(free);
    let vasca = Figura::Vasca(usati as f32 / total.max(1) as f32, due("{} occupati", "{} taken").replace("{}", &tondi(usati)), due("{} in tutto", "{} in all").replace("{}", &tondi(total)));
    let ci_sta = if min / 60 == 1 { due("Ci sta circa {} di video", "Room for about {} of film") } else { due("Ci stanno circa {} di video", "Room for about {} of film") };
    let mut c = carta(title.replace("{}", &tondi(free)), ci_sta.replace("{}", &video), vec![vasca]);
    if poco {
        c.yes = (due("Fai spazio", "Free up space"), Act::Url("ms-settings:storagesense".into()));
    }
    Some(c)
}
fn batteria(st: &State) -> Idea {
    let Some(b) = st.battery else {
        return carta(due("Qui non c'è batteria", "No battery here").into(), due("Il PC va solo a corrente", "This PC runs on the mains").into(), vec![]);
    };
    let n = b.percent as i64;
    let (title, sub) = match (b.plugged, b.minutes) {
        (true, _) if n >= 100 => (due("È carica", "It is full").to_string(), due("Puoi staccare la presa", "You can unplug it").to_string()),
        (true, _) if b.charging => (due("Si sta caricando", "It is charging").into(), due("È {}", "It is at {}").replace("{}", &al(n))),
        (true, _) => (due("Sei attaccato alla presa", "It is plugged in").into(), due("È {} e non si carica", "At {}, not charging").replace("{}", &al(n))),
        (_, Some(m)) => (due("Fino alle {}", "Until {}").replace("{}", &st.clock(minutes(st.now + m as i64 * 60))), due("Ancora {}, con {}", "Another {}, with {}").replacen("{}", &span(m as i64 * 60), 1).replacen("{}", &il(n), 1)),
        _ => (due("È {}", "It is at {}").replace("{}", &al(n)), due("Windows non sa ancora per quanto", "Windows cannot say for how long yet").into()),
    };
    carta(title, sub, vec![Figura::Carica(n as f32 / 100.0)])
}
fn claude(st: &State) -> Option<Idea> {
    let u = st.claude.as_ref()?;
    // Past its hour it has started again since it was read.
    let resta = |(n, t): (_, Option<i64>)| if t.is_some_and(|t| t <= st.now) { (100, None) } else { ((100 - n as i64).max(0), t) };
    let riga = |nome: &str, (n, t): (i64, Option<i64>), giorno: bool| {
        let quando = t.map_or(String::new(), |t| format!(", {} {}", due("riparte", "back"), if giorno && Date::of(t) != st.today() { weekday(Date::of(t).weekday()).into() } else { due("alle {}", "at {}").replace("{}", &st.clock(minutes(t))) }));
        (nome.to_string(), format!("{}{quando}", percent(n)), n as f32 / 100.0)
    };
    let (ore, sett) = (u.hours.map(resta), u.week.map(resta));
    // Whichever is nearly gone is what counts.
    let n = match (ore, sett) {
        (Some(a), Some(b)) if b.0 < 10 => a.0.min(b.0),
        (Some(a), _) => a.0,
        (_, b) => b?.0,
    };
    let title = if n == 0 { due("È finito", "It is used up").into() } else { due("Ti resta {}", "You have {} left").replace("{}", &il(n)) };
    let v = [ore.map(|x| riga(due("Adesso", "Now"), x, false)), sett.map(|x| riga(due("Settimana", "This week"), x, true))];
    Some(carta(title, String::new(), vec![Figura::Barre(v.into_iter().flatten().collect())]))
}

/// `None`: this computer does not know, for all that the question sounded like it.
pub fn risposta(st: &State, d: &Domanda) -> Option<Idea> {
    match d {
        Domanda::Impegni(day, cerca) => Some(impegni(st, d, *day, cerca.as_deref())),
        Domanda::Tempo(app, periodo) => tempo(st, app.as_deref(), *periodo),
        Domanda::Spazio(pieno) => spazio(st, *pieno),
        Domanda::Batteria => Some(batteria(st)),
        Domanda::Meteo(day, cosa, parte) => meteo(st, d, *day, *cosa, *parte),
        Domanda::Claude => claude(st),
    }
}

/// How much of Claude is left has to be asked for first.
pub fn guarda() -> Idea {
    Idea { id: PENSA.into(), title: due("Guardo quanto resta", "Looking how much is left").into(), ..Default::default() }
}

/// Things the computer has by the name that was written.
pub fn intendi(v: Vec<(String, Act)>) -> Idea {
    carta(due("Cerchi questo?", "Do you mean this?").into(), String::new(), vec![Figura::Scelte(v)])
}
pub fn conto(r: &str) -> Idea {
    Idea { number: true, yes: (due("Copia", "Copy"), Act::Copy(r.replace(' ', ""))), ..carta(r.into(), String::new(), vec![]) }
}
/// What is worth knowing of each before one is chosen.
pub fn come(chi: Chi) -> &'static str {
    match chi {
        Chi::ClaudeCode => due("Risponde qui", "Answers here"),
        Chi::DuckAi => due("Senza account", "No account"),
        Chi::ChatGpt => due("Nel browser", "In the browser"),
        Chi::Gemini | Chi::Copilot | Chi::Claude => due("La domanda si incolla", "You paste it"),
    }
}
/// Whoever is thinking has this page to itself.
pub const PENSA: &str = "pensa";
pub fn pensa() -> Idea {
    Idea { id: PENSA.into(), title: due("Sto chiedendo a Claude", "Asking Claude").into(), ..Default::default() }
}
/// The question is not lost.
pub fn claude_tace(domanda: String, testo: Option<String>) -> Idea {
    Idea { yes: (due("Riprova", "Try again"), Act::Comp(Cosa::Claude(domanda, testo))), ..carta(due("Claude non risponde", "Claude does not answer").into(), due("Controlla Internet e riprova", "Check the Internet and try again").into(), vec![]) }
}
pub fn niente_testo(domanda: &str) -> Idea {
    Idea { yes: (due("Riprova", "Try again"), Act::Comp(Cosa::Chiedi(domanda.into()))), ..carta(due("Non c'è testo copiato", "No text was copied").into(), due("Copia qualcosa con Ctrl + C, poi riprova", "Copy something with Ctrl + C, then try again").into(), vec![]) }
}
/// It was asked elsewhere, in the browser.
pub fn altrove(chi: Chi, incolla: bool) -> Idea {
    carta(due("L'ho chiesto a {}", "{} has it").replace("{}", chi.nome()), if incolla { due("Incolla la domanda nella pagina con Ctrl + V", "Paste the question in the page with Ctrl + V") } else { due("La risposta è nel browser", "The answer is in the browser") }.into(), vec![])
}
/// The longest title: two lines and a bit.
const TITOLO: usize = 90;
/// What Claude has said, laid out. It is asked for a first line that answers, then for one of three forms (`claude::COME`);
/// whatever else comes is shown as plain text, and nothing of it is lost.
pub fn di_claude(r: &str) -> Idea {
    let r = r.replace("\r\n", "\n").replace("**", "").replace("__", "");
    let mut foglio = None;
    let mut testo = r.trim().to_string();
    if let Some((prima, resto)) = testo.clone().split_once("<foglio>") {
        let (dentro, dopo) = resto.split_once("</foglio>").unwrap_or((resto, ""));
        foglio = Some(dentro.trim().to_string()).filter(|f| !f.is_empty());
        testo = format!("{}\n{}", prima.trim(), dopo.trim()).trim().to_string();
    }
    let pulita = |l: &str| l.trim().trim_start_matches('#').trim().to_string();
    let mut righe: Vec<String> = testo.lines().map(pulita).collect();
    let mut title = String::new();
    if let Some(l) = righe.first().cloned() {
        // A first line that is a whole paragraph: its first sentence, if that is short.
        let fine = l.char_indices().find(|(i, c)| matches!(c, '.' | '!' | '?') && l[i + 1..].starts_with(' ')).map(|x| x.0 + 1);
        if l.chars().count() <= TITOLO {
            title = l;
            righe.remove(0);
        } else if let Some(i) = fine.filter(|i| l[..*i].chars().count() <= TITOLO) {
            title = l[..i].into();
            righe[0] = l[i..].trim().into();
        }
    }
    let title = title.strip_suffix('.').map_or(title.clone(), Into::into);
    let title = if !title.is_empty() { title } else if foglio.is_some() { due("Ecco il testo", "Here is the text").into() } else { due("Ecco cosa dice", "Here is what it says").into() };
    let piene: Vec<&String> = righe.iter().filter(|l| !l.is_empty()).collect();
    // «Dove: stessa aula», on every line.
    let campo = |l: &String| {
        let (a, b) = l.trim_start_matches(['-', '•', '*', ' ']).split_once(": ")?;
        (a.chars().count() <= 14 && !b.trim().is_empty()).then(|| (a.trim().to_string(), b.trim().to_string()))
    };
    // «Dati da ricordare:» above them says nothing.
    let da = (piene.len() > 2 && piene[0].ends_with(':')) as usize;
    let campi: Option<Vec<_>> = piene[da..].iter().map(|l| campo(l)).collect();
    let mut figure = vec![];
    match campi {
        // Long ones are read, not looked up, and only prose scrolls.
        Some(v) if (2..=6).contains(&v.len()) && v.iter().map(|c| c.1.chars().count()).sum::<usize>() <= 200 => figure.push(Figura::Campi(v)),
        _ if piene.is_empty() => {}
        _ => {
            let t = piene.iter().map(|l| l.strip_prefix("- ").or(l.strip_prefix("* ")).map_or(l.to_string(), |r| format!("• {r}"))).collect::<Vec<_>>();
            // Air between paragraphs, none within a list.
            let mut s = String::new();
            for (i, l) in t.iter().enumerate() {
                if i > 0 {
                    s += if l.starts_with('•') && t[i - 1].starts_with('•') { "\n" } else { "\n\n" };
                }
                s += l;
            }
            figure.push(Figura::Prosa(s, false));
        }
    }
    let copia = foglio.clone();
    if let Some(f) = foglio {
        // A long one has to be read whole before it is sent to anybody.
        figure.insert(0, if f.chars().count() > 160 { Figura::Prosa(f, true) } else { Figura::Fogli(vec![(String::new(), f)]) });
        // One of them scrolls, not two.
        if matches!(figure[0], Figura::Prosa(..)) {
            figure.truncate(1);
        }
    }
    Idea {
        id: "claude".into(),
        title,
        yes: copia.clone().map_or(("", Act::None), |f| (due("Copia testo", "Copy the text"), Act::Copy(f))),
        no: Some(niente()),
        mezzo: Mezzo::Figure(figure),
        piede: Piede::Claude(r.replace("<foglio>", "").replace("</foglio>", "").trim().to_string()),
        ..Default::default()
    }
}

// How a conversation is laid out.

/// The colours of what is written on the sea.
pub fn mare(c: Palette) -> Palette {
    Palette { text: Color::WHITE, dim: CHIARO, faint: CHIARO, track: Color::WHITE.alpha(0.16), well: Color::WHITE.alpha(0.12), line: Color::WHITE.alpha(0.2), accent: Color::WHITE, good: Color::WHITE, warn: ALBICOCCA, ..c }
}
const SU: f32 = 14.0;
const TRA: f32 = 8.0;
const ARIA: f32 = 16.0;
const PIEDE: f32 = 24.0;
const WI: f32 = W - 2.0 * PAD;
/// Beside the title stands its sun.
const DOPO_IL_SOLE: f32 = 32.0;
/// A bubble is so much larger than its words, and they are no wider than this.
const BORDO: (f32, f32) = (26.0, 14.0);
const PAROLA: f32 = 210.0;
/// shortcut: so many earlier questions are shown above or below the open one; more need a list that scrolls.
const PRIMA_DI: usize = 3;
/// How high the pages are on which nothing is read yet.
const SCRIVI: f32 = 250.0;
const CHIEDE: f32 = 262.0;

/// Something is being written.
pub fn scrive(st: &State) -> bool {
    st.field == Some(Field::Chiedi) || !st.draft(Field::Chiedi).trim().is_empty()
}
fn bolla(sh: &Shared, t: &str) -> (String, f32, f32) {
    let t = capital(t.trim());
    // Enough to know it again.
    let t = if t.chars().count() > 160 { t.chars().take(150).collect::<String>().trim_end().to_string() + "\u{2026}" } else { t };
    let (w, h) = sh.measure(&t, 14.0, 400, Some(PAROLA));
    (t, w.ceil() + BORDO.0, (h.ceil() + BORDO.1).max(34.0))
}
fn disegna_bolla(ui: &mut Ui, y: f32, (t, w, h): &(String, f32, f32), ora: bool) -> Rect {
    let r = rect(W - PAD - w, y, *w, *h);
    super::carta::bolla(ui, r, if ora { Color::WHITE } else { PRIMA }, true);
    ui.para(t, rect(r.x + BORDO.0 / 2.0, r.y + BORDO.1 / 2.0, w - BORDO.0 + 2.0, *h), 14.0, if ora { PAROLE } else { Color::WHITE });
    r
}
/// The questions so far: which it is, its words, and whether its answer is open.
fn domande(st: &State) -> Vec<(usize, String, bool)> {
    let c = &st.comp;
    let mut v: Vec<_> = c.filo.iter().enumerate().map(|(i, f)| (i, f.0.clone(), c.voce.is_none() && c.aperta == Some(i))).collect();
    // One whose answer is not kept, or that was broken off.
    let ora = match &c.voce {
        Some(v) => Some(v.testo()).filter(|t| !t.is_empty()),
        None => c.domanda.clone().filter(|_| c.aperta.is_none()),
    };
    v.extend(ora.map(|t| (usize::MAX, t, true)));
    while v.len() > PRIMA_DI + 1 {
        let Some(i) = v.iter().position(|x| !x.2) else { break };
        v.remove(i);
    }
    v
}
/// The answer there is: also that something went wrong while it listened.
fn foglio(st: &State) -> Option<Idea> {
    match &st.comp.voce {
        Some(v) => super::voce::guasto(v),
        None => st.comp.carta.clone(),
    }
}
fn titolo_alto(sh: &Shared, i: &Idea) -> f32 {
    if i.number { 42.0 } else { sh.measure(&i.title, 20.0, 400, Some(WI - DOPO_IL_SOLE)).1.ceil().max(26.0) }
}
fn sub_alto(sh: &Shared, i: &Idea) -> f32 {
    if i.sub.is_empty() { 0.0 } else { sh.measure(&i.sub, 13.0, 400, Some(WI)).1.ceil() + 6.0 }
}
/// What helps with the answer itself; on the other pages it takes the place of «Speak».
fn sotto(i: &Idea) -> bool {
    !i.yes.0.is_empty() && !voce(i)
}
fn voce(i: &Idea) -> bool {
    i.id.starts_with("voce") || i.id == LAVORO
}
/// Something is being fetched.
pub const LAVORO: &str = "lavoro";
/// From its title to its end.
fn risposta_alta(st: &State, sh: &Shared, i: &Idea) -> f32 {
    let mezzo = match &i.mezzo {
        Mezzo::Figure(v) => v.iter().map(|f| ARIA + altezza(sh, f)).sum(),
        _ => super::carta::mezzo_alto(st, sh, i),
    };
    let piede = if matches!(i.piede, Piede::Niente) { 0.0 } else { 10.0 + PIEDE };
    titolo_alto(sh, i) + sub_alto(sh, i) + mezzo + if sotto(i) { ARIA + BUTTON } else { 0.0 } + piede
}
fn chiede(st: &State) -> Option<&Idea> {
    st.comp.carta.as_ref().filter(|c| st.comp.voce.is_none() && c.id == PENSA)
}
/// The whole page.
pub fn alta(st: &State, sh: &Shared) -> f32 {
    if st.comp.voce.as_ref().is_some_and(|v| super::voce::guasto(v).is_none()) {
        return super::voce::ALTA;
    }
    if chiede(st).is_some() {
        return CHIEDE + st.comp.domanda.as_ref().map_or(0.0, |d| bolla(sh, d).2 - 34.0);
    }
    if st.comp.voce.is_none() && scrive(st) {
        return SCRIVI;
    }
    let bolle: f32 = domande(st).iter().map(|d| bolla(sh, &d.1).2 + if d.2 { 12.0 } else { TRA }).sum();
    SU + bolle + foglio(st).map_or(0.0, |i| risposta_alta(st, sh, &i)) + ARIA + BUTTON + ARIA
}
/// The sea over all of the page, with the sun at that height.
pub fn sole(ui: &mut Ui, v: Voce, y: f32) {
    let r = ui.p.area();
    mark(ui, rect(0.0, 0.0, r.w, r.h), Mood::Voce(v, y.round() as i16));
}
/// What it is doing, in the middle.
pub fn detto(ui: &Ui, y: f32, t: &str) {
    ui.center(t, rect(PAD, y - 14.0, WI, 28.0), 20.0, 400, Color::WHITE);
}
/// The one button at the end.
pub fn in_fondo(ui: &mut Ui, label: &str, act: Act) {
    let h = ui.p.area().h;
    tasto(ui, rect(PAD, h - PAD - BUTTON, WI, BUTTON), None, label, Kind::Mare, act);
}

pub fn draw(ui: &mut Ui) {
    let st = ui.st;
    ui.c = mare(ui.c);
    if let Some(v) = st.comp.voce.as_ref().filter(|v| super::voce::guasto(v).is_none()) {
        return super::voce::draw(ui, v);
    }
    if let Some(i) = chiede(st) {
        let b = st.comp.domanda.as_ref().map(|d| bolla(ui.p.shared(), d));
        let giu = b.as_ref().map_or(0.0, |b| b.2 - 34.0);
        sole(ui, Voce::Chiede, 104.0 + giu);
        if let Some(b) = &b {
            disegna_bolla(ui, SU, b, true);
        }
        detto(ui, 162.0 + giu, &i.title);
        return in_fondo(ui, due("Ferma", "Stop"), Act::Comp(Cosa::Lascia));
    }
    if st.comp.voce.is_none() && scrive(st) {
        sole(ui, Voce::Scrive, 66.0);
        detto(ui, 114.0, due("Scrivi pure", "Go ahead and write"));
        let r = rect(PAD, SCRIVI - PAD - BUTTON - 12.0 - 42.0, WI, 42.0);
        super::carta::bolla(ui, r, Color::WHITE, true);
        let c = ui.c;
        (ui.c.text, ui.c.faint, ui.c.accent) = (PAROLE, PAROLE.alpha(0.6), BLU);
        let nome = due("Cosa vuoi sapere?", "What would you like to know?");
        let s = ui.spot(r, nome, 17.0, Act::Field(Field::Chiedi));
        (s.role, s.glow) = (Role::Field, None);
        ui.edit(r.inset(13.0, 0.0), Field::Chiedi, nome, 14.0);
        ui.c = c;
        return in_fondo(ui, due("Invia", "Send"), Act::Submit(Field::Chiedi));
    }
    let Some(i) = foglio(st) else { return };
    let v = domande(st);
    let sh = ui.p.shared();
    let bolle: Vec<_> = v.iter().map(|d| bolla(sh, &d.1)).collect();
    // Its sun stands in line with the first line of the title.
    let fino = v.iter().position(|d| d.2).map_or(0, |n| n + 1);
    let titolo = SU + bolle[..fino].iter().zip(&v).map(|(b, d)| b.2 + if d.2 { 12.0 } else { TRA }).sum::<f32>();
    sole(ui, Voce::Fatto, titolo + if i.number { 21.0 } else { 13.0 });
    let mut y = SU;
    for (d, b) in v.iter().zip(&bolle) {
        let r = disegna_bolla(ui, y, b, d.2);
        y += b.2 + if d.2 { 12.0 } else { TRA };
        if d.2 {
            let h = risposta_alta(st, sh, &i);
            risposta_qui(ui, rect(PAD, y, WI, h), &i);
            y += h + TRA;
        } else {
            ui.spot(r, &format!("{}: {}", due("Hai chiesto", "You asked"), b.0), 17.0, Act::Comp(Cosa::Riapri(d.0)));
        }
    }
    if fino == 0 {
        let h = risposta_alta(st, sh, &i);
        risposta_qui(ui, rect(PAD, titolo, WI, h), &i);
    }
    let r = rect(PAD, ui.p.area().h - PAD - BUTTON, WI, BUTTON);
    match i.yes.0 {
        _ if i.id == LAVORO => tasto(ui, r, None, due("Ferma", "Stop"), Kind::Mare, Act::Comp(Cosa::Lascia)),
        // Whoever cannot be heard can always write.
        si if voce(&i) && !si.is_empty() => {
            let q = r.columns(2, 8.0);
            tasto(ui, q[0], None, si, Kind::Mare, i.yes.1.clone());
            tasto(ui, q[1], Some(g::KEYBOARD), due("Scrivi", "Write"), Kind::Mare, Act::Comp(Cosa::Scrivi));
        }
        _ => parla_scrivi(ui, r, true),
    }
}
fn risposta_qui(ui: &mut Ui, mut a: Rect, i: &Idea) {
    let (st, c) = (ui.st, ui.c);
    let mut r = a.cut_top(titolo_alto(ui.p.shared(), i));
    r.cut_left(DOPO_IL_SOLE);
    if i.number {
        if let Mezzo::Figure(v) = &i.mezzo {
            if let Some(Figura::Gradi(_, sky)) = v.first() {
                let q = r.cut_right(48.0);
                ui.center(super::bar::sky_glyph(*sky, st.weather.as_ref().is_none_or(|w| w.day)), q, 32.0, 400, c.text);
            }
        }
        let size = (36.0 * r.w / (ui.p.measure(&i.title, 36.0, 400) + 2.0)).clamp(20.0, 36.0);
        ui.text(&i.title, r, size, 400, c.text);
    } else {
        ui.para(&i.title, rect(r.x, r.y, r.w, r.h + 4.0), 20.0, c.text);
    }
    let h = sub_alto(ui.p.shared(), i);
    if h > 0.0 {
        let r = a.cut_top(h);
        ui.para(&i.sub, rect(r.x, r.y + 6.0, r.w, r.h), 13.0, c.dim);
    }
    match &i.mezzo {
        Mezzo::Figure(v) => {
            for f in v {
                a.cut_top(ARIA);
                let h = altezza(ui.p.shared(), f);
                figura(ui, a.cut_top(h), f);
            }
        }
        _ => {
            let h = super::carta::mezzo_alto(st, ui.p.shared(), i);
            super::carta::mezzo(ui, a.cut_top(h), i);
        }
    }
    if sotto(i) {
        a.cut_top(ARIA);
        let r = a.cut_top(BUTTON);
        tasto(ui, r, None, i.yes.0, Kind::Normal, i.yes.1.clone());
    }
    if matches!(i.piede, Piede::Niente) {
        return;
    }
    a.cut_top(10.0);
    let mut r = a.cut_top(PIEDE);
    if let Piede::Claude(t) = &i.piede {
        let copia = due("Copia", "Copy");
        let q = r.cut_right(ui.p.measure(copia, 12.5, 400).ceil() + 2.0);
        ui.text(copia, q, 12.5, 400, c.text);
        ui.spot(q.inset(-10.0, -1.0), copia, 8.0, Act::Copy(t.clone()));
    }
    let chi = match &i.piede {
        Piede::Fonte(t) => t.as_str(),
        _ => due("Claude, può sbagliare", "Claude, it can be wrong"),
    };
    ui.text(chi, r, 12.5, 400, c.dim);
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
        assert_eq!(dice(&st, "cosa ho domani?").unwrap().0, "A free day");
        st.own = vec![OwnEvent { title: "Lezione".into(), start: oggi.add(1).at(510) }, OwnEvent { title: "Finita".into(), start: oggi.at(480) }];
        assert!(dice(&st, "cosa ho domani?").unwrap().0.starts_with("One thing, at 8:30"));
        assert_eq!(dice(&st, "impegni di oggi"), s("Nothing left today", "The next thing is tomorrow"), "that one is over");
        assert!(dice(&st, "ho lezione domani?").unwrap().0.starts_with("Yes, at 8:30"));
        assert!(dice(&st, "ho palestra domani?").unwrap().0.contains("“palestra”"));
        st.names.insert("dv".into(), "DaVinci Resolve".into());
        assert_eq!(dice(&st, "quanto montaggio questa settimana?"), None, "no such app was ever seen");
        st.screen.add(oggi, "dv", 7200);
        st.screen.add(oggi, "web", 600);
        st.screen.add(oggi.add(-7), "dv", 3600);
        assert_eq!(dice(&st, "quanto montaggio questa settimana?"), s("2h", "Montaggio, 1h more than last week"));
        assert_eq!(dice(&st, "quante ore al pc oggi"), s("2h 10m", "Mostly DaVinci Resolve"));
        assert_eq!(dice(&st, "quanto davinci ieri").unwrap().0, "No DaVinci Resolve yesterday");
        assert_eq!(dice(&st, "quanto pesa la luna"), None, "that is not an app");
        for t in ["quanto spazio ho", "che tempo fa", "quanto claude mi resta"] {
            assert_eq!(dice(&st, t), None, "not known yet");
        }
        assert_eq!(dice(&st, "batteria").unwrap().0, "No battery here");
    }
    #[test]
    fn risponde_a_quello_che_si_chiede() {
        let mut st = alle(12, 0);
        let titolo = |st: &State, t: &str| smooth_core::chiedi::leggi(t, st.today()).and_then(|d| risposta(st, &d)).map(|i| i.title).unwrap();
        st.claude = Some(crate::claude::Use { hours: Some((34, Some(st.now + 3600))), week: Some((95, Some(st.now + 86400 * 2))), read: st.now });
        assert_eq!(titolo(&st, "quanto claude mi resta"), "You have 5% left", "the week is what runs out");
        st.claude.as_mut().unwrap().week = Some((95, Some(st.now - 60)));
        assert_eq!(titolo(&st, "quanto claude mi resta"), "You have 66% left", "the week has begun again");
        let b = |plugged, minutes| Some(smooth_platform::power::Battery { percent: 64, charging: plugged, plugged, saver: false, minutes });
        st.battery = b(false, Some(190));
        assert!(titolo(&st, "quanto dura la batteria?").starts_with("Until 15:10") || titolo(&st, "quanto dura la batteria?").starts_with("Until 3:10"));
        st.battery = b(true, None);
        assert_eq!(titolo(&st, "quanto dura la batteria?"), "It is charging");
        st.disk = Some((18 << 30, 500 << 30));
        assert_eq!(titolo(&st, "il disco è pieno?"), "Nearly, 18 GB are left");
    }
    #[test]
    fn dice_quando_piove() {
        let st = alle(12, 0);
        let v = |p: &[f32]| p.iter().enumerate().map(|(i, p)| (10 + i as u8, *p)).collect::<Vec<_>>();
        assert_eq!(piove(&st, &v(&[0.0, 10.0, 39.0])), None);
        assert_eq!(piove(&st, &[]), None);
        for (p, detto) in [(&[60.0, 60.0][..], "all the time"), (&[0.0, 50.0, 0.0], "around"), (&[0.0, 50.0, 0.0, 50.0, 0.0], "now and then"), (&[0.0, 50.0, 50.0], " on"), (&[0.0, 50.0, 50.0, 0.0], " to ")] {
            assert!(piove(&st, &v(p)).unwrap().contains(detto), "{p:?}");
        }
    }
    #[test]
    fn di_claude_non_si_perde_niente() {
        let fig = |i: &Idea| if let Mezzo::Figure(v) = &i.mezzo { v.clone() } else { vec![] };
        let i = di_claude("Si sposta a giovedì.\n\nQuando: giovedì alle 17\n- **Dove**: stessa aula");
        assert_eq!(i.title, "Si sposta a giovedì");
        assert!(matches!(&fig(&i)[..], [Figura::Campi(v)] if v[1] == ("Dove".into(), "stessa aula".into())));
        let i = di_claude("È spostata.\n\nDati da ricordare:\nQuando: giovedì\nDove: stessa aula\nPortare: le stampe");
        assert!(matches!(&fig(&i)[..], [Figura::Campi(v)] if v.len() == 3));
        let i = di_claude(&format!("Così.\n\nPasta: {0}\nCrema: {0}", "mescola ".repeat(20)));
        assert!(matches!(&fig(&i)[..], [Figura::Prosa(t, _)] if t.starts_with("Pasta: ")));
        let i = di_claude("Ecco.\n<foglio>Ciao, arrivo tardi.</foglio>");
        assert!(matches!(&i.yes.1, Act::Copy(t) if t == "Ciao, arrivo tardi."));
        assert!(matches!(&fig(&i)[..], [Figura::Fogli(_)]));
        // Not closed, or nothing but a sheet.
        assert!(matches!(&di_claude("<foglio>Solo questo").yes.1, Act::Copy(t) if t == "Solo questo"));
        let lungo = "parola ".repeat(60);
        for r in [format!("Titolo\n\n{lungo}"), lungo.clone(), format!("Sì, si può. {lungo}")] {
            let i = di_claude(&r);
            let Some(Figura::Prosa(t, false)) = fig(&i).into_iter().next() else { panic!("{r}") };
            assert_eq!(t.matches("parola").count(), 60);
            assert!(matches!(&i.piede, Piede::Claude(c) if c == r.trim()));
        }
        assert_eq!(di_claude("Quarantadue").title, "Quarantadue");
        assert!(fig(&di_claude("Quarantadue")).is_empty());
    }
}
