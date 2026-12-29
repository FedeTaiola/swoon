//! «Quando apro Premiere, esporta il video»: something to be told of when a moment of this computer comes, not an hour.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Quando {
    /// An app gets its first window. As it was said.
    Apro(String),
    /// The Wi-Fi of home is there again.
    Casa,
    /// The charger is plugged in.
    Caricatore,
    /// At a time, which the companion itself has proposed.
    Alle(i64),
    /// Somebody is back in front of the screen.
    Torno,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Memo {
    pub quando: Quando,
    pub cosa: String,
}

/// Small letters without accents; of the signs only commas and colons stay, on their own.
pub fn piano(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        let c = crate::search::fold(c);
        match c {
            ',' | ':' | ';' => out.push_str(" , "),
            c if c.is_alphanumeric() => out.extend(c.to_lowercase()),
            _ => out.push(' '),
        }
    }
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

const INIZI: [&str; 8] = ["quando", "appena", "non appena", "la prossima volta che", "when", "whenever", "next time", "as soon as"];
const CASA: [&str; 9] = ["torno a casa", "arrivo a casa", "sono a casa", "rientro a casa", "saro a casa", "i get home", "i am home", "i m home", "i come home"];
const PRESA: [&str; 10] = [
    "attacco il caricatore", "collego il caricatore", "metto in carica il pc", "metto in carica", "attacco la presa", "attacco la corrente", "metto il pc in carica", "i plug in the charger", "i plug it in", "i plug in",
];
const TORNO: [&str; 10] = ["torno al pc", "torno al computer", "torno qui", "torno davanti al pc", "mi risiedo", "sblocco il pc", "riapro il pc", "i am back", "i m back", "i come back"];
const APRO: [&str; 7] = ["apro", "avvio", "lancio", "uso", "i open", "i start", "i launch"];
const PRIMA: [&str; 13] = ["ricordami di", "ricordami che", "ricordami", "dimmi di", "dimmi che", "dimmi", "devo", "remind me to", "remind me that", "remind me", "tell me to", "tell me", "di"];
const ARTICOLI: [&str; 9] = ["il ", "lo ", "la ", "l ", "i ", "le ", "un ", "the ", "a "];

/// Without what stands before it, if that is a word of its own.
fn dopo<'a>(s: &'a str, parole: &[&str]) -> Option<&'a str> {
    let resti = parole.iter().filter_map(|p| s.strip_prefix(p)).filter(|r| r.is_empty() || r.starts_with(' '));
    resti.min_by_key(|r| r.len()).map(str::trim_start)
}

/// Whether somebody wants to be told «when …», understood or not.
pub fn chiede(text: &str) -> bool {
    let t = piano(text);
    // A question about a time is not a wish: «quando inizia la lezione?»
    let domanda = text.trim_end().ends_with('?');
    !domanda && (dopo(&t, &INIZI).is_some() || dopo(&t, &["ricordami", "remind me"]).is_some())
}
/// What to say and when. `None`: no moment that this computer can feel, or nothing to say.
pub fn leggi(text: &str) -> Option<Memo> {
    if !chiede(text) {
        return None;
    }
    // Word by word, so that what is to be said keeps its own letters.
    let parole: Vec<&str> = text.split_whitespace().collect();
    let testo = |da: usize, a: usize| parole[da..a].join(" ");
    // «quando …» may come first or last.
    let (inizio, prima) = (0..parole.len()).find_map(|i| dopo(&piano(&testo(i, parole.len())), &INIZI).is_some().then(|| (i, testo(0, i))))?;
    let coda = testo(inizio, parole.len());
    let piana = piano(&coda);
    let resto = dopo(&piana, &INIZI)?;
    let fisso = |frasi: &[&str], q: Quando| {
        let r = dopo(resto, frasi)?;
        Some((q, r.trim_start_matches([',', ' ']).split_whitespace().filter(|w| *w != ",").count()))
    };
    let momento = fisso(&CASA, Quando::Casa).or_else(|| fisso(&PRESA, Quando::Caricatore)).or_else(|| fisso(&TORNO, Quando::Torno));
    let (quando, restano) = momento.or_else(|| {
        let r = dopo(resto, &APRO)?;
        let r = ARTICOLI.iter().find_map(|a| r.strip_prefix(a)).unwrap_or(r);
        // Without a comma the app is one word, or all there is when what to say came first.
        let (app, cosa) = match r.split_once(" , ") {
            Some(due) => due,
            None if !prima.trim().is_empty() => (r, ""),
            None => r.split_once(' ')?,
        };
        (!app.trim().is_empty()).then(|| (Quando::Apro(app.trim().into()), cosa.split_whitespace().filter(|w| *w != ",").count()))
    })?;
    // The last `restano` plain words, in the letters they were written in.
    let mut cosa = if prima.trim().is_empty() {
        let mut da = parole.len();
        let mut contate = 0;
        while da > inizio && contate < restano {
            da -= 1;
            contate += piano(parole[da]).split_whitespace().filter(|w| *w != ",").count();
        }
        testo(da, parole.len())
    } else {
        prima
    };
    cosa = cosa.trim_matches([',', ':', ' ', '.', ';']).to_string();
    cosa = pulita(cosa);
    (!cosa.is_empty()).then(|| Memo { quando, cosa: crate::i18n::capital(&cosa) })
}
/// «ricordami di chiamare Marco»: what, where no moment was said. `None`: one was, and it was not understood.
pub fn senza_momento(text: &str) -> Option<String> {
    let parole: Vec<&str> = text.split_whitespace().collect();
    if !chiede(text) || (0..parole.len()).any(|i| dopo(&piano(&parole[i..].join(" ")), &INIZI).is_some()) {
        return None;
    }
    let cosa = pulita(text.trim_matches([',', ':', ' ', '.', ';']).to_string());
    (!cosa.is_empty()).then(|| crate::i18n::capital(&cosa))
}
/// «ricordami di …» is not part of it.
fn pulita(mut cosa: String) -> String {
    for _ in 0..2 {
        let n = cosa.split_whitespace().count();
        if let Some(r) = dopo(&piano(&cosa), &PRIMA) {
            let tolte = n.saturating_sub(r.split_whitespace().count()).max(1);
            cosa = cosa.split_whitespace().skip(tolte).collect::<Vec<_>>().join(" ");
        }
    }
    cosa
}

