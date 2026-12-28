//! The windows «Save» and «Open» of Windows: taken to the folder that was chosen, not replaced.
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::UI::WindowsAndMessaging::*;

fn class(h: HWND) -> String {
    let mut b = [0u16; 64];
    let n = unsafe { GetClassNameW(h, &mut b) };
    String::from_utf16_lossy(&b[..n.max(0) as usize])
}
struct Seen {
    edit: HWND,
    files: bool,
}
unsafe extern "system" fn child(h: HWND, l: LPARAM) -> BOOL {
    let s = &mut *(l.0 as *mut Seen);
    let c = class(h);
    s.files |= c == "DUIViewWndClassName";
    if s.edit.is_invalid() && c == "Edit" && IsWindowVisible(h).as_bool() && GetParent(h).is_ok_and(|p| class(p) == "ComboBox") {
        s.edit = h;
    }
    true.into()
}
/// The box with the file name: a visible one inside a list box, with files in the same window.
fn edit(dialog: isize) -> Option<HWND> {
    let h = HWND(dialog as _);
    if dialog == 0 || class(h) != "#32770" {
        return None;
    }
    let mut s = Seen { edit: HWND::default(), files: false };
    unsafe {
        let _ = EnumChildWindows(Some(h), Some(child), LPARAM(&raw mut s as isize));
    }
    (s.files && !s.edit.is_invalid()).then_some(s.edit)
}
pub fn is(window: isize) -> bool {
    edit(window).is_some()
}
fn send(h: HWND, m: u32, w: usize, text: *const u16) {
    unsafe {
        SendMessageTimeoutW(h, m, WPARAM(w), LPARAM(text as isize), SMTO_ABORTIFHUNG, 1000, None);
    }
}
/// Write the path in the box, press OK, which for a folder means «go there», and put back the name that was
/// there. Blocks for a moment; `false` when the window is gone.
pub fn go(dialog: isize, path: &str) -> bool {
    let Some(e) = edit(dialog) else { return false };
    let folder = std::path::Path::new(path).is_dir();
    let mut before = [0u16; 1024];
    send(e, WM_GETTEXT, before.len(), before.as_mut_ptr());
    let text = HSTRING::from(if folder { format!("{}\\", path.trim_end_matches('\\')) } else { path.to_string() });
    unsafe {
        let h = HWND(dialog as _);
        let _ = SetForegroundWindow(h);
        send(e, WM_SETTEXT, 0, text.as_ptr());
        let ok = GetDlgItem(Some(h), IDOK.0).unwrap_or_default();
        let _ = PostMessageW(Some(h), WM_COMMAND, WPARAM(IDOK.0 as usize), LPARAM(ok.0 as isize));
        if folder {
            std::thread::sleep(std::time::Duration::from_millis(350));
            if IsWindow(Some(e)).as_bool() {
                send(e, WM_SETTEXT, 0, before.as_ptr());
            }
        }
    }
    true
}
