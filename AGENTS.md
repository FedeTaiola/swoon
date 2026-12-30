# Guida per l'agente AI che lavora su Swoon

**Il nome:** dal 28/12/2026 il progetto si chiama Swoon. `codice/` è la versione di prima e resta «Trova» in programma, cartelle e file; `trova2/` è la 2.0, programma `swoon.exe`. I dati restano in `%APPDATA%\Trova` per tutte e due: non spostarli, si perderebbero foto e collegamenti.

Trova sostituisce il tasto Windows e aggiunge due pannelli e una barra su Windows 11. Cosa fa per chi la usa lo dice `codice/README.md` (Swoon: `docs/pubblico/README.md`, che nel repo pubblico è `README.md`); qui c'è quello che serve per modificarlo.

La persona con cui parli può non essere un programmatore: parole semplici, i comandi li esegui tu, e dille prima cosa cambierà sullo schermo.

## Regole
- **Niente dati personali nel codice.** Nome, foto, calendari e date stanno in `%APPDATA%\Trova\personale.json` (`src/Personale.cs`, modello `codice/personale.esempio.json`). Link iCal e permessi Spotify non vanno mai letti, stampati o copiati.
- **La modifica più piccola che funziona.** Nessuna dipendenza nuova: solo ciò che Windows ha già. Eccezione: `trova2/`, la versione 2.0 in Rust nata da smooth (`trova2/ORIGINE.md`).
- **La tavolozza è fissa:** azzurro, blu e arancio di `trova2/TAVOLOZZA.md`. Codice preso da altri progetti usa questi colori, non i suoi. Si cambia solo se lo chiede chi la usa.
- **Leggero e subito pronto.** Tutto ciò che chiede qualcosa a Windows, al disco o alla rete gira fuori dal filo della finestra. Da chiuso, niente timer nuovi. Misura memoria e processore prima e dopo (`tools/misura.ps1`).
- **Ogni cosa in un posto solo:** sinistra = com'è il PC adesso; Start = voglio aprire o trovare; destra = il tempo e chi mi cerca.
- **Nessuna impostazione finta** (`trova2/`): ogni voce comanda qualcosa che si vede, e il nome dice cosa. La prova `every_setting_is_obeyed_somewhere` ferma quelle che nessuno legge; che l'effetto si veda va guardato a mano.
- **Chiedi prima** di installare la barra, riavviare explorer, aprire finestre o simulare tasti: la persona sta usando il PC.
- Codice, commenti e nomi in italiano, come quello che c'è.

## Swoon (`trova2/`): come deve restare
- **Niente scatta:** ogni cambio di misura o posto usa le molle di `crates/motion`. Guarda i fotogrammi (`trova2/docs/cinema`) prima di dirlo finito.
- **Dove si clicca lo dice il mouse:** la cosa si illumina. Niente frecce.
- **Distanza fissa tra i segni della barra**, su ogni schermo e con qualunque numero di app. Quello che va e viene sta a sinistra dell'orologio e non sposta il resto.
- **Il pannello di sinistra è alto quanto lo schermo** e la sua cornice non cambia; una card aperta la riempie; le misure si cambiano solo in «Misure».
- **Il companion mostra una cosa sola** alla volta (`State::pill`); onde e sole ci sono sempre.
- **`docs/companion.html` spiega tutto il companion** a chi vuole saperne di più. Se cambi cosa fa, cosa usa o cosa esce dal PC, aggiorna lì la sezione e la versione nello stesso lavoro. I disegni della pagina sono scritti nella pagina.
- **Misure in unità, non in pixel,** provate su schermi piccoli e grandi (`--render bar foto.png it dark screen=1366x768`).
- **Le librerie che qualche edizione di Windows non ha** si caricano per nome, altrimenti il programma non parte.
- Prove: `cargo test --profile fast --workspace` da `trova2/`.

