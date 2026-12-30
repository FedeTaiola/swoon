//! The first run: who you are, how much of it you want, what it takes the place of. Then it is ready,
//! and what was chosen arrives by itself.
use super::trova::due;
use crate::aggiunte::{Arrivo, Cosa, TUTTE};
use crate::foto::{Fai, Lavoro};
use crate::state::*;
use crate::ui::*;
use smooth_core::color::Color;
use smooth_core::config::{Chi, Config};
use smooth_core::i18n::tr;
use smooth_core::tavolozza::{BLU, CELESTE};
use smooth_core::{rect, Rect};
use std::rc::Rc;

pub const SIZE: (f32, f32) = (560.0, 448.0);
/// The last page, after everything was chosen.
pub const FINE: u8 = 3;

pub fn draw(ui: &mut Ui, step: u8) {
    let (st, c) = (ui.st, ui.c);
    let mut a = ui.p.area().inset(34.0, 30.0);
    let mut foot = a.cut_bottom(40.0);
    if step < FINE {
        for i in 0..FINE {
            let on = i == step;
            ui.p.fill(rect(foot.x + i as f32 * 14.0 + if i > step { 14.0 } else { 0.0 }, foot.cy() - 3.5, if on { 21.0 } else { 7.0 }, 7.0), 3.5, if on { c.accent } else { c.track });
        }
    }
    let next = foot.cut_right(150.0);
    let back = |ui: &mut Ui, foot: &mut Rect, to| drop(ui.button(foot.cut_right(110.0).inset(6.0, 0.0), None, tr("Back"), Kind::Quiet, Act::Open(What::Welcome(to))));
    match step {
        0 => {
            head(ui, &mut a, due("Ciao, sono Swoon", "Hello, I am Swoon"), due("Niente account. Quello che fai resta su questo PC", "No account. What you do stays on this PC"));
            card(ui, a.cut_top(120.0));
            a.cut_top(16.0);
            ui.field(a.cut_top(44.0), Field::Name, due("Come ti chiami?", "What is your name?"), Some(g::PERSON), 14.0);
            a.cut_top(8.0);
            let label = if st.photo.is_some() { due("Cambia foto", "Change the photo") } else { due("Scegli una foto", "Choose a photo") };
            ui.button(a.cut_top(40.0), None, label, Kind::Normal, Act::Photo(Fai::File(Lavoro::Scegli)));
            ui.button(next, None, tr("Continue"), Kind::Primary, Act::Open(What::Welcome(1)));
        }
        1 => {
            head(ui, &mut a, due("Quanto lo vuoi completo?", "How much of it do you want?"), due("Il resto lo scarico io, mentre lo usi", "I fetch the rest while you use it"));
            let packs = [
                (due("Essenziale", "Essential"), due("Solo Swoon. Non scarico altro", "Only Swoon. Nothing else is fetched"), [false, false]),
                (due("Consigliato", "Recommended"), due("Trovi anche tutti i file", "You find every file too"), [true, false]),
                (due("Completo", "Complete"), due("Come lo usiamo noi", "The way we use it"), [true, true]),
            ];
            let cells = a.cut_top(80.0).columns(3, 8.0);
            for ((name, sub, w), r) in packs.into_iter().zip(cells) {
                let on = st.vuole == w;
                ui.p.fill(r, 14.0, if on { c.raised } else { c.card });
                if on {
                    ui.p.stroke(r.inset(1.0, 1.0), 13.0, 2.0, c.accent);
                }
                ui.text(name, rect(r.x + 14.0, r.y + 11.0, r.w - 28.0, 20.0), 13.5, 600, c.text);
                ui.para(sub, rect(r.x + 14.0, r.y + 35.0, r.w - 24.0, 40.0), 12.0, c.dim);
                ui.spot(r, name, 14.0, Act::Pacchetto(w)).role = Role::Radio(on);
            }
            a.cut_top(10.0);
            for x in TUTTE {
                let r = a.cut_top(56.0).inset(0.0, 3.0);
                let (t, s, peso) = racconta(x);
                if st.aggiunte[x as usize] == Arrivo::Pronta {
                    riga(ui, r, t, s, 90.0);
                    ui.right(due("C'è già", "Already here"), r.inset(16.0, 0.0), 12.5, 400, c.dim);
                } else {
                    let on = st.vuole[x as usize];
                    riga(ui, r, t, &format!("{s}. {peso}"), 60.0);
                    let mut w = st.vuole;
                    w[x as usize] ^= true;
                    ui.toggle(r, 16.0, 14.0, on, t, Act::Pacchetto(w));
                }
            }
            let r = a.cut_top(56.0).inset(0.0, 3.0);
            let chi = Chi::scelto(st.cfg.ai.ask, st.claude_there);
            riga(ui, r, &format!("{}: {}", due("Assistente", "Assistant"), chi.nome()), super::risposte::come(chi), 100.0);
            let v: Vec<Chi> = [Chi::ClaudeCode, Chi::DuckAi, Chi::ChatGpt, Chi::Gemini, Chi::Copilot, Chi::Claude].into_iter().filter(|x| *x != Chi::ClaudeCode || st.claude_there).collect();
            let dopo = v[(v.iter().position(|x| *x == chi).unwrap_or(0) + 1) % v.len()];
            ui.button(rect(r.right() - 98.0, r.cy() - 16.0, 86.0, 32.0), None, due("Cambia", "Change"), Kind::Normal, Act::Set(Rc::new(move |c| c.ai.ask = Some(dopo))));
            back(ui, &mut foot, 0);
            ui.button(next, None, tr("Continue"), Kind::Primary, Act::Open(What::Welcome(2)));
        }
        2 => {
            head(ui, &mut a, due("Cosa vuoi sostituire?", "What shall it replace?"), due("Torna tutto com'era con un clic", "One click brings everything back"));
            let g = &st.cfg.general;
            type Row<'a> = (&'a str, &'a str, bool, Act);
            let set = |f: fn(&mut Config)| Act::Set(Rc::new(f));
            let rows: [Row; 3] = [
                (due("Barra delle applicazioni", "Taskbar"), due("Quella di Windows si nasconde finché Swoon è acceso", "The one of Windows hides while Swoon runs"), g.replace_taskbar, set(|c| c.general.replace_taskbar ^= true)),
                (due("Tasto Windows", "Windows key"), due("Apre Start e la ricerca di Swoon", "Opens Start and the search of Swoon"), g.win_key, set(|c| c.general.win_key ^= true)),
                (due("Avvia con Windows", "Start with Windows"), due("È già lì quando accendi il PC", "It is there when you turn on the PC"), st.autostart, Act::Autostart(!st.autostart)),
            ];
            for (t, s, on, act) in rows {
                let r = a.cut_top(66.0).inset(0.0, 4.0);
                riga(ui, r, t, s, 60.0);
                ui.toggle(r, 16.0, 14.0, on, t, act);
            }
            back(ui, &mut foot, 1);
            let some = TUTTE.iter().any(|x| st.vuole[*x as usize] && st.aggiunte[*x as usize] != Arrivo::Pronta);
            ui.button(next, None, if some { due("Installa e inizia", "Install and begin") } else { due("Inizia", "Begin") }, Kind::Primary, Act::Comincia);
        }
        _ => {
            let title = match st.name() {
                "" => due("Swoon è pronto", "Swoon is ready").to_string(),
                n => format!("{}, {n}", due("Swoon è pronto", "Swoon is ready")),
            };
            let v: Vec<Cosa> = TUTTE.into_iter().filter(|x| st.vuole[*x as usize]).collect();
            let sub = if v.is_empty() { due("Premi il tasto Windows per cominciare", "Press the Windows key to begin") } else { due("Puoi già usarlo. Il resto arriva da solo", "You can use it already. The rest comes by itself") };
            head(ui, &mut a, &title, sub);
            if v.is_empty() {
                card(ui, a.cut_top(120.0));
            }
            for x in v {
                arrivo(ui, a.cut_top(78.0).inset(0.0, 4.0), x);
            }
            ui.button(next, None, due("Apri Start", "Open Start"), Kind::Primary, Act::Open(What::Start));
        }
    }
}
/// What it is, what it does, and what it costs.
pub fn racconta(x: Cosa) -> (&'static str, &'static str, &'static str) {
    match x {
        Cosa::Everything => ("Everything", due("Trova i file di tutti i dischi", "Finds the files of every disk"), due("2 MB, un permesso", "2 MB, one permission")),
        Cosa::Voce => (due("Voce", "Voice"), due("Capisce quello che dici, senza Internet", "Understands what you say, without Internet"), "497 MB"),
    }
}
/// How far one of them is.
pub fn stato(a: &Arrivo) -> String {
    match a {
        Arrivo::Manca => due("Non c'è", "Not here").into(),
        Arrivo::Scarica(v) => format!("{} {}%", due("Scarico", "Fetching"), (v * 100.0) as u32),
        Arrivo::Permesso => due("Windows ti chiede il permesso", "Windows asks for your permission").into(),
        Arrivo::Pronta => due("Pronto", "Ready").into(),
        Arrivo::Guasto(e) => (*e).into(),
    }
}
fn arrivo(ui: &mut Ui, r: Rect, x: Cosa) {
    let (st, c) = (ui.st, ui.c);
    let a = &st.aggiunte[x as usize];
    let guasto = matches!(a, Arrivo::Guasto(_));
    ui.card(r);
    let q = r.inset(16.0, 0.0);
    ui.text(racconta(x).0, rect(q.x, r.y + 11.0, q.w, 20.0), 13.5, 600, c.text);
    ui.right(&stato(a), rect(q.x, r.y + 11.0, q.w - if guasto { 160.0 } else { 0.0 }, 20.0), 12.5, 400, if guasto { c.bad } else { c.dim });
    if guasto {
        ui.button(rect(q.right() - 150.0, r.y + 6.0, 150.0, 30.0), None, tr("Try again"), Kind::Normal, Act::Aggiungi(x));
    }
    let b = rect(q.x, r.bottom() - 21.0, q.w, 6.0);
    ui.p.fill(b, 3.0, c.track);
    let v = match a {
        Arrivo::Scarica(v) => v.clamp(0.0, 1.0),
        Arrivo::Permesso | Arrivo::Pronta => 1.0,
        _ => 0.0,
    };
    if v > 0.0 {
        ui.p.fill_gradient(rect(b.x, b.y, (b.w * v).max(6.0), 6.0), 3.0, &[(0.0, CELESTE), (1.0, BLU)], true);
    }
}
/// `right`: what the control at the end of it takes.
fn riga(ui: &mut Ui, r: Rect, t: &str, s: &str, right: f32) {
    let c = ui.c;
    ui.p.fill(r, 14.0, c.card);
    let q = r.inset(16.0, 0.0);
    ui.text(t, rect(q.x, r.cy() - 19.5, q.w - right, 20.0), 13.5, 600, c.text);
    ui.text(s, rect(q.x, r.cy() + 0.5, q.w - right, 18.0), 12.0, 400, c.dim);
}
/// The card of Start in small, with the name as it is being written.
fn card(ui: &mut Ui, r: Rect) {
    use smooth_core::tavolozza::MATTINA;
    let st = ui.st;
    ui.p.fill_slant(r, 14.0, MATTINA.0, MATTINA.1);
    let w = |a| Color::WHITE.alpha(a);
    let round = rect(r.right() - 122.0, r.y + 10.0, 100.0, 100.0);
    ui.p.inside(r, 14.0, || {
        for q in [170.0, 124.0, 82.0] {
            ui.p.circle(round.cx(), round.cy(), q, w(0.055));
        }
        ui.p.vector("M0 60C140 110 240 10 380 44C520 80 620 10 720 30L720 120L0 120Z", (r.x - 16.0, r.y + 62.0), None, w(0.13));
    });
    ui.text(&super::saluti::greet(st, "", false), rect(r.x + 20.0, r.y + 18.0, 300.0, 22.0), 14.0, 400, w(1.0));
    let typed = if st.field == Some(Field::Name) { st.draft(Field::Name).trim() } else { "" };
    let name = if typed.is_empty() { st.name() } else { typed };
    let size = (42.0 * (r.w - 180.0) / ui.p.measure(name, 42.0, 400).max(1.0)).clamp(18.0, 42.0);
    ui.text(name, rect(r.x + 18.0, r.y + 42.0, r.w - 170.0, 56.0), size, 400, w(1.0));
    match &st.photo {
        Some(b) => {
            // All of the circle is covered; how it is framed is set later, on the real card.
            let k = (round.w / b.w as f32).max(round.h / b.h as f32);
            let pic = round.center(b.w as f32 * k, b.h as f32 * k);
            ui.p.fill(round, 50.0, w(0.16));
            ui.p.inside(round, 50.0, || ui.p.image_fit(b, pic, 1.0));
        }
        None => {
            ui.p.fill(round, 50.0, w(0.17));
            ui.p.icon(g::PERSON, round, 36.0, w(0.8));
        }
    }
    ui.spot(round, due("Scegli una foto", "Choose a photo"), 50.0, Act::Photo(Fai::File(Lavoro::Scegli)));
}
fn head(ui: &mut Ui, a: &mut Rect, title: &str, sub: &str) {
    ui.text(title, a.cut_top(36.0), 24.0, 600, ui.c.text);
    ui.text(sub, a.cut_top(24.0), 13.5, 400, ui.c.dim);
    a.cut_top(18.0);
}
/// The mark of the app: waves under a low sun, as in `res/swoon.svg`.
pub fn mark(ui: &Ui, r: Rect) {
    use smooth_core::tavolozza::*;
    let k = r.w / 240.0;
    // The drawing starts at 8, 8 and is 240 wide.
    let wave = |d: &str, col| {
        let d: Vec<String> = d.split(' ').map(|t| t.parse::<f32>().map_or(t.into(), |v| format!("{:.2}", (v - 8.0) * k))).collect();
        ui.p.vector(&d.join(" "), (r.x, r.y), None, col);
    };
    ui.p.fill_slant(r.inset(0.3, 0.3), 56.0 * k, NOTTE.0, NOTTE.1);
    ui.p.circle(r.x + 150.0 * k, r.y + 84.0 * k, 36.0 * k, ARANCIO);
    wave("M 8 164 C 48 96 108 118 132 150 C 156 182 204 176 248 128 L 248 192 C 248 222.9 222.9 248 192 248 L 64 248 C 33.1 248 8 222.9 8 192 Z", AZZURRO);
    wave("M 10 207 C 56 156 104 176 136 196 C 172 218 210 211 248 184 L 248 192 C 248 222.9 222.9 248 192 248 L 64 248 C 38 248 16 230 10 207 Z", smooth_core::color::Color::WHITE);
}
