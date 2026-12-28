# Le immagini del README: Swoon disegnata da `--render` con dati finti, sopra sfondi fatti con la nostra tavolozza.
# Da trova2/, dopo aver compilato:  python docs/immagini.py     (servono Pillow e il carattere Poppins)
import math, os, subprocess, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter, ImageFont

QUI = Path(__file__).parent
EXE, OUT = QUI.parent / 'target/fast/swoon.exe', QUI.parent.parent / 'docs/immagini'
TMP = Path(tempfile.mkdtemp())
CARATTERI = [Path(os.environ['LOCALAPPDATA']) / 'Microsoft/Windows/Fonts', Path('C:/Windows/Fonts')]
rgb = lambda h: tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))

# cielo sopra, cielo sotto, onde dal fondo in avanti
MOMENTI = {
    'mattina': ('5AB4F7', '2B95EE', ['4CC2FF', '2B95EE', '0A5FC0']),
    'sera': ('3A6CC8', 'E48038', ['3A6CC8', '24458F', '152A63']),
    'notte': ('24458F', '0A1330', ['0A5FC0', '0A4C9E', '152A63']),
}


def sfondo(nome, w, h, sole=.74):
    alto, basso, onde = MOMENTI[nome]
    a, b = rgb(alto), rgb(basso)
    im = Image.new('RGB', (1, 256))
    im.putdata([tuple(round(x + (y - x) * min(1, i / 190)) for x, y in zip(a, b)) for i in range(256)])
    im = im.resize((w, h), Image.BICUBIC)
    r = h * 0.17
    alone = Image.new('L', (w, h))
    cerchio = lambda r, k: tuple(v * k for v in (w * sole - r, h * .3 - r, w * sole + r, h * .3 + r))
    ImageDraw.Draw(alone).ellipse(cerchio(2 * r, 1), fill=90)
    im.paste(rgb('FEC279'), (0, 0), alone.filter(ImageFilter.GaussianBlur(r)))
    disco = Image.new('L', (w * 2, h * 2))
    ImageDraw.Draw(disco).ellipse(cerchio(r, 2), fill=255)
    im.paste(rgb('FCAD51'), (0, 0), disco.resize((w, h), Image.LANCZOS))
    for n, col in enumerate(onde):
        y = lambda x: h * (.5 + .16 * n) + h * .085 * math.sin(x / w * (5.2 + n) + 1.9 * n) + h * .03 * math.sin(x / w * 11 + n)
        m = Image.new('L', (w * 2, h * 2))
        ImageDraw.Draw(m).polygon([(0, h * 2)] + [(x * 2, y(x) * 2) for x in range(0, w + 5, 4)] + [(w * 2, h * 2)], fill=255)
        im.paste(rgb(col), (0, 0), m.resize((w, h), Image.LANCZOS))
    return im


def dati():
    """Una cartella di dati vuota con un sole al posto della foto: niente di chi la lancia finisce nelle immagini."""
    d = TMP / 'Trova'
    d.mkdir(exist_ok=True)
    im = Image.new('RGBA', (656, 900))
    p = ImageDraw.Draw(im)
    p.ellipse((130, 60, 530, 460), fill=rgb('FEC279') + (255,))
    for x, y, r in ((150, 430, 105), (300, 370, 140), (460, 430, 115)):
        p.ellipse((x - r, y - r, x + r, y + r), fill=(255, 255, 255, 255))
    p.rounded_rectangle((45, 420, 575, 535), 57, fill=(255, 255, 255, 255))
    im.save(d / 'foto.png')
    return {**os.environ, 'APPDATA': str(TMP)}


AMB = dati()


