"""Gira una scena: lancia la cinepresa senza aprire finestre e salva il filmato nella cartella temporanea."""
import subprocess, sys, tempfile
from pathlib import Path
T = Path(__file__).resolve().parents[2]
C = Path(tempfile.gettempdir()) / 'swoon-cinema'; C.mkdir(exist_ok=True)
sys.path.insert(0, str(T / 'docs'))
import immagini as I
def gira(nome, momento, copione, w=1600, h=1000, sole=.74, prova='cinema', **env):
    muro = C / f'cielo-{momento}-{w}x{h}-{sole}.png'
    if not muro.exists(): I.sfondo(momento, w, h, sole, mare=False).save(muro)
    # Il vetro sfoca lo sfondo intero, mare compreso.
    vetro = C / f'muro-{momento}-{w}x{h}-{sole}.png'
    if not vetro.exists(): I.sfondo(momento, w, h, sole).save(vetro)
    (C / f'{nome}.txt').write_text(copione, encoding='utf8')
    e = {**I.AMB, 'FILM': str(C / f'{nome}.mkv'), 'WALL': str(muro), 'VETRO': str(vetro), 'ONDE': ','.join(I.MOMENTI[momento][2]), 'SCRIPT': str(C / f'{nome}.txt'), **{k: str(v) for k, v in env.items()}}
    r = subprocess.run([(C / 'exe.txt').read_text(), prova, '--nocapture'], env=e, capture_output=True, text=True, encoding='utf8', errors='replace', timeout=170)
    print(nome, 'ok' if r.returncode == 0 else 'NO', *[l for l in (r.stdout + r.stderr).splitlines() if 'fotogrammi' in l or 'panicked' in l or '?' in l][:200 if 'TEMPI' in env else 4])
    return r.returncode == 0
def foglio(nome, ogni=15, largo=480, colonne=4):
    subprocess.run(['ffmpeg', '-y', '-v', 'error', '-i', str(C / f'{nome}.mkv'), '-vf', f"select='not(mod(n,{ogni}))',scale={largo}:-1,tile={colonne}x20:color=black", '-frames:v', '1', '-update', '1', str(C / f'{nome}-foglio.png')], check=True)
    from PIL import Image
    im = Image.open(C / f'{nome}-foglio.png').convert('RGB'); im.crop((0, 0, im.width, im.getbbox()[3])).save(C / f'{nome}-foglio.png')
