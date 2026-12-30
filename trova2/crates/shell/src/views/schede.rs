//! The two cards at the bottom of Start. Which ones is up to whoever uses it: from the settings the cover makes room for a
//! gallery, and what is chosen there is seen at once in its place.
use super::start::{most, pinned, MINE};
use super::trova::*;
use crate::state::*;
use crate::ui::*;
use smooth_core::config::{Chi, Scheda, Start};
use smooth_core::date::{minutes, Date};
use smooth_core::i18n::tr;
use smooth_core::{rect, Rect};

const TRA: f32 = 10.0;
/// All that can be chosen, in the order of the gallery.
const TUTTE: [Scheda; 8] = [Scheda::Usate, Scheda::Cartelle, Scheda::Youtube, Scheda::Film, Scheda::Google, Scheda::Siti, Scheda::Chiedi, Scheda::Consumi];
/// Apps every Windows has or nearly so, for whoever has not used any yet.
const COMUNI: [&str; 8] = [
    "MSEdge",
    "Chrome",
    "Microsoft.Windows.Explorer",
    "Microsoft.Windows.Photos_8wekyb3d8bbwe!App",
    "Microsoft.WindowsCalculator_8wekyb3d8bbwe!App",
    "Microsoft.WindowsNotepad_8wekyb3d8bbwe!App",
    "windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel",
    "Microsoft.WindowsStore_8wekyb3d8bbwe!App",
];

/// Those chosen, or else what suits this computer.
pub fn scelte(st: &State) -> [Scheda; 2] {
    let consumi = st.claude_there || st.accounts.iter().any(|a| a.id == "codex");
    st.cfg.start.cards.unwrap_or([Scheda::Youtube, if consumi { Scheda::Consumi } else { Scheda::Usate }])
}
/// Where they are. An empty place gives its room to the other, except while one is choosing.
pub fn posti(st: &State, a: Rect) -> [Option<Rect>; 2] {
    let v = scelte(st);
    let half = (a.w - TRA) / 2.0;
    let due = [rect(a.x, a.y, half, a.h), rect(a.x + half + TRA, a.y, half, a.h)];
    if st.vetrina.is_none() {
        for n in 0..2 {
            if v[n] == Scheda::Vuota {
                return if n == 0 { [None, Some(a)] } else { [Some(a), None] };
            }
        }
    }
    due.map(Some)
}

fn parole(x: Scheda) -> (char, &'static str, &'static str) {
    match x {
        Scheda::Vuota => (g::ADD, due("Vuota", "Empty"), ""),
        Scheda::Usate => (g::APPS, due("Le più usate", "Most used"), due("Sei app, quelle che apri di più", "Six apps, those you open most")),
        Scheda::Cartelle => (g::FOLDER, due("Cartelle", "Folders"), due("Download, Documenti, Immagini", "Downloads, Documents, Pictures")),
        Scheda::Youtube => ('\u{E714}', "YouTube", due("Cerca, Shorts, Iscrizioni", "Search, Shorts, Subscriptions")),
        Scheda::Film => ('\u{E8B2}', due("Film e serie", "Films and series"), "Netflix, Prime, Disney+"),
        Scheda::Google => (g::CLOUD, "Google", due("Gmail, Drive, Documenti", "Gmail, Drive, Docs")),
        Scheda::Siti => (g::GLOBE, due("I tuoi siti", "Your sites"), due("Fino a quattro, li scegli tu", "Up to four, you choose them")),
        Scheda::Chiedi => ('\u{E8BD}', due("Chiedi", "Ask"), "ChatGPT, Gemini, Copilot"),
        Scheda::Consumi => (g::SPEED, due("Consumi", "Limits"), due("Quanto resta con Claude o Codex", "What is left with Claude or Codex")),
    }
}

