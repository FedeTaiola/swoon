//! Help in the settings: what do you want to do, what is here and what is missing, and what to do when it goes wrong.
use super::settings::List;
use super::trova::due;
use super::welcome::{racconta, stato};
use crate::aggiunte::{Arrivo, Cosa};
use crate::state::*;
use smooth_core::config::Chi;
use smooth_core::i18n::tr;
use smooth_core::quando::piano;

const PAGES: usize = 4;
/// What somebody may want to do, in the words they may use for it, and where that is.
fn voci() -> [(&'static str, &'static str, &'static str, Act); 8] {
    let page = |p| Act::Open(What::Settings(p));
    [
        (due("Mettere la mia foto in Start", "Put my photo on Start"), due("Si sceglie, si sposta e si taglia lì", "Choose it, move it and cut it there"), "foto nome immagine viso photo name picture", page(Page::You)),
        (due("Cambiare le card di Start", "Change the cards of Start"), due("YouTube, cartelle, film, i tuoi siti e altre", "YouTube, folders, films, your sites and more"), "card youtube claude siti film cards sites", Act::Vetrina(Some(0))),
        (due("Spostare la barra in alto", "Move the bar to the top"), due("«Posizione sullo schermo»", "“Place on the screen”"), "barra posizione sopra sotto bar top bottom", page(Page::Bar)),
        (due("Tornare alla barra di Windows", "Go back to the taskbar of Windows"), due("Togli «Sostituisci la barra», oppure esci da Info", "Turn off “Replace the taskbar”, or quit under About"), "barra togliere uscire disinstallare spegnere taskbar quit remove", page(Page::General)),
        (due("Collegare il mio calendario", "Connect my calendar"), due("Serve l'indirizzo segreto: lì c'è scritto dove trovarlo", "It takes the secret address: it says there where to find it"), "calendario impegni google outlook apple calendar events", page(Page::Feeds)),
        (due("Far parlare meno un'app", "Make an app speak less"), due("Parla, solo il numerino, oppure muta", "Speaks, only a number, or mute"), "notifiche silenzio muta zitta avvisi notifications quiet mute", page(Page::Alerts)),
        (due("Rivedere quello che ho copiato", "See what I copied"), due("Anche con Win+V", "With Win+V too"), "copia incolla appunti copiato clipboard paste", Act::Open(What::Clips)),
        (due("Cercare dentro una finestra Salva", "Search from a Save window"), due("Con Salva aperta premi il tasto Windows: la cartella che scegli arriva lì", "With Save open press the Windows key: the folder you choose goes there"), "cartella file salva apri save open folder", Act::None),
    ]
}
fn trova(q: &str) -> Vec<(&'static str, &'static str, Act)> {
    let q = piano(q);
    let v = voci().into_iter().filter(|v| {
        let t = piano(&format!("{} {}", v.0, v.2));
        let words: Vec<&str> = t.split(' ').collect();
        q.split(' ').filter(|w| w.len() > 2).all(|w| words.iter().any(|x| x.starts_with(w)))
    });
    v.map(|v| (v.0, v.1, v.3)).collect()
}
/// What Windows does not let Swoon do: its name, and the page where that is changed.
const PERMESSI: [(&str, &str, &str, &str); 3] =
    [("userNotificationListener", "Notifiche", "Notifications", "notifications"), ("location", "Posizione", "Location", "location"), ("microphone", "Microfono", "Microphone", "microphone")];
pub fn negati() -> Vec<usize> {
    use windows::Win32::System::Registry::HKEY_CURRENT_USER;
    const STORE: &str = r"Software\Microsoft\Windows\CurrentVersion\CapabilityAccessManager\ConsentStore";
    let no = |p: String| smooth_platform::util::reg_text(HKEY_CURRENT_USER, &p, "Value").is_some_and(|v| v == "Deny");
    (0..PERMESSI.len()).filter(|i| no(format!(r"{STORE}\{}", PERMESSI[*i].0)) || no(format!(r"{STORE}\{}\NonPackaged", PERMESSI[*i].0))).collect()
}
/// The version of Windows and the screens.
pub fn macchina() -> String {
    use smooth_platform::util::{monitors, reg_text};
    use windows::Win32::System::Registry::HKEY_LOCAL_MACHINE;
    let build = reg_text(HKEY_LOCAL_MACHINE, r"SOFTWARE\Microsoft\Windows NT\CurrentVersion", "CurrentBuildNumber").unwrap_or_default();
    let v: Vec<String> = monitors().iter().map(|m| format!("{}×{} {}%", m.w, m.h, (m.scale * 100.0).round())).collect();
    format!("Windows {build}\n{}: {}", due("Schermo", "Screens"), v.join(", "))
}
/// What helps whoever looks into a problem. Nothing in it tells who wrote it.
pub fn dettagli(st: &State) -> String {
    let have = |x: Cosa| if st.aggiunte[x as usize] == Arrivo::Pronta { due("sì", "yes") } else { "no" };
    let version = smooth_core::release::Version::own();
    format!("Swoon {version}\n{}\n{}: {}\nEverything: {}, {}: {}", st.macchina, due("Lingua", "Language"), smooth_core::i18n::language_code(), have(Cosa::Everything), due("voce", "voice"), have(Cosa::Voce))
}
fn segnala(st: &State) -> String {
    let body = format!("{}\n\n\n---\n{}", due("Cosa è successo:", "What happened:"), dettagli(st));
    format!("https://github.com/{}/issues/new?body={}", smooth_core::release::REPO, smooth_core::search::encode(&body))
}

pub fn draw(l: &mut List) {
    let st = l.ui.st;
    let cfg = &st.cfg;
    l.wide(Field::Aiuto, due("Cosa vuoi fare?", "What do you want to do?"));
    let q = st.draft(Field::Aiuto).trim();
    let v = trova(q);
    if v.is_empty() {
        l.note(due("Non trovo niente. Prova con una parola sola, per esempio «foto».", "I find nothing. Try a single word, for example “photo”."));
    }
    for (t, s, act) in v.into_iter().take(if q.is_empty() { PAGES } else { 8 }) {
        if matches!(act, Act::None) {
            l.row(t, s, 0.0);
        } else {
            l.button(t, s, due("Portami lì", "Take me there"), act);
        }
    }

    l.section(due("Cosa c'è e cosa manca", "What is here and what is missing"));
    for x in crate::aggiunte::TUTTE {
        let (name, cosa, peso) = racconta(x);
        match (&st.aggiunte[x as usize], x) {
            (Arrivo::Pronta, Cosa::Voce) => l.button(name, &format!("{}. {peso} {}", due("Pronta", "Ready"), due("sul disco", "on the disk")), tr("Remove"), Act::ViaVoce),
            (Arrivo::Pronta, _) => drop(l.row(name, &format!("{}. {cosa}", due("Pronto", "Ready")), 0.0)),
            (Arrivo::Manca, Cosa::Everything) => l.button(name, due("Manca. Vedo solo una parte dei file", "Missing. I see only some of the files"), due("Installa", "Install"), Act::Aggiungi(x)),
            (Arrivo::Manca, _) => l.button(name, &format!("{cosa}. {peso}"), due("Installa", "Install"), Act::Aggiungi(x)),
            (a @ Arrivo::Guasto(_), _) => l.button(name, &stato(a), tr("Try again"), Act::Aggiungi(x)),
            (a, _) => drop(l.row(name, &stato(a), 0.0)),
        }
    }
    let chi = Chi::scelto(cfg.ai.ask, st.claude_there);
    l.button(due("Assistente", "Assistant"), &format!("{}. {}", chi.nome(), super::risposte::come(chi)), due("Cambia", "Change"), Act::Open(What::Settings(Page::Ai)));
    let no = &st.negati;
    let title = due("Permessi di Windows", "Permissions of Windows");
    match no.first() {
        None => drop(l.row(title, due("Notifiche, posizione e microfono accesi", "Notifications, location and microphone are on"), 0.0)),
        Some(i) => {
            let names: Vec<&str> = no.iter().map(|i| due(PERMESSI[*i].1, PERMESSI[*i].2)).collect();
            l.button(title, &format!("{}: {}", due("Spenti", "Off"), names.join(", ")), due("Sistema", "Fix"), Act::Url(format!("ms-settings:privacy-{}", PERMESSI[*i].3)))
        }
    }

    l.section(due("Se qualcosa non va", "If something is wrong"));
    l.pair(
        due("Segnala un problema", "Report a problem"),
        due("Si apre GitHub: leggi e invii tu", "GitHub opens: you read it and send it"),
        &[(due("Copia i dettagli", "Copy the details"), Act::Copy(dettagli(st))), (due("Segnala", "Report"), Act::Url(segnala(st)))],
    );
    l.note(&format!("{} {}", due("Contiene solo questo:", "It holds only this:"), dettagli(st).replace('\n', " · ")));
    l.pair(due("Salva una copia", "Save a copy"), due("Impostazioni, nome e foto. Non i calendari", "Settings, name and photo. Not the calendars"), &[(due("Riprendi", "Restore"), Act::Riprendi), (due("Salva", "Save"), Act::Copia)]);
    let title = due("Rimetti come all'inizio", "Back to the beginning");
    if st.prima.is_some() {
        l.button(title, due("Fatto. Puoi ancora tornare a com'era", "Done. You can still go back"), due("Annulla", "Undo"), Act::ComEra);
    } else {
        l.button(title, due("Nome, foto e calendari restano. Prima salvo una copia", "Name, photo and calendars stay. A copy is saved first"), due("Rimetti", "Reset"), Act::DaCapo);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn it_understands_ones_own_words() {
        let first = |q: &str| trova(q).first().map(|v| v.0);
        assert_eq!(first("immagine"), Some(voci()[0].0));
        assert_eq!(first("disinstallare"), Some(voci()[3].0));
        assert_eq!(first("google"), Some(voci()[4].0));
        assert_eq!((trova("").len(), trova("astronave").len()), (8, 0));
    }
}
