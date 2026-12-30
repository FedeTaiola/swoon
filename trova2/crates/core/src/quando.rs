//! What somebody means by a word: small letters without accents, and which program «montaggio» is.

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
    #[test]
    fn sa_di_che_app_si_parla() {
        assert!(intende("premiere", "Adobe Premiere Pro 2026") && intende("montaggio", "DaVinci Resolve") && intende("Chrome", "Google Chrome"));
        assert!(!intende("montaggio", "Word") && !intende("", "Word") && !intende("arc", "Search"));
        assert!(!intende("web", "Monarch"));
    }
}
