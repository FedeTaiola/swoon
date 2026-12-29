//! The Bluetooth devices of the opened card: those that are connected above, the paired ones below.
use crate::state::Act;
use crate::ui::{g, Ui};
use crate::views::trova::due;
use smooth_core::bluetooth::DeviceKind;
use smooth_core::{rect, Rect};
use smooth_platform::net::{Bluetooth, Net};

const ROW: f32 = 42.0;
const HEAD: f32 = 26.0;

fn glyph(k: DeviceKind) -> char {
    match k {
        DeviceKind::Headphones => g::HEADPHONES,
        DeviceKind::Speaker => g::SPEAKER,
        DeviceKind::Keyboard => g::KEYBOARD,
        DeviceKind::Mouse => '\u{E962}',
        DeviceKind::Gamepad => '\u{E7FC}',
        DeviceKind::Phone => '\u{E8EA}',
        DeviceKind::Other => g::BLUETOOTH,
    }
}
/// What a click on it does; only what makes sound can be asked.
fn act(d: &Bluetooth) -> Act {
    if d.audio {
        Act::Headset(d.container, !d.connected)
    } else {
        Act::None
    }
}
fn groups(n: &Net) -> [(&'static str, Vec<&Bluetooth>); 2] {
    let of = |on: bool| n.devices.iter().filter(|d| d.connected == on).collect();
    [(due("Collegati", "Connected"), of(true)), (due("Abbinati", "Paired"), of(false))]
}
pub fn height(n: &Net) -> f32 {
    groups(n).iter().filter(|g| !g.1.is_empty()).map(|g| HEAD + g.1.len() as f32 * ROW).sum::<f32>().max(1.0)
}

pub fn list(ui: &mut Ui, mut a: Rect) {
    let (st, c) = (ui.st, ui.c);
    for (title, all) in groups(&st.net).into_iter().filter(|g| !g.1.is_empty()) {
        ui.text(title, a.cut_top(HEAD).inset(12.0, 0.0), 11.0, 400, c.dim);
        for d in all {
            let r = a.cut_top(ROW);
            let asked = st.net.asked(d);
            let word = match asked {
                Some(x) if x.failed => due("Non risponde", "No answer"),
                Some(x) if x.connect => due("Collego…", "Connecting…"),
                Some(_) => due("Scollego…", "Letting go…"),
                None if !d.audio => "",
                None if d.connected => due("Scollega", "Disconnect"),
                None => due("Collega", "Connect"),
            };
            if d.audio {
                ui.spot(r.inset(0.0, 1.0), &format!("{}: {word}", d.name), 8.0, act(d));
            }
            let mut r = r.inset(10.0, 0.0);
            let at = r.cut_left(30.0);
            // The battery goes round the picture of the device.
            if let Some(b) = d.battery {
                ui.p.ring(at.cx(), at.cy(), 14.0, 2.0, b as f32 / 100.0, if b <= 20 { c.warn } else { c.accent }, c.track);
            }
            ui.p.icon(glyph(d.kind), at, 13.0, if d.connected { c.accent } else { c.dim });
            r.cut_left(10.0);
            if !word.is_empty() {
                let wide = ui.p.measure(word, 11.0, 400) + 2.0;
                ui.right(word, r.cut_right(wide), 11.0, 400, if asked.is_some() { c.dim } else { c.accent });
                r.cut_right(8.0);
            }
            let how = match d.battery {
                Some(b) => format!("{b}%"),
                None if d.connected => due("Collegato", "Connected").into(),
                None => due("Abbinato", "Paired").into(),
            };
            ui.text(&d.name, rect(r.x, r.cy() - 17.0, r.w, 18.0), 12.0, 400, c.text);
            ui.text(&how, rect(r.x, r.cy() + 1.0, r.w, 15.0), 10.5, 400, c.dim);
        }
    }
}
