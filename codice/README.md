# Trova, la versione prima di Swoon

**Il tasto Windows, rifatto.** Lo premi, scrivi due lettere e hai trovato l'app, il file o la cartella. Intorno, due pannelli in vetro e una barra delle applicazioni più pulita.

![La pagina Start di Trova](../docs/immagini/start.png)

Per Windows 11, in italiano. Non sostituisce Windows: ci si appoggia sopra, e un doppio clic riporta tutto com'era.

> **Si chiamava Trova.** La versione che si installa oggi ha ancora quel nome nel programma, nelle cartelle e in questa guida. La 2.0, in [`trova2/`](../trova2/), è già Swoon.

*Swoon (formerly Trova) is a Windows 11 Start menu, search and side-panel replacement written in plain C#/WPF, plus a taskbar mod for Windhawk. The interface and the code are in Italian.*

## Cosa fa

| Dove | Cosa trovi |
|---|---|
| **Tasto Windows** | Ricerca già pronta su app, file e cartelle. Capisce le sigle (`ps` = Photoshop), gli errori di battitura, le frasi («pdf di ieri») e i conti |
| **Pannello a sinistra** | Com'è il PC adesso: musica, Wi-Fi, Bluetooth, audio, luminosità, batteria con risparmio energetico a un clic, app in background. Dietro la freccia della luce: modalità aereo, luce calda, rotazione, hotspot, trasmetti, proietta, condividi, accessibilità, tema |
| **Pannello a destra** | La giornata: meteo, calendario con le feste italiane, eventi di Google, notifiche |
| **Finestre Salva e Apri** | Premi il tasto Windows, cerchi la cartella e la finestra ci salta dentro |
| **Barra** (facoltativa) | Un pezzo unico che si allarga con le finestre: strumenti a sinistra, orologio e notifiche a destra. Dice se internet funziona davvero, quanto prende il Wi-Fi, se sei in modalità aereo e se la batteria è in carica o in risparmio |

<p>
<img src="../docs/immagini/sinistra.png" width="48%" alt="Pannello di sinistra: musica, reti, audio, luce, batteria">
<img src="../docs/immagini/oggi.png" width="48%" alt="Pannello di destra: meteo, calendario, eventi e notifiche">
</p>

*Immagini con dati inventati; quella di sinistra è il pannello ancora vuoto.*

## Installazione

Servono Windows 11 su un PC Intel o AMD e circa cinque minuti; altri cinque se vuoi la barra.

1. Scarica lo ZIP del progetto ed **estrailo** in una cartella che non sposterai (per esempio `Documenti\Trova`).
2. Doppio clic su **`INSTALLA.cmd`**. Se Windows avvisa che l'autore è sconosciuto: *Ulteriori informazioni* → *Esegui comunque*. Gli script sono leggibili: puoi aprirli prima con Blocco note.
3. Rispondi alle domande: nome, foto (facoltativa), se vuoi anche la barra.
4. Premi il tasto Windows.

L'installazione guidata controlla il PC e, con il tuo sì, scarica quello che manca: [Everything](https://www.voidtools.com) per cercare i file e, solo per la barra, [Windhawk](https://windhawk.net). Poi crea il programma sul tuo PC partendo dal codice.

**Se Everything è appena stato installato**, aprilo una volta: potrebbe chiederti il permesso di leggere i dischi.

### Collegare il resto (facoltativo)

