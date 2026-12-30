//! What Swoon can bring in for whoever wants it: Everything, which knows every file, and the voice.
//! Each arrives by itself behind the scenes; one that fails does not stop the other.
use crate::app::App;
use crate::jobs::{Link, Msg};
use crate::state::*;
use crate::views::topic;
use crate::views::trova::due;
use smooth_platform::{detta, everything, util, web};
use std::path::Path;
use std::time::Duration;

/// Voidtools' own installer; the sum is the one they publish next to it.
const EVERYTHING: &str = "https://www.voidtools.com/Everything-1.4.1.1032.x64-Setup.exe";
const EVERYTHING_PESO: u64 = 1_998_736;
const EVERYTHING_SOMMA: &str = "c42efad041d4c0bb4d4ac97ae7cbe89f153ec1fe078772392e749c7f5d5282d3";
/// Its defaults without the icon on the desktop. The service lets it read the disks without asking every time.
const EVERYTHING_OPZIONI: &str = r#"/S -install-options "-app-data -disable-run-as-admin -install-service -install-run-on-system-startup -install-start-menu-shortcuts -uninstall-folder-context-menu -uninstall-url-protocol""#;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cosa {
    Everything,
    Voce,
}
pub const TUTTE: [Cosa; 2] = [Cosa::Everything, Cosa::Voce];
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Arrivo {
    #[default]
    Manca,
    Scarica(f32),
    /// Windows is asking whether it may be installed.
    Permesso,
    Pronta,
    Guasto(&'static str),
}
impl Arrivo {
    pub fn lavora(&self) -> bool {
        matches!(self, Arrivo::Scarica(_) | Arrivo::Permesso)
    }
}

/// What is there already. Nothing on its way is disturbed.
pub fn guarda(st: &mut State) {
    for x in TUTTE {
        let c = match x {
            Cosa::Everything => everything::installed(),
            Cosa::Voce => detta::pronta(),
        };
        let a = &mut st.aggiunte[x as usize];
        match a {
            Arrivo::Scarica(_) | Arrivo::Permesso => {}
            _ if c => *a = Arrivo::Pronta,
            Arrivo::Pronta => *a = Arrivo::Manca,
            _ => {}
        }
    }
}

fn prendi(link: Link, x: Cosa) {
    util::thread("addition", move || {
        let di = |a| link.send(Msg::Aggiunta(x, a));
        let r = match x {
            Cosa::Everything => installa(&di),
            Cosa::Voce => {
                let detto = std::cell::Cell::new(-1.0f32);
                let avanza = |v: f32| {
                    if v - detto.get() >= 0.005 {
                        detto.set(v);
                        di(Arrivo::Scarica(v));
                    }
                };
                detta::scarica(|| true, avanza).map_err(|e| match e {
                    detta::Intoppo::Posto => due("Servono 1,3 GB liberi", "It needs 1.3 GB of room"),
                    detta::Intoppo::Rovinato => due("È arrivata rovinata", "It arrived damaged"),
                    detta::Intoppo::Rete | detta::Intoppo::Fermato => due("Internet si è fermato", "The Internet has stopped"),
                })
            }
        };
        di(r.map_or_else(Arrivo::Guasto, |()| Arrivo::Pronta));
    });
}
fn installa(di: &dyn Fn(Arrivo)) -> Result<(), &'static str> {
    let rete = due("Internet si è fermato", "The Internet has stopped");
    let b = web::fetch(EVERYTHING, EVERYTHING_PESO as usize + 1, |n| di(Arrivo::Scarica(n as f32 / EVERYTHING_PESO as f32))).map_err(|_| rete)?;
    let dir = std::env::temp_dir().join(format!("swoon-everything-{}", std::process::id()));
    let r = std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(dir.join("Everything-Setup.exe"), b)).map_err(|_| due("Non c'è spazio", "There is no room")).and_then(|_| avvia(&dir.join("Everything-Setup.exe"), di));
    let _ = std::fs::remove_dir_all(dir);
    r
}
fn avvia(exe: &Path, di: &dyn Fn(Arrivo)) -> Result<(), &'static str> {
    use std::os::windows::fs::OpenOptionsExt;
    // Others may read it (1), but nobody can swap it between here and the installer.
    let _fermo = std::fs::OpenOptions::new().read(true).share_mode(1).open(exe);
    if _fermo.is_err() || util::sha256_file(exe).as_deref() != Some(EVERYTHING_SOMMA) {
        return Err(due("È arrivato rovinato", "It arrived damaged"));
    }
    di(Arrivo::Permesso);
    if !util::run(&exe.to_string_lossy(), EVERYTHING_OPZIONI, true) {
        return Err(due("Manca il tuo permesso", "It needs your permission"));
    }
    for n in 0..240 {
        std::thread::sleep(Duration::from_millis(500));
        // The installer may still be writing in the first moments.
        if n >= 8 && n % 8 == 0 {
            everything::wake();
        }
        if n >= 8 && everything::awake() {
            return Ok(());
        }
    }
    Err(due("Non si è installato", "It was not installed"))
}

impl App {
    /// Bring in what is missing of these.
    pub fn aggiungi(&mut self, cose: &[Cosa]) {
        guarda(&mut self.st);
        for x in cose {
            let a = &mut self.st.aggiunte[*x as usize];
            if self.run.hands_off || a.lavora() || *a == Arrivo::Pronta {
                continue;
            }
            *a = Arrivo::Scarica(0.0);
            prendi(self.link.clone(), *x);
        }
        self.dirty |= topic::VIEW;
    }
    pub fn aggiunta(&mut self, x: Cosa, a: Arrivo) {
        self.dirty |= topic::VIEW;
        // Who is looking at it needs no word about it.
        let visto = matches!(self.panel(), Some(What::Welcome(_))) || self.shown.window.is_some();
        match (&a, x) {
            _ if visto => {}
            (Arrivo::Pronta, Cosa::Everything) => self.say(due("Ora trovo tutti i file", "Now I find every file"), due("Everything è pronto", "Everything is ready")),
            (Arrivo::Pronta, Cosa::Voce) => self.say(due("Ora ti sento", "Now I can hear you"), due("Anche senza Internet", "Even without Internet")),
            (Arrivo::Guasto(e), _) => {
                let t = if x == Cosa::Everything { due("Everything non è arrivato", "Everything did not arrive") } else { due("La voce non è arrivata", "The voice did not arrive") };
                self.say(t, &format!("{e}. {}", due("Riprova da Aiuto", "Try again from Help")));
            }
            _ => {}
        }
        self.st.aggiunte[x as usize] = a;
    }
}

#[cfg(test)]
mod tests {
    /// Asks GitHub for real: `cargo test -p smooth-shell dal_vivo -- --ignored`.
    #[test]
    #[ignore]
    fn dal_vivo() {
        use smooth_core::release;
        let r = release::read(&smooth_platform::web::get(&format!("https://api.github.com/repos/{}/releases/latest", release::REPO)).unwrap()).unwrap();
        println!("{} {} {}", r.version, r.size, r.sum);
    }
}
