# La testata del README pubblico: il mare di Swoon che si muove davvero, in un SVG solo, senza immagini né caratteri da scaricare.
# Da trova2/:  python docs/testata.py     (serve fontTools)
import math
from pathlib import Path
from fontTools.pens.svgPathPen import SVGPathPen
from fontTools.pens.transformPen import TransformPen
from fontTools.ttLib import TTFont

QUI = Path(__file__).parent
RES, OUT = QUI.parent / 'crates/compose/res', QUI.parent.parent / 'docs/immagini'


def scritta(testo, corpo, x, y, file='Poppins-Regular.ttf', spazio=0):
    """Il testo come tracciato, centrato in `x`: su GitHub i caratteri nostri non ci sono."""
    f = TTFont(RES / file)
    g, mappa, k = f.getGlyphSet(), f.getBestCmap(), corpo / f['head'].unitsPerEm
    nomi = [mappa[ord(c)] for c in testo]
    largo = sum(g[n].width * k + spazio for n in nomi) - spazio
    x -= largo / 2
    d = ''
    for n in nomi:
        p = SVGPathPen(g, ntos=lambda v: f'{v:.1f}'.rstrip('0').rstrip('.'))
        g[n].draw(TransformPen(p, (k, 0, 0, -k, x, y)))
        d += p.getCommands()
        x += g[n].width * k + spazio
    return d


def onda(y, alta, giri, fase, w=1280, h=420):
    """Due giri interi di seguito: scorrendo di uno solo il cerchio si chiude senza che si veda."""
    f = lambda x: y + alta * math.sin(2 * math.pi * giri * x / w + fase) + alta * .35 * math.sin(4 * math.pi * giri * x / w + fase * 2)
    p = [(x, f(x)) for x in range(0, w * 2 + 1, 20)]
    return f'M0 {h}V{p[0][1]:.1f}' + 'L' + ' '.join(f'{x} {v:.1f}' for x, v in p) + f'V{h}Z'


