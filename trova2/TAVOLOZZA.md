# La tavolozza di Trova

Scelta da Fede il 28/12/2026: azzurro, blu e arancio del menu Start. **Non cambia quando arrivano codice, funzioni o progetti nuovi:** i loro colori si sostituiscono con questi. Per cambiarla serve il sì di Fede.

Nel codice sta in un posto solo: `crates/shapes/src/tavolozza.rs`. Una prova (`i_colori_di_trova_restano_questi`) cade se qualcuno la tocca o la schiarisce. La Trova in C# ha gli stessi valori in `codice/src/Pannelli.xaml`, `Vetrata.cs` e `Disegni.cs`.

## Blu
| Nome | Colore | Dove |
|---|---|---|
| Azzurro | `#4CC2FF` | accento sul tema **scuro** |
| Blu | `#0067C0` | accento sul tema **chiaro** |
| Celeste → Blu | `#2B95EE` → `#0067C0` | cursori, tasti accesi, pulsanti principali (testo bianco) |
| Inchiostro | `#0F1B2A` | testo sul tema chiaro, segni scuri su sfondo chiaro |

## Arancio, solo piccoli tocchi
| Nome | Colore | Dove |
|---|---|---|
| Albicocca | `#FEC279` | feste e avvisi sul tema scuro, nastro |
| Arancio | `#FCAD51` | onde della musica, inizio del nastro (trasparente) |
| Fiamma | `#E48038` | poca carica, consumi oltre l'80%, fine del nastro |
| Ruggine | `#9A380E` | feste e avvisi sul tema chiaro |

Eccezione approvata da Fede il 30/12: in «Lo sapevi?» del companion il mare è arancio. Vuol dire: qui impari un trucco.

## Sfondo di Start, da sinistra in alto a destra in basso
| Momento | Colori |
|---|---|
| Buongiorno | `#5AB4F7` → `#0A5FC0` |
| Buon pomeriggio | `#2B95EE` → `#0A4C9E` |
| Buonasera | `#3A6CC8` → `#152A63` |
| Buonanotte | `#24458F` → `#0A1330` |

## Fuori dalla tavolozza, apposta
Cielo del meteo, logo di Windows, rosso di YouTube, giallo del risparmio energetico, colori dei calendari, copertina del brano, verde e rosso di «riuscito» ed «elimina».

## Perché si era persa
smooth ricava il colore dallo sfondo e sul tema chiaro lo annerisce finché si legge: il nostro azzurro diventava un blu spento. Ora i colori di Trova arrivano sullo schermo come sono (`Palette::new`).
