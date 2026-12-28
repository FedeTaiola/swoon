//! How well something fits what was typed, what kind of thing it is, and what a phrase like «pdf di ieri»
//! means. Trova's own search: exact names first, then abbreviations everybody uses, then the rest.
use crate::search::fold;

/// Italian name, English name, what Everything is asked for. Apps and settings are found here.
pub const KINDS: [(&str, &str, &str); 9] = [
    ("Tutto", "All", ""),
    ("App", "Apps", "-"),
    ("Cartelle", "Folders", "folder:"),
    ("Documenti", "Documents", "ext:pdf;doc;docx;odt;rtf;txt;md;xls;xlsx;csv;ods;ppt;pptx;odp;epub;pages;key"),
    ("Immagini", "Pictures", "ext:png;jpg;jpeg;gif;webp;svg;heic;bmp;tif;tiff;psd;ai;raw;cr2;ico"),
    ("Video", "Videos", "ext:mp4;mov;mkv;avi;webm;m4v;prproj;drp;aep;mp3;wav;m4a;flac;aac;ogg"),
    ("Codice", "Code", "ext:cs;js;ts;tsx;jsx;py;java;c;cpp;h;html;css;json;xml;xaml;sql;sh;ps1;bat;yml;yaml;ipynb;php;go;rs;kt;m;v;vhd"),
    ("Altro", "Other", ""),
    ("Impostazioni", "Settings", "-"),
];
pub const ALL: usize = 0;
pub const APPS: usize = 1;
pub const FOLDERS: usize = 2;
pub const CODE: usize = 6;
pub const OTHER: usize = 7;
pub const SETTINGS: usize = 8;

pub fn kind(name: &str, folder: bool) -> usize {
    if folder {
        return FOLDERS;
    }
    let Some((_, ext)) = name.rsplit_once('.') else { return OTHER };
    let ext = ext.to_lowercase();
    KINDS.iter().position(|k| k.2.strip_prefix("ext:").is_some_and(|l| l.split(';').any(|e| e == ext))).unwrap_or(OTHER)
}

/// What people call the programs of Windows, by file name or by name.
const WORDS: [(&str, &str); 22] = [
    ("cmd", "linea di comando riga di comando prompt terminale console dos shell"),
    ("powershell", "terminale console shell ps"),
    ("terminale", "terminal wt console shell riga linea di comando"),
    ("regedit", "registro"),
    ("taskmgr", "task manager processi attivita"),
    ("notepad", "blocco note testo"),
    ("blocco note", "notepad testo"),
    ("calcolatrice", "calc calculator conti"),
    ("paint", "disegno mspaint"),
    ("strumento di cattura", "snipping screenshot schermata cattura"),
    ("esplora file", "explorer cartelle"),
    ("control", "pannello di controllo control panel"),
    ("impostazioni", "settings opzioni"),
    ("fotocamera", "camera webcam"),
    ("winword", "word documento"),
    ("excel", "foglio calcolo"),
    ("powerpnt", "powerpoint presentazione slide"),
    ("code", "vscode vs code editor"),
    ("photoshop", "ps foto"),
    ("brave", "browser internet"),
    ("chrome", "browser internet"),
    ("msedge", "browser internet"),
];
pub fn words(name: &str, exe: &str) -> String {
    let n = name.to_lowercase();
    let mut keys = vec![exe];
    if n != exe {
        keys.push(&n);
    }
    keys.iter().filter_map(|k| WORDS.iter().find(|w| w.0 == *k)).map(|w| w.1).collect::<Vec<_>>().join(" ")
}

/// Written like this they win over any file.
const SHORT: &str = "ps photoshop,pr premiere,pp premiere,ae after effects,ai illustrator,id indesign,lr lightroom,ame media encoder,au audition,xd adobe xd,dr davinci,vs visual studio,vsc visual studio code,vscode visual studio code,wa whatsapp,wp whatsapp,yt youtube,ig instagram,tg telegram,dc discord,sp spotify,gpt chatgpt,wt terminale,ff firefox,gc chrome,np blocco note,xl excel,ppt powerpoint,obs obs studio,ag antigravity,cc claude,tm gestione attivita";

