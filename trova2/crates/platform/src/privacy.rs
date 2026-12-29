//! Which programs are using the microphone or the camera right now.
use crate::audio::Ears;
use crate::util::process_path;
use crate::Post;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use windows::core::*;
use windows::Win32::Foundation::*;
use windows::Win32::Media::MediaFoundation::*;
use windows::Win32::System::LibraryLoader::{GetProcAddress, LoadLibraryExW, LOAD_LIBRARY_SEARCH_SYSTEM32};
use windows::Win32::System::Threading::*;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct InUse {
    /// Program paths.
    pub microphone: Vec<String>,
    pub camera: Vec<String>,
}

/// Who is watching through each camera. A report need not name them all, so the others keep what was last said of them.
type Seen = Arc<Mutex<HashMap<String, Vec<u32>>>>;

#[implement(IMFSensorActivitiesReportCallback)]
struct Eyes(Seen, Box<dyn Fn()>);
impl IMFSensorActivitiesReportCallback_Impl for Eyes_Impl {
    fn OnActivitiesReport(&self, all: Ref<IMFSensorActivitiesReport>) -> Result<()> {
        let all = all.ok()?;
        unsafe {
            for r in (0..all.GetCount()?).filter_map(|i| all.GetActivityReport(i).ok()) {
                let (mut b, mut n) = ([0u16; 512], 0);
                r.GetSymbolicLink(&mut b, &mut n)?;
                let on = (0..r.GetProcessCount()?).filter_map(|i| r.GetProcessActivity(i).ok()).filter(|p| p.GetStreamingState().is_ok_and(|s| s.as_bool()));
                let pids = on.filter_map(|p| p.GetProcessId().ok()).collect();
                if let Ok(mut seen) = self.0.lock() {
                    seen.insert(crate::util::text(&b), pids);
                }
            }
        }
        self.1();
        Ok(())
    }
}
/// Asked for by name: editions of Windows without the media features have no such library, and Swoon would not start there.
fn eyes(seen: Seen, wake: impl Fn() + 'static) -> Option<IMFSensorActivityMonitor> {
    type Create = unsafe extern "system" fn(*mut core::ffi::c_void, *mut Option<IMFSensorActivityMonitor>) -> HRESULT;
    let call: IMFSensorActivitiesReportCallback = Eyes(seen, Box::new(wake)).into();
    let mut m = None;
    unsafe {
        let mf = LoadLibraryExW(w!("mfplat.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
        let start: unsafe extern "system" fn(u32, u32) -> HRESULT = std::mem::transmute(GetProcAddress(mf, s!("MFStartup"))?);
        start(MF_VERSION, MFSTARTUP_LITE).ok().ok()?;
        let lib = LoadLibraryExW(w!("mfsensorgroup.dll"), None, LOAD_LIBRARY_SEARCH_SYSTEM32).ok()?;
        let create: Create = std::mem::transmute(GetProcAddress(lib, s!("MFCreateSensorActivityMonitor"))?);
        create(call.as_raw(), &mut m).ok().ok()?;
        m.as_ref()?.Start().ok()?;
    }
    m
}

/// Reports now and on every change - sleeps in between.
pub fn watch(post: Post<InUse>) {
    crate::util::thread("privacy", move || unsafe {
        let Ok(e) = CreateEventW(None, false, false, None) else { return };
        // Newer versions of Windows no longer write down where we can read it who uses what: both are asked of who serves them.
        let mut ears = Ears::new(move || drop(SetEvent(e))).ok();
        let seen = Seen::default();
        let _eyes = eyes(seen.clone(), move || drop(SetEvent(e)));
        let mut last = InUse::default();
        loop {
            let mut camera: Vec<String> = seen.lock().map(|s| s.values().flatten().filter_map(|p| process_path(*p)).collect()).unwrap_or_default();
            camera.sort();
            camera.dedup();
            let mut now = InUse { microphone: ears.as_mut().map(|e| e.recording()).unwrap_or_default(), camera };
            // Windows' own parts are not worth an alert.
            for v in [&mut now.microphone, &mut now.camera] {
                v.retain(|p| !p.to_lowercase().contains("\\windows\\system32\\"));
            }
            if now != last {
                last = now.clone();
                post(now);
            }
            if WaitForSingleObject(e, INFINITE) == WAIT_FAILED {
                return;
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn windows_agrees_to_tell_about_the_cameras() {
        unsafe { drop(windows::Win32::System::Com::CoInitializeEx(None, windows::Win32::System::Com::COINIT_MULTITHREADED)) };
        assert!(eyes(Seen::default(), || ()).is_some());
    }
}
