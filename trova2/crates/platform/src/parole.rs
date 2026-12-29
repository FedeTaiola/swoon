//! The words in a document, as Windows itself reads them for its search, and those that are spoken.
use std::path::Path;
use windows::core::*;
use windows::Win32::Foundation::{E_FAIL, E_NOINTERFACE, S_OK};
use windows::Win32::Storage::IndexServer::*;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32};

/// More than this nobody summarises at once.
pub const MOLTO: usize = 60_000;

/// The text of a document. Plain files are read as they are, for the others Windows must know the kind: PDF and those of Office it does.
pub fn testo(p: &Path) -> Result<String> {
    let est = p.extension().unwrap_or_default().to_string_lossy().to_lowercase();
    let t = if ["txt", "md", "csv", "tex", "log"].contains(&est.as_str()) {
        smooth_core::store::read(p).unwrap_or_default()
    } else {
        fuori(p).ok_or(Error::from(E_FAIL))?
    };
    // Lines that say nothing go.
    let mut t = t.lines().map(str::trim).filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n");
    if let Some((i, _)) = t.char_indices().nth(MOLTO) {
        t.truncate(i);
    }
    if t.is_empty() { Err(Error::from(E_FAIL)) } else { Ok(t) }
}
pub const OPZIONE: &str = "--parole";
/// Another process of this program reads it: those readers belong to whoever made the kind of document, and that of
/// PDF takes the whole program down with it when its thread ends.
fn fuori(p: &Path) -> Option<String> {
    use std::os::windows::process::CommandExt;
    const NO_WINDOW: u32 = 0x0800_0000;
    let nulla = std::process::Stdio::null;
    let mut c = std::process::Command::new(std::env::current_exe().ok()?).arg(OPZIONE).arg(p).stdin(nulla()).stderr(nulla()).stdout(std::process::Stdio::piped()).creation_flags(NO_WINDOW).spawn().ok()?;
    let mut out = c.stdout.take()?;
    let legge = std::thread::spawn(move || {
        let mut b = vec![];
        std::io::Read::read_to_end(&mut out, &mut b).map(|_| b)
    });
    let fino = std::time::Instant::now() + std::time::Duration::from_secs(30);
    while c.try_wait().ok()?.is_none() {
        if std::time::Instant::now() > fino {
            let _ = c.kill();
        }
        std::thread::sleep(std::time::Duration::from_millis(30));
    }
    // Only what was written to the end counts.
    let mut b = legge.join().ok()?.ok()?;
    (b.pop() == Some(0)).then(|| String::from_utf8_lossy(&b).into_owned())
}
/// What that other process does.
pub fn scrivi(p: &Path) {
    use std::io::Write;
    use windows::Win32::System::{Com::*, Threading::*};
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        if let Ok(t) = filtro(p) {
            let mut o = std::io::stdout().lock();
            let _ = o.write_all(t.as_bytes()).and_then(|_| o.write_all(&[0])).and_then(|_| o.flush());
        }
        // At once: on the ordinary way out that reader would fall.
        let _ = TerminateProcess(GetCurrentProcess(), 0);
    }
}
/// Asked for by name: not every edition of Windows has the search.
fn filtro(p: &Path) -> Result<String> {
    type Load = unsafe extern "system" fn(PCWSTR, *mut core::ffi::c_void, *mut *mut core::ffi::c_void) -> HRESULT;
    unsafe {
        let lib = LoadLibraryExW(w!("query.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32)?;
        let load: Load = std::mem::transmute(GetProcAddress(lib, s!("LoadIFilter")).ok_or(Error::from(E_NOINTERFACE))?);
        let mut raw = std::ptr::null_mut();
        load(PCWSTR(HSTRING::from(p).as_ptr()), std::ptr::null_mut(), &mut raw).ok()?;
        let f: IFilter = IUnknown::from_raw(raw).cast()?;
        let mut flags = 0;
        let come = IFILTER_INIT_CANON_PARAGRAPHS.0 | IFILTER_INIT_HARD_LINE_BREAKS.0 | IFILTER_INIT_CANON_SPACES.0 | IFILTER_INIT_APPLY_INDEX_ATTRIBUTES.0;
        HRESULT(f.Init(come as u32, &[], &mut flags)).ok()?;
        let mut out = String::new();
        let mut guasti = 0;
        while out.len() < 4 * MOLTO {
            let mut pezzo = STAT_CHUNK::default();
            let r = HRESULT(f.GetChunk(&mut pezzo));
            if r != S_OK {
                // The end, or a part it cannot look into; the next one may be fine.
                guasti += 1;
                if r == FILTER_E_END_OF_CHUNKS || guasti > 20 {
                    break;
                }
                continue;
            }
            if pezzo.flags.0 & CHUNK_TEXT.0 == 0 {
                continue;
            }
            if pezzo.breakType != CHUNK_NO_BREAK {
                out.push(if pezzo.breakType == CHUNK_EOW { ' ' } else { '\n' });
            }
            loop {
                let mut b = [0u16; 4096];
                let mut n = b.len() as u32 - 1;
                if f.GetText(&mut n, PWSTR(b.as_mut_ptr())) < 0 || n == 0 {
                    break;
                }
                out.push_str(&String::from_utf16_lossy(&b[..n as usize]));
            }
        }
        Ok(out)
    }
}

/// It does not listen yet.
fn orecchio(lingua: &str) -> Result<windows::Media::SpeechRecognition::SpeechRecognizer> {
    use windows::Media::SpeechRecognition::*;
    // It wants `it-IT` where the interface only says `it`.
    let lingua = SpeechRecognizer::SupportedTopicLanguages()?.into_iter().find(|l| l.LanguageTag().is_ok_and(|t| t.to_string().starts_with(lingua))).ok_or(Error::from(E_FAIL))?;
    let r = SpeechRecognizer::Create(&lingua)?;
    let regole = SpeechRecognitionTopicConstraint::Create(SpeechRecognitionScenario::Dictation, h!("chiedi"))?;
    r.Constraints()?.Append(&regole)?;
    if r.CompileConstraintsAsync()?.join()?.Status()? != SpeechRecognitionResultStatus::Success {
        return Err(Error::from(E_FAIL));
    }
    Ok(r)
}
/// Listen to one sentence. Blocks until it is over. Fails where Windows has no speech or was not allowed to use it.
/// shortcut: once begun it listens until there is silence, also when nobody wants to know any more.
pub fn ascolta(lingua: &str) -> Result<String> {
    use windows::Media::SpeechRecognition::*;
    let detto = orecchio(lingua)?.RecognizeAsync()?.join()?;
    match detto.Status()? {
        SpeechRecognitionResultStatus::Success => Ok(detto.Text()?.to_string()),
        _ => Err(Error::from(E_FAIL)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn legge_un_testo_e_taglia_i_vuoti() {
        let p = std::env::temp_dir().join(format!("swoon-parole-{}.txt", std::process::id()));
        std::fs::write(&p, "Uno \n\n  due\n").unwrap();
        assert_eq!(testo(&p).unwrap(), "Uno\ndue");
        let _ = std::fs::remove_file(p);
    }
    /// Whether this Windows has ears for us; nothing is recorded.
    #[test]
    #[ignore]
    fn sa_ascoltare() {
        let _ = unsafe { windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED) };
        for l in ["it-IT", "it"] {
            println!("{l} {:?}", orecchio(l).map(|_| "pronto"));
        }
    }
}
