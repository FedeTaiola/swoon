//! La tavolozza di Trova, quella del menu Start: azzurro, blu e arancio. L'ha scelta Fede.
//!
//! **I colori di Trova stanno solo qui.** Codice nuovo, anche preso da altri progetti, li prende da
//! qui o da `Palette`, e non porta i suoi. Non si schiariscono, non si scuriscono e non si ricavano
//! dallo sfondo: per cambiarli serve il sì di Fede. La spiegazione è in `trova2/TAVOLOZZA.md`.
use crate::color::{rgb, Color};

// Blu.
/// Il colore che risalta sul tema scuro.
pub const AZZURRO: Color = rgb(0x4cc2ff);
/// Il colore che risalta sul tema chiaro.
pub const BLU: Color = rgb(0x0067c0);
/// Con `BLU` fa la sfumatura di cursori, tasti accesi e pulsanti principali.
pub const CELESTE: Color = rgb(0x2b95ee);
/// Testo sul tema chiaro, segni scuri su qualcosa di chiaro.
pub const INCHIOSTRO: Color = rgb(0x0f1b2a);

// Arancio: solo piccoli tocchi.
/// Feste sul tema scuro, l'inizio del nastro.
pub const ALBICOCCA: Color = rgb(0xfec279);
/// Onde della musica.
pub const ARANCIO: Color = rgb(0xfcad51);
/// Poca carica, limite vicino, la fine del nastro.
pub const FIAMMA: Color = rgb(0xe48038);
/// Feste e avvisi sul tema chiaro.
pub const RUGGINE: Color = rgb(0x9a380e);

/// Le copertine di Start, da sinistra in alto a destra in basso.
pub const NOTTE: (Color, Color) = (rgb(0x24458f), rgb(0x0a1330));
pub const MATTINA: (Color, Color) = (rgb(0x5ab4f7), rgb(0x0a5fc0));
pub const POMERIGGIO: (Color, Color) = (CELESTE, rgb(0x0a4c9e));
pub const SERA: (Color, Color) = (rgb(0x3a6cc8), rgb(0x152a63));

// Il companion (disegno approvato da Fede il 30/12/2026).
/// Il cielo del cerchio: di notte, quando non c'è niente, e col sole.
pub const RIPOSO: Color = rgb(0x101b45);
pub const SVEGLIO: Color = rgb(0x2f5fc0);
/// Ieri sera: cielo, luna, stelle e schiuma. Il mare è il blu di `NOTTE`.
pub const IERI: (Color, Color) = (rgb(0x0d1738), rgb(0x0a1330));
pub const LUNA: Color = rgb(0xe2efff);
pub const STELLE: Color = rgb(0xcfe2ff);
pub const SCHIUMA_NOTTE: Color = rgb(0x8fb4ea);
/// Novità: il cielo di giorno.
pub const NOVITA: (Color, Color) = (rgb(0x8fd0ff), rgb(0x4cb0f7));
/// Lo sapevi: la schiuma del mare `ARANCIO`, sotto il cielo `SERA`.
pub const SCHIUMA_SERA: Color = rgb(0xfff0dc);
/// La conversazione, su un mare `BLU`: tasti, domande di prima, parole nella bolla bianca, righe piccole.
pub const FONDALE: Color = rgb(0x123a75);
pub const PRIMA: Color = rgb(0x0b57a0);
pub const PAROLE: Color = rgb(0x0a3d78);
pub const CHIARO: Color = rgb(0xd9edff);
/// La bolla di chi ti scrive.
pub const BOLLA: Color = rgb(0x414a63);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::Palette;

    /// Se cade, qualcuno ha cambiato i colori di Trova: si rimettono, a meno che non l'abbia chiesto Fede.
    #[test]
    fn i_colori_di_trova_restano_questi() {
        let tutti = [AZZURRO, BLU, CELESTE, INCHIOSTRO, ALBICOCCA, ARANCIO, FIAMMA, RUGGINE];
        assert_eq!(tutti.map(Color::hex), ["#4cc2ff", "#0067c0", "#2b95ee", "#0f1b2a", "#fec279", "#fcad51", "#e48038", "#9a380e"]);
        let (scuro, chiaro) = (Palette::new(true, AZZURRO, 0.62), Palette::new(false, AZZURRO, 0.62));
        assert_eq!((scuro.accent, chiaro.accent), (AZZURRO, BLU), "l'accento arriva sullo schermo senza ritocchi");
        assert_eq!((scuro.fire, chiaro.fire), ((CELESTE, BLU), (CELESTE, BLU)));
        assert!(chiaro.on_accent.contrast(chiaro.accent) > 4.5 && scuro.on_accent.contrast(scuro.accent) > 4.5);
    }
}