pub fn fila(ui: &mut Ui, a: Rect) {
    let v = scelte(ui.st);
    for (n, r) in posti(ui.st, a).into_iter().enumerate() {
        let Some(r) = r else { continue };
        let slot = n as u8;
        let sceglie = ui.st.vetrina.is_some();
        // While one is choosing the cards only show themselves.
        let prima = ui.out.spots.len();
        match v[n] {
            Scheda::Vuota => {
                ui.p.stroke(r.inset(0.5, 0.5), CARD - 0.5, 1.0, ui.c.line);
                ui.center(due("Vuota", "Empty"), r, 13.0, 400, ui.c.dim);
            }
            Scheda::Usate => usate(ui, r),
            Scheda::Consumi => consumi(ui, r),
            x => con_campo(ui, r, slot, x),
        }
        if sceglie {
            if v[n] != Scheda::Siti {
                ui.out.spots.truncate(prima);
            }
            let nome = if n == 0 { due("Card a sinistra", "Card at the left") } else { due("Card a destra", "Card at the right") };
            let s = Spot { role: Role::Radio(ui.st.vetrina == Some(slot)), ..ui.spot(r, nome, CARD, Act::Vetrina(Some(slot))).clone() };
            ui.out.spots.pop();
            // Below what can be taken away on it.
            ui.out.spots.insert(prima, s);
            if ui.st.vetrina == Some(slot) {
                ui.out.ring = Some((r, CARD));
            }
        }
    }
}

/// Instead of the cover: all the cards there are.
pub fn galleria(ui: &mut Ui, mut a: Rect) {
    let c = ui.c;
    let Some(slot) = ui.st.vetrina else { return };
    let ora = scelte(ui.st)[slot as usize];
    let h = (a.h - 8.0) / 2.0;
    for riga in TUTTE.chunks(4) {
        for (r, x) in a.cut_top(h).columns(4, 8.0).into_iter().zip(riga) {
            let (glyph, nome, che) = parole(*x);
            card(ui, r);
            let mut q = r.inset(13.0, 8.0);
            ui.p.icon(glyph, q.cut_top(18.0).cut_left(20.0), 17.0, c.accent);
            q.cut_top(3.0);
            ui.text(nome, q.cut_top(18.0), 13.0, 400, c.text);
            ui.para(che, q, 10.5, c.dim);
            if ora == *x {
                ui.p.stroke(r.inset(1.0, 1.0), CARD - 1.0, 2.0, c.accent);
            }
            ui.spot(r, nome, CARD, Act::Scheda(*x)).role = Role::Radio(ora == *x);
        }
        a.cut_top(8.0);
    }
}
/// Instead of the search: which place is being filled.
pub fn piede(ui: &mut Ui, r: Rect) {
    let Some(slot) = ui.st.vetrina else { return };
    ui.p.fill(r, CARD, ui.c.card);
    let mut a = r.inset(6.0, 6.0);
    ui.slim(a.cut_right(84.0), None, due("Fatto", "Done"), Kind::Primary, Act::Vetrina(None));
    a.cut_right(6.0);
    // One of the two has to be there.
    if scelte(ui.st)[1 - slot as usize] != Scheda::Vuota {
        ui.slim(a.cut_right(112.0), None, due("Lascia vuota", "Leave empty"), Kind::Normal, Act::Scheda(Scheda::Vuota));
        a.cut_right(6.0);
    }
    a.cut_left(10.0);
    ui.text(if slot == 0 { due("Card a sinistra: scegline una", "Card at the left: choose one") } else { due("Card a destra: scegline una", "Card at the right: choose one") }, a, 13.0, 400, ui.c.text);
}

// The cards.

