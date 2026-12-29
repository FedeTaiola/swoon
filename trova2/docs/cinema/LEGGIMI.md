# La cinepresa

I filmati del README sono Swoon vera: una prova disegna barra e pannelli fuori dallo schermo, esegue un copione e riprende. Non si apre nessuna finestra e i dati sono inventati. Zoom, puntatore e angoli tondi si aggiungono dopo.

Servono Rust, Python con Pillow (per la testata anche playwright ed Edge), `ffmpeg` nel PATH e tutto salvato in git. Da questa cartella:

```
python prepara.py            mette la cinepresa nel programma e lo compila
python scene.py apre         gira una scena (senza nomi, tutte)
python monta.py pannello     la monta in docs/immagini (senza nomi, tutte)
python testata.py swoon.exe  la testata, con i pezzi veri della barra
python prepara.py --togli    rimette il programma com'era
```

| File | |
|---|---|
| `cinema.rs` | la cinepresa |
| `scene.py` | i copioni |
| `monta.py` | inquadrature e misure |
| `testata.html`, `testata.py` | la testata animata: disegnata fotogramma per fotogramma, idea della testata di smooth |
| `../testata.py` | il pulsante per scaricare, in SVG |
| `../immagini.py` | gli sfondi e il profilo inventato |

Una scena alla volta: due insieme fanno saltare i fotogrammi. `scene.py` dice quanti ne ha saltati.
