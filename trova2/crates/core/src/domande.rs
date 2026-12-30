//! What is asked in words but answered without anybody who thinks: sums, timers, apps to open, and nothing else.
use crate::quando::piano;

/// «quanto fa 12 per 8?» → `12 * 8`, for `calc`. Without such a beginning the text as it is.
pub fn conto(text: &str) -> String {
    let t = text.trim().trim_end_matches(['?', '=', ' ']).to_lowercase().replace('’', "'");
    let da = ["quanto fanno ", "quanto fa ", "quant'è ", "quanto è ", "calcola ", "how much is ", "what is ", "what's "];
    let mut s = da.iter().find_map(|p| t.strip_prefix(p)).unwrap_or(&t).to_string();
    for (parola, segno) in [(" diviso per ", "/"), (" diviso ", "/"), (" divided by ", "/"), (" per ", "*"), (" x ", "*"), (" times ", "*"), (" più ", "+"), (" plus ", "+"), (" meno ", "-"), (" minus ", "-")] {
        s = s.replace(parola, segno);
    }
    s
}
/// «metti un timer di 10 minuti» → `10 minuti`, for `quickadd::duration`.
pub fn timer(text: &str) -> Option<String> {
    let t = piano(text);
    let p: Vec<&str> = t.split(' ').collect();
    if p.len() > 9 || !p.contains(&"timer") {
        return None;
    }
    let vuote = ["timer", "metti", "mettimi", "imposta", "avvia", "fai", "fammi", "partire", "un", "il", "di", "da", "per", "e", "set", "start", "a", "for", "of", "and"];
    Some(p.into_iter().filter(|w| !vuote.contains(w)).collect::<Vec<_>>().join(" "))
}
/// «apri Word» → `word`.
pub fn apri(text: &str) -> Option<String> {
    let t = piano(text);
    let nome = ["apri ", "aprimi ", "avvia ", "lancia ", "open ", "launch "].iter().find_map(|p| t.strip_prefix(p))?;
    let nome = senza_articolo(nome);
    (!nome.is_empty() && nome.split(' ').count() <= 4).then(|| nome.to_string())
}
fn senza_articolo(s: &str) -> &str {
    ["il ", "lo ", "la ", "l ", "i ", "gli ", "le ", "un ", "uno ", "una ", "the ", "a ", "an "].iter().find_map(|a| s.strip_prefix(a)).unwrap_or(s).trim()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_the_computer_knows_by_itself() {
        let fa = |s: &str| crate::calc::eval(&conto(s), true);
        assert_eq!(fa("Quanto fa 12 per 8?"), Some(96.0));
        assert_eq!(fa("quant'è 15% di 80"), Some(12.0));
        assert_eq!(fa("100 diviso per 4"), Some(25.0));
        assert_eq!(fa("quanto fa freddo"), None);
        let tra = |s: &str| timer(s).and_then(|t| crate::quickadd::duration(&t));
        // The words for minutes are those of the language.
        assert_eq!(timer("Metti un timer di 10 minuti").as_deref(), Some("10 minuti"));
        assert_eq!((tra("timer 25"), tra("che timer")), (Some(1500), None));
        assert_eq!((apri("Apri la calcolatrice").as_deref(), apri("apri"), apri("aprire")), (Some("calcolatrice"), None, None));
    }
}
