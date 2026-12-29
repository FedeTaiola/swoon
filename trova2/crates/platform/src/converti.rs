//! A copy of a film or a picture in another form, beside the original, which is never touched. Windows does the work.
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
use windows::core::*;
use windows::Foundation::*;
use windows::Graphics::Imaging::*;
use windows::Media::MediaProperties::*;
use windows::Media::Transcoding::*;
use windows::Storage::*;
use windows_future::{AsyncActionProgressHandler, AsyncStatus};

/// Everything that takes long belongs to a turn; whoever stops it begins another one.
static TURNO: AtomicU32 = AtomicU32::new(0);
pub fn nuovo_turno() -> u32 {
    TURNO.fetch_add(1, Relaxed) + 1
}
pub fn vale(turno: u32) -> bool {
    TURNO.load(Relaxed) == turno
}

/// `Vacanza leggero.mp4` beside `Vacanza.mov`, or `Vacanza leggero (2).mp4` if there is one already.
pub fn nome_libero(da: &Path, aggiunta: &str, est: &str) -> PathBuf {
    let base = da.file_stem().unwrap_or_default().to_string_lossy();
    let nome = |n: u32| {
        let conta = if n > 1 { format!(" ({n})") } else { String::new() };
        da.with_file_name(format!("{base}{aggiunta}{conta}.{est}"))
    };
    (1..).map(nome).find(|p| !p.exists()).unwrap()
}

fn file(p: &Path) -> Result<StorageFile> {
    StorageFile::GetFileFromPathAsync(&HSTRING::from(p))?.join()
}
/// A new, empty file. It fails rather than taking the place of one that has just appeared.
fn crea(p: &Path) -> Result<StorageFile> {
    let cartella = StorageFolder::GetFolderFromPathAsync(&HSTRING::from(p.parent().unwrap_or(p)))?.join()?;
    cartella.CreateFileAsync(&HSTRING::from(p.file_name().unwrap_or_default()), CreationCollisionOption::FailIfExists)?.join()
}

/// What a second of the light film weighs, in bits: picture and sound.
const PESO: (u32, u32) = (2_300_000, 160_000);
/// How long a film is in seconds and how heavy the light copy would be; `None` where Windows cannot tell.
pub fn stima(da: &Path) -> Option<(u64, u64)> {
    let v = file(da).ok()?.Properties().ok()?.GetVideoPropertiesAsync().ok()?.join().ok()?;
    let secondi = v.Duration().ok()?.Duration as u64 / 10_000_000;
    (secondi > 0).then_some((secondi, secondi * (PESO.0 + PESO.1) as u64 / 8))
}
/// The size of the light film: its shorter side has 720 at most, and it is never made larger.
fn misura(w: u32, h: u32) -> (u32, u32) {
    let k = (720.0 / w.min(h).max(1) as f64).min(1.0);
    // Encoders want even numbers.
    let pari = |n: u32| (((n as f64 * k) / 2.0).round() as u32 * 2).max(2);
    (pari(w), pari(h))
}

