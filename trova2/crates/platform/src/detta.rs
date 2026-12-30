//! What is said, written down on this computer. The engine needs a gigabyte, so another process of this program has it,
//! only while somebody speaks and a little longer. The sound is never kept in a file and never leaves that process.
//! It writes a sentence at a time: one word after the other would be more than an ordinary processor can do.
use crate::{util, web, Post};
use std::io::{BufRead, Write};
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering::SeqCst};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Foundation::E_FAIL;
use windows::Win32::Media::Audio::*;
use windows::Win32::Media::Multimedia::WAVE_FORMAT_IEEE_FLOAT;
use windows::Win32::System::Com::*;
use windows::Win32::System::LibraryLoader::*;

pub const OPZIONE: &str = "--voce";
/// Samples in a second.
const HZ: usize = 16000;
/// So long it stays after the last word: the next question need not wait for it.
const RESTA: Duration = Duration::from_secs(120);
/// A pause that ends a sentence, and the longest one, in seconds.
pub const PAUSA: f32 = 0.7;
const FRASE: f32 = 14.0;
/// Somebody who does not pause sees his words so many seconds later at most.
const ANTEPRIMA: usize = 4 * HZ;
const NO_WINDOW: u32 = 0x0800_0000;

/// What it reports, with the number of the turn.
#[derive(Clone, Debug, PartialEq)]
pub enum Detto {
    /// From now on it hears: a microphone takes up to a second to wake up.
    Sente,
    /// Somebody speaks, or has been silent for `PAUSA`.
    Parla(bool),
    /// All of this turn so far: what stays, and what is only a first look.
    Parole { ferme: String, incerte: String },
    /// That was all.
    Fine(String),
    /// It does not start, or it fell.
    Rotto,
}
enum Ordine {
    Via(u32, bool, Post<(u32, Detto)>),
    Basta,
}

// In the shell.

struct Orecchio {
    p: Child,
    a: ChildStdin,
    /// The turn whose end has not come yet, or 0.
    aperto: Arc<AtomicU32>,
}
impl Drop for Orecchio {
    fn drop(&mut self) {
        let _ = self.p.kill();
        let _ = self.p.wait();
    }
}
fn capo() -> &'static Sender<Ordine> {
    static CAPO: OnceLock<Sender<Ordine>> = OnceLock::new();
    CAPO.get_or_init(|| {
        let (tx, rx) = channel();
        util::thread("dictation", move || {
            let mut o: Option<Orecchio> = None;
            loop {
                // While a turn is open it is needed.
                let m = match rx.recv_timeout(RESTA) {
                    Ok(m) => m,
                    Err(RecvTimeoutError::Timeout) => {
                        if o.as_ref().is_some_and(|o| o.aperto.load(SeqCst) == 0) {
                            o = None;
                        }
                        continue;
                    }
                    Err(_) => return,
                };
                match m {
                    Ordine::Via(turno, leggero, post) => {
                        let riga = format!("via {turno} {}\n", leggero as u8);
                        let di = |o: &mut Orecchio| {
                            o.aperto.store(turno, SeqCst);
                            o.a.write_all(riga.as_bytes()).is_ok()
                        };
                        if !o.as_mut().is_some_and(&di) {
                            o = accendi(&post);
                            if !o.as_mut().is_some_and(&di) {
                                o = None;
                                post((turno, Detto::Rotto));
                            }
                        }
                    }
                    Ordine::Basta => {
                        if let Some(o) = &mut o {
                            let _ = o.a.write_all(b"basta\n");
                        }
                    }
                }
            }
        });
        tx
    })
}
fn accendi(post: &Post<(u32, Detto)>) -> Option<Orecchio> {
    // From its own folder: the engine then gets plain names, whatever letters the name of the user has.
    let mut p = Command::new(std::env::current_exe().ok()?).arg(OPZIONE).current_dir(cartella()).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).creation_flags(NO_WINDOW).spawn().ok()?;
    let (a, da) = (p.stdin.take()?, p.stdout.take()?);
    let aperto = Arc::new(AtomicU32::new(0));
    let (post, mio) = (post.clone(), aperto.clone());
    util::thread("dictated", move || {
        for r in std::io::BufReader::new(da).lines().map_while(std::result::Result::ok) {
            if let Some((t, d)) = leggi(&r) {
                if matches!(d, Detto::Fine(_)) {
                    let _ = mio.compare_exchange(t, 0, SeqCst, SeqCst);
                }
                post((t, d));
            }
        }
        match mio.swap(0, SeqCst) {
            0 => {}
            t => post((t, Detto::Rotto)),
        }
    });
    Some(Orecchio { p, a, aperto })
}
fn leggi(r: &str) -> Option<(u32, Detto)> {
    let v: Vec<&str> = r.split('\t').collect();
    let d = match v[1..] {
        ["A"] => Detto::Sente,
        ["V", s] => Detto::Parla(s == "1"),
        ["P", f, i] => Detto::Parole { ferme: f.into(), incerte: i.into() },
        ["F", t] => Detto::Fine(t.into()),
        _ => return None,
    };
    Some((v[0].parse().ok()?, d))
}
/// Listen from now on. `leggero`: only whole sentences, to spare the battery.
pub fn ascolta(turno: u32, leggero: bool, post: Post<(u32, Detto)>) {
    let _ = capo().send(Ordine::Via(turno, leggero, post));
}
/// Nothing more is heard; `Detto::Fine` follows once all is written down.
pub fn basta() {
    let _ = capo().send(Ordine::Basta);
}

