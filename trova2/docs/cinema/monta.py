"""Dai filmati alle webp di docs/immagini: inquadratura, puntatore, angoli tondi trasparenti.
python monta.py [nomi]     senza nomi, tutte"""
import json, subprocess, sys
from pathlib import Path
from gira import C, T
from PIL import Image, ImageDraw
OUT = T.parent / 'docs/immagini'
W, H = 1920, 1200

def leggi(nome, w=W, h=H):
    p = subprocess.Popen(['ffmpeg', '-v', 'error', '-i', str(C / f'{nome}.mkv'), '-f', 'rawvideo', '-pix_fmt', 'rgb24', '-'], stdout=subprocess.PIPE)
    while len(b := p.stdout.read(w * h * 3)) == w * h * 3: yield Image.frombuffer('RGB', (w, h), b, 'raw', 'RGB', 0, 1)

def freccia(k):
    s = 8; im = Image.new('RGBA', (26 * s, 34 * s)); d = ImageDraw.Draw(im)
    pt = [(2, 2), (2, 24), (7.4, 19.2), (11, 27.4), (15, 25.7), (11.5, 17.8), (18.6, 17.4)]
    q = [(x * s, y * s) for x, y in pt]
    d.line(q + q[:2], fill=(15, 27, 42, 255), width=round(2.6 * s), joint='curve'); d.polygon(q, fill=(255, 255, 255, 255))
    return im.resize((round(26 * k), round(34 * k)), Image.LANCZOS)

def morbido(t): return t * t * t * (t * (6 * t - 15) + 10)

class Camera:
    """mosse: (quando, quanto dura, x, y, ingrandimento) con x e y da 0 a 1."""
    def __init__(s, mosse, largo, alto): s.m, s.w, s.h = mosse, largo, alto
    def __call__(s, t):
        a = (.5, .5, 1.0)
        for t0, d, *b in s.m:
            if t <= t0: break
            f = morbido(min(1, (t - t0) / d)); a = tuple(x + (y - x) * f for x, y in zip(a, b))
        x, y, z = a
        w = min(W, H * s.w / s.h) / z; h = w * s.h / s.w
        l = max(min(x * W - w / 2, W - w), 0); u = max(min(y * H - h / 2, H - h), 0)
        return l, u, min(w, W - l), min(h, H - u)

def tondo(w, h, r):
    m = Image.new('L', (w * 4, h * 4)); ImageDraw.Draw(m).rounded_rectangle((0, 0, w * 4 - 1, h * 4 - 1), r * 4, fill=255)
    return m.resize((w, h), Image.LANCZOS)

def giro(fr, n=12):
    """La fine si scioglie nell'inizio: ripartendo non si vede lo stacco."""
    fr = list(fr); testa = fr[:n]
    for i in range(n): fr[len(fr) - n + i] = Image.blend(fr[len(fr) - n + i].convert('RGBA'), testa[i].convert('RGBA'), (i + 1) / (n + 1))
    return fr[n:]

def inquadra(nome, cam, w, h, raggio=0, puntatore=True):
    """I fotogrammi pronti, uno alla volta."""
    segue = json.loads((C / f'{nome}.mkv.json').read_text())
    premuto = 0
    m = tondo(w, h, raggio) if raggio else None
    for i, f in enumerate(leggi(nome)):
        l, u, cw, ch = cam(i / 30)
        im = f.resize((w, h), Image.LANCZOS, (l, u, l + cw, u + ch))
        if puntatore and i < len(segue):
            x, y, giu = segue[i]; z = w / cw
            premuto += ((1 if giu else 0) - premuto) * .5
            k = z * 1.45 * (1 - .14 * premuto)
            if premuto > .03:
                r = 26 * z * (.5 + .5 * premuto); a = Image.new('L', (w, h)); px, py = (x - l) * z, (y - u) * z
                ImageDraw.Draw(a).ellipse((px - r, py - r, px + r, py + r), fill=round(70 * premuto)); im.paste((255, 255, 255), (0, 0), a)
            c = freccia(k); im.paste(c, (round((x - l) * z - 2 * k), round((y - u) * z - 2 * k)), c)
        if m: im = im.convert('RGBA'); im.putalpha(m)
        yield im