def vista(nome, tema, muro, posto, k=1, schermo=(1920, 1080)):
    """Disegna una vista sul suo pezzo di sfondo e la rimette dov'era. `posto`: dalla misura all'angolo in alto a sinistra."""
    f = TMP / f'{nome}-{tema}-{muro.width}'
    def scatta(w):
        w.save(f'{f}-muro.png')
        subprocess.run([EXE, '--render', nome, f'{f}.png', 'it', tema, f'screen={schermo[0]}x{schermo[1]}', f'scale={k}',
                        f'wall={f}-muro.png', 'accent=#4cc2ff' if tema == 'dark' else 'accent=#0067c0'], env=AMB, check=True, timeout=60)
        return Image.open(f'{f}.png').convert('RGB')
    w, h = scatta(muro.crop((0, 0, 64, 64))).size
    x, y = posto(w, h)
    return scatta(muro.crop((x, y, x + w, y + h))), (x, y)


def scena(momento, tema, viste, w=1720, h=860):
    """Pannelli e barra come sullo schermo, uno accanto all'altro."""
    muro = sfondo(momento, w, h)
    im = muro.copy()
    # I pannelli finiscono 66 sopra il bordo, la loro ombra si ferma dove comincia la barra.
    pezzi = [vista(n, tema, muro, (lambda c: lambda a, b: (round((w - a) * c), h - 26 - b))(c), schermo=(w, h - 70)) for n, c in viste]
    for p, dove in pezzi:
        im.paste(p, dove)
    barra, _ = vista('bar', tema, muro, lambda a, b: (0, h - b), schermo=(w, h))
    im.paste(barra.crop((0, barra.height - 58, w, barra.height)), (0, h - 58))
    return im


def scritta(im, k):
    icona = Image.open(QUI.parent / 'crates/shell/res/swoon.ico')
    icona.size = (256, 256)
    icona = icona.convert('RGBA').resize((92 * k, 92 * k), Image.LANCZOS)
    file = next(c / 'Poppins-Regular.ttf' for c in CARATTERI if (c / 'Poppins-Regular.ttf').exists())
    f = ImageFont.truetype(str(file), 84 * k)
    p = ImageDraw.Draw(im)
    lungo = p.textlength('Swoon', font=f)
    x = (im.width - lungo - 116 * k) / 2
    im.paste(icona, (round(x), 82 * k), icona)
    p.text((x + 116 * k, 130 * k), 'Swoon', font=f, fill='white', anchor='lm')


def striscione():
    k, w, h = 2, 1280, 360
    def uno(m, tema):
        muro = sfondo(m, w * k, h * k, .9)
        im = muro.copy()
        b, dove = vista('bar', tema, muro.crop((40 * k, 0, 1240 * k, h * k)), lambda a, b: (0, (h - 30) * k - b), k, (1200, 720))
        im.paste(b, (40 * k + dove[0], dove[1]))
        scritta(im, k)
        return im.resize((w, h), Image.LANCZOS)
    q = [uno('mattina', 'light'), uno('sera', 'dark'), uno('notte', 'dark')]
    fr, ms = [], []
    for a, b in zip(q, q[1:] + q[:1]):
        fr.append(a), ms.append(2600)
        for i in range(1, 16):
            t = i / 16
            fr.append(Image.blend(a, b, t * t * (3 - 2 * t))), ms.append(40)
    fr[0].save(OUT / 'banner.webp', save_all=True, append_images=fr[1:], duration=ms, loop=0, quality=82, method=4)


if __name__ == '__main__':
    lavori = [
        striscione,
        lambda: scena('notte', 'dark', [('quick', 0), ('start', .5), ('home', 1)]).save(OUT / 'scuro.jpg', quality=90),
        lambda: scena('mattina', 'light', [('quick', 0), ('search', .5), ('home', 1)]).save(OUT / 'chiaro.jpg', quality=90),
        lambda: scena('sera', 'dark', [('clips', .12), ('screen', .95)], 1500, 800).save(OUT / 'appunti.jpg', quality=90),
    ]
    with ThreadPoolExecutor(2) as e:
        for x in [e.submit(l) for l in lavori]:
            x.result()