enum Segno {
    Glifo(char),
    Lettera(String),
    /// Two letters, for names that begin alike.
    Sigla(&'static str),
}
/// A search, and four places.
fn con_campo(ui: &mut Ui, r: Rect, slot: u8, x: Scheda) {
    let c = ui.c;
    card(ui, r);
    let mut a = r.inset(10.0, 10.0);
    let mut top = a.cut_top(40.0);
    a.cut_top(8.0);
    ui.p.fill(top, 11.0, c.card);
    top.cut_left(12.0);
    if x == Scheda::Youtube {
        let logo = top.cut_left(28.0).center(28.0, 20.0);
        ui.p.fill(logo, 6.0, rgb(0xff0033));
        ui.p.vector("M0 0L9 5L0 10Z", (logo.cx() - 4.0, logo.cy() - 5.0), None, WHITE);
    } else {
        ui.p.icon(parole(x).0, top.cut_left(22.0), 16.0, c.accent);
    }
    top.cut_left(10.0);
    let siti = &ui.st.cfg.start.sites;
    let scrive = x == Scheda::Siti && (siti.is_empty() || ui.st.vetrina.is_some() || ui.st.field == Some(Field::Sito)) && siti.len() < Start::SITES;
    let campo = if scrive { Field::Sito } else { Field::Carta(slot) };
    let cosa = match x {
        _ if scrive => due("Scrivi un indirizzo, poi Invio", "Write an address, then Enter"),
        Scheda::Youtube => due("Cerca su YouTube", "Search YouTube"),
        Scheda::Cartelle => due("Cerca una cartella", "Search a folder"),
        Scheda::Film => due("Cerca un film", "Search a film"),
        Scheda::Google => due("Cerca in Drive", "Search Drive"),
        Scheda::Chiedi => due("Chiedi qualcosa", "Ask something"),
        _ => due("Cerca sul web", "Search the web"),
    };
    let segno = if scrive { g::ADD } else if x == Scheda::Chiedi { g::RIGHT } else { g::SEARCH };
    ui.icon_button(top.cut_right(38.0).center(32.0, 32.0), segno, cosa, Act::Submit(campo));
    ui.spot(top, cosa, 9.0, Act::Field(campo)).role = Role::Field;
    ui.edit(top, campo, cosa, 13.0);

    let gl = Segno::Glifo;
    let url = |u: &str| Act::Url(u.into());
    let let_ = |s: &str| Segno::Lettera(s.into());
    let posti: Vec<(Segno, String, Act)> = match x {
        Scheda::Youtube => vec![
            (gl(g::HOME), "Home".into(), url("https://www.youtube.com/")),
            (gl('\u{E8EA}'), "Shorts".into(), url("https://www.youtube.com/shorts")),
            (gl('\u{E8F1}'), due("Iscrizioni", "Subs").into(), url("https://www.youtube.com/feed/subscriptions")),
            (gl('\u{E9D2}'), "Studio".into(), url("https://studio.youtube.com/")),
        ],
        // By name, so that they are found wherever OneDrive or somebody has put them.
        Scheda::Cartelle => vec![
            (gl(g::DOWNLOAD), "Download".into(), url("shell:Downloads")),
            (gl(g::FILE), due("Documenti", "Documents").into(), url("shell:Personal")),
            (gl(g::PICTURE), due("Immagini", "Pictures").into(), url("shell:My Pictures")),
            (gl(g::SCREEN), "Desktop".into(), url("shell:Desktop")),
        ],
        Scheda::Film => vec![
            (let_("Netflix"), "Netflix".into(), url("https://www.netflix.com/")),
            (let_("Prime"), "Prime Video".into(), url("https://www.primevideo.com/")),
            (let_("Disney"), "Disney+".into(), url("https://www.disneyplus.com/")),
            (let_("RaiPlay"), "RaiPlay".into(), url("https://www.raiplay.it/")),
        ],
        Scheda::Google => vec![
            (gl('\u{E715}'), "Gmail".into(), url("https://mail.google.com/")),
            (gl(g::CLOUD), "Drive".into(), url("https://drive.google.com/")),
            (gl(g::FILE), due("Documenti", "Docs").into(), url("https://docs.google.com/document/")),
            (gl('\u{E714}'), "Meet".into(), url("https://meet.google.com/")),
        ],
        // What is written goes along.
        Scheda::Chiedi => [Chi::ChatGpt, Chi::Gemini, Chi::Copilot, Chi::Claude].map(|k| (Segno::Sigla(sigla(k)), k.nome().to_string(), Act::Chiedi(k, ui.st.draft(campo).trim().to_string()))).into(),
        _ => {
            let mut v: Vec<_> = siti.iter().map(|s| (let_(host(s)), host(s).to_string(), url(s))).collect();
            if v.len() < Start::SITES {
                v.push((gl(g::ADD), due("Aggiungi", "Add").into(), Act::Field(Field::Sito)));
            }
            v
        }
    };
    let toglie = x == Scheda::Siti && ui.st.vetrina.is_some();
    for (n, (q, (segno, nome, act))) in a.columns(4, 6.0).into_iter().zip(posti).enumerate() {
        ui.p.fill(q, 11.0, c.track);
        let su = rect(q.x, q.cy() - 26.0, q.w, 26.0);
        match segno {
            Segno::Glifo(k) => ui.p.icon(k, su, 18.0, c.text),
            Segno::Sigla(k) => {
                let s = su.center(26.0, 24.0);
                ui.p.fill(s, 7.0, c.raised);
                ui.center(k, s, 11.5, 400, c.text);
            }
            Segno::Lettera(k) => letter(ui.p, &c, &k, su.center(24.0, 24.0), 1.0),
        }
        ui.center(&nome, rect(q.x + 4.0, q.cy() + 5.0, q.w - 8.0, 18.0), 11.0, 400, c.text);
        if toglie && n < siti.len() {
            ui.p.icon(g::CLOSE, rect(q.right() - 20.0, q.y + 4.0, 16.0, 16.0), 10.0, c.dim);
            ui.spot(q, &format!("{} {nome}", due("Togli", "Remove")), 11.0, Act::Sito(n));
        } else {
            ui.spot(q, &nome, 11.0, act);
        }
    }
}
pub fn sigla(k: Chi) -> &'static str {
    match k {
        Chi::DuckAi => "Du",
        Chi::ChatGpt => "Gp",
        Chi::Gemini => "Ge",
        Chi::Copilot => "Co",
        Chi::Claude => "Cl",
        Chi::ClaudeCode => "CC",
    }
}
/// The name of a site: its address without what all of them have.
fn host(url: &str) -> &str {
    let h = url.split("://").last().unwrap_or(url);
    let h = h.split(['/', '?', '#']).next().unwrap_or(h);
    h.strip_prefix("www.").unwrap_or(h)
}