/// What people call a kind of work, and programs it is done with.
const GENERI: [(&[&str], &[&str]); 6] = [
    (&["montaggio", "video", "editing"], &["davinci", "resolve", "premiere", "clipchamp", "capcut", "vegas pro", "final cut", "shotcut", "kdenlive"]),
    (&["browser", "internet", "web"], &["chrome", "edge", "firefox", "opera", "brave", "vivaldi", "arc"]),
    (&["mail", "posta", "email"], &["outlook", "thunderbird", "mail", "gmail"]),
    (&["musica", "music"], &["spotify", "apple music", "tidal", "deezer", "lettore multimediale", "media player"]),
    (&["codice", "programmazione", "code", "coding"], &["visual studio", "code", "intellij", "pycharm", "android studio", "claude"]),
    (&["foto", "photos"], &["photoshop", "lightroom", "foto", "photos", "affinity photo"]),
];
/// Whether that is what somebody means by it: «premiere» is Adobe Premiere Pro, «montaggio» too.
pub fn intende(detto: &str, app: &str) -> bool {
    let (d, a) = (piano(detto), format!(" {} ", piano(app)));
    let c_e = |p: &str| a.contains(&format!(" {p} ")) || p.len() > 3 && a.contains(&format!(" {p}"));
    !d.is_empty() && (c_e(&d) || GENERI.iter().any(|(nomi, app)| nomi.contains(&d.as_str()) && app.iter().any(|p| c_e(p))))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn m(t: &str) -> Option<(Quando, String)> {
        leggi(t).map(|m| (m.quando, m.cosa))
    }
    #[test]
    fn chiede_il_momento_che_manca() {
        assert_eq!(senza_momento("Ricordami di chiamare Marco."), Some("Chiamare Marco".into()));
        for t in ["ricordami", "quando piove, chiudi", "ricordami di uscire quando piove", "cosa ho domani?"] {
            assert_eq!(senza_momento(t), None, "{t}");
        }
    }
    #[test]
    fn capisce_i_momenti() {
        use Quando::*;
        let s = String::from;
        for (t, q, c) in [
            ("quando torno a casa, chiama Olek", Casa, "Chiama Olek"),
            ("Quando torno a casa chiama Olek", Casa, "Chiama Olek"),
            ("ricordami di chiamare Olek quando torno a casa", Casa, "Chiamare Olek"),
            ("Appena arrivo a casa: ricordami di stampare la Tesi", Casa, "Stampare la Tesi"),
            ("quando attacco il caricatore, fai il backup", Caricatore, "Fai il backup"),
            ("quando torno al PC devo rispondere a Marco", Torno, "Rispondere a Marco"),
            ("quando apro Premiere, esporta in 4K", Apro(s("premiere")), "Esporta in 4K"),
            ("quando apro il montaggio, togli l'audio", Apro(s("montaggio")), "Togli l'audio"),
            ("quando apro Visual Studio Code, fai il push", Apro(s("visual studio code")), "Fai il push"),
            ("quando apro chrome rispondi alla mail", Apro(s("chrome")), "Rispondi alla mail"),
            ("Ricordami di salvare quando apro Word", Apro(s("word")), "Salvare"),
            ("when I get home, call Olek", Casa, "Call Olek"),
            ("remind me to export when I open Premiere", Apro(s("premiere")), "Export"),
        ] {
            assert_eq!(m(t), Some((q, s(c))), "{t}");
        }
    }
    #[test]
    fn non_finge_di_aver_capito() {
        for t in ["quando piove, prendi l'ombrello", "quando torno a casa", "cosa ho domani?", "quando inizia la lezione?", "ricordami di bere", ""] {
            assert_eq!(m(t), None, "{t}");
        }
        assert!(chiede("quando piove, prendi l'ombrello") && chiede("ricordami di bere"));
        assert!(!chiede("quando inizia la lezione?") && !chiede("cosa ho domani"));
    }
    #[test]
    fn sa_di_che_app_si_parla() {
        assert!(intende("premiere", "Adobe Premiere Pro 2026") && intende("montaggio", "DaVinci Resolve") && intende("Chrome", "Google Chrome"));
        assert!(!intende("montaggio", "Word") && !intende("", "Word") && !intende("arc", "Search"));
        assert!(!intende("web", "Monarch"));
    }
}
