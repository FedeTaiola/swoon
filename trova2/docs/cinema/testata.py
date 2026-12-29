"""La testata del README, disegnata fotogramma per fotogramma: niente registrazione dal vivo, quindi non scatta mai.
python testata.py swoon.exe [secondi...]   con dei secondi, solo quei fotogrammi. Servono playwright, Edge e ffmpeg."""
import functools, http.server, io, subprocess, sys, tempfile, threading, urllib.parse
from pathlib import Path
from PIL import Image
from playwright.sync_api import sync_playwright
QUI = Path(__file__).resolve().parent
T, OUT = QUI.parents[1], QUI.parents[2] / 'docs/immagini'
C = Path(tempfile.gettempdir()) / 'swoon-cinema'; S = C / 'strati'
FPS, L, W, H = 30, 9, 1440, 480
def strati(exe):
    vol = [f'pill-volume:0.{30 + 3 * i}' for i in range(15)]
    for nome, tema, ora in (('mattina', 'light', '9:12'), ('sera', 'dark', '19:47'), ('notte', 'dark', '23:05')):
        subprocess.run([exe, '--render', 'layers', str(S / nome), tema, f'ora={ora}', 'it', 'scale=3', 'bar', 'pill-music', 'pill-toast', *vol], check=True, capture_output=True)
class Muto(http.server.SimpleHTTPRequestHandler):
    def log_message(s, *a): pass
    def translate_path(s, p):
        p = urllib.parse.unquote(p.split('?')[0])
        return str(S / p[8:]) if p.startswith('/strati/') else str(T / p.lstrip('/'))
def gira(exe, solo):
    strati(exe)
    srv = http.server.ThreadingHTTPServer(('127.0.0.1', 0), Muto); threading.Thread(target=srv.serve_forever, daemon=True).start()
    with sync_playwright() as p:
        b = p.chromium.launch(channel='msedge', headless=True); g = b.new_page(viewport={'width': W, 'height': H}, device_scale_factor=16 / 9)
        g.on('pageerror', lambda e: print('ERRORE', e))
        g.goto(f'http://127.0.0.1:{srv.server_port}/docs/cinema/testata.html?strati=/strati'); g.evaluate('pronta')
        def foto(t):
            g.evaluate(f'disegna({t})'); return Image.open(io.BytesIO(g.screenshot())).convert('RGB').resize((1280, 427), Image.LANCZOS)
        if solo: yield from ((t, foto(t)) for t in solo)
        else: yield from ((i / FPS, foto(i / FPS)) for i in range(FPS * L))
        b.close()
    srv.shutdown()
if __name__ == '__main__':
    exe, solo = sys.argv[1], [float(x) for x in sys.argv[2:]]
    if solo:
        for t, im in gira(exe, solo): im.save(C / f'testata-{t}.png')
        sys.exit()
    p = subprocess.Popen(['ffmpeg', '-y', '-v', 'error', '-f', 'rawvideo', '-pix_fmt', 'rgb24', '-s', '1280x427', '-r', str(FPS), '-i', '-', '-c:v', 'libwebp_anim', '-quality', '82', '-compression_level', '5', '-loop', '0', str(OUT / 'testata.webp')], stdin=subprocess.PIPE)
    for t, im in gira(exe, []):
        if abs(t - 2) < .01: im.save(OUT / 'testata-ferma.webp', quality=88, method=6)
        p.stdin.write(im.tobytes())
    p.stdin.close(); assert p.wait() == 0
    print(round((OUT / 'testata.webp').stat().st_size / 1e6, 2), 'MB')
