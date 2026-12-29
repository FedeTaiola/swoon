# Da dove viene

Questa cartella parte da [fursonek/smooth](https://github.com/fursonek/smooth) 0.6.0, commit `f8599a83c7216d11eca02cb884f4af203839281f`, copiata il 2026-12-28.
Licenza GPL-3.0 (`LICENSE`), come Trova; i moduli `motion`, `shapes` e `compose` sono anche MIT/Apache-2.0. Il merito del motore e delle animazioni è del suo autore.

## Cosa abbiamo cambiato
- **Barra:** tre schede (strumenti a sinistra, app al centro dello schermo, orologio a destra) invece della fila di isole: `shell/src/layout.rs`, `shell/src/views/bar.rs`, ordine predefinito in `core/src/config.rs`.
- **Icone della barra:** le nostre, in `shell/src/views/signs.rs`; `Painter::vector` disegna i tracciati scritti come nello XAML di Trova.
- **Orologio:** quadrante, secondi, data, campanella. `bar.live = true` nella configurazione rimette musica, eventi e agenti al suo posto, come in smooth.
- **Pillola assistente:** a sinistra di Start, separata dall'orologio, con pannelli suoi: `shell/src/views/assist.rs`. Il banner di Windows si sposta mentre parla la pillola (`platform/src/wins.rs`); l'elenco delle notifiche viene dal suo archivio (`platform/src/notify.rs`).
- **Notifiche a tre gruppi:** parla, numerino, muta (`Voice` in `core/src/config.rs`), scelte per app nelle impostazioni; numerini sulle icone della barra;
- **Barra in un pezzo solo** quando una finestra la tocca: un vetro sotto le tre schede (`Overlay::lay`, `Glass::bare`, `layout::plate`).
- **Start e ricerca:** `shell/src/views/start.rs`, `shell/src/search.rs`; punteggi, sigle, frasi e abitudini in `core/src/finder.rs`; Everything in `platform/src/everything.rs` (senza, risponde l'indice di Windows); salto in Salva/Apri in `platform/src/dialog.rs`.
- **Pannello destro:** `shell/src/views/home.rs`; nome, foto, calendari e abitudini della prima Trova in `shell/src/personal.rs`.
- **Pannello sinistro:** `shell/src/views/quick.rs`, mattoni comuni in `views/trova.rs`; `platform/src/{switches,behind,probe,place,secret}.rs`, `shell/src/{spotify,claude}.rs`.
- **Aggiornamenti di smooth tolti:** metterebbero smooth al posto di Trova (`App::look_for_update`).
- **Colori:** la tavolozza di Trova al posto di quella presa dallo sfondo (`TAVOLOZZA.md`, `shapes/src/tavolozza.rs`).
- **Icona di Start:** logo originale di Windows in quattro vetri animati (`pane` in `shell/src/ui.rs`, `turn` e `greet` in `shell/src/surface.rs`).
- **Nome:** Swoon dal 28/12/2026 (`core::APP`, `swoon.exe`, testi in tutte le lingue, classi delle finestre). I moduli restano `smooth-*` e la variabile `SMOOTH_HOME`, per confrontare il codice con l'originale. L'icona è nostra: `crates/shell/res/swoon.svg`. `core/src/release.rs` ora indica il nostro repo, ma il controllo degli aggiornamenti resta spento.
- **Pannelli:** il sinistro nasce dagli strumenti, il destro dall'orologio, Start al centro dello schermo: `shell/src/overlay.rs`.
- **Ombra del vetro:** una sola, leggera (`compose/src/glass.rs`).
- **Ogni schermo:** isole larghe al massimo 358, colonne dei pannelli alte al massimo 766, scala ridotta sotto 820×640 (`shell/src/layout.rs`, `views/trova.rs`).
- **Altri PC:** Poppins e le librerie di Visual C++ sono dentro il programma (`compose/res`, `.cargo/config.toml`).
- **Installazione:** un doppio clic installa; avvio con un'attività pianificata più la chiave Run (`shell/src/install.rs`, `--startup`).
- **Tasto Windows:** l'aggancio si rinnova ogni minuto (`keys::renew`); se si apre lo Start di Windows, si apre il nostro (`instead_of_start`).
- **Presi da smooth 0.7.0 il 29/12/2026,** nei nostri menu e con i nostri colori: prova di velocità (`platform/src/speed.rs`), dischi e chiavette (`drives.rs`), cuffie (`headset.rs`), testo nelle immagini (`ocr.rs`), scaricamenti (`downloads.rs`), avanzamento sotto le icone (`tray.rs`), parole dei brani (`shell/src/words.rs`), codice QR.
- **Nostro, il companion in grande:** `shell/src/compagno.rs`, `views/{carta,puntini,sapevi,risposte,giornata}.rs`, `core/src/{chiedi,quando}.rs`, `platform/src/{converti,parole}.rs`; il salto alla lettera è in `views/az.rs`. Cosa sa fare tutto: `GUIDA.md`.

- **La voce (1.1.0), nostra:** `platform/src/detta.rs`, `shell/src/voce.rs`, `views/voce.rs`. Il motore non è dentro il programma: lo scarica Swoon la prima volta. Modello [Parakeet TDT 0.6b v3](https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3) di NVIDIA (CC BY 4.0), convertito a int8 dal progetto [sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx) (Apache 2.0), che lo fa girare con ONNX Runtime di Microsoft (MIT); le pause le trova [Silero VAD](https://github.com/snakers4/silero-vad) (MIT).

## Comandi (da `trova2/`)
| Comando | Cosa fa |
|---|---|
| `cargo build -p smooth-shell --profile fast` | il programma, in `target/fast/swoon.exe` |
| `cargo test --workspace --profile fast` | le prove |
| `target/fast/swoon.exe --render bar foto.png it light scale=1.5` | una foto della barra con dati finti, senza aprire finestre |