// Its files.

/// Bytes to fetch, as they are told.
pub const PESO: u64 = 488_140_948 + 8_477_986 + 643_854;
/// All of it packed and unpacked, for a moment.
const POSTO: u64 = 1_300_000_000;
const MODELLO: &str = "https://github.com/k2-fsa/sherpa-onnx/releases/download/asr-models/";
const PEZZI: [(&str, &str, u64, &str); 3] = [
    (MODELLO, "sherpa-onnx-nemo-parakeet-tdt-0.6b-v3-int8.tar.bz2", 488_140_948, "45894326b0394a80b928be7f80dad937e94275acd0ebbd8de356c95f4d539f9d"),
    (MODELLO, "silero_vad.onnx", 643_854, "9e2449e1087496d8d4caba907f23e0bd3f78d91fa552479bb9c23ac09cbb1fd6"),
    // The one that brings the runtime of C with it.
    ("https://github.com/k2-fsa/sherpa-onnx/releases/download/v2.0.4/", "sherpa-onnx-v2.0.4-win-x64-shared-MT-Release-no-tts-lib.tar.bz2", 8_477_986, "cb82aa455d4058ab68b64ba0db79f35aabc407c93b679608116555ea1b6a18ae"),
];
/// Written last. Another engine gets another name.
const PRONTA: &str = "parakeet-v3.sherpa-2.0.4";

