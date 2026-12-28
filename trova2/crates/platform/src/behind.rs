//! What the programs behind the icons near the clock are for, how much memory they take, and closing them.
use crate::util::process_path;
use crate::wins;
use std::collections::HashMap;
use windows::Win32::Foundation::*;
use windows::Win32::System::Diagnostics::ToolHelp::*;
use windows::Win32::System::ProcessStatus::*;
use windows::Win32::System::Threading::*;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Behind {
    pub exe: String,
    pub name: String,
    pub what: String,
    /// All its processes together.
    pub memory: u64,
    /// Closing it breaks something.
    pub needed: bool,
    /// Windows' own, or ours: not worth a line.
    pub part_of_windows: bool,
}

/// File name, name, what it does in Italian and in English, whether it must stay.
const KNOWN: &str = "\
onedrive|OneDrive|I tuoi file nella nuvola Microsoft|Your files in Microsoft's cloud|
googledrivefs|Google Drive|I tuoi file nella nuvola Google|Your files in Google's cloud|
intelgraphicssoftware|Scheda video Intel|Impostazioni di schermo e grafica|Display and graphics settings|
securityhealthsystray|Sicurezza di Windows|Antivirus e protezione|Virus protection|!
jucheck|Java|Avvisa se c'è un aggiornamento|Tells about updates|
autodarkmodesvc|Auto Dark Mode|Passa da chiaro a scuro da solo|Switches between light and dark|
everything|Everything|Swoon usa questo per cercare i file|Finds your files|!
windhawk|Windhawk|Tiene lo stile della barra|Styles the taskbar|!
whatsapp.root|WhatsApp|Messaggi|Messages|
telegram|Telegram|Messaggi|Messages|
discord|Discord|Chat e voce|Chat and voice|
claude|Claude|Assistente AI|AI assistant|
chatgpt|ChatGPT|Assistente AI|AI assistant|
brave|Brave|Browser aperto in background|Browser in the background|
swipeesplora|Swipe Esplora file|I tuoi gesti in Esplora file|Gestures in File Explorer|
wispr flow|Wispr Flow|Scrive quello che detti|Writes what you say|
figma|Figma|Design|Design|
notion|Notion|Appunti|Notes|
sharex|ShareX|Schermate e registrazioni|Screenshots and recordings|
obs64|OBS|Registra lo schermo|Records the screen|
ms-teams|Teams|Riunioni e chat|Meetings and chat|
zoom|Zoom|Riunioni|Meetings|
olk|Outlook|Posta|Mail|
phoneexperiencehost|Collegamento al telefono|Il telefono sul PC|Your phone on the PC|
adobearm|Adobe|Cerca aggiornamenti di Acrobat|Looks for updates of Acrobat|
officec2rclient|Office|Aggiornamenti di Office|Updates of Office|
mcuicnt|McAfee|Antivirus|Virus protection|!
windscribe|Windscribe|VPN|VPN|
openvpnconnect|OpenVPN|VPN|VPN|
speedifyui|Speedify|VPN|VPN|
flow.launcher|Flow Launcher|Cerca e apre app|Finds and opens apps|
dsatray|Intel Driver|Cerca driver aggiornati|Looks for new drivers|
deskflow|Deskflow|Un mouse per più PC|One mouse for several PCs|
anydesk|AnyDesk|Controllo a distanza|Remote control|";
const HIDDEN: [&str; 7] = ["explorer", "rundll32", "taskmgr", "trova", "swoon", "smooth", "monotificationux"];

fn known(exe: &str, italian: bool) -> Behind {
    let stem = crate::util::file_stem(exe);
    let low = stem.to_lowercase();
    let mut b = Behind { exe: exe.into(), part_of_windows: HIDDEN.contains(&low.as_str()), ..Default::default() };
    match KNOWN.lines().map(|l| l.split('|').collect::<Vec<_>>()).find(|l| l[0] == low) {
        Some(l) => (b.name, b.what, b.needed) = (l[1].into(), l[if italian { 2 } else { 3 }].into(), l[4] == "!"),
        None => (b.name, b.what) = (wins::describe(exe), if italian { "Programma in background" } else { "Program in the background" }.into()),
    }
    b
}

/// Every process of these programs, and the memory it keeps for itself.
fn processes(wanted: impl Fn(&str) -> bool) -> Vec<(u32, String, u64)> {
    let mut out = vec![];
    unsafe {
        let Ok(s) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return out };
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(s, &mut e).is_ok();
        while more {
            let pid = e.th32ProcessID;
            if let Some(exe) = process_path(pid).filter(|p| wanted(p)) {
                let mut c = PROCESS_MEMORY_COUNTERS_EX::default();
                if let Ok(p) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) {
                    let _ = GetProcessMemoryInfo(p, &mut c as *mut _ as _, size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32);
                    let _ = CloseHandle(p);
                }
                out.push((pid, exe, c.PrivateUsage as u64));
            }
            more = Process32NextW(s, &mut e).is_ok();
        }
        let _ = CloseHandle(s);
    }
    out
}

/// One answer for each process. Slow.
pub fn look(pids: &[u32], italian: bool) -> Vec<Option<Behind>> {
    let exes: Vec<Option<String>> = pids.iter().map(|p| process_path(*p)).collect();
    let mut memory: HashMap<String, u64> = HashMap::new();
    for (_, exe, m) in processes(|p| exes.iter().flatten().any(|e| e == p)) {
        *memory.entry(exe).or_default() += m;
    }
    exes.into_iter().map(|e| e.map(|e| Behind { memory: memory.get(&e).copied().unwrap_or(0), ..known(&e, italian) })).collect()
}

/// A program with windows is asked, so it can save; one without is ended. Whether that worked.
pub fn close(exe: &str) -> bool {
    let open: Vec<isize> = wins::Lister::default().list().into_iter().filter(|w| process_path(w.pid).as_deref() == Some(exe)).map(|w| w.hwnd).collect();
    if !open.is_empty() {
        open.into_iter().for_each(wins::close);
        return true;
    }
    // The first may take the others with it, so only what is left at the end counts.
    for (pid, ..) in processes(|p| p == exe) {
        wins::end(pid);
    }
    std::thread::sleep(std::time::Duration::from_millis(300));
    processes(|p| p == exe).is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_line_of_the_table_is_whole() {
        assert!(KNOWN.lines().all(|l| l.split('|').count() == 5));
        let e = known(r"C:\x\Everything.exe", true);
        assert!(e.needed && e.name == "Everything" && !e.part_of_windows);
        assert!(known(r"C:\Windows\explorer.exe", true).part_of_windows);
    }
    #[test]
    fn a_running_program_has_memory() {
        let b = look(&[std::process::id()], false);
        assert!(b[0].as_ref().unwrap().memory > 0);
    }
}