- **Google Calendar:** pannello di destra → *Collega Google Calendar*, e segui i passi. È in sola lettura.
- **Meteo:** accendi la posizione nelle Impostazioni di Windows.
- **Prossimi brani di Spotify** (serve Premium): crea un'app su [developer.spotify.com](https://developer.spotify.com/dashboard) con indirizzo di ritorno `http://127.0.0.1:8766/`, copia il suo *Client ID* in `%LOCALAPPDATA%\Programs\Trova\spotify-app.txt`, poi premi *Collega Spotify* nel pannello di sinistra.
- **Consumi di Claude:** compaiono da soli se hai [Claude Code](https://claude.com/claude-code).

### Personalizzare

Apri `%APPDATA%\Trova\personale.json` con Blocco note e salva. Per vedere le modifiche rilancia `INSTALLA.cmd`, oppure esci e rientra in Windows.

| Voce | Cosa scrivere |
|---|---|
| `nome` | Il nome nella pagina Start |
| `rinnovoClaude` | Un giorno di rinnovo dell'abbonamento mensile, `2026-12-10`; vuoto = non si vede |
| `calendari` | In ordine di importanza. `cerca`: parole nel nome del calendario, separate da `\|`; `colore`; `altri: true` per i calendari di altre persone |

La foto è `%APPDATA%\Trova\foto.png`. Per le app nella colonna: tasto destro su un'app → *Fissa*.

## Modificarlo con il tuo agente AI

Il progetto è pensato anche per questo. Apri la cartella con Claude Code, Codex, Cursor o un altro agente e chiedi in italiano semplice:

> Leggi AGENTS.md. Vorrei togliere YouTube dalla pagina Start e metterci i miei tre siti preferiti.

[`AGENTS.md`](../AGENTS.md) gli spiega com'è fatto il codice, come provarlo e quali errori non ripetere. Se qualcosa va storto c'è EMERGENZA.

## Se qualcosa va storto

**Doppio clic su `EMERGENZA - torna a Windows normale.cmd`.** Tornano la barra e il tasto Windows originali, senza cancellare niente. Se la barra è sparita: Ctrl+Maiusc+Esc → *Esegui nuova attività* → *Sfoglia* → quel file. Per riaccendere: di nuovo `INSTALLA.cmd`.

Con la barra si installa anche un *guardiano*: se Esplora risorse cade due volte in dieci minuti, spegne da solo le modifiche alla barra. Scrive cosa è successo in `C:\Program Files\Trova\diario.log`. La barra dipende da parti interne di Windows, quindi un aggiornamento di Windows può romperla.

**Disinstallare:** prima EMERGENZA, poi da PowerShell nella cartella del progetto:

```powershell
.\codice\dist\Trova.exe --uninstall
```

Se avevi messo la barra, anche questo, da PowerShell aperto come amministratore:

```powershell
Unregister-ScheduledTask 'Trova guardiano' -Confirm:$false
```

Restano da cancellare a mano, se vuoi, `%APPDATA%\Trova`, `%LOCALAPPDATA%\Programs\Trova` e `C:\Program Files\Trova`. Everything e Windhawk si tolgono dalle Impostazioni di Windows.

## Privacy

Nessun account, nessuna statistica, nessun server nostro. Dal PC esce solo questo:

| Verso | Cosa | Quando |
|---|---|---|
| Open-Meteo, BigDataCloud | posizione arrotondata a circa 1 km | meteo più vecchio di 15 minuti, aprendo il pannello di destra |
| Pagina di prova di Microsoft (Google di riserva) | niente di tuo: serve a sapere se internet funziona | ogni 4 secondi |
| Google Calendar, Spotify | la richiesta dei tuoi dati | solo se li colleghi |
| Claude Code | la domanda sui consumi | aprendo Start, se è installato |

Il link del calendario e il permesso di Spotify sono salvati cifrati per il tuo utente di Windows. L'elenco di ciò che apri più spesso resta in `%APPDATA%\Trova\uso.txt`. Per «Le più usate» Trova conta anche i clic fatti in ogni app: salva solo il nome dell'app e un punteggio, mai dove o su cosa hai cliccato, in `%APPDATA%\Trova\clic.txt`.

## Com'è nato

Federico Taiola, studente di Ingegneria Informatica, voleva un tasto Windows che trovasse subito le cose. In due giorni, il 23 e 24 dicembre 2026, il progetto è diventato anche Start, pannelli e barra. **Il codice l'ha scritto Claude, l'agente AI di Anthropic, dentro Claude Code**; Federico ha deciso cosa fare, provato sul suo PC e bocciato quello che non andava.

**Gli strumenti usati**

| Strumento | Per cosa |
|---|---|
| C# 5, .NET Framework 4.8, WPF | Il programma. Si compila con il `csc.exe` già dentro Windows, senza Visual Studio né librerie da scaricare |
| [Everything](https://www.voidtools.com) | L'indice dei file: Trova gli fa le domande e ordina le risposte |
| [Windhawk](https://windhawk.net) + C++ | La barra: una versione modificata di *Windows 11 Taskbar Styler* di m417z, con il tema DockLike |
| PowerShell, Utilità di pianificazione | Installazione, emergenza, guardiano |
| Claude Code | Ricerche, codice, prove, misure e questa pagina |

**Le strade scartate**

- *Seelen UI*, una barra completa già pronta: da fermo usava 7-8% di processore e 367-495 MB.
- *Files* al posto di Esplora file: provato, modificato e tolto lo stesso giorno.
- *Disegno senza scheda video*: meno memoria, ma ogni apertura costava circa un secondo.

**Quello che abbiamo imparato**

- Un pannello sembra istantaneo se è già disegnato: Trova non nasconde le finestre, le copre. Da oltre un secondo a meno di un decimo.
- Una modifica può funzionare a caldo e far cadere Windows all'accensione. È successo con la freccetta delle icone nascoste: ora ogni modifica alla barra si prova riavviando Esplora risorse tre volte.

**Quanto pesa**, sul PC di Federico: circa 300 MB di memoria e 0,5% di un core da chiuso; Start si apre in 70-96 ms, i pannelli in 47-61 ms.

## Limiti

- Solo in italiano, solo Windows 11 x64. Provato su un PC solo (build 26300, un monitor).
- Con una finestra da amministratore in primo piano, il tasto Windows apre lo Start di Windows.
- Le finestre Salva e Apri restano quelle di Windows: Trova ci salta dentro, non le sostituisce.
- Con il carattere [Poppins](https://fonts.google.com/specimen/Poppins) installato è come nelle immagini; senza, usa quello di Windows.

## Swoon 2.0

In [`trova2/`](../trova2/) c'è la versione nuova, in Rust, ancora in prova. **Nasce da [smooth](https://github.com/fursonek/smooth) di fursonek** (versione 0.6.0, GPL v3): il motore e le animazioni sono suoi, copiati e modificati dal 28 dicembre 2026. Disposizione, colori, ricerca e funzioni sono nostri. Cosa è cambiato, pezzo per pezzo: [`trova2/ORIGINE.md`](../trova2/ORIGINE.md). Swoon non è collegata a smooth né al suo autore.

## Licenza e ringraziamenti

[GPL v3](../LICENSE): puoi usarlo, modificarlo e ridarlo ad altri, lasciando la stessa licenza e il codice aperto.

Grazie a **fursonek** per smooth, base di Swoon 2.0, a **m417z** per Windhawk, *Windows 11 Taskbar Styler* (GPL v3, base della nostra barra) e *Taskbar flyout positions*, all'autore del tema *DockLike* e a **voidtools** per Everything. Le nostre modifiche alla mod sono tutte in [`crea-mod-barra.py`](windhawk/crea-mod-barra.py). Trova non è collegato a Microsoft, Anthropic, Google o Spotify.