pub fn cartella() -> PathBuf {
    util::data_dir().join("voce")
}
pub fn pronta() -> bool {
    cartella().join(PRONTA).exists()
}
/// Give the room back. It can be fetched again.
pub fn togli() -> std::io::Result<()> {
    std::fs::remove_dir_all(cartella())
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Intoppo {
    /// It was stopped.
    Fermato,
    Posto,
    Rete,
    /// What came is not what was published, or cannot be unpacked.
    Rovinato,
}
/// Fetch the engine. What has arrived stays when it is stopped, and the next time goes on from there.
pub fn scarica(vale: impl Fn() -> bool, avanza: impl Fn(f32)) -> std::result::Result<(), Intoppo> {
    let parte = util::data_dir().join("voce.parte");
    std::fs::create_dir_all(&parte).map_err(|_| Intoppo::Posto)?;
    let gia: u64 = std::fs::read_dir(&parte).into_iter().flatten().flatten().filter_map(|f| f.metadata().ok()).map(|m| m.len()).sum();
    if util::free_bytes(&parte).is_some_and(|b| b + gia < POSTO) {
        return Err(Intoppo::Posto);
    }
    let mut prima = 0;
    for (da, nome, peso, somma) in PEZZI {
        let f = parte.join(nome);
        // It is unpacked faster than fetched: the last hundredth is for that.
        let r = web::save(&format!("{da}{nome}"), &f, peso, |n| {
            avanza((prima + n) as f32 / PESO as f32 * 0.99);
            vale()
        });
        if !vale() {
            return Err(Intoppo::Fermato);
        }
        r.map_err(|_| Intoppo::Rete)?;
        if util::sha256_file(&f).as_deref() != Some(somma) {
            let _ = std::fs::remove_file(&f);
            return Err(Intoppo::Rovinato);
        }
        prima += peso;
    }
    let fatto = disponi(&parte, &cartella());
    if fatto.is_err() {
        let _ = std::fs::remove_dir_all(&parte);
    }
    fatto.map_err(|_| Intoppo::Rovinato)
}
/// Unpack what was fetched and put it in its place.
fn disponi(parte: &Path, casa: &Path) -> std::io::Result<()> {
    let nuova = parte.join("nuova");
    let _ = std::fs::remove_dir_all(&nuova);
    std::fs::create_dir_all(&nuova)?;
    let tar = PathBuf::from(std::env::var_os("SystemRoot").unwrap_or("C:\\Windows".into())).join("System32\\tar.exe");
    for (_, nome, ..) in PEZZI {
        let f = parte.join(nome);
        if !nome.ends_with(".bz2") {
            std::fs::rename(&f, nuova.join(nome))?;
            continue;
        }
        // The libraries lie one folder deeper.
        let via = if nome.contains("-lib.") { "2" } else { "1" };
        let ok = Command::new(&tar).args(["--exclude", "*test_wavs*", "--exclude", "*.lib", "--exclude", "*cxx*", "--exclude", "*providers*", "--strip-components", via, "-xf"]).arg(&f).arg("-C").arg(&nuova).creation_flags(NO_WINDOW).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status()?;
        if !ok.success() {
            return Err(std::io::ErrorKind::InvalidData.into());
        }
        std::fs::remove_file(&f)?;
    }
    for f in [ENCODER, DECODER, JOINER, TOKENS, VOCE, "onnxruntime.dll", "sherpa-onnx-c-api.dll"] {
        nuova.join(f.trim_end_matches('\0')).metadata()?;
    }
    std::fs::write(nuova.join(PRONTA), "")?;
    let _ = std::fs::remove_dir_all(casa);
    std::fs::rename(&nuova, casa)?;
    let _ = std::fs::remove_dir_all(parte);
    Ok(())
}

// The other process.

/// The turn that is heard now, or 0.
static ATTIVO: AtomicU32 = AtomicU32::new(0);
/// Sentences the engine has not read yet.
static CODA: AtomicUsize = AtomicUsize::new(0);

enum Suono {
    Via(u32, bool),
    Pezzo(u32, Vec<f32>),
    Fine(u32),
}
enum Lavoro {
    Ferma(u32, Vec<f32>),
    Incerta(u32, Vec<f32>),
    Fine(u32),
}
fn scrivi(r: String) {
    let mut o = std::io::stdout().lock();
    if writeln!(o, "{r}").and_then(|_| o.flush()).is_err() {
        esci(0);
    }
}
fn esci(come: u32) -> ! {
    use windows::Win32::System::Threading::*;
    unsafe {
        // At once: the engine may be in the middle of a sentence nobody waits for.
        let _ = TerminateProcess(GetCurrentProcess(), come);
    }
    std::process::exit(come as i32)
}
/// What that other process does. `wav`: that file instead of the microphone, as fast as it was spoken, for trials.
pub fn servi(wav: Option<String>) {
    if wav.is_some() {
        // Beside the file nothing is there.
        let _ = std::env::set_current_dir(cartella());
    }
    let (suoni, da_sentire) = channel();
    // The microphone does not wait for it.
    grande("pauses", move || {
        let Ok(m) = Motore::apri() else { esci(1) };
        let m = Arc::new(m);
        let (lavori, da_leggere) = channel();
        let a = m.clone();
        grande("reader", move || legge(&a, da_leggere));
        divide(&m, da_sentire, lavori)
    });
    for r in std::io::stdin().lines().map_while(std::result::Result::ok) {
        let v: Vec<&str> = r.split(' ').collect();
        match v[..] {
            ["via", t, l] => {
                let Ok(t) = t.parse() else { continue };
                ATTIVO.store(t, SeqCst);
                let _ = suoni.send(Suono::Via(t, l == "1"));
                let (tx, wav) = (suoni.clone(), wav.clone());
                util::thread("microphone", move || {
                    // Why it is not heard the shell finds out by itself.
                    let _ = match wav {
                        Some(f) => dal_file(t, &f, &tx),
                        None => microfono(t, &tx),
                    };
                    while ATTIVO.load(SeqCst) == t {
                        std::thread::sleep(Duration::from_millis(20));
                    }
                    let _ = tx.send(Suono::Fine(t));
                });
            }
            _ => ATTIVO.store(0, SeqCst),
        }
    }
    esci(0);
}
/// The engine wants more room than the threads of the shell have.
fn grande(nome: &str, f: impl FnOnce() + Send + 'static) {
    if std::thread::Builder::new().name(nome.into()).stack_size(8 << 20).spawn(f).is_err() {
        esci(1);
    }
}
/// Hands on what is heard, and says when that begins.
fn manda(turno: u32, tx: &Sender<Suono>) -> impl FnMut(Vec<f32>) + '_ {
    let mut primo = true;
    move |v| {
        if std::mem::take(&mut primo) {
            scrivi(format!("{turno}\tA"));
        }
        let _ = tx.send(Suono::Pezzo(turno, v));
    }
}
fn microfono(turno: u32, tx: &Sender<Suono>) -> Result<()> {
    let mut manda = manda(turno, tx);
    unsafe {
        let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let c: IAudioClient = e.GetDefaultAudioEndpoint(eCapture, eConsole)?.Activate(CLSCTX_ALL, None)?;
        let f = WAVEFORMATEX { wFormatTag: WAVE_FORMAT_IEEE_FLOAT as u16, nChannels: 1, nSamplesPerSec: HZ as u32, nAvgBytesPerSec: 4 * HZ as u32, nBlockAlign: 4, wBitsPerSample: 32, cbSize: 0 };
        // Windows makes one channel of it, at the rate that is wanted.
        c.Initialize(AUDCLNT_SHAREMODE_SHARED, AUDCLNT_STREAMFLAGS_AUTOCONVERTPCM | AUDCLNT_STREAMFLAGS_SRC_DEFAULT_QUALITY, 10_000_000, 0, &f, None)?;
        let cap: IAudioCaptureClient = c.GetService()?;
        c.Start()?;
        loop {
            let ancora = ATTIVO.load(SeqCst) == turno;
            let mut v = vec![];
            while cap.GetNextPacketSize()? > 0 {
                let (mut p, mut n, mut flags) = (std::ptr::null_mut(), 0, 0);
                cap.GetBuffer(&mut p, &mut n, &mut flags, None, None)?;
                if flags & AUDCLNT_BUFFERFLAGS_SILENT.0 as u32 != 0 || p.is_null() {
                    v.resize(v.len() + n as usize, 0.0);
                } else {
                    v.extend_from_slice(std::slice::from_raw_parts(p as *const f32, n as usize));
                }
                cap.ReleaseBuffer(n)?;
            }
            if !v.is_empty() {
                manda(v);
            }
            if !ancora {
                return Ok(());
            }
            std::thread::sleep(Duration::from_millis(30));
        }
    }
}
/// 16-bit, one channel, 16000 a second.
fn dal_file(turno: u32, f: &str, tx: &Sender<Suono>) -> Result<()> {
    let mut manda = manda(turno, tx);
    let b = std::fs::read(f)?;
    let v: Vec<f32> = b[44.min(b.len())..].chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]]) as f32 / 32768.0).collect();
    let da = Instant::now();
    for (i, p) in v.chunks(HZ / 20).enumerate() {
        std::thread::sleep((da + Duration::from_millis(50 * i as u64)).saturating_duration_since(Instant::now()));
        if ATTIVO.load(SeqCst) != turno {
            break;
        }
        manda(p.to_vec());
    }
    Ok(())
}
/// Finds the pauses, and sends every sentence to be read.
fn divide(m: &Motore, rx: Receiver<Suono>, tx: Sender<Lavoro>) {
    struct Turno {
        n: u32,
        vad: *const Cosa,
        leggero: bool,
        tutto: Vec<f32>,
        /// Up to here it was sent, when the sentence of now began, and up to where a first look was taken.
        fatto: usize,
        inizio: usize,
        visto: usize,
        parla: bool,
    }
    let manda = |l| {
        CODA.fetch_add(1, SeqCst);
        let _ = tx.send(l);
    };
    let frasi = |t: &mut Turno| {
        while let Some((da, n)) = m.frase(t.vad) {
            // A little before it: the first sound is quiet.
            let (a, b) = (da.saturating_sub(HZ / 5).max(t.fatto), (da + n).min(t.tutto.len()));
            if a < b {
                manda(Lavoro::Ferma(t.n, t.tutto[a..b].to_vec()));
                (t.fatto, t.inizio, t.visto) = (b, b, b);
            }
        }
    };
    let mut ora: Option<Turno> = None;
    for s in rx {
        match s {
            Suono::Via(n, leggero) => {
                let vad = m.pause();
                if vad.is_null() {
                    esci(1);
                }
                ora = Some(Turno { n, vad, leggero, tutto: vec![], fatto: 0, inizio: 0, visto: 0, parla: false });
            }
            Suono::Pezzo(n, v) => {
                let Some(t) = ora.as_mut().filter(|t| t.n == n) else { continue };
                t.tutto.extend_from_slice(&v);
                let parla = m.senti(t.vad, &v);
                frasi(t);
                if t.parla != parla {
                    t.parla = parla;
                    if parla {
                        t.inizio = t.tutto.len().saturating_sub(HZ).max(t.fatto);
                        t.visto = t.inizio;
                    }
                    scrivi(format!("{n}\tV\t{}", parla as u8));
                }
                if parla && !t.leggero && t.tutto.len() - t.visto >= ANTEPRIMA && CODA.load(SeqCst) == 0 {
                    t.visto = t.tutto.len();
                    manda(Lavoro::Incerta(n, t.tutto[t.inizio..].to_vec()));
                }
            }
            Suono::Fine(n) => {
                let Some(mut t) = ora.take_if(|t| t.n == n) else { continue };
                m.chiudi(t.vad);
                frasi(&mut t);
                m.via(t.vad);
                manda(Lavoro::Fine(n));
            }
        }
    }
}
fn legge(m: &Motore, rx: Receiver<Lavoro>) {
    let Some(r) = m.carica() else { esci(1) };
    let (mut turno, mut ferme) = (0, String::new());
    for l in rx {
        let (Lavoro::Ferma(n, _) | Lavoro::Incerta(n, _) | Lavoro::Fine(n)) = l;
        if n != turno {
            (turno, ferme) = (n, String::new());
        }
        match l {
            Lavoro::Ferma(_, v) => {
                let t = m.testo(r, &v);
                if !t.is_empty() {
                    ferme = format!("{ferme} {t}").trim().into();
                }
                // Also when there was nothing in it: the first look at it goes.
                scrivi(format!("{n}\tP\t{ferme}\t"));
            }
            Lavoro::Incerta(_, v) => scrivi(format!("{n}\tP\t{ferme}\t{}", m.testo(r, &v))),
            Lavoro::Fine(_) => scrivi(format!("{n}\tF\t{ferme}")),
        }
        CODA.fetch_sub(1, SeqCst);
    }
}