pub fn plain(s: &str) -> String {
    s.chars().flat_map(|c| fold(c).to_lowercase()).collect()
}
fn pieces(s: &str) -> Vec<&str> {
    s.split([' ', '-', '_', '.', '(', ')', '[', ']', ',', '\'']).filter(|p| !p.is_empty()).collect()
}
/// First letters, also inside words: WhatsApp is «wa».
fn humps(name: &str) -> String {
    let mut out = String::new();
    let mut before = ' ';
    for c in name.chars() {
        if c.is_alphanumeric() && (!before.is_alphanumeric() || c.is_uppercase() && before.is_lowercase()) {
            out.push(c);
        }
        before = c;
    }
    plain(&out)
}

/// 0: not at all; up to 100: exactly. `exe` and `words` are other ways to call an app.
pub fn rate(name: &str, typed: &str, exe: &str, words: &str) -> i32 {
    let (n, t) = (plain(name), plain(typed.trim()));
    if t.is_empty() {
        return 0;
    }
    if n == t || n.rsplit_once('.').is_some_and(|s| s.0 == t) {
        return 100;
    }
    if exe == t {
        return 96;
    }
    if !(exe.is_empty() && words.is_empty()) && SHORT.split(',').filter_map(|s| s.split_once(' ')).any(|(k, v)| k == t && n.contains(v)) {
        return 98;
    }
    if n.starts_with(&t) {
        return 84;
    }
    let (have, want) = (pieces(&n), pieces(&t));
    if want.is_empty() {
        return if n.contains(&t) { 40 } else { 0 };
    }
    let begins = |w: &&str| have.iter().any(|p| p.starts_with(*w));
    let long = t.chars().count() > 1;
    if want.iter().all(|w| begins(w)) {
        70
    } else if !words.is_empty() && format!(" {words}").contains(&format!(" {t}")) {
        66
    } else if long && (have.iter().filter_map(|p| p.chars().next()).collect::<String>().starts_with(&t) || humps(name).starts_with(&t)) {
        60
    } else if long && exe.starts_with(&t) {
        56
    } else if want.iter().all(|w| begins(w) || w.len() > 1 && words.split(' ').any(|p| p.starts_with(*w))) {
        50
    } else if want.iter().all(|w| n.contains(*w)) {
        40
    } else {
        0
    }
}

/// Only for apps: all the letters are there, in order, and the first one begins a word («phtsp»). 20 to 46.
pub fn abbreviated(name: &str, typed: &str) -> i32 {
    let n: Vec<char> = plain(name).chars().collect();
    let t: Vec<char> = plain(typed).chars().filter(|c| *c != ' ').collect();
    if t.len() < 3 {
        return 0;
    }
    let mut best = 0;
    for from in 0..n.len() {
        if n[from] != t[0] || from > 0 && n[from - 1].is_alphanumeric() {
            continue;
        }
        let (mut last, mut k, mut holes, mut starts) = (from, 1, 0, 1);
        for j in from + 1..n.len() {
            if k == t.len() {
                break;
            }
            if n[j] != t[k] {
                continue;
            }
            if n[j - 1].is_alphanumeric() {
                holes += (j - last - 1) as i32;
            } else {
                starts += 1;
            }
            (last, k) = (j, k + 1);
        }
        if k == t.len() && holes <= 8 {
            best = best.max((38 - 2 * holes + 4 * starts).clamp(20, 46));
        }
    }
    best
}

