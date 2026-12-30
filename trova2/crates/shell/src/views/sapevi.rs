//! «Did you know?»: one hidden thing at a time, on a day when it would have helped. Each is said once, and one a day at most.
//! All of these are real: whoever changes one of them changes its line here.
use super::carta::{Demo, Mezzo};
use super::idea::Idea;
use super::trova::due;
use crate::compagno::Cosa;
use crate::state::*;
use smooth_compose::sea::Mood;

pub struct Funzione {
    pub id: &'static str,
    /// What has to have happened today, and how often.
    momento: (&'static str, u32),
    /// What to do, and how.
    titolo: (&'static str, &'static str),
    come: (&'static str, &'static str),
    /// Whether it is switched on: nobody is sent to a door that is locked.
    c_e: fn(&State) -> bool,
    demo: Demo,
    prova: fn() -> Act,
}

pub const FUNZIONI: [Funzione; 12] = [
    Funzione {
        id: "rotella",
        momento: ("volume", 3),
        titolo: ("Volume? Usa la rotella", "Volume? Use the wheel"),
        come: ("Col mouse sull'altoparlante della barra", "With the mouse over the loudspeaker"),
        c_e: |_| true,
        demo: Demo::Rotella,
        prova: || Act::None,
    },
    Funzione {
        id: "winv",
        momento: ("copie", 8),
        titolo: ("Ritrovi tutto ciò che copi", "Find all you copied"),
        come: ("Premi Windows e V insieme", "Press Windows and V together"),
        c_e: |st| st.cfg.feeds.clipboard && st.cfg.general.clips_key,
        demo: Demo::Copia,
        prova: || Act::Toggle(What::Clips),
    },
    Funzione {
        id: "conti",
        momento: ("calcolatrice", 1),
        titolo: ("Fai i conti in Start", "Do sums in Start"),
        come: ("Scrivi 12*8: il risultato è già lì", "Type 12*8 and the result is there"),
        c_e: |_| true,
        demo: Demo::Scrivi("12*8", "96"),
        prova: || Act::Open(What::Start),
    },
    Funzione {
        id: "timer",
        momento: ("orologio", 1),
        titolo: ("Avvia un timer da Start", "Start a timer from Start"),
        come: ("Scrivi «timer 10» e premi Invio", "Type “timer 10” and press Enter"),
        c_e: |_| true,
        demo: Demo::Scrivi("timer 10", "10:00"),
        prova: || Act::Open(What::Start),
    },
    Funzione {
        id: "numeri",
        momento: ("barra", 12),
        titolo: ("Apri le app coi numeri", "Open apps by number"),
        come: ("Windows e 2 apre la seconda della barra", "Windows and 2 opens the second one"),
        c_e: |st| st.cfg.general.win_key,
        demo: Demo::Tasti(&["Win", "2"]),
        prova: || Act::None,
    },
    Funzione {
        id: "rotellina",
        momento: ("nuova finestra", 2),
        titolo: ("Apri un'altra finestra", "Open another window"),
        come: ("Premi la rotella sull'icona della barra", "Press the wheel on its icon in the bar"),
        c_e: |st| !st.cfg.bar.middle_click_closes,
        demo: Demo::Mouse,
        prova: || Act::None,
    },
    Funzione {
        id: "alttab",
        momento: ("alt tab", 12),
        titolo: ("Trova una finestra", "Find a window"),
        come: ("Tieni Alt, premi Tab e scrivi il nome", "Hold Alt, press Tab and type the name"),
        c_e: |st| st.cfg.general.alt_tab,
        demo: Demo::Tasti(&["Alt", "Tab", "N"]),
        prova: || Act::None,
    },
    Funzione {
        id: "schermata",
        momento: ("schermate", 2),
        titolo: ("Trascina le tue schermate", "Drag your screenshots"),
        come: ("Appena fatte, prendile dalla pillola", "Take them from the pill, right after"),
        c_e: |st| st.cfg.alerts.shots,
        demo: Demo::Trascina,
        prova: || Act::Url("ms-screenclip:".into()),
    },
    Funzione {
        id: "zittisci",
        momento: ("ignorate", 4),
        titolo: ("Zittisci un'app", "Mute an app"),
        come: ("Scegli chi può avvisarti", "Choose who may tell you things"),
        c_e: |st| st.cfg.alerts.in_pill,
        demo: Demo::Muto,
        prova: || Act::Open(What::Settings(Page::Alerts)),
    },
    Funzione {
        id: "destro",
        momento: ("impostazioni", 2),
        titolo: ("Le impostazioni, subito", "The settings, at once"),
        come: ("Tasto destro sull'orologio della barra", "Right-click the clock of the bar"),
        c_e: |_| true,
        demo: Demo::Destro,
        prova: || Act::None,
    },
    Funzione {
        id: "tab",
        momento: ("ricerche", 6),
        titolo: ("Cerca solo app, o solo file", "Only apps, or only files"),
        come: ("Mentre scrivi in Start, premi Tab", "While you type in Start, press Tab"),
        c_e: |_| true,
        demo: Demo::Tasti(&["Tab"]),
        prova: || Act::Open(What::Start),
    },
    Funzione {
        id: "winc",
        momento: ("companion", 5),
        titolo: ("Chiamami dalla tastiera", "Call me from the keyboard"),
        come: ("Premi Windows e C insieme", "Press Windows and C together"),
        c_e: |st| st.cfg.general.win_key,
        demo: Demo::Tasti(&["Win", "C"]),
        prova: || Act::None,
    },
];

pub const ID: &str = "sapevi:";

/// The one for today: that which was begun, or else the first that would have helped.
pub fn consiglio(st: &State) -> Option<Idea> {
    let oggi = st.today();
    let m = &st.comp.mem;
    let f = match &m.sapevi {
        // It was seen: that is it for today.
        Some((d, id)) if *d == oggi => FUNZIONI.iter().find(|f| f.id == *id && !m.sapute.contains(f.id))?,
        _ => FUNZIONI.iter().find(|f| !m.sapute.contains(f.id) && st.comp.volte(f.momento.0, oggi) >= f.momento.1 && (f.c_e)(st))?,
    };
    Some(Idea {
        id: format!("{ID}{}", f.id),
        sopra: due("Lo sapevi?", "Did you know?"),
        title: due(f.titolo.0, f.titolo.1).into(),
        sub: due(f.come.0, f.come.1).into(),
        yes: (due("Provo", "Let me try"), Act::Comp(Cosa::Prova(std::rc::Rc::new((f.prova)())))),
        no: Some((due("Lo so già", "I know"), Act::Comp(Cosa::LoSo(f.id)))),
        mood: Mood::Sapevi,
        mezzo: Mezzo::Trucco(f.demo),
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::super::puntini::tests::alle;
    use super::*;
    #[test]
    fn una_volta_sola_e_quando_serviva() {
        let mut st = alle(15, 0);
        let dice = |st: &State| consiglio(st).map_or(String::new(), |i| i.id);
        assert_eq!(dice(&st), "", "nothing has happened");
        for _ in 0..3 {
            st.comp.conta("volume", st.today());
        }
        assert_eq!(dice(&st), "sapevi:rotella");
        st.comp.conta("calcolatrice", st.today());
        // Seen, and the panel was closed: no other one today.
        st.comp.visto("sapevi:rotella", st.today());
        assert_eq!(dice(&st), "");
        st.now += 86400;
        assert_eq!(dice(&st), "", "yesterday's calculator");
        st.comp.conta("calcolatrice", st.today());
        for _ in 0..9 {
            st.comp.conta("volume", st.today());
        }
        assert_eq!(dice(&st), "sapevi:conti", "never the same twice");
    }
    #[test]
    fn non_manda_a_una_porta_chiusa() {
        let mut st = alle(15, 0);
        (0..20).for_each(|_| st.comp.conta("alt tab", st.today()));
        st.cfg.general.alt_tab = false;
        assert!(consiglio(&st).is_none());
        st.cfg.general.alt_tab = true;
        assert!(consiglio(&st).is_some());
        let ids: std::collections::HashSet<_> = FUNZIONI.iter().map(|f| f.id).collect();
        assert_eq!(ids.len(), FUNZIONI.len());
    }
}