/// Make the film light, or keep only its sound. `avanza` hears 0–1. What was begun is removed when it fails or is stopped.
pub fn video(da: &Path, a: &Path, solo_audio: bool, turno: u32, avanza: impl Fn(f32) + Send + 'static) -> Result<()> {
    let sorgente = file(da)?;
    let profilo = if solo_audio {
        MediaEncodingProfile::CreateM4a(AudioEncodingQuality::High)?
    } else {
        let p = MediaEncodingProfile::CreateMp4(VideoEncodingQuality::HD720p)?;
        let v = sorgente.Properties()?.GetVideoPropertiesAsync()?.join()?;
        let (mut w, mut h) = (v.Width()?, v.Height()?);
        // A film held upright is kept lying down with a note to turn it, and that is followed on the way.
        if matches!(v.Orientation()?, FileProperties::VideoOrientation::Rotate90 | FileProperties::VideoOrientation::Rotate270) && w > h {
            (w, h) = (h, w);
        }
        if w > 0 && h > 0 {
            let (w, h) = misura(w, h);
            p.Video()?.SetWidth(w)?;
            p.Video()?.SetHeight(h)?;
        }
        p.Video()?.SetBitrate(PESO.0)?;
        p.Audio()?.SetBitrate(PESO.1)?;
        p
    };
    let nuovo = crea(a)?;
    let fatto = (|| {
        let t = MediaTranscoder::new()?;
        t.SetAlwaysReencode(!solo_audio)?;
        let pronto = t.PrepareFileTranscodeAsync(&sorgente, &nuovo, &profilo)?.join()?;
        if !pronto.CanTranscode()? {
            return Err(Error::new(windows::Win32::Foundation::E_FAIL, format!("{:?}", pronto.FailureReason()?)));
        }
        let lavoro = pronto.TranscodeAsync()?;
        lavoro.SetProgress(&AsyncActionProgressHandler::new(move |_, p: Ref<f64>| {
            avanza((*p as f32 / 100.0).clamp(0.0, 1.0));
            Ok(())
        }))?;
        while lavoro.Status()? == AsyncStatus::Started {
            if !vale(turno) {
                lavoro.Cancel()?;
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        }
        lavoro.GetResults()
    })();
    let fatto = if vale(turno) { fatto } else { Err(Error::from(windows::Win32::Foundation::E_ABORT)) };
    if fatto.is_err() {
        let _ = std::fs::remove_file(a);
    }
    fatto
}

/// The picture as a JPG, at most `lato` on its longer side (0: as large as it is).
pub fn jpg(da: &Path, a: &Path, lato: u32, qualita: f32) -> Result<()> {
    let d = BitmapDecoder::CreateAsync(&file(da)?.OpenAsync(FileAccessMode::Read)?.join()?)?.join()?;
    let (w, h) = (d.PixelWidth()?, d.PixelHeight()?);
    let k = if lato == 0 { 1.0 } else { (lato as f64 / w.max(h).max(1) as f64).min(1.0) };
    let t = BitmapTransform::new()?;
    t.SetScaledWidth(((w as f64 * k) as u32).max(1))?;
    t.SetScaledHeight(((h as f64 * k) as u32).max(1))?;
    t.SetInterpolationMode(BitmapInterpolationMode::Fant)?;
    // Turned as the camera was held.
    let gira = ExifOrientationMode::RespectExifOrientation;
    let px = d.GetPixelDataTransformedAsync(BitmapPixelFormat::Bgra8, BitmapAlphaMode::Straight, &t, gira, ColorManagementMode::ColorManageToSRgb)?.join()?.DetachPixelData()?;
    let mut px = px.to_vec();
    // What can be seen through becomes white: a JPG knows nothing else.
    for p in px.as_chunks_mut::<4>().0.iter_mut().filter(|p| p[3] < 255) {
        let a = p[3] as u32;
        for c in &mut p[..3] {
            *c = ((*c as u32 * a + 255 * (255 - a)) / 255) as u8;
        }
        p[3] = 255;
    }
    let (mut w, mut h) = (t.ScaledWidth()?, t.ScaledHeight()?);
    if d.OrientedPixelWidth()? != d.PixelWidth()? {
        (w, h) = (h, w);
    }
    let nuovo = crea(a)?;
    let fatto = (|| {
        let s = nuovo.OpenAsync(FileAccessMode::ReadWrite)?.join()?;
        let opzioni = BitmapPropertySet::new()?;
        opzioni.Insert(h!("ImageQuality"), &BitmapTypedValue::Create(&PropertyValue::CreateSingle(qualita)?, PropertyType::Single)?)?;
        let e = BitmapEncoder::CreateWithEncodingOptionsAsync(BitmapEncoder::JpegEncoderId()?, &s, &opzioni)?.join()?;
        e.SetPixelData(BitmapPixelFormat::Bgra8, BitmapAlphaMode::Ignore, w, h, 96.0, 96.0, &px)?;
        e.FlushAsync()?.join()?;
        s.Close()
    })();
    if fatto.is_err() {
        let _ = std::fs::remove_file(a);
    }
    fatto
}

#[cfg(test)]
mod tests {
    use super::*;
    fn cartella(nome: &str) -> PathBuf {
        let _ = unsafe { windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED) };
        let d = std::env::temp_dir().join(format!("swoon-{nome}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }
    /// With files of one's own: `MEDIA=folder cargo test -- --ignored dal_vero`.
    #[test]
    #[ignore]
    fn dal_vero() {
        cartella("vero");
        let d = PathBuf::from(std::env::var_os("MEDIA").unwrap());
        let (turno, da) = (nuovo_turno(), d.join("Prova.mov"));
        println!("stima {:?}", stima(&da));
        for (audio, est) in [(false, "mp4"), (true, "m4a")] {
            let (a, passi) = (nome_libero(&da, " leggero", est), std::sync::Arc::new(AtomicU32::new(0)));
            let p = passi.clone();
            let r = video(&da, &a, audio, turno, move |v| drop((p.fetch_add(1, Relaxed), assert!((0.0..=1.0).contains(&v)))));
            println!("{est} {r:?} {} byte, {passi:?} passi", a.metadata().map_or(0, |m| m.len()));
        }
    }
    #[test]
    fn il_film_leggero_tiene_la_sua_forma() {
        assert_eq!((misura(3840, 2160), misura(1080, 1920), misura(640, 360), misura(721, 721)), ((1280, 720), (720, 1280), (640, 360), (720, 720)));
    }
    #[test]
    fn una_foto_diventa_un_jpg_e_resta() {
        let d = cartella("jpg");
        let (da, px) = (d.join("prova.png"), crate::image::Pixels { w: 300, h: 100, bgra: [0, 0, 255, 255].repeat(30_000) });
        crate::image::save_png(&da, &px).unwrap();
        let prima = std::fs::read(&da).unwrap();
        std::fs::write(nome_libero(&da, "", "jpg"), "altro").unwrap();
        let a = nome_libero(&da, "", "jpg");
        assert!(a.ends_with("prova (2).jpg"));
        jpg(&da, &a, 150, 0.8).unwrap();
        let q = crate::image::load(&a.to_string_lossy(), 0).unwrap();
        assert_eq!((q.w, q.h), (150, 50));
        assert!(q.bgra[2] > 200 && q.bgra[0] < 60, "{:?}", &q.bgra[..4]);
        assert!(jpg(&da, &a, 0, 0.8).is_err(), "never over another file");
        assert_eq!((std::fs::read(&da).unwrap(), std::fs::read(d.join("prova.jpg")).unwrap()), (prima, b"altro".to_vec()));
        let _ = std::fs::remove_dir_all(d);
    }
}