/// Something of the engine.
type Cosa = std::ffi::c_void;
type Nome = *const i8;
const ENCODER: &str = "encoder.int8.onnx\0";
const DECODER: &str = "decoder.int8.onnx\0";
const JOINER: &str = "joiner.int8.onnx\0";
const TOKENS: &str = "tokens.txt\0";
const VOCE: &str = "silero_vad.onnx\0";
const VERSIONE: &str = "2.0.4";
fn c(s: &'static str) -> Nome {
    debug_assert!(s.ends_with('\0'));
    s.as_ptr() as Nome
}
/// `SherpaOnnxVadModelConfig` of 2.0.4.
#[repr(C)]
#[derive(Clone, Copy)]
struct Pause {
    modello: Nome,
    soglia: f32,
    silenzio: f32,
    parlato: f32,
    finestra: i32,
    massimo: f32,
    /// The first part ends here, at a full eight bytes.
    _vuoto: i32,
    hz: i32,
    fili: i32,
    provider: Nome,
    debug: i32,
    ten: [usize; 4],
}
/// `SherpaOnnxOfflineRecognizerConfig` of 2.0.4, eight bytes at a time: of its many engines only one is named.
type Config = [usize; 80];
fn config(fili: usize) -> Config {
    let mut v = [0; 80];
    let due = |a: usize, b: usize| a | b << 32;
    let nome = |s| c(s) as usize;
    v[0] = due(HZ, 80);
    (v[1], v[2], v[3]) = (nome(ENCODER), nome(DECODER), nome(JOINER));
    v[13] = nome(TOKENS);
    v[14] = fili;
    v[15] = nome("cpu\0");
    v[16] = nome("nemo_transducer\0");
    v[68] = nome("greedy_search\0");
    v[69] = 4;
    v
}
struct Motore {
    crea: unsafe extern "C" fn(*const Config) -> *const Cosa,
    flusso: unsafe extern "C" fn(*const Cosa) -> *const Cosa,
    accetta: unsafe extern "C" fn(*const Cosa, i32, *const f32, i32),
    decidi: unsafe extern "C" fn(*const Cosa, *const Cosa),
    esito: unsafe extern "C" fn(*const Cosa) -> *const Nome,
    esito_via: unsafe extern "C" fn(*const Nome),
    flusso_via: unsafe extern "C" fn(*const Cosa),
    vad: unsafe extern "C" fn(*const Pause, f32) -> *const Cosa,
    vad_senti: unsafe extern "C" fn(*const Cosa, *const f32, i32),
    vad_vuoto: unsafe extern "C" fn(*const Cosa) -> i32,
    vad_parla: unsafe extern "C" fn(*const Cosa) -> i32,
    vad_primo: unsafe extern "C" fn(*const Cosa) -> *const Tratto,
    vad_tratto_via: unsafe extern "C" fn(*const Tratto),
    vad_avanti: unsafe extern "C" fn(*const Cosa),
    vad_chiudi: unsafe extern "C" fn(*const Cosa),
    vad_via: unsafe extern "C" fn(*const Cosa),
}
#[repr(C)]
struct Tratto {
    inizio: i64,
    suono: *mut f32,
    n: i32,
}
impl Motore {
    fn apri() -> Result<Motore> {
        unsafe {
            let qui = std::env::current_dir()?;
            // Windows has an older `onnxruntime.dll` of its own: ours has to be there first.
            let apre = |n: &str| LoadLibraryExW(&HSTRING::from(qui.join(n).as_path()), None, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32);
            apre("onnxruntime.dll")?;
            let l = apre("sherpa-onnx-c-api.dll")?;
            macro_rules! f {
                ($n:literal) => {
                    std::mem::transmute(GetProcAddress(l, s!($n)).ok_or(Error::from(E_FAIL))?)
                };
            }
            let versione: unsafe extern "C" fn() -> Nome = f!("SherpaOnnxGetVersionStr");
            if std::ffi::CStr::from_ptr(versione()).to_bytes() != VERSIONE.as_bytes() {
                return Err(E_FAIL.into());
            }
            Ok(Motore {
                crea: f!("SherpaOnnxCreateOfflineRecognizer"),
                flusso: f!("SherpaOnnxCreateOfflineStream"),
                accetta: f!("SherpaOnnxAcceptWaveformOffline"),
                decidi: f!("SherpaOnnxDecodeOfflineStream"),
                esito: f!("SherpaOnnxGetOfflineStreamResult"),
                esito_via: f!("SherpaOnnxDestroyOfflineRecognizerResult"),
                flusso_via: f!("SherpaOnnxDestroyOfflineStream"),
                vad: f!("SherpaOnnxCreateVoiceActivityDetector"),
                vad_senti: f!("SherpaOnnxVoiceActivityDetectorAcceptWaveform"),
                vad_vuoto: f!("SherpaOnnxVoiceActivityDetectorEmpty"),
                vad_parla: f!("SherpaOnnxVoiceActivityDetectorDetected"),
                vad_primo: f!("SherpaOnnxVoiceActivityDetectorFront"),
                vad_tratto_via: f!("SherpaOnnxDestroySpeechSegment"),
                vad_avanti: f!("SherpaOnnxVoiceActivityDetectorPop"),
                vad_chiudi: f!("SherpaOnnxVoiceActivityDetectorFlush"),
                vad_via: f!("SherpaOnnxDestroyVoiceActivityDetector"),
            })
        }
    }
    fn carica(&self) -> Option<*const Cosa> {
        // Four are the fastest here, six are slower.
        let fili = std::thread::available_parallelism().map_or(2, |n| n.get() / 2).clamp(1, 4);
        let r = unsafe { (self.crea)(&config(fili)) };
        (!r.is_null()).then_some(r)
    }
    fn testo(&self, r: *const Cosa, v: &[f32]) -> String {
        unsafe {
            let s = (self.flusso)(r);
            (self.accetta)(s, HZ as i32, v.as_ptr(), v.len() as i32);
            (self.decidi)(r, s);
            let e = (self.esito)(s);
            // The text is the first thing in it.
            let t = if e.is_null() || (*e).is_null() { String::new() } else { std::ffi::CStr::from_ptr(*e).to_string_lossy().split_whitespace().collect::<Vec<_>>().join(" ") };
            if !e.is_null() {
                (self.esito_via)(e);
            }
            (self.flusso_via)(s);
            t
        }
    }
    fn pause(&self) -> *const Cosa {
        let p = Pause { modello: c(VOCE), soglia: 0.5, silenzio: PAUSA, parlato: 0.2, finestra: 512, massimo: FRASE, _vuoto: 0, hz: HZ as i32, fili: 1, provider: c("cpu\0"), debug: 0, ten: [0; 4] };
        unsafe { (self.vad)(&p, 60.0) }
    }
    fn senti(&self, vad: *const Cosa, v: &[f32]) -> bool {
        unsafe {
            (self.vad_senti)(vad, v.as_ptr(), v.len() as i32);
            (self.vad_parla)(vad) != 0
        }
    }
    /// The next sentence that is over: where it begins and how long it is.
    fn frase(&self, vad: *const Cosa) -> Option<(usize, usize)> {
        unsafe {
            if (self.vad_vuoto)(vad) != 0 {
                return None;
            }
            let t = (self.vad_primo)(vad);
            let r = ((*t).inizio.max(0) as usize, (*t).n.max(0) as usize);
            (self.vad_tratto_via)(t);
            (self.vad_avanti)(vad);
            Some(r)
        }
    }
    fn chiudi(&self, vad: *const Cosa) {
        unsafe { (self.vad_chiudi)(vad) }
    }
    fn via(&self, vad: *const Cosa) {
        unsafe { (self.vad_via)(vad) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn legge_quello_che_arriva() {
        assert_eq!(leggi("7\tA"), Some((7, Detto::Sente)));
        assert_eq!(leggi("7\tV\t1"), Some((7, Detto::Parla(true))));
        assert_eq!(leggi("7\tP\tChe ore\tsono"), Some((7, Detto::Parole { ferme: "Che ore".into(), incerte: "sono".into() })));
        assert_eq!(leggi("7\tP\tChe ore\t"), Some((7, Detto::Parole { ferme: "Che ore".into(), incerte: String::new() })));
        assert_eq!(leggi("7\tF\t"), Some((7, Detto::Fine(String::new()))));
        assert_eq!((leggi(""), leggi("x\tF\ta"), leggi("7\tZ\ta")), (None, None, None));
    }
    #[test]
    fn i_pezzi_fanno_il_peso() {
        assert_eq!(PEZZI.iter().map(|p| p.2).sum::<u64>(), PESO);
        // As the header of 2.0.4 has it, asked of the compiler of C.
        assert_eq!((size_of::<Config>(), size_of::<Pause>(), std::mem::offset_of!(Pause, hz), std::mem::offset_of!(Pause, provider)), (640, 88, 32, 40));
    }
    /// Three seconds of the real microphone, twice; only counted.
    #[test]
    #[ignore]
    fn il_microfono_si_apre() {
        let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
        for _ in 0..2 {
            let (tx, rx) = channel();
            ATTIVO.store(1, SeqCst);
            let da = Instant::now();
            let conta = std::thread::spawn(move || {
                let mut v: Vec<(f32, usize)> = vec![];
                for s in rx {
                    if let Suono::Pezzo(_, p) = s {
                        v.push((da.elapsed().as_secs_f32(), p.len()));
                    }
                }
                v
            });
            std::thread::spawn(|| {
                std::thread::sleep(Duration::from_secs(3));
                ATTIVO.store(0, SeqCst);
            });
            let r = microfono(1, &tx);
            drop(tx);
            let v = conta.join().unwrap();
            let tutti: usize = v.iter().map(|p| p.1).sum();
            let (a, z) = (v[0], v[v.len() - 1]);
            let ritmo = (tutti - a.1) as f32 / (z.0 - a.0);
            println!("{r:?} primo dopo {:.2} s con {}, poi {ritmo:.0} al secondo", a.0, a.1);
            assert!(r.is_ok() && (ritmo / HZ as f32 - 1.0).abs() < 0.1);
        }
    }
    /// Half a gigabyte, into `SMOOTH_HOME`.
    #[test]
    #[ignore]
    fn scarica_davvero() {
        let r = scarica(|| true, |v| print!("{:.0}% ", v * 100.0));
        println!("{r:?} {}", pronta());
        assert!(r.is_ok() && pronta());
    }
}
