// App installate, icone, file recenti, apertura: tutto chiesto a Windows.
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Interop;
using System.Windows.Media;
using System.Windows.Media.Imaging;

static class Shell
{
    [ComImport, Guid("bcc18b79-ba16-442f-80c4-8a59c30c463b"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IShellItemImageFactory { [PreserveSig] int GetImage(Misura size, int flags, out IntPtr hbm); }
    [StructLayout(LayoutKind.Sequential)] struct Misura { public int x, y; }

    [DllImport("shell32.dll", CharSet = CharSet.Unicode)]
    static extern int SHCreateItemFromParsingName(string nome, IntPtr pbc, ref Guid riid, out IShellItemImageFactory f);
    [DllImport("gdi32.dll")] static extern bool DeleteObject(IntPtr o);

    static readonly Dictionary<string, ImageSource> icone = new Dictionary<string, ImageSource>();

    // Anteprima grande: miniatura vera per foto, video e PDF; altrimenti l'icona.
    public static ImageSource Anteprima(string percorso) { return Disegna(percorso, 256, 0); }

    static ImageSource Disegna(string percorso, int lato, int come)
    {
        try
        {
            var riid = typeof(IShellItemImageFactory).GUID;
            IShellItemImageFactory f;
            IntPtr hbm;
            if (SHCreateItemFromParsingName(percorso, IntPtr.Zero, ref riid, out f) == 0 && f.GetImage(new Misura { x = lato, y = lato }, come, out hbm) == 0)
            {
                var img = Imaging.CreateBitmapSourceFromHBitmap(hbm, IntPtr.Zero, Int32Rect.Empty, BitmapSizeOptions.FromEmptyOptions());
                img.Freeze();
                DeleteObject(hbm);
                return img;
            }
        }
        catch (Exception e) { Debug.WriteLine(e); }   // senza icona si usa lo stesso
        return null;
    }

    // Le icone delle app restano su disco: disegnarle tutte a ogni avvio costava 15 secondi di processore, rileggerle quasi niente.
    static readonly string cassetto = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), @"Programs\Trova\icone");
    static readonly object unaAllaVolta = new object();     // in parallelo si intralciano: 15 secondi invece di 6
    static ImageSource DaDisco(string percorso)
    {
        string nome;
        using (var h = System.Security.Cryptography.SHA1.Create()) nome = BitConverter.ToString(h.ComputeHash(System.Text.Encoding.UTF8.GetBytes(percorso))).Replace("-", "");
        var file = Path.Combine(cassetto, nome + ".png");
        try
        {
            if (File.Exists(file) && DateTime.Now - File.GetLastWriteTime(file) < TimeSpan.FromDays(14))      // un'app aggiornata può cambiare icona
                using (var s = new MemoryStream(File.ReadAllBytes(file)))
                {
                    var letta = BitmapFrame.Create(s, BitmapCreateOptions.None, BitmapCacheOption.OnLoad);
                    letta.Freeze();
                    return letta;
                }
        }
        catch (Exception e) { Debug.WriteLine(e); }         // file rovinato: si ridisegna e si riscrive
        lock (unaAllaVolta)
        {
            var img = Disegna(percorso, 48, 4);
            if (img == null) return null;
            try
            {
                Directory.CreateDirectory(cassetto);
                var png = new PngBitmapEncoder();
                png.Frames.Add(BitmapFrame.Create((BitmapSource)img));
                using (var s = File.Create(file)) png.Save(s);
            }
            catch (IOException e) { Debug.WriteLine(e); }
            catch (UnauthorizedAccessException e) { Debug.WriteLine(e); }
            return img;
        }
    }

    public static ImageSource Icona(string percorso)
    {
        ImageSource img;
        lock (icone) if (icone.TryGetValue(percorso, out img)) return img;
        img = percorso.StartsWith("shell:") ? DaDisco(percorso) : Disegna(percorso, 48, 4 /* solo icona */);
        lock (icone)
        {
            if (icone.Count > 400) icone.Clear();     // tetto alla memoria
            icone[percorso] = img;
        }
        return img;
    }

    // Nome del programma di ogni app, senza .exe.
    public static readonly Dictionary<string, string> Exe = new Dictionary<string, string>();

    public static HashSet<string> Nascoste = new HashSet<string>();       // non in «Tutte le app» (Regole.DaMostrare); la ricerca le trova

    // La stessa lista del menu Start (shell:AppsFolder).
    public static List<KeyValuePair<string, string>> Tutte = new List<KeyValuePair<string, string>>();     // l'ultima lettura
    public static List<KeyValuePair<string, string>> App()
    {
        var lista = new List<KeyValuePair<string, string>>();
        var nascoste = new HashSet<string>();
        dynamic shell = Activator.CreateInstance(Type.GetTypeFromProgID("Shell.Application"));
        foreach (dynamic v in shell.NameSpace("shell:AppsFolder").Items())
        {
            string nome = v.Name, id = v.Path;
            var basso = nome.ToLowerInvariant();
            if (basso.Contains("uninstall") || basso.Contains("disinstalla") || id.StartsWith("http")) continue;
            lista.Add(new KeyValuePair<string, string>(nome, @"shell:AppsFolder\" + id));
            // «cmd» deve trovare Prompt dei comandi: si tiene anche il nome del programma. Se l'app è solo una scorciatoia a cmd con altro dentro, no.
            var bersaglio = v.ExtendedProperty("System.Link.TargetParsingPath") as string;
            if (!Regole.DaMostrare(nome, id, bersaglio)) nascoste.Add(@"shell:AppsFolder\" + id);
            var exe = id.EndsWith(".exe", StringComparison.OrdinalIgnoreCase) ? id : bersaglio;
            if (!string.IsNullOrEmpty(exe) && !(id.Contains("AutoGenerated") && Path.GetFileName(exe).ToLowerInvariant() == "cmd.exe"))
                lock (Exe) Exe[@"shell:AppsFolder\" + id] = Path.GetFileNameWithoutExtension(exe).ToLowerInvariant();
        }
        Nascoste = nascoste;
        return Tutte = lista.OrderBy(a => a.Key, StringComparer.CurrentCultureIgnoreCase).ToList();
    }

    public static void Apri(string cosa)
    {
        try
        {
            if (cosa.StartsWith("shell:")) Process.Start("explorer.exe", cosa);
            else if (cosa.StartsWith("rundll32.exe ")) Process.Start("rundll32.exe", cosa.Substring(13));
            else Process.Start(new ProcessStartInfo(cosa) { UseShellExecute = true, WorkingDirectory = cosa.Contains(":") && !cosa.Contains("\\") ? "" : Path.GetDirectoryName(cosa) ?? "" });
        }
        catch (Exception e) { MessageBox.Show("Non riesco ad aprire " + cosa + "\n" + e.Message, "Trova"); }
    }

    // Windows chiede conferma da solo; se dici no, non succede niente.
    public static void ComeAmministratore(string cosa)
    {
        try { Process.Start(new ProcessStartInfo(cosa) { UseShellExecute = true, Verb = "runas" }); }
        catch (System.ComponentModel.Win32Exception e) { if (e.NativeErrorCode != 1223) MessageBox.Show("Non riesco ad aprire come amministratore\n" + e.Message, "Trova"); }
    }

    // In Esplora file, con l'elemento selezionato.
    public static void Mostra(string percorso) { Process.Start("explorer.exe", "/select,\"" + percorso + "\""); }
}
