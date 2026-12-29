# Il mare e il profilo inventato che stanno nei filmati del README (docs/cinema).
import math, os, tempfile
from pathlib import Path
from PIL import Image, ImageDraw, ImageFilter

TMP = Path(tempfile.mkdtemp())
rgb = lambda h: tuple(int(h[i:i + 2], 16) for i in (0, 2, 4))

# cielo sopra, cielo sotto, onde dal fondo in avanti
MOMENTI = {
    'mattina': ('5AB4F7', '2B95EE', ['4CC2FF', '2B95EE', '0A5FC0']),
    'sera': ('3A6CC8', 'E48038', ['3A6CC8', '24458F', '152A63']),
    'notte': ('24458F', '0A1330', ['0A5FC0', '0A4C9E', '152A63']),
}


def sfumatura(a, b, w, h, fine=1.0):
    """Dall'alto in basso; da `fine` in poi resta il secondo colore."""
    im = Image.new('RGB', (1, 256))
    im.putdata([tuple(round(x + (y - x) * min(1, i / 255 / fine)) for x, y in zip(a, b)) for i in range(256)])
    return im.resize((w, h), Image.BICUBIC)


def sfondo(nome, w, h, sole=.74, mare=True):
    """Il mare di Swoon: cielo, sole con il suo alone, tre onde con la cresta chiara."""
    alto, basso, onde = MOMENTI[nome]
    im = sfumatura(rgb(alto), rgb(basso), w, h, .74)
    r, cx, cy = h * .15, w * sole, h * .33
    cerchio = lambda r, k=1: tuple(v * k for v in (cx - r, cy - r, cx + r, cy + r))
    for grande, forza in ((3.2, 60), (1.7, 80)):
        alone = Image.new('L', (w // 4, h // 4))
        ImageDraw.Draw(alone).ellipse(cerchio(grande * r, .25), fill=forza)
        im.paste(rgb('FEC279'), (0, 0), alone.filter(ImageFilter.GaussianBlur(r * grande / 9)).resize((w, h), Image.BICUBIC))
    disco = Image.new('L', (w * 2, h * 2))
    ImageDraw.Draw(disco).ellipse(cerchio(r, 2), fill=255)
    luce = Image.new('RGB', (w, h), rgb('FCAD51'))
    luce.paste(sfumatura(rgb('FEC279'), rgb('FCAD51'), w, round(2 * r)), (0, round(cy - r)))
    im.paste(luce, (0, 0), disco.resize((w, h), Image.LANCZOS))
    for n, col in enumerate(onde if mare else []):
        cima = h * (.5 + .16 * n)
        y = lambda x: cima + h * .085 * math.sin(x / w * (5.2 + n) + 1.9 * n) + h * .03 * math.sin(x / w * 11 + n)
        punti = [(x * 2, y(x) * 2) for x in range(0, w + 5, 4)]
        m = Image.new('L', (w * 2, h * 2))
        ImageDraw.Draw(m).polygon([(0, h * 2)] + punti + [(w * 2, h * 2)], fill=255)
        c = rgb(col)
        chiaro, scuro = tuple(round(v + (l - v) * .16) for v, l in zip(c, rgb('4CC2FF'))), tuple(round(v * .72) for v in c)
        acqua = Image.new('RGB', (w, h), chiaro)
        su = round(cima - h * .12)
        acqua.paste(sfumatura(chiaro, scuro, w, h - su), (0, su))
        im.paste(acqua, (0, 0), m.resize((w, h), Image.LANCZOS))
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

