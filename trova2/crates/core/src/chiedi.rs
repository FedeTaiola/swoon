//! What somebody asks the companion, as far as this computer knows the answer by itself. Everything else is not ours to guess.
use crate::date::Date;
use crate::quando::piano;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Periodo {
    Oggi,
    Ieri,
    Settimana,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Domanda {
    /// What is in the calendar on that day.
    Impegni(Date),
    /// Time at the computer, or with one app as it was called.
    Tempo(Option<String>, Periodo),
    Spazio,
    Batteria,
    Meteo(Date),
    /// How much of Claude has been used.
    Claude,
}

const GIORNI: [[&str; 2]; 7] = [["lunedi", "monday"], ["martedi", "tuesday"], ["mercoledi", "wednesday"], ["giovedi", "thursday"], ["venerdi", "friday"], ["sabato", "saturday"], ["domenica", "sunday"]];
/// Words around the app in «quanto tempo ho passato su Chrome oggi».
const INTORNO: [&str; 72] = [
    "quanto", "quanta", "quante", "quanti", "tempo", "ore", "ora", "minuti", "ho", "hai", "sono", "stato", "stata", "passato", "usato", "usata", "fatto", "di", "del", "della", "su", "sul", "sulla", "in", "con", "a", "al", "il", "la", "lo", "l", "davanti", "allo", "pc", "computer", "schermo", "oggi", "ieri", "questa", "settimana", "lavorato", "giocato", "how",
    "much", "many", "long", "time", "hours", "have", "has", "did", "i", "spent", "spend", "used", "use", "on", "the", "my", "at", "today", "yesterday", "this", "week", "been", "was", "with", "screen", "per", "e", "ci", "da",
];

/// The day that is spoken of, if any.
fn giorno(p: &[&str], today: Date) -> Option<Date> {
    p.iter().find_map(|w| match *w {
        "oggi" | "stasera" | "stamattina" | "stanotte" | "pomeriggio" | "today" | "tonight" => Some(today),
        "domani" | "domattina" | "tomorrow" => Some(today.add(1)),
        "dopodomani" => Some(today.add(2)),
        w => GIORNI.iter().position(|g| g.contains(&w)).map(|g| today.add((g as i64 - today.weekday() as i64).rem_euclid(7))),
    })
}

pub fn leggi(text: &str, today: Date) -> Option<Domanda> {
    let t = piano(text);
    let p: Vec<&str> = t.split_whitespace().filter(|w| *w != ",").collect();
    let c_e = |v: &[&str]| p.iter().any(|w| v.contains(w));
    // Long sentences and those that want something made are for somebody who can think.
    if p.is_empty() || p.len() > 12 || c_e(&["riassumi", "riassumimi", "scrivi", "scrivimi", "spiega", "spiegami", "traduci", "copiato", "perche", "consigliami", "summarize", "write", "explain", "translate", "copied", "why"]) {
        return None;
    }
    let quando = giorno(&p, today);
    if c_e(&["claude"]) {
        return c_e(&["quanto", "quanta", "limite", "limiti", "consumo", "consumi", "consumato", "usato", "resta", "rimasto", "rimane", "how", "limit", "limits", "left", "used"]).then_some(Domanda::Claude);
    }
    if c_e(&["spazio", "disco", "giga", "gb", "space", "disk"]) {
        return Some(Domanda::Spazio);
    }
    if c_e(&["batteria", "autonomia", "battery"]) {
        return Some(Domanda::Batteria);
    }
    let tempo_che_fa = c_e(&["tempo"]) && c_e(&["che", "com", "come"]) && !c_e(&["pc", "computer", "passato", "quanto"]);
    if tempo_che_fa || c_e(&["meteo", "piove", "pioggia", "piovera", "ombrello", "gradi", "temperatura", "freddo", "caldo", "nevica", "neve", "nevichera", "weather", "rain", "umbrella", "temperature", "cold", "warm", "snow"]) {
        return Some(Domanda::Meteo(quando.unwrap_or(today)));
    }
    if c_e(&["quanto", "quante", "quanta", "how"]) && !c_e(&["manca", "mancano", "costa", "costano"]) {
        let app: Vec<&str> = p.iter().copied().filter(|w| !INTORNO.contains(w)).collect();
        let al_pc = c_e(&["pc", "computer", "schermo", "screen", "lavorato"]);
        let periodo = match () {
            _ if c_e(&["settimana", "week"]) => Periodo::Settimana,
            _ if c_e(&["ieri", "yesterday"]) => Periodo::Ieri,
            _ => Periodo::Oggi,
        };
        return match app[..] {
            [] => al_pc.then_some(Domanda::Tempo(None, periodo)),
            _ if app.len() <= 3 => Some(Domanda::Tempo(Some(app.join(" ")), periodo)),
            _ => None,
        };
    }
    let impegni = ["impegni", "impegno", "agenda", "calendario", "appuntamenti", "appuntamento", "eventi", "lezioni", "riunioni", "programma", "programmi", "schedule", "calendar", "events", "meetings", "appointments"];
    let cosa_ho = c_e(&["cosa", "che", "what", "ho", "do"]) && c_e(&["ho", "faccio", "fare", "succede", "have", "on"]) && quando.is_some();
    (c_e(&impegni) || cosa_ho).then(|| Domanda::Impegni(quando.unwrap_or(today)))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn capisce_modi_diversi_di_chiedere() {
        use Domanda::*;
        // A Tuesday.
        let oggi = Date::new(2026, 12, 29);
        let app = |s: &str| Some(s.to_string());
        for (t, d) in [
            ("Cosa ho domani?", Impegni(oggi.add(1))),
            ("che impegni ho giovedì", Impegni(oggi.add(2))),
            ("Impegni", Impegni(oggi)),
            ("cosa devo fare oggi?", Impegni(oggi)),
            ("ho lezioni lunedì?", Impegni(oggi.add(6))),
            ("what do I have tomorrow?", Impegni(oggi.add(1))),
            ("Quanto montaggio questa settimana?", Tempo(app("montaggio"), Periodo::Settimana)),
            ("quanto tempo ho passato su Chrome oggi", Tempo(app("chrome"), Periodo::Oggi)),
            ("quante ore al PC ieri?", Tempo(None, Periodo::Ieri)),
            ("Quanto sono stato al computer", Tempo(None, Periodo::Oggi)),
            ("quanto ho usato Premiere Pro questa settimana", Tempo(app("premiere pro"), Periodo::Settimana)),
            ("Quanto spazio ho?", Spazio),
            ("il disco è pieno?", Spazio),
            ("quanto dura la batteria", Batteria),
            ("Che tempo fa domani?", Meteo(oggi.add(1))),
            ("com'è il tempo", Meteo(oggi)),
            ("piove sabato?", Meteo(oggi.add(4))),
            ("serve l'ombrello stasera?", Meteo(oggi)),
            ("quanto Claude mi resta?", Claude),
            ("Quanto ho consumato di Claude", Claude),
        ] {
            assert_eq!(leggi(t, oggi), Some(d), "{t}");
        }
    }
    #[test]
    fn il_resto_non_lo_inventa() {
        let oggi = Date::new(2026, 12, 29);
        for t in ["Riassumi quello che ho copiato", "chi era Alan Turing?", "quanto manca a Natale", "scrivi una mail al prof", "cosa ho copiato", "claude", "", "quanto è alta la torre di Pisa rispetto alla torre Eiffel"] {
            assert_eq!(leggi(t, oggi), None, "{t}");
        }
    }
}