def salva(fotogrammi, uscita, fps=30, q=74, ogni=1, ferma=0):
    p = None; n = 0
    for i, im in enumerate(giro(fotogrammi)):
        if i % ogni: continue
        im = im.convert('RGBA')
        if i == ferma: im.save(OUT / (Path(uscita).stem + '-ferma.webp'), quality=84, method=6)
        if p is None:
            p = subprocess.Popen(['ffmpeg', '-y', '-v', 'error', '-f', 'rawvideo', '-pix_fmt', 'rgba', '-s', f'{im.width}x{im.height}', '-r', f'{fps}/{ogni}', '-i', '-', '-c:v', 'libwebp_anim', '-quality', str(q), '-compression_level', '4', '-loop', '0', '-pix_fmt', 'yuva420p', str(OUT / uscita)], stdin=subprocess.PIPE)
        p.stdin.write(im.tobytes()); n += 1
    p.stdin.close(); assert p.wait() == 0
    print(uscita, n, 'fotogrammi', round((OUT / uscita).stat().st_size / 1e6, 2), 'MB', flush=True)

def affianca(gruppi, w, h, posti):
    """Più inquadrature nello stesso quadro; la più corta aspetta sull'ultimo fotogramma."""
    ult = [None] * len(gruppi); it = [iter(g) for g in gruppi]
    while True:
        vivi = 0
        for i, g in enumerate(it):
            n = next(g, None)
            if n is not None: ult[i] = n; vivi += 1
        if not vivi: return
        q = Image.new('RGBA', (w, h))
        for im, dove in zip(ult, posti): q.paste(im, dove)
        yield q

# Dall'isola di sinistra a quella di destra, escluse: nessuna resta tagliata.
CENTRO = lambda w, h: Camera([(-1, .1, .5, 1, 1.4755)], w, h)
def companion():
    w, h = 1200, 560
    salva(inquadra('companion', CENTRO(w, h), w, h, 22), 'companion.webp', q=78, ferma=230)
def risposte():
    w, h = 1200, 720
    salva(inquadra('risposte', CENTRO(w, h), w, h, 22), 'conversazione.webp', q=78, ferma=150)
def pannello():
    w, h = 400, 744
    salva(affianca([inquadra(n, Camera([(-1, .1, 0, .5, 1)], w, h), w, h, 18) for n in ('apre', 'rete', 'misure')], 1240, h, [(0, 0), (420, 0), (840, 0)]), 'pannello.webp', ferma=130)
def cerca():
    w, h = 1200, 688
    salva(inquadra('cerca', CENTRO(w, h), w, h, 22), 'cerca.webp', ferma=100)
def giornata():
    a = inquadra('copia', Camera([(-1, .1, .5, 0, 1.07)], 840, 720), 840, 720, 20, False)
    b = inquadra('giorno', Camera([(-1, .1, 1, .5, 1)], 380, 720), 380, 720, 20)
    salva(affianca([a, b], 1240, 720, [(0, 0), (860, 0)]), 'giornata.webp', ferma=150)
def umori():
    w = 348
    m = tondo(240, 240, 120)
    # Il bordo: sul fondo bianco di GitHub l'onda bianca sparirebbe.
    orlo = Image.new('L', (960, 960)); ImageDraw.Draw(orlo).ellipse((0, 0, 959, 959), outline=255, width=12); orlo = orlo.resize((240, 240), Image.LANCZOS)
    fr = list(leggi('umori', w * 3, w))
    for i, n in enumerate(('calmo', 'novita', 'tra-poco')):
        def g():
            for f in fr:
                im = f.resize((240, 240), Image.LANCZOS, (i * w + 1, 1, (i + 1) * w - 1, w - 1)).convert('RGB'); im.paste((143, 170, 205), (0, 0), orlo); im = im.convert('RGBA'); im.putalpha(m); yield im
        salva(g(), f'companion-{n}.webp', q=82, ferma=80)
if __name__ == '__main__':
    for n in sys.argv[1:] or ['companion', 'risposte', 'pannello', 'cerca', 'giornata', 'umori']: globals()[n]()