/// A slip of the fingers or letters left out («phtshop»): only for apps, when nothing else fits.
pub fn nearly(name: &str, typed: &str) -> bool {
    let t: Vec<char> = plain(typed).chars().filter(|c| *c != ' ').collect();
    if t.len() < 4 {
        return false;
    }
    let n = plain(name);
    pieces(&n).iter().any(|p| {
        let p: Vec<char> = p.chars().collect();
        if p[0] != t[0] || p.len() > t.len() * 2 {
            return false;
        }
        let mut i = 0;
        for c in &p {
            if i < t.len() && *c == t[i] {
                i += 1;
            }
        }
        i == t.len() || apart(&p, &t) <= 1 + t.len() / 7
    })
}
fn apart(a: &[char], b: &[char]) -> usize {
    let mut d = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for i in 0..=a.len() {
        for j in 0..=b.len() {
            d[i][j] = if i == 0 || j == 0 {
                i + j
            } else {
                let mut v = (d[i - 1][j].min(d[i][j - 1]) + 1).min(d[i - 1][j - 1] + (a[i - 1] != b[j - 1]) as usize);
                // Two letters the wrong way round are one mistake.
                if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                    v = v.min(d[i - 2][j - 2] + 1);
                }
                v
            };
        }
    }
    d[a.len()][b.len()]
}

const OF_KIND: [(&str, &str); 11] = [
    ("pdf", "ext:pdf"),
    ("foto immagine immagini screenshot", KINDS[4].2),
    ("video filmato filmati", "ext:mp4;mov;mkv;avi;webm;m4v"),
    ("musica audio canzone canzoni", "ext:mp3;wav;m4a;flac;aac;ogg"),
    ("word", "ext:doc;docx"),
    ("excel foglio fogli", "ext:xls;xlsx;csv"),
    ("presentazione presentazioni slide powerpoint", "ext:ppt;pptx"),
    ("documento documenti", KINDS[3].2),
    ("cartella cartelle", "folder:"),
    ("codice script", KINDS[6].2),
    ("zip archivio archivi", "ext:zip;rar;7z"),
];
const OF_TIME: [(&str, &str); 5] = [("oggi", "dm:today"), ("ieri", "dm:yesterday"), ("settimana", "dm:last7days"), ("mese", "dm:last30days"), ("anno", "dm:last365days")];
const SAID: &str = "di del della dello dei delle da il la le i gli questa questo quest'anno ultima ultimo ultime ultimi scorsa scorso modificati modificate fatti fatte";

/// «pdf di ieri» as a question to Everything; `None` when the words say nothing of the kind.
pub fn understand(typed: &str) -> Option<String> {
    let t = plain(typed);
    let words: Vec<&str> = t.split_whitespace().collect();
    let find = |list: &'static [(&str, &str)], w: &str| list.iter().find(|r| r.0.split(' ').any(|x| x == w)).map(|r| r.1);
    let (mut kind, mut time, mut rest) = (None, None, vec![]);
    for w in &words {
        if let Some(k) = find(&OF_KIND, w).filter(|_| kind.is_none()) {
            kind = Some(k);
        } else if let Some(k) = find(&OF_TIME, w).filter(|_| time.is_none()) {
            time = Some(k);
        } else if !SAID.split(' ').any(|s| s == *w) {
            rest.push(*w);
        }
    }
    if words.len() < 2 || kind.is_none() && (time.is_none() || rest.is_empty()) {
        return None;
    }
    rest.extend(kind);
    rest.extend(time);
    Some(rest.join(" "))
}