## Comandi (da `codice/`)
| Comando | Cosa fa |
|---|---|
| `build.ps1` | prove, poi `dist\Trova.exe`. Le prove vogliono Everything acceso e aprono per qualche secondo una finestra Salva |
| `build.ps1 -SenzaProve` | solo il programma |
| `tools\zona.ps1` | zona di prova: le finestre vere con i cursori delle animazioni di ogni menu, senza installare. I valori scelti vanno in `Moto` (`src/Vetrata.cs`) |
| `dist\Trova.exe --install` | sostituisce quella installata e la riavvia. Tieni prima una copia della vecchia |
| `windhawk\installa-mod.ps1 barra-docklike` | installa la barra (chiede l'amministratore); con `-Spegni` la toglie |
| `emergenza.ps1` / `accendi.ps1` | torna a Windows normale / riaccende tutto, barra compresa |

Se PowerShell blocca gli script: `powershell -ExecutionPolicy Bypass -File build.ps1`.

## Dove sta cosa
| File in `codice/src/` | Compito |
|---|---|
| `Programma.cs` | avvio, installazione, protezioni, diario degli errori |
| `Vetrata.cs`, `Vetro.cs`, `Pannelli.xaml`, `Disegni.cs` | base delle finestre, vetro, grafica di tutto, disegni animati |
| `Finestra.cs` | Start e risultati |
| `Pannelli.cs` | pannello di sinistra (`Sinistra`) e di destra (`Oggi`) |
| `Cercatore.cs`, `Regole.cs`, `Everything.cs` | punteggi e sigle; cosa è tuo e cosa di sistema; domande a Everything |
| `Sistema.cs`, `Moderno.cs`, `Sfondo.cs`, `Shell.cs` | audio, luce, batteria; radio, musica, notifiche; app in background; app installate e icone |
| `Vassoio.cs` | il menu vero delle app in background (quello delle icone vicino all'orologio di Windows) |
| `Abitudini.cs` | conta i clic per app, per «Le più usate» |
| `Comandi.cs` | comandi rapidi dietro la freccia della luce: aereo, rotazione, luce calda, hotspot |
| `Agenda.cs`, `Meteo.cs`, `Spotify.cs`, `Consumi.cs` | calendario, meteo, brani, consumi di Claude |
| `Barra.cs` | dati per la barra, nella memoria condivisa `TrovaStato` |
| `TastoWin.cs`, `Dialogo.cs`, `Icona.cs` | tasto Windows; salto in Salva/Apri; icona vicino all'orologio |

La barra è in `codice/windhawk/`: stili in `barra-docklike.json`, codice in `barra-docklike.wh.cpp`. Quest'ultimo lo genera `crea-mod-barra.py` dalla mod originale: **ogni modifica al C++ va fatta nello script e poi rigenerata**. La barra apre i pannelli con gli eventi `TrovaMostra`, `TrovaRete`, `TrovaAudio`, `TrovaEnergia`, `TrovaOggi`.

`tests/Prova.cs` sono le prove: logica nuova, prova nuova.

## Errori già pagati
**Barra (può far cadere explorer)**
- Mai `Visibility=Collapsed` su `SystemTray.ChevronIconView`: explorer cade all'accensione. Larghezza 0 e opacità 0.
- Mai scegliere «DockLike» dal menu della mod: su Windows 26300 manda explorer in crash. Gli stili corretti sono nel JSON.
- Una modifica che va a caldo può cadere all'avvio: riavvia explorer 3 volte (con il permesso della persona) prima di dirla finita.
- La maniglia della memoria condivisa resta aperta, altrimenti dopo un riavvio di Trova la barra guarda quella vecchia.

**Windows**
- Risparmio energetico: `GetSystemPowerStatus` resta a 0 anche da acceso (build 26300); lo stato vero arriva da `PowerSettingRegisterNotification`. Con il caricatore collegato non si accende da programma.
- Luce calda, `SetAutoRotation` (numero 2507) e accensione del risparmio non sono documentati: un aggiornamento di Windows può romperli.

**WPF**
- Le finestre si coprono (`DWMWA_CLOAK`), non si nascondono: usa `Aperta`, mai `W.IsVisible`.
- Niente `RenderMode.SoftwareOnly`: ogni disegno costa circa un secondo.
- `BitmapCache` va sul contenitore dell'elemento con l'ombra, non sull'elemento.
- Spostare uno `Slider` in un altro contenitore può far scattare `ValueChanged` e cambiare davvero volume o luce.
- `Border.CornerRadius` si imposta dentro uno `Style`, non come attributo su un `Button`: compila e poi la finestra non si apre.
- Niente `new CultureInfo` o `GetFolderPath` dentro cicli lunghi.

**C# e PowerShell**
- Il compilatore di Windows si ferma a C# 5: niente `$"..."`, `?.`, `nameof`, `=>` nei membri.
- `await` su WinRT passa da `.Fine()` (`Moderno.cs`). Le notifiche si leggono una volta per volta.
- PowerShell è 5.1: gli `.ps1` con accenti vanno salvati in UTF-8 con BOM.
