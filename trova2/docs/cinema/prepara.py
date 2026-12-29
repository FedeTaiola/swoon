"""Mette la cinepresa dentro il programma e lo compila; con `--togli` rimette i file com'erano. Prima serve tutto salvato in git."""
import re, subprocess, sys
from gira import C, I, T

RITOCCATI = ['Cargo.toml', 'crates/shell/src/overlay.rs', 'crates/shell/src/render.rs']


def git(*a): return subprocess.run(['git', *a], cwd=T, check=True, capture_output=True, text=True).stdout


def leggi(p): return (T / p).read_text(encoding='utf8')


def scrivi(p, s): (T / p).write_text(s, encoding='utf8', newline='\n')


def togli():
    git('checkout', '--', *RITOCCATI)
    (T / 'crates/shell/src/cinema.rs').unlink(missing_ok=True)


def italiano(s):
    """I dati finti di `--render` sono in inglese."""
    for a,b in {'Are we still on for tomorrow? I can bring the prints.':'Ci siamo per domani? Porto io le stampe.','Olek Kowal':'Giulia Ferri','"Headphones"':'"Cuffie"','"Desk speakers"':'"Casse"','"Keyboard"':'"Tastiera"','Harbour Guest':'Porto ospiti','"Library"':'"Biblioteca"','"Lighthouse"':'"Faro"','Meet at the north entrance, 13:00':'Ci vediamo all’ingresso nord, 13:00',
     'The harbour office opens at eight. Bring the blue folder and both sets of keys, and ask for the tide table at the desk.\\n\\nThe boat leaves from the second pier.':'La capitaneria apre alle otto. Porta la cartella blu e le chiavi, e chiedi la tabella delle maree.\\n\\nLa barca parte dal secondo molo.',
     '"Remote Desktop"':'"Desktop remoto"','"Task Manager"':'"Gestione attività"','"Snipping Tool"':'"Strumento di cattura"','"Design review"':'"Revisione"','Starts in 15 minutes in the small room':'Inizia tra 15 minuti nella sala piccola','st.wifi_ask = Some("Biblioteca".into());':'','"Ola Nowak"':'"Marta Lis"',
     'format!("C:\\\\Windows\\\\Web\\\\{name}.jpg")':'{ let _ = name; format!("FOTO/{i}.jpg") }'}.items():
        assert a in s,a; s=s.replace(a,b)
    for a,b in {'Explorer':'Esplora file','Notepad':'Blocco note','Calculator':'Calcolatrice','Terminal':'Terminale','Settings':'Impostazioni','Notes':'Note'}.items():
        s,n=re.subn(r'(app\("[^"]+", )"%s"'%a, r'\1"%s"'%b, s); assert n,a
    s=s.replace(r'st.wifi_ask = Some("Library".into());','')
    return s.replace('FOTO', (C / 'foto').as_posix())


def metti():
    if git('status', '--porcelain', '--', *RITOCCATI):
        sys.exit('Ci sono modifiche non salvate in ' + ', '.join(RITOCCATI) + ': salvale in git, poi riprova.')
    (C / 'foto').mkdir(exist_ok=True)
    for i, (m, x) in enumerate([('mattina', .3), ('sera', .5), ('notte', .7), ('sera', .2), ('mattina', .7), ('notte', .3), ('sera', .8), ('mattina', .5)]):
        I.sfondo(m, 1920, 1200, x).save(C / f'foto/{i}.jpg', quality=92)
    scrivi('crates/shell/src/cinema.rs', (T / 'docs/cinema/cinema.rs').read_text(encoding='utf8'))
    scrivi('crates/shell/src/overlay.rs', leggi('crates/shell/src/overlay.rs') + '\n#[cfg(test)]\n#[path = "cinema.rs"]\nmod cinema;\n')
    scrivi('crates/shell/src/render.rs', italiano(re.sub(r'^fn (demo|pick)\(', r'pub fn \1(', leggi('crates/shell/src/render.rs'), flags=re.M)))
    scrivi('Cargo.toml', leggi('Cargo.toml').replace('"Graphics_DirectX", ', '"Graphics_Capture", "Graphics_DirectX", ')
           .replace('"Win32_System_WinRT_Composition",', '"Win32_System_WinRT_Composition", "Win32_System_WinRT_Direct3D11",'))
    r = subprocess.run(['cargo', 'test', '--profile', 'fast', '--no-run', '-p', 'smooth-shell'], cwd=T, capture_output=True, text=True, encoding='utf8')
    exe = re.search(r'\((.*?\.exe)\)', r.stderr)
    if r.returncode or not exe: sys.exit(r.stderr[-3000:])
    (C / 'exe.txt').write_text(str(T / exe.group(1)))


if __name__ == '__main__':
    togli() if '--togli' in sys.argv else metti()