fn usate(ui: &mut Ui, r: Rect) {
    let st = ui.st;
    card(ui, r);
    let mine = pinned(st);
    let mut v = most(st);
    v.extend(COMUNI.iter().filter(|id| st.app(id).is_some()).map(|s| s.to_string()));
    let mut seen: std::collections::HashSet<String> = mine.into_iter().take(MINE).collect();
    v.retain(|id| seen.insert(id.clone()));
    let mut a = r.inset(8.0, 8.0);
    let cols = if r.w > 500.0 { 6 } else { 3 };
    let rows = 6 / cols;
    let h = a.h / rows as f32;
    for riga in v.chunks(cols).take(rows) {
        for (q, id) in a.cut_top(h).columns(cols, 4.0).into_iter().zip(riga) {
            let nome = st.app_name(id);
            ui.spot(q, &nome, 11.0, Act::Launch(id.clone())).alt = Act::Open(What::Menu(Menu::StartApp(id.clone())));
            ui.picture(&super::start::app_icon(st, id), rect(q.x, q.y + 6.0, q.w, 32.0).center(32.0, 32.0));
            ui.center(&nome, rect(q.x + 5.0, q.y + 42.0, q.w - 10.0, 18.0), 11.0, 400, ui.c.text);
        }
    }
}

/// One line of a limit: name, how much is used, and when it starts again in local time.
fn riga(ui: &mut Ui, a: &mut Rect, name: &str, v: Option<(u32, Option<i64>)>) {
    let (st, c) = (ui.st, ui.c);
    a.cut_top(5.0);
    let mut line = a.cut_top(23.0);
    // What was over by now has started again from nothing.
    let v = v.map(|(used, end)| if end.is_some_and(|e| e < st.now) { (0, None) } else { (used, end) });
    let much = v.map_or("–".into(), |v| format!("{}%", v.0));
    ui.right(&much, line.cut_right(56.0), 17.0, 400, c.text);
    let nw = ui.p.measure(name, 12.5, 400) + 10.0;
    ui.text(name, line.cut_left(nw), 12.5, 400, c.text);
    if let Some(e) = v.and_then(|v| v.1) {
        let d = Date::of(e);
        let day = match d.days() - st.today().days() {
            0 => due("alle", "at").to_string(),
            1 => due("domani alle", "tomorrow at").into(),
            _ => format!("{} {} {},", smooth_core::i18n::weekday_short(d.weekday()).trim_end_matches('.'), d.d, smooth_core::i18n::month(d.m).to_lowercase().chars().take(3).collect::<String>()),
        };
        ui.text(&format!("{} {day} {}", due("riparte", "starts again"), st.clock(minutes(e))), line, 11.0, 400, c.dim);
    }
    let bar = a.cut_top(7.0);
    ui.p.fill(bar, 3.5, c.track);
    if let Some((used, _)) = v.filter(|v| v.0 > 0) {
        ui.p.fill(rect(bar.x, bar.y, (bar.w * used.min(100) as f32 / 100.0).max(7.0), bar.h), 3.5, if used >= 80 { FIAMMA } else { c.accent });
    }
}
/// What is used of Claude Code, or else of Codex.
fn consumi(ui: &mut Ui, r: Rect) {
    let (st, c) = (ui.st, ui.c);
    card(ui, r);
    let mut a = r.inset(16.0, 9.0);
    let codex = st.accounts.iter().find(|p| p.id == "codex").filter(|_| !st.claude_there);
    if !st.claude_there && codex.is_none() {
        let mut q = a.inset(0.0, 14.0);
        ui.text(due("Consumi", "Limits"), q.cut_top(26.0), 14.0, 400, c.text);
        ui.para(due("Qui vedi quanto ti resta con Claude Code o con Codex. Su questo PC non c'è nessuno dei due.", "Here you see what is left with Claude Code or Codex. Neither is on this computer."), q, 12.0, c.dim);
        return;
    }
    let nome = if codex.is_some() { "Codex" } else { "Claude" };
    let mut head = a.cut_top(28.0);
    let app = st.apps.iter().find(|a| a.name == nome).map(|a| a.id.clone());
    let u = st.claude.clone().unwrap_or_default();
    let read = codex.map_or(u.read, |p| p.seen);
    let note = if st.asking_claude && codex.is_none() {
        due("aggiorno…", "updating…").to_string()
    } else if read > 0 {
        super::home::ago(st, read)
    } else {
        String::new()
    };
    let w = ui.p.measure(&note, 11.0, 400) + 2.0;
    ui.right(&note, head.cut_right(w), 11.0, 400, c.dim);
    if let Some(id) = app {
        ui.spot(rect(head.x - 6.0, head.y, 96.0, head.h), &format!("{} {nome}", tr("Open")), 9.0, Act::Launch(id.clone()));
        ui.picture(&super::start::app_icon(st, &id), head.cut_left(22.0).center(22.0, 22.0));
        head.cut_left(9.0);
    }
    ui.text(nome, head, 14.0, 400, c.text);
    if let Some(p) = codex {
        // It speaks in UTC, the card in the time of the wall.
        let shift = st.now - super::bar::utc(st);
        for w in p.windows.iter().filter(|w| w.label.is_empty()).take(2) {
            let name = if w.length > 86400 { due("Settimana", "Week") } else { due("Ultime ore", "Last hours") };
            riga(ui, &mut a, name, Some((w.used.round() as u32, (w.resets_at > 0).then_some(w.resets_at + shift))));
        }
        return;
    }
    riga(ui, &mut a, due("Ultime 5 ore", "Last 5 hours"), u.hours);
    riga(ui, &mut a, due("Settimana", "Week"), u.week);
    if let Some(d) = st.renewal().filter(|_| a.h >= 24.0) {
        let d = crate::claude::renewal(d, st.today());
        let line = a.cut_bottom(22.0);
        ui.text(due("Rinnovo abbonamento", "Renewal"), line, 12.5, 400, c.text);
        ui.right(&format!("{} {}", d.d, smooth_core::i18n::month(d.m).to_lowercase()), line, 12.5, 400, c.text);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_site_is_called_by_its_name() {
        assert_eq!(super::host("https://www.ansa.it/sito?x=1"), "ansa.it");
        assert_eq!(super::host("github.com"), "github.com");
    }
}
