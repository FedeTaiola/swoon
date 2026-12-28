// Le app accese in background: quelle che Windows nasconde dietro la freccetta della barra, con il nome vero e a cosa servono.
// Windows tiene in NotifyIconSettings ogni programma che ha messo un'icona lì; qui restano solo quelli accesi adesso.
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;
using System.Text;
using Microsoft.Win32;

class InSfondo
{
    public string Nome, Cosa, Exe, Apre;
    public bool Serve;              // spegnerla rompe qualcosa: niente pulsante per chiudere
    public long Memoria;
    public List<int> Processi = new List<int>();
}

static class Sfondo
{
    [DllImport("shell32.dll")] static extern int SHGetKnownFolderPath(ref Guid id, int come, IntPtr chi, out IntPtr percorso);
    [DllImport("kernel32.dll")] static extern IntPtr OpenProcess(int cosa, bool eredita, int id);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] static extern bool QueryFullProcessImageName(IntPtr h, int come, StringBuilder nome, ref int lungo);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);

    // programma | nome | a cosa serve | «serve» se non va chiusa | cosa aprire, se non è il programma stesso
    static readonly Dictionary<string, string[]> note = new[] {
        "onedrive|OneDrive|I tuoi file nella nuvola Microsoft||", "googledrivefs|Google Drive|I tuoi file nella nuvola Google||", "intelgraphicssoftware|Scheda video Intel|Impostazioni di schermo e grafica||",
        "securityhealthsystray|Sicurezza di Windows|Antivirus e protezione|serve|windowsdefender:", "jucheck|Java|Avvisa se c'è un aggiornamento||",
        "autodarkmodesvc|Auto Dark Mode|Passa da chiaro a scuro da solo||", "everything|Everything|Trova usa questo per cercare i file|serve|", "windhawk|Windhawk|Tiene lo stile della barra|serve|",
        "whatsapp.root|WhatsApp|Messaggi||", "telegram|Telegram|Messaggi||", "discord|Discord|Chat e voce||", "claude|Claude|Assistente AI||", "chatgpt|ChatGPT|Assistente AI||", "brave|Brave|Browser aperto in background||",
        "swipeesplora|Swipe Esplora file|I tuoi gesti in Esplora file||", "wispr flow|Wispr Flow|Scrive quello che detti||", "figma|Figma|Design||", "notion|Notion|Appunti||", "sharex|ShareX|Schermate e registrazioni||", "obs64|OBS|Registra lo schermo||",
        "ms-teams|Teams|Riunioni e chat||", "zoom|Zoom|Riunioni||", "olk|Outlook|Posta||", "phoneexperiencehost|Collegamento al telefono|Il telefono sul PC||", "adobearm|Adobe|Cerca aggiornamenti di Acrobat||", "officec2rclient|Office|Aggiornamenti di Office||",
        "mcuicnt|McAfee|Antivirus|serve|", "windscribe|Windscribe|VPN||", "openvpnconnect|OpenVPN|VPN||", "speedifyui|Speedify|VPN||", "flow.launcher|Flow Launcher|Cerca e apre app||", "dsatray|Intel Driver|Cerca driver aggiornati||", "deskflow|Deskflow|Un mouse per più PC||",
        "anydesk|AnyDesk|Controllo a distanza||" }.Select(r => r.Split('|')).ToDictionary(r => r[0], r => r);
    static readonly string[] fuori = { "explorer", "rundll32", "taskmgr", "trova", "monotificationux" };       // pezzi di Windows, e noi

    // «{6D80…}\Everything\Everything.exe» → il percorso vero.
    public static string Vero(string scritto)
    {
        Guid id;
        IntPtr p;
        var fine = scritto.IndexOf('}');
        if (!scritto.StartsWith("{") || fine < 0 || !Guid.TryParse(scritto.Substring(0, fine + 1), out id) || SHGetKnownFolderPath(ref id, 0, IntPtr.Zero, out p) != 0) return scritto;
        var casa = Marshal.PtrToStringUni(p);
        Marshal.FreeCoTaskMem(p);
        return casa + scritto.Substring(fine + 1);
    }

    // Le app dello Store non si aprono dal loro exe: serve la famiglia, «5319275A.WhatsAppDesktop_cv1g1gvanyjgm». null = programma normale.
    public static string Famiglia(string exe)
    {
        var i = exe.IndexOf(@"\WindowsApps\", StringComparison.OrdinalIgnoreCase);
        if (i < 0) return null;
        var pezzi = exe.Substring(i + 13).Split('\\')[0].Split('_');
        return pezzi.Length < 3 ? null : pezzi[0] + "_" + pezzi[pezzi.Length - 1];
    }

    public static string Programma(int id)
    {
        var h = OpenProcess(0x1000 /* solo leggere poche cose: va anche con quelli di amministratore */, false, id);
        if (h == IntPtr.Zero) return null;
        var b = new StringBuilder(1024);
        var n = b.Capacity;
        var ok = QueryFullProcessImageName(h, 0, b, ref n);
        CloseHandle(h);
        return ok ? b.ToString() : null;
    }

    public static List<InSfondo> Accese()
    {
        var viste = new Dictionary<string, InSfondo>(StringComparer.OrdinalIgnoreCase);
        using (var k = Registry.CurrentUser.OpenSubKey(@"Control Panel\NotifyIconSettings"))
            if (k != null) foreach (var n in k.GetSubKeyNames()) using (var v = k.OpenSubKey(n))
                {
                    var scritto = v == null ? null : v.GetValue("ExecutablePath") as string;
                    if (string.IsNullOrEmpty(scritto)) continue;
                    var exe = Vero(scritto);
                    if (!fuori.Contains(Path.GetFileNameWithoutExtension(exe).ToLowerInvariant())) viste[exe] = new InSfondo { Exe = exe };
                }
        var nomi = new HashSet<string>(viste.Keys.Select(Path.GetFileNameWithoutExtension), StringComparer.OrdinalIgnoreCase);
        foreach (var p in Process.GetProcesses()) using (p)
            {
                InSfondo a;
                if (!nomi.Contains(p.ProcessName)) continue;
                var exe = Programma(p.Id);
                if (exe == null || !viste.TryGetValue(exe, out a)) continue;
                a.Processi.Add(p.Id);
                a.Memoria += p.PrivateMemorySize64;
            }
        var accese = viste.Values.Where(a => a.Processi.Count > 0).ToList();
        foreach (var a in accese) Descrivi(a);
        return accese.OrderBy(a => a.Serve).ThenByDescending(a => a.Memoria).ToList();
    }

    // Chi usa più memoria adesso: tutti i processi dello stesso programma insieme.
    public static List<InSfondo> Pesanti(int quanti)
    {
        var tutti = new Dictionary<string, InSfondo>(StringComparer.OrdinalIgnoreCase);
        foreach (var p in Process.GetProcesses()) using (p)
            {
                InSfondo a;
                if (p.Id <= 4 || p.ProcessName == "Memory Compression") continue;
                if (!tutti.TryGetValue(p.ProcessName, out a)) tutti[p.ProcessName] = a = new InSfondo();
                a.Processi.Add(p.Id);
                a.Memoria += p.PrivateMemorySize64;
            }
        var primi = new List<InSfondo>();
        foreach (var a in tutti.Values.OrderByDescending(a => a.Memoria))
        {
            if (primi.Count == quanti) break;
            a.Exe = a.Processi.Select(Programma).FirstOrDefault(e => e != null);
            if (a.Exe == null) continue;        // pezzi protetti di Windows
            Descrivi(a);
            primi.Add(a);
        }
        return primi;
    }

    static void Descrivi(InSfondo a)
    {
        string[] r;
        var nome = Path.GetFileNameWithoutExtension(a.Exe);
        a.Apre = a.Exe;
        if (note.TryGetValue(nome.ToLowerInvariant(), out r))
        {
            a.Nome = r[1];
            a.Cosa = r[2];
            a.Serve = r[3] == "serve";
            if (r[4].Length > 0) a.Apre = r[4];
            return;
        }
        var v = File.Exists(a.Exe) ? FileVersionInfo.GetVersionInfo(a.Exe) : null;
        a.Nome = v == null || string.IsNullOrWhiteSpace(v.FileDescription) ? nome : v.FileDescription.Trim();
        a.Cosa = v == null || string.IsNullOrWhiteSpace(v.CompanyName) ? "Programma in background" : "Programma di " + v.CompanyName.Trim();
    }

    // Se ha finestre aperte glielo si chiede con garbo, così può far salvare; altrimenti si spegne.
    public static bool Chiudi(InSfondo a)
    {
        var con = false;
        var tutti = new List<Process>();
        foreach (var id in a.Processi)
            try { var p = Process.GetProcessById(id); if (string.Equals(Programma(id), a.Exe, StringComparison.OrdinalIgnoreCase)) tutti.Add(p); }     // il numero può essere passato a un altro programma
            catch (ArgumentException) { }       // già chiuso
        foreach (var p in tutti) if (p.MainWindowHandle != IntPtr.Zero) { p.CloseMainWindow(); con = true; }
        if (con) return false;
        foreach (var p in tutti)
            try { p.Kill(); }
            catch (InvalidOperationException) { }
            catch (System.ComponentModel.Win32Exception) { return false; }      // è di amministratore
        return true;
    }
}
