//! «Did you know?»: one hidden thing at a time, on a day when it would have helped. Each is said once, and one a day at most.
//! All of these are real: whoever changes one of them changes its line here.
use super::carta::{Demo, Mezzo};
use super::idea::Idea;
use super::trova::due;
use crate::compagno::Cosa;
use crate::state::*;

pub struct Funzione {
    pub id: &'static str,
    /// What has to have happened today, and how often.
    momento: (&'static str, u32),
    titolo: (&'static str, &'static str),
    /// `{}` is how often it happened.
    testo: (&'static str, &'static str),
    /// Whether it is switched on: nobody is sent to a door that is locked.
    c_e: fn(&State) -> bool,
    come: Come,
}
enum Come {
    Mostra(Demo),
    Prova(fn() -> Act),
}
use Come::*;

pub const FUNZIONI: [Funzione; 14] = [
    Funzione {
        id: "rotella",
        momento: ("volume", 3),
        titolo: ("Il volume, senza aprire niente", "The volume, without opening anything"),
        testo: ("Oggi l'hai cambiato {} volte dal pannello. Gira la rotella sull'altoparlante della barra.", "You changed it {} times in the panel today. Turn the wheel over the loudspeaker of the bar."),
        c_e: |_| true,
        come: Mostra(Demo::Rotella),
    },
    Funzione {
        id: "winv",
        momento: ("copie", 8),
        titolo: ("Tutto quello che copi resta", "All that you copy stays"),
        testo: ("Oggi hai copiato {} cose. Con Win + V le ritrovi tutte, anche le immagini.", "You copied {} things today. Win + V finds them all, pictures too."),
        c_e: |st| st.cfg.feeds.clipboard && st.cfg.general.clips_key,
        come: Prova(|| Act::Toggle(What::Clips)),
    },
    Funzione {
        id: "conti",
        momento: ("calcolatrice", 1),
        titolo: ("I conti si fanno in Start", "Start does the sums"),
        testo: ("Hai aperto la calcolatrice. Scrivi 12*8 in Start e il risultato è già lì.", "You opened the calculator. Type 12*8 in Start and there is the result."),
        c_e: |_| true,
        come: Prova(|| Act::Open(What::Start)),
    },
    Funzione {
        id: "timer",
        momento: ("orologio", 1),
        titolo: ("Il timer si scrive", "A timer is typed"),
        testo: ("Hai aperto l'Orologio. In Start scrivi «timer 10» e parte da lì.", "You opened the Clock. Type «timer 10» in Start and it starts there."),
        c_e: |_| true,
        come: Prova(|| Act::Open(What::Start)),
    },
    Funzione {
        id: "numeri",
        momento: ("barra", 12),
        titolo: ("Le app della barra hanno un numero", "The apps on the bar have a number"),
        testo: ("Oggi hai premuto {} icone. Win + 1 apre la prima, Win + 2 la seconda, fino a 9.", "You pressed {} icons today. Win + 1 opens the first, Win + 2 the second, up to 9."),
        c_e: |st| st.cfg.general.win_key,
        come: Mostra(Demo::Tasti(&["Win", "2"])),
    },
    Funzione {
        id: "rotellina",
        momento: ("nuova finestra", 2),
        titolo: ("Un'altra finestra, un colpo solo", "Another window at one stroke"),
        testo: ("Premi la rotella del mouse su un'icona della barra: apre un'altra finestra.", "Press the wheel of the mouse on an icon of the bar: it opens another window."),
        c_e: |st| !st.cfg.bar.middle_click_closes,
        come: Mostra(Demo::Mouse),
    },
    Funzione {
        id: "alttab",
        momento: ("alt tab", 12),
        titolo: ("Alt + Tab sa cercare", "Alt + Tab can search"),
        testo: ("Tieni Alt, premi Tab e scrivi il nome: resta solo la finestra che cerchi. Canc la chiude.", "Hold Alt, press Tab and type the name: only the window you want is left. Del closes it."),
        c_e: |st| st.cfg.general.alt_tab,
        come: Mostra(Demo::Tasti(&["Alt", "Tab", "N"])),
    },
    Funzione {
        id: "schermata",
        momento: ("schermate", 2),
        titolo: ("Le schermate si trascinano", "Screenshots can be dragged"),
        testo: ("Appena ne fai una resta qualche secondo qui da me: trascinala dove ti serve.", "Each stays with me for some seconds: drag it to where you need it."),
        c_e: |st| st.cfg.alerts.shots,
        come: Prova(|| Act::Url("ms-screenclip:".into())),
    },
    Funzione {
        id: "zittisci",
        momento: ("ignorate", 4),
        titolo: ("Un'app parla troppo?", "Does an app talk too much?"),
        testo: ("Oggi hai scartato {} notifiche. Premine una qui da me e scegli «Zittisci».", "You dismissed {} notifications today. Press one here and choose «Mute»."),
        c_e: |st| st.cfg.alerts.in_pill,
        come: Prova(|| Act::Open(What::Settings(Page::Alerts))),
    },
    Funzione {
        id: "destro",
        momento: ("impostazioni", 2),
        titolo: ("Le impostazioni sono sotto il mouse", "The settings are under the mouse"),
        testo: ("Tasto destro sull'orologio o su di me: il menu della barra è lì.", "Right-click the clock, or me: there is the menu of the bar."),
        c_e: |_| true,
        come: Mostra(Demo::Destro),
    },
    Funzione {
        id: "tab",
        momento: ("ricerche", 6),
        titolo: ("Cerca solo quello che vuoi", "Search only for what you want"),
        testo: ("Mentre scrivi in Start, Tab passa da un tipo all'altro: app, documenti, immagini.", "While you type in Start, Tab goes from one kind to the next: apps, documents, pictures."),
        c_e: |_| true,
        come: Mostra(Demo::Tasti(&["Tab"])),
    },
    Funzione {
        id: "winc",
        momento: ("companion", 5),
        titolo: ("Arrivo anche con Win + C", "I also come with Win + C"),
        testo: ("Oggi mi hai aperto {} volte col mouse. Da qualunque programma basta Win + C.", "You opened me {} times with the mouse today. Win + C works from any program."),
        c_e: |st| st.cfg.general.win_key,
        come: Mostra(Demo::Tasti(&["Win", "C"])),
    },
    Funzione {
        id: "file",
        momento: ("file copiati", 3),
        titolo: ("I file puoi lasciarli cadere qui", "Files can be dropped here"),
        testo: ("Trascinane uno su di me: alleggerisco i video, trasformo le foto, riassumo i documenti.", "Drag one onto me: I make films lighter, turn pictures into JPG, sum up documents."),
        c_e: |st| st.cfg.home.stash,
        come: Mostra(Demo::Cade),
    },
    Funzione {
        id: "quando",
        momento: ("todo", 2),
        titolo: ("Certe cose non hanno un'ora", "Some things have no hour"),
        testo: ("Scrivimi qui sotto «quando apro Word, salva una copia». Te lo dico in quel momento.", "Type here below «when I open Word, save a copy». I will say so then."),
        c_e: |_| true,
        come: Prova(|| Act::Field(Field::Chiedi)),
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
    let demo = match f.come {
        Mostra(d) if st.comp.mostra.is_some() => Some(d),
        _ => None,
    };
    let volte = st.comp.volte(f.momento.0, oggi).max(f.momento.1);
    Some(Idea {
        id: format!("{ID}{}", f.id),
        title: due(f.titolo.0, f.titolo.1).into(),
        sub: due("Lo sapevi?", "Did you know?").into(),
        yes: match f.come {
            Mostra(_) => (if demo.is_some() { due("Rivedi", "Once more") } else { due("Fammi vedere", "Show me") }, Act::Comp(Cosa::Mostra)),
            Prova(a) => (due("Prova", "Try it"), Act::Comp(Cosa::Prova(std::rc::Rc::new(a())))),
        },
        no: Some((due("Lo so già", "I know"), Act::Comp(Cosa::LoSo(f.id)))),
        mezzo: Mezzo::Testo(due(f.testo.0, f.testo.1).replace("{}", &volte.to_string()), demo),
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
