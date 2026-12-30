//! Questions to the program Everything, which has every file name on the disks in its head.
//! Its answer comes as a message to a window of ours (`query2` of its SDK).
use std::cell::RefCell;
use std::time::{Duration, Instant};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Found {
    pub name: String,
    pub folder: String,
    pub is_folder: bool,
    pub size: u64,
    /// Seconds since 1970, UTC.
    pub changed: i64,
}
impl Found {
    pub fn path(&self) -> String {
        format!("{}{}{}", self.folder, if self.folder.ends_with('\\') { "" } else { "\\" }, self.name)
    }
}

const ANSWER: usize = 7;
thread_local!(static GOT: RefCell<Option<Vec<u8>>> = const { RefCell::new(None) });

fn there() -> Option<HWND> {
    unsafe { FindWindowW(w!("EVERYTHING_TASKBAR_NOTIFICATION"), None).ok().filter(|h| !h.is_invalid()) }
}
fn exe() -> std::path::PathBuf {
    std::path::PathBuf::from(std::env::var_os("ProgramFiles").unwrap_or_default()).join(r"Everything\Everything.exe")
}
/// It runs, and can be asked.
pub fn awake() -> bool {
    there().is_some()
}
/// It runs, from wherever that is, or could be started.
pub fn installed() -> bool {
    awake() || exe().exists()
}
/// Start it, if it is on this computer and asleep.
pub fn wake() {
    if there().is_none() {
        let exe = exe();
        if exe.exists() {
            let _ = std::process::Command::new(exe).arg("-startup").spawn();
        }
    }
}

unsafe extern "system" fn window(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if m == WM_COPYDATA {
        if let Some(d) = (l.0 as *const COPYDATASTRUCT).as_ref().filter(|d| d.dwData == ANSWER && !d.lpData.is_null()) {
            GOT.set(Some(std::slice::from_raw_parts(d.lpData as *const u8, d.cbData as usize).to_vec()));
            return LRESULT(1);
        }
    }
    DefWindowProcW(h, m, w, l)
}

/// The newest `max` that fit, and how many there are in all. Blocks for up to three seconds; `None` when
/// Everything is not there or does not answer.
pub fn ask(question: &str, max: u32) -> Option<(Vec<Found>, u32)> {
    let to = there()?;
    unsafe {
        let class = w!("TrovaAnswers");
        let me = GetModuleHandleW(None).ok()?.into();
        RegisterClassW(&WNDCLASSW { lpfnWndProc: Some(window), hInstance: me, lpszClassName: class, ..Default::default() });
        let h = CreateWindowExW(Default::default(), class, None, Default::default(), 0, 0, 0, 0, Some(HWND_MESSAGE), None, Some(me), None).ok()?;
        // Everything may run with more rights than we do.
        let _ = ChangeWindowMessageFilterEx(h, WM_COPYDATA, MSGFLT_ALLOW, None);
        GOT.set(None);
        // Name, folder, size and date of change; by that date, newest first.
        let mut q: Vec<u8> = [h.0 as usize as u32, ANSWER as u32, 0, 0, max, 1 | 2 | 0x10 | 0x40, 14].iter().flat_map(|n| n.to_le_bytes()).collect();
        q.extend(question.encode_utf16().chain([0]).flat_map(|c| c.to_le_bytes()));
        let data = COPYDATASTRUCT { dwData: 18, cbData: q.len() as u32, lpData: q.as_ptr() as _ };
        let until = Instant::now() + Duration::from_secs(3);
        let sent = SendMessageTimeoutW(to, WM_COPYDATA, WPARAM(h.0 as usize), LPARAM(&raw const data as isize), SMTO_ABORTIFHUNG, 2000, None);
        while sent.0 != 0 && GOT.with_borrow(Option::is_none) {
            let left = until.saturating_duration_since(Instant::now()).as_millis() as u32;
            if left == 0 {
                break;
            }
            MsgWaitForMultipleObjects(None, false, left, QS_ALLINPUT);
            let mut m = MSG::default();
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() {
                DispatchMessageW(&m);
            }
        }
        let _ = DestroyWindow(h);
    }
    read(&GOT.take()?)
}

fn read(d: &[u8]) -> Option<(Vec<Found>, u32)> {
    let int = |at: usize| Some(u32::from_le_bytes(d.get(at..at + 4)?.try_into().ok()?));
    let long = |at: usize| Some(u64::from_le_bytes(d.get(at..at + 8)?.try_into().ok()?));
    let text = |at: &mut usize| {
        let n = int(*at)? as usize;
        let s = d.get(*at + 4..(*at + 4).checked_add(n.checked_mul(2)?)?)?;
        *at += 4 + (n + 1) * 2;
        Some(String::from_utf16_lossy(&s.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect::<Vec<_>>()))
    };
    let mut out = vec![];
    for i in 0..int(4)? as usize {
        let mut at = int(24 + i * 8)? as usize;
        let (name, mut folder) = (text(&mut at)?, text(&mut at)?);
        if folder.ends_with(':') {
            folder.push('\\');
        }
        let (size, changed) = (long(at)?, long(at + 8)?);
        let known = changed != u64::MAX && changed > 0;
        out.push(Found {
            name,
            folder,
            is_folder: int(20 + i * 8)? & 1 != 0,
            size: if size == u64::MAX { 0 } else { size },
            changed: if known { (changed / 10_000_000) as i64 - 11_644_473_600 } else { 0 },
        });
    }
    Some((out, int(0)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn an_answer_cut_short_is_no_answer() {
        assert!(read(&[1, 0, 0, 0, 1, 0, 0, 0]).is_none());
        assert_eq!(read(&[0; 20]), Some((vec![], 0)));
    }
    /// Only where Everything runs: elsewhere there is nothing to ask.
    #[test]
    fn it_answers_when_it_is_there() {
        if there().is_some() {
            let (v, all) = ask("explorer.exe", 5).expect("an answer");
            assert!(all > 0 && !v.is_empty() && v[0].path().to_lowercase().contains("explorer.exe"), "{v:?}");
        }
    }
}
