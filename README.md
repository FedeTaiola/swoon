<p align="center"><img src="docs/immagini/banner.webp" width="100%" alt="La barra di Swoon su tre sfondi, mattina, sera e notte: tre isole di vetro con strumenti, app e orologio"></p>
<h1 align="center">Swoon</h1>
<p align="center">Una scrivania nuova per Windows 11: tre isole di vetro, uno Start che trova tutto, due pannelli che nascono dalla barra.</p>
<p align="center"><a href="#averla">Averla</a> · <a href="#cosa-fa">Cosa fa</a> · <a href="#privacy">Privacy</a> · <a href="#da-dove-viene">Da dove viene</a></p>

![Tema scuro: pannello del PC a sinistra, Start al centro, la giornata a destra](docs/immagini/scuro.jpg)

Swoon prende il posto della barra delle applicazioni, del menu Start e dei pannelli rapidi. È un programma solo, scritto in Rust e disegnato
dallo stesso compositore che usa Windows. Niente browser nascosto, nessun account.

> **Stato: in prova.** Gira tutti i giorni su un portatile; su altri PC è stata corretta con la 0.7.0 ed è ancora poco provata. `swoon --try` la accende accanto alla barra di Windows
> senza cambiare niente.

*Swoon is a Windows 11 shell: a glass taskbar, a Start menu with its own search, and two side panels. It is based on
[smooth](https://github.com/fursonek/smooth) by fursonek. This page is in Italian; the program also speaks English.*

## Cosa fa

Ogni cosa sta in un posto solo: a sinistra com'è il PC adesso, al centro quello che vuoi aprire, a destra il tempo e chi ti cerca.

**La barra** ha tre isole della stessa misura: strumenti, app, orologio. Le icone crescono sotto il mouse, saltano quando aprono qualcosa e
mostrano le finestre dal vivo quando ci passi sopra. Se una finestra arriva fino in fondo allo schermo, le tre isole si uniscono in un vetro solo.

**Start e ricerca** si aprono con il tasto Windows, già pronti a scrivere. Trovano app, file, cartelle e impostazioni. Capiscono le sigle
(`ps` = Photoshop), le lettere saltate, le frasi («pdf di ieri») e i conti. Quello che apri spesso sale in cima. `yt`, `gh` e `wiki` davanti a una parola
cercano su YouTube, GitHub e Wikipedia.

**Nelle finestre Salva e Apri** premi il tasto Windows, cerchi la cartella e la finestra ci salta dentro.

**A sinistra, il PC:** musica con i brani di Spotify, Wi-Fi, Bluetooth, audio, luminosità, batteria, app in background. Il pannello è
alto quanto lo schermo e le card se lo dividono: più spazio hanno, più cose mostrano. Un clic in qualsiasi punto di una card la apre, un altro la
richiude. In «Volume e luce» ci sono anche il volume di ogni app, otto comandi rapidi e il tema chiaro o scuro. Per cambiare le misure porta il mouse
sulla lineetta in fondo al pannello, che diventa il pulsante «Misure»: trascini una card, oppure scegli P, M o G.

![Il pannello di sinistra: chiuso, con volume e luce aperti, mentre si scelgono le misure](docs/immagini/misure.jpg)

**Il companion** è il cerchio con l'onda accanto al tasto Windows (<kbd>Win</kbd>+<kbd>C</kbd>). Ti dice una cosa per volta, con il pulsante per
farla: un evento che sta per iniziare, il lavoro da cui riprendere, una pausa, il disco quasi pieno. «Non ora» la mette via fino a domani.

**Le notifiche** hanno tre voci, app per app: parla, solo il numerino, muta.

**A destra, la giornata:** meteo, notifiche, un calendario che scorre a settimane con le feste italiane, gli eventi di Google.

![Tema chiaro: la ricerca al posto della pagina Start](docs/immagini/chiaro.jpg)

**Quello che hai copiato** si apre con <kbd>Win</kbd>+<kbd>V</kbd>: testi, link, colori, file e immagini che si vedono davvero. Scrivi per cercare,
<kbd>Invio</kbd> incolla dove stavi scrivendo. Quello che usi spesso si può tenere.

**Una schermata** appena fatta aspetta qualche secondo nell'isola di destra: la trascini in una chat o in una cartella, oppure la apri e ci disegni sopra.

![Gli appunti e i comandi rapidi della luce](docs/immagini/appunti.jpg)

**Si muove tutto con le molle.** I pannelli crescono dall'isola che li apre e ci rientrano. Se in Windows hai spento le animazioni, stanno fermi.

| Tasti | |
|---|---|
| <kbd>Win</kbd> oppure <kbd>Ctrl</kbd>+<kbd>Esc</kbd> | Start e ricerca |
| <kbd>Win</kbd>+<kbd>1</kbd>…<kbd>9</kbd> | quell'app sulla barra; con <kbd>Maiusc</kbd> una finestra nuova |
| <kbd>Win</kbd>+<kbd>A</kbd> | pannello di sinistra |
| <kbd>Win</kbd>+<kbd>N</kbd> | notifiche, nel pannello di destra |
| <kbd>Win</kbd>+<kbd>V</kbd> | quello che hai copiato |
| <kbd>Win</kbd>+<kbd>Ctrl</kbd>+<kbd>V</kbd> | volume di ogni app |
| tasto destro | menu |

<kbd>Alt</kbd>+<kbd>Tab</kbd> resta quello di Windows. Chi vuole quello con le finestre dal vivo lo accende nelle impostazioni.

## La barra di Windows torna sempre

- Com'era la barra viene scritto **prima** di nasconderla.
- Un secondo programma, minuscolo, aspetta il primo: se Swoon si chiude o cade, rimette la barra di Windows.
- Non tocca file di sistema, non entra negli altri programmi, non chiede l'amministratore.
- Se tutto il resto fallisce: `swoon --restore`.

## Averla

Serve Windows 11 x64. Non serve essere amministratore.

1. Scarica [`swoon.exe`](https://github.com/FedeTaiola/swoon/releases/latest/download/swoon.exe).
2. Doppio clic. Si copia fra i tuoi programmi, si accende e da lì in poi parte da sola con Windows.

Il programma non è firmato: Windows può avvisarti («Ulteriori informazioni», poi «Esegui comunque»). Se è acceso *Controllo intelligente
delle app*, Windows può bloccarla del tutto. Chi ha scaricato tutta la cartella può fare doppio clic su `INSTALLA.cmd`, che fa le stesse cose.

**Una versione nuova** si installa allo stesso modo, sopra quella vecchia: non si aggiorna da sola.
**Per toglierla:** Impostazioni di Windows, *App installate*, Swoon. **Per spegnerla subito:** `EMERGENZA - torna a Windows normale.cmd`.
L'avvio automatico si spegne dalle impostazioni di Swoon o da Gestione attività. Impostazioni e appunti stanno in `%LOCALAPPDATA%\Swoon`.

**Per compilarla** servono [Rust](https://rustup.rs) e gli strumenti C++ di Visual Studio:

```
cd trova2
cargo build --release
target\release\swoon.exe --try        accanto alla barra di Windows, senza prendere tasti
target\release\swoon.exe --install    la installa
```

Con [Everything](https://www.voidtools.com) acceso la ricerca vede tutti i file; senza, usa l'indice di Windows.

**Le tue cose** stanno in `%APPDATA%\Trova`, la cartella di quando si chiamava così: `personale.json` per nome e calendari
([modello](codice/personale.esempio.json)), `foto.png` per la foto di Start. Google Calendar si collega dal pannello di destra, in sola lettura.

**La versione di prima** si chiama Trova, è in C# e ha un'installazione guidata: [la sua guida](codice/README.md).

## Quanto pesa

Sul PC di Federico, un portatile con Windows 11 build 26300, dicembre 2026:

| | |
|---|---|
| Il programma | un file da 5,4 MB |
| Memoria privata | 37 MB appena accesa, con la 0.7.0; fino a 58 MB misurati dopo l'uso con la versione di prima |
| Processore da ferma | di solito 0,3–4 % di un core, con qualche picco ancora da capire |
| La Trova di prima, per confronto | 366 MB |

## Privacy

Nessuna statistica, nessun account, nessun server nostro. Dal PC esce solo questo:

| Verso | Cosa | Quando |
|---|---|---|
| Open-Meteo, BigDataCloud | la posizione arrotondata | per il meteo |
| Pagina di prova di Microsoft, Google di riserva | niente di tuo: serve a sapere se internet funziona | ogni pochi secondi |
| Google Calendar, Spotify | la richiesta dei tuoi dati | solo se li colleghi |
| Claude Code | la domanda sui consumi | aprendo Start, se è installato |

Il link del calendario e il permesso di Spotify sono cifrati per il tuo utente di Windows. Gli appunti restano in una cartella sul PC, si possono
spegnere e saltano quello che i gestori di password segnano come privato.

## Limiti

- La 0.9.0 è provata dal vivo su un PC solo, con un monitor. Le altre misure di schermo sono controllate solo in immagine.
- Con una finestra da amministratore in primo piano il tasto Windows arriva prima a Windows: Swoon se ne accorge e apre il suo Start al suo posto,
  ma quello di Windows può vedersi per un attimo.
- Desktop virtuali e <kbd>Win</kbd>+<kbd>Tab</kbd> restano di Windows.
- Luce calda, rotazione e risparmio energetico usano parti di Windows non documentate: un aggiornamento può romperli.

## Il codice

| | |
|---|---|
| [`trova2/crates/motion`](trova2/crates/motion) | le molle, che si possono interrompere in ogni momento |
| [`trova2/crates/shapes`](trova2/crates/shapes) | colori e [la nostra tavolozza](trova2/TAVOLOZZA.md) |
| [`trova2/crates/compose`](trova2/crates/compose) | vetro, ombre, testo |
| [`trova2/crates/core`](trova2/crates/core) | quello che si decide senza chiedere a Windows, con le sue prove |
| [`trova2/crates/platform`](trova2/crates/platform) | finestre, audio, musica, notifiche, rete |
| [`trova2/crates/shell`](trova2/crates/shell) | il programma |
| [`codice`](codice) | la versione di prima, in C# |

Anche le immagini di questa pagina sono codice, con dati inventati: [`trova2/docs/immagini.py`](trova2/docs/immagini.py).
Per modificarla con un agente AI basta aprire la cartella e chiedere in italiano semplice: [`AGENTS.md`](AGENTS.md) gli spiega il resto.

## Da dove viene

**Il motore è quello di [smooth](https://github.com/fursonek/smooth) di fursonek**, versione 0.6.0: vetro, molle, animazioni e buona parte del
programma sono suoi, copiati e modificati dal 28 dicembre 2026. Nostri sono la disposizione, i colori, la ricerca, i pannelli e il nome. Anche
questa pagina segue la struttura della sua. Cosa è cambiato, pezzo per pezzo: [`trova2/ORIGINE.md`](trova2/ORIGINE.md).

Swoon è di Federico Taiola, studente di Ingegneria Informatica: ha deciso cosa fare, l'ha provata e ha bocciato quello che non andava. Il codice
nostro l'ha scritto Claude, l'agente AI di Anthropic, dentro Claude Code.

## Licenza

[GNU GPL, versione 3](LICENSE): puoi usarla, modificarla e ridarla ad altri, con la stessa licenza e il codice aperto. `motion`, `shapes` e `compose`
sono anche MIT o Apache 2.0. Dati del meteo di [Open-Meteo](https://open-meteo.com), CC BY 4.0. Il carattere [Poppins](https://fonts.google.com/specimen/Poppins) è
dentro il programma, con la [licenza OFL](trova2/crates/compose/res/Poppins-OFL.txt).

Swoon non è collegata a smooth, Microsoft, Anthropic, Google o Spotify.