def testata(nome, cielo, onde, testo, stelle):
    w, h = 1280, 420
    giri = [(22, 1, .4, 26), (26, 1, 2.6, 19), (20, 2, 4.4, 23)]
    acqua = ''
    for i, (c, (alta, g, fase, sec)) in enumerate(zip(onde, giri)):
        verso = ' reverse' if i == 1 else ''
        acqua += (f'<g class="su" style="animation-delay:{i * .12}s"><path d="{onda(276 + 42 * i, alta, g, fase)}" fill="url(#o{i})" '
                  f'style="animation:va {sec}s linear infinite{verso}"/></g>')
    luci = ''.join(f'<circle cx="{x}" cy="{y}" r="{r}" fill="#fff" style="animation:luce {4 + i % 3}s ease-in-out {i * .7}s infinite"/>'
                   for i, (x, y, r) in enumerate(stelle))
    sfum = ''.join(f'<linearGradient id="o{i}" x1="0" y1="0" x2="0" y2="1"><stop stop-color="{a}"/><stop offset="1" stop-color="{b}"/></linearGradient>' for i, (a, b) in enumerate(onde))
    (OUT / f'testata-{nome}.svg').write_text(f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" role="img" aria-label="Swoon. Windows 11, ma vivo.">
<defs><linearGradient id="c" x1="0" y1="0" x2="0" y2="1"><stop stop-color="{cielo[0]}"/><stop offset=".75" stop-color="{cielo[1]}"/></linearGradient>
<linearGradient id="s" x1="0" y1="0" x2="0" y2="1"><stop stop-color="#FEC279"/><stop offset="1" stop-color="#FCAD51"/></linearGradient>
<radialGradient id="a"><stop stop-color="#FEC279" stop-opacity=".55"/><stop offset="1" stop-color="#FEC279" stop-opacity="0"/></radialGradient>{sfum}
<clipPath id="r"><rect width="{w}" height="{h}" rx="28"/></clipPath>
<style>
@keyframes va{{to{{transform:translateX(-{w}px)}}}}
@keyframes sale{{from{{transform:translateY(230px)}}to{{transform:none}}}}
@keyframes onda{{from{{transform:translateY(120px)}}to{{transform:none}}}}
@keyframes entra{{from{{opacity:0;transform:translateY(16px)}}to{{opacity:1;transform:none}}}}
@keyframes dondola{{50%{{transform:translateY(-7px)}}}}
@keyframes luce{{0%,100%{{opacity:.15}}50%{{opacity:.8}}}}
.sole{{animation:sale 1.9s cubic-bezier(.2,1.25,.35,1) both}}.sole g{{animation:dondola 7s ease-in-out 2s infinite}}
.su{{animation:onda 1.4s cubic-bezier(.2,1.2,.35,1) both}}.t{{animation:entra .9s ease-out .7s both}}.u{{animation:entra .9s ease-out 1s both}}
@media (prefers-reduced-motion:reduce){{*{{animation:none!important}}}}
</style></defs>
<g clip-path="url(#r)"><rect width="{w}" height="{h}" fill="url(#c)"/>{luci}
<g class="sole"><g><circle cx="1010" cy="196" r="190" fill="url(#a)"/><circle cx="1010" cy="196" r="66" fill="url(#s)"/></g></g>
{acqua}
<path class="t" d="{scritta('Swoon', 128, w / 2, 172)}" fill="{testo}"/>
<path class="u" d="{scritta('Windows 11, ma vivo.', 27, w / 2, 224)}" fill="{testo}" fill-opacity=".92"/></g></svg>
''', encoding='utf8', newline='\n')



def scarica():
    """Il pulsante: un'onda di luce ci passa sopra ogni tanto."""
    w, h = 400, 84
    (OUT / 'scarica.svg').write_text(f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" role="img" aria-label="Scarica per Windows 11">
<defs><linearGradient id="b" x1="0" y1="0" x2="1" y2="1"><stop stop-color="#2B95EE"/><stop offset="1" stop-color="#0067C0"/></linearGradient>
<linearGradient id="l"><stop stop-color="#fff" stop-opacity="0"/><stop offset=".5" stop-color="#fff" stop-opacity=".35"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient>
<clipPath id="r"><rect width="{w}" height="{h}" rx="42"/></clipPath>
<style>@keyframes p{{0%,60%{{transform:translateX(-160px)}}100%{{transform:translateX(460px)}}}}@keyframes g{{50%{{transform:translateY(4px)}}}}.l{{animation:p 5s ease-in-out infinite}}.g{{animation:g 2.4s ease-in-out infinite}}
@media (prefers-reduced-motion:reduce){{*{{animation:none!important}}.l{{opacity:0}}}}</style></defs>
<g clip-path="url(#r)"><rect width="{w}" height="{h}" fill="url(#b)"/><rect class="l" width="120" height="{h}" fill="url(#l)"/></g>
<path class="g" d="M56 26V48M46 39L56 49L66 39M44 58H68" fill="none" stroke="#fff" stroke-width="4" stroke-linecap="round" stroke-linejoin="round"/>
<path d="{scritta('Scarica per Windows 11', 24, 224, 50)}" fill="#fff"/></svg>
''', encoding='utf8', newline='\n')


if __name__ == '__main__':
    scarica()
    testata('giorno', ('#2B95EE', '#5AB4F7'), [('#4CC2FF', '#2B95EE'), ('#2B95EE', '#0A5FC0'), ('#0A5FC0', '#0A4C9E')], '#fff', [])
    testata('notte', ('#0A1330', '#24458F'), [('#0A5FC0', '#0A4C9E'), ('#0A4C9E', '#152A63'), ('#152A63', '#0A1330')], '#fff',
            [(120, 70, 1.6), (260, 130, 1.2), (390, 52, 1.8), (520, 40, 1.1), (760, 62, 1.5), (850, 120, 1.1), (1180, 60, 1.6), (1235, 150, 1.2), (70, 180, 1.1)])
