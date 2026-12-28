//! Switches of Windows that have no official command, or hide deep in its settings: airplane mode,
//! night light, the rotation lock, the hotspot, the theme and the energy saver.
use crate::Post;
use std::sync::atomic::{AtomicI32, Ordering::SeqCst};
use std::sync::Mutex;
use std::time::Duration;
use windows::core::*;
use windows::Devices::Radios::*;
use windows::Networking::Connectivity::NetworkInformation;
use windows::Networking::NetworkOperators::*;
use windows::Win32::Foundation::*;
use windows::Win32::System::LibraryLoader::*;
use windows::Win32::System::Power::*;
use windows::Win32::System::Registry::*;
use windows::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Switch {
    Airplane,
    NightLight,
    RotationLock,
    Hotspot,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Switches {
    pub airplane: bool,
    pub night: bool,
    pub locked: bool,
    pub hotspot: bool,
}
impl Switches {
    pub fn get(&self, s: Switch) -> bool {
        match s {
            Switch::Airplane => self.airplane,
            Switch::NightLight => self.night,
            Switch::RotationLock => self.locked,
            Switch::Hotspot => self.hotspot,
        }
    }
    pub fn put(&mut self, s: Switch, on: bool) {
        *match s {
            Switch::Airplane => &mut self.airplane,
            Switch::NightLight => &mut self.night,
            Switch::RotationLock => &mut self.locked,
            Switch::Hotspot => &mut self.hotspot,
        } = on;
    }
}

/// Slow: it asks every radio.
pub fn read() -> Switches {
    Switches { airplane: airplane(), night: night(), locked: locked(), hotspot: hotspot() }
}
/// Slow. Whether Windows did it.
pub fn set(s: Switch, on: bool) -> bool {
    match s {
        Switch::Airplane => set_airplane(on),
        Switch::NightLight => set_night(on),
        Switch::RotationLock => set_locked(on),
        Switch::Hotspot => set_hotspot(on),
    }
}

fn radios() -> Vec<Radio> {
    Radio::GetRadiosAsync().and_then(|a| a.join()).map(|v| v.into_iter().collect()).unwrap_or_default()
}
fn is_on(r: &Radio) -> bool {
    r.State().is_ok_and(|s| s == RadioState::On)
}
fn airplane() -> bool {
    let all = radios();
    !all.is_empty() && !all.iter().any(is_on)
}
/// Which radios were on before, so that only they come back.
static WERE_ON: Mutex<Vec<String>> = Mutex::new(vec![]);
fn set_airplane(on: bool) -> bool {
    if !Radio::RequestAccessAsync().and_then(|a| a.join()).is_ok_and(|a| a == RadioAccessStatus::Allowed) {
        return false;
    }
    let all = radios();
    let name = |r: &Radio| r.Name().map(|n| n.to_string()).unwrap_or_default();
    let mut were = WERE_ON.lock().unwrap();
    if on {
        *were = all.iter().filter(|r| is_on(r)).map(name).collect();
    }
    let state = if on { RadioState::Off } else { RadioState::On };
    let mut fine = true;
    for r in all.iter().filter(|r| if on { is_on(r) } else { were.is_empty() || were.contains(&name(r)) }) {
        fine &= r.SetStateAsync(state).and_then(|a| a.join()).is_ok_and(|s| s == RadioAccessStatus::Allowed);
    }
    fine
}

fn user32(name: PCSTR) -> Option<unsafe extern "system" fn() -> isize> {
    unsafe { GetProcAddress(GetModuleHandleW(w!("user32.dll")).ok()?, name) }
}
fn locked() -> bool {
    unsafe {
        let Some(f) = user32(s!("GetAutoRotationState")) else { return false };
        let f: unsafe extern "system" fn(*mut i32) -> BOOL = std::mem::transmute(f);
        let mut s = 0;
        f(&mut s).as_bool() && s & 1 != 0
    }
}
fn set_locked(on: bool) -> bool {
    unsafe {
        // SetAutoRotation has no name in the library, only this number.
        let Some(f) = user32(PCSTR(2507 as *const u8)) else { return false };
        let f: unsafe extern "system" fn(BOOL) -> BOOL = std::mem::transmute(f);
        let _ = f((!on).into());
    }
    locked() == on
}

const NIGHT: &str = r"Software\Microsoft\Windows\CurrentVersion\CloudStore\Store\DefaultAccount\Current\default$windows.data.bluelightreduction.bluelightreductionstate\windows.data.bluelightreduction.bluelightreductionstate";
fn night() -> bool {
    crate::util::reg_bytes(HKEY_CURRENT_USER, NIGHT, "Data").is_some_and(|d| d.len() > 18 && d[18] == 0x15)
}
fn set_night(on: bool) -> bool {
    let Some(new) = crate::util::reg_bytes(HKEY_CURRENT_USER, NIGHT, "Data").and_then(|d| tinted(&d, on, crate::util::now())) else { return false };
    unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(NIGHT), w!("Data"), REG_BINARY.0, Some(new.as_ptr() as _), new.len() as u32).is_ok() }
}
/// On: 0x15 at place 18 and two more bytes at 23. Places 10 to 14 hold the time: Windows only
/// listens to a newer one. `None`: a format we do not know, so it is left alone.
fn tinted(d: &[u8], on: bool, now: i64) -> Option<Vec<u8>> {
    if d.len() < 25 || d[..2] != [0x43, 0x42] || ![0x13, 0x15].contains(&d[18]) {
        return None;
    }
    let mut n = d.to_vec();
    if on != (d[18] == 0x15) {
        n[18] = if on { 0x15 } else { 0x13 };
        if on {
            n.splice(23..23, [0x10, 0]);
        } else if d[23..25] == [0x10, 0] {
            n.drain(23..25);
        } else {
            return None;
        }
    }
    for i in 0..5 {
        n[10 + i] = (now >> (7 * i) & 0x7f) as u8 | if i < 4 { 0x80 } else { 0 };
    }
    Some(n)
}