/// Pieces of paths nobody goes through by hand, and files that go with them.
const DULL: [&str; 15] = [
    r":\Windows\", r":\Program Files", r":\ProgramData\", r"\AppData\", r"\$Recycle.Bin", r"\System Volume Information", r"\node_modules\", r"\__pycache__\", r"\venv\", r"\obj\", r"\android-sdk\",
    r"\site-packages\", r"\bin\Debug", r"\cache\", r"\.",
];
const DULL_FILES: &str = "ext:dll;sys;tmp;log;dat;ini;pdb;obj;lnk;manifest;mui;cat;pyc;cache";
/// The question for the user's own files, and for all the others.
pub fn mine(q: &str) -> String {
    format!("{q} {} !{DULL_FILES}", DULL.map(|d| format!("!\"{d}\"")).join(" "))
}
pub fn others(q: &str) -> String {
    format!("{q} <{}|{DULL_FILES}>", DULL.map(|d| format!("\"{d}\"")).join("|"))
}
/// Somebody else's code inside the user's folders: found, but after the rest.
pub fn technical(folder: &str) -> bool {
    let f = folder.to_lowercase() + "\\";
    [r"\vendor\", r"\lib\", r"\scoop\", r"\python3", r"\dist\", r"\build\", r"\packages\", r"\target\", r"\doc\html\"].iter().any(|d| f.contains(d))
}

/// Whether an app belongs in the list of all apps. The others are found by typing their name.
pub fn worth_showing(name: &str, id: &str, target: &str) -> bool {
    const NAMES: [&str; 9] = ["troubleshooter", "risoluzione problemi", "reset preferences", "skinned", "ordina materiali", "settings", "energy star", "hardware diagnostics", "system event utility"];
    const OFF: [&str; 8] = [
        "microsoftwindows.client.",
        "microsoft.windowscommunicationsapps",
        "microsoft.windowsmaps",
        "microsoft.mixedreality",
        "microsoft.windowsfeedbackhub",
        "microsoft.gethelp",
        "microsoftcorporationii.microsoftfamily",
        "microsoft.windows.shell.rundialog",
    ];
    const PAPERS: [&str; 8] = [".chm", ".pdf", ".txt", ".html", ".htm", ".url", ".msc", ".rtf"];
    const PIECES: [&str; 23] = [
        "winpath", "wizlink", "javacpl", "gswin64", "git-cmd", "git-gui", "wintoast", "python", "pythonw", "node", "setup", "msiexec", "activation", "appcertui", "dsaservicehelper", "setlang", "ocpubmgr", "lync",
        "msoev", "appvlp", "blackmagicrawspeedtest", "uninstall", "unins000",
    ];
    let (name, id, at) = (name.to_lowercase(), id.to_lowercase(), target.to_lowercase());
    if NAMES.iter().any(|n| name.contains(n)) || OFF.iter().any(|s| id.starts_with(s)) {
        return false;
    }
    if at.is_empty() || at.starts_with("::") || at.contains("://") {
        return true;
    }
    if PAPERS.iter().any(|p| at.ends_with(p)) {
        return false;
    }
    let file = at.rsplit('\\').next().unwrap_or("");
    let exe = file.rsplit_once('.').map_or(file, |f| f.0);
    if PIECES.contains(&exe) {
        return false;
    }
    if !at.contains(r":\windows\") {
        return true;
    }
    // With a name Windows made up it is a shortcut with something else in it.
    ["cmd", "powershell", "taskmgr", "control", "explorer"].contains(&exe) && !at.contains(r"\syswow64\") && (exe == "taskmgr" || !id.contains("autogenerated"))
}

/// What is opened and how often: it fades by half every two weeks. One line each: thing, points, when, typed.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Habits(Vec<(String, f64, i64, String)>);
const TICKS: i64 = 10_000_000;
/// From the year 1, as .NET counts.
const EPOCH: i64 = 62_135_596_800;
impl Habits {
    pub fn read(text: &str) -> Self {
        let row = |l: &str| {
            let c: Vec<&str> = l.trim_start_matches('\u{feff}').split('\t').collect();
            Some((c.first()?.to_string(), c.get(1)?.parse().ok()?, c.get(2)?.parse::<i64>().ok()? / TICKS - EPOCH, c.get(3)?.to_string()))
        };
        Habits(text.lines().filter_map(row).collect())
    }
    pub fn write(&self, now: i64) -> String {
        let mut v: Vec<_> = self.0.iter().collect();
        v.sort_by(|a, b| fade(b.1, b.2, now).total_cmp(&fade(a.1, a.2, now)));
        v.iter().take(300).map(|r| format!("{}\t{:.3}\t{}\t{}\r\n", r.0, r.1, (r.2 + EPOCH) * TICKS, r.3)).collect()
    }
    pub fn add(&mut self, what: &str, typed: &str, now: i64) {
        let typed = typed.trim().replace(['\t', '\n', '\r'], " ").to_lowercase();
        match self.0.iter_mut().find(|r| r.0.eq_ignore_ascii_case(what)) {
            Some(r) => (r.1, r.2, r.3) = (fade(r.1, r.2, now) + 1.0, now, typed),
            None => self.0.push((what.into(), 1.0, now, typed)),
        }
    }
    /// Everything with its points of today.
    pub fn all(&self, now: i64) -> impl Iterator<Item = (&str, f64)> {
        self.0.iter().map(move |r| (r.0.as_str(), fade(r.1, r.2, now)))
    }
    /// Up to 24 for the habit, and 40 when it was chosen for these very letters the last time.
    pub fn bonus(&self, what: &str, typed: &str, now: i64) -> i32 {
        let Some(r) = self.0.iter().find(|r| r.0.eq_ignore_ascii_case(what)) else { return 0 };
        let t = typed.trim().to_lowercase();
        (8.0 * (1.0 + fade(r.1, r.2, now)).log2()).min(24.0) as i32 + if !t.is_empty() && r.3.starts_with(&t) { 40 } else { 0 }
    }
}
fn fade(points: f64, when: i64, now: i64) -> f64 {
    points * 0.5f64.powf((now - when).max(0) as f64 / 86400.0 / 14.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn short_names_win() {
        let app = |n: &str, t: &str| rate(n, t, "x", "");
        assert_eq!(app("Adobe Photoshop 2026", "ps"), 98);
        assert_eq!(app("WhatsApp", "wa"), 98);
        assert_eq!(rate("Blocco note", "notepad", "notepad", ""), 96);
        assert!(rate("Prompt dei comandi", "linea di comando", "cmd", &words("Prompt dei comandi", "cmd")) >= 66);
        // A file called ps is no app.
        assert_eq!(rate("photoshop-notes.txt", "ps", "", ""), 0);
        assert_eq!(rate("relazione.pdf", "relazione", "", ""), 100);
        assert!(abbreviated("Adobe Photoshop", "phtsp") > 0 && abbreviated("Notepad", "phtsp") == 0);
        assert!(nearly("Photoshop", "phtoshop") && !nearly("Photoshop", "excel"));
    }
    #[test]
    fn phrases_become_questions() {
        assert_eq!(understand("pdf di ieri").as_deref(), Some("ext:pdf dm:yesterday"));
        assert!(understand("foto settimana natale").unwrap().starts_with("natale ext:png"));
        assert_eq!(understand("relazione"), None);
        assert_eq!(understand("questa settimana"), None);
    }
    #[test]
    fn kinds_go_by_the_ending() {
        assert_eq!([kind("a.PDF", false), kind("a", true), kind("b.rs", false), kind("c", false)], [3, FOLDERS, CODE, OTHER]);
    }
    #[test]
    fn only_real_apps_are_listed() {
        assert!(worth_showing("Claude", "Claude_x!App", ""));
        assert!(worth_showing("Gestione attività", "Microsoft.AutoGenerated.{1}", r"C:\Windows\system32\taskmgr.exe"));
        assert!(!worth_showing("Developer Command Prompt", "Microsoft.AutoGenerated.{2}", r"C:\Windows\system32\cmd.exe"));
        assert!(!worth_showing("Manuale", "x", r"C:\a\manual.pdf"));
    }
    #[test]
    fn habits_fade_and_survive_the_file() {
        let mut h = Habits::default();
        let day = 86400;
        h.add("a", "ps", 1000 * day);
        h.add("a", "ps", 1000 * day);
        let again = Habits::read(&h.write(1000 * day));
        assert_eq!(again, h);
        assert_eq!(again.bonus("A", "p", 1000 * day), 40 + 12);
        assert_eq!(again.all(1014 * day).next().unwrap().1, 1.0);
    }
}