fn tether() -> Option<NetworkOperatorTetheringManager> {
    NetworkOperatorTetheringManager::CreateFromConnectionProfile(&NetworkInformation::GetInternetConnectionProfile().ok()?).ok()
}
fn hotspot() -> bool {
    tether().and_then(|t| t.TetheringOperationalState().ok()).is_some_and(|s| s == TetheringOperationalState::On)
}
fn set_hotspot(on: bool) -> bool {
    let Some(t) = tether() else { return false };
    let done = if on { t.StartTetheringAsync() } else { t.StopTetheringAsync() };
    done.and_then(|a| a.join()).and_then(|r| r.Status()).is_ok_and(|s| s == TetheringOperationStatus::Success)
}

/// Light or dark, for Windows and every program.
pub fn set_theme(light: bool) {
    for n in ["AppsUseLightTheme", "SystemUsesLightTheme"] {
        let _ = crate::util::reg_set_u32(HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", n, light as u32);
    }
    unsafe {
        // Whoever does not answer is skipped.
        let _ = SendMessageTimeoutW(HWND_BROADCAST, WM_SETTINGCHANGE, WPARAM(0), LPARAM(w!("ImmersiveColorSet").0 as isize), SMTO_ABORTIFHUNG, 200, None);
    }
}

// The energy saver.

const SAVER_STATUS: GUID = GUID::from_u128(0x550e8400_e29b_41d4_a716_446655440000);
const SAVER: GUID = GUID::from_u128(0xde830923_a562_41af_a086_e3a2c6bad2da);
const THRESHOLD: GUID = GUID::from_u128(0xe69653ca_cf7f_4f05_aa73_cb833fa90ad4);
/// What Windows said last; -1 before it did. `GetSystemPowerStatus` stays at 0 on newer versions.
static TOLD: AtomicI32 = AtomicI32::new(-1);
static HEARS: Mutex<Option<Post<()>>> = Mutex::new(None);

unsafe extern "system" fn heard(_: *const core::ffi::c_void, _: u32, setting: *const core::ffi::c_void) -> u32 {
    let s = &*(setting as *const POWERBROADCAST_SETTING);
    if s.DataLength >= 4 {
        TOLD.store((s.Data.as_ptr() as *const i32).read_unaligned(), SeqCst);
        if let Some(p) = HEARS.lock().unwrap().as_ref() {
            p(());
        }
    }
    0
}
/// Hear about the energy saver from now on.
pub fn watch_saver(post: Post<()>) {
    *HEARS.lock().unwrap() = Some(post);
    let who = DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS { Callback: Some(heard), Context: std::ptr::null_mut() };
    let mut h = std::ptr::null_mut();
    unsafe {
        let _ = PowerSettingRegisterNotification(&SAVER_STATUS, DEVICE_NOTIFY_CALLBACK, HANDLE(&who as *const _ as _), &mut h);
    }
}
pub fn saver(status_flag: bool) -> bool {
    match TOLD.load(SeqCst) {
        -1 => status_flag,
        n => n > 0,
    }
}
/// Windows has no command for it: the battery threshold goes to 100 (or 0) until it obeys, and
/// then back to what the user has chosen. Slow; does nothing while plugged in.
pub fn set_saver(on: bool) -> bool {
    unsafe {
        let mut plan = std::ptr::null_mut();
        if PowerGetActiveScheme(None, &mut plan).is_err() || plan.is_null() {
            return false;
        }
        let id = *plan;
        let _ = LocalFree(Some(HLOCAL(plan as _)));
        let mut was = 0u32;
        if PowerReadDCValueIndex(None, Some(&id), Some(&SAVER), Some(&THRESHOLD), &mut was) != 0 {
            return false;
        }
        let write = |v: u32| PowerWriteDCValueIndex(None, &id, Some(&SAVER), Some(&THRESHOLD), v);
        let _ = write(if on { 100 } else { 0 });
        let _ = PowerSetActiveScheme(None, Some(&id));
        for _ in 0..40 {
            if saver(false) == on {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let _ = write(was);
        if saver(false) == on {
            return true;
        }
        // It did not obey: everything as before.
        let _ = PowerSetActiveScheme(None, Some(&id));
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn night_light_goes_on_and_off_again() {
        let mut off = vec![0u8; 41];
        off[..2].copy_from_slice(&[0x43, 0x42]);
        off[18] = 0x13;
        let now = 1_790_000_000;
        let on = tinted(&off, true, now).unwrap();
        assert_eq!((on.len(), on[18], &on[23..25]), (43, 0x15, &[0x10u8, 0][..]));
        let time = (0..5).map(|i| ((on[10 + i] & 0x7f) as i64) << (7 * i)).sum::<i64>();
        assert_eq!(time, now);
        let back = tinted(&on, false, now).unwrap();
        assert_eq!((back.len(), back[18]), (41, 0x13));
        assert!(tinted(&[1, 2, 3], true, now).is_none(), "an unknown format is left alone");
    }
}
