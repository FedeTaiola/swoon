// Quali app usi di più. A ogni clic, ovunque sullo schermo, si segna di quale app è la finestra sotto il mouse: solo l'app e un punteggio,
// mai il punto o il contenuto. Resta sul PC, in %APPDATA%\Trova\clic.txt, e si dimezza ogni due settimane (come Uso).
// Si ascolta con Raw Input e non con un gancio: il gancio starebbe in mezzo a ogni movimento del mouse, questo no.
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
using System.Windows.Interop;
using System.Windows.Threading;

static class Abitudini
{
    [StructLayout(LayoutKind.Sequential)] struct Dispositivo { public ushort pagina, uso; public int come; public IntPtr finestra; }
    [StructLayout(LayoutKind.Sequential)] struct Punto { public int x, y; }
    [StructLayout(LayoutKind.Sequential, Pack = 4)] struct Chiave { public Guid gruppo; public int numero; }
    [StructLayout(LayoutKind.Sequential)] struct Valore { public ushort tipo, a, b, c; public IntPtr dato, altro; }
    [ComImport, Guid("886D8EEB-8CF2-4446-8D02-CDBA1DBDCF99"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IPropertyStore { int GetCount(out int n); int GetAt(int i, out Chiave k); [PreserveSig] int GetValue(ref Chiave k, out Valore v); }

    [DllImport("user32.dll", SetLastError = true)] static extern bool RegisterRawInputDevices(Dispositivo[] d, int quanti, int lungo);
    [DllImport("user32.dll")] static extern int GetRawInputData(IntPtr h, uint cosa, byte[] dove, ref int lungo, int testa);
    [DllImport("user32.dll")] static extern bool GetCursorPos(out Punto p);
    [DllImport("user32.dll")] static extern IntPtr WindowFromPoint(Punto p);
    [DllImport("user32.dll")] static extern IntPtr GetAncestor(IntPtr h, int quale);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out int processo);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern int GetClassName(IntPtr h, StringBuilder nome, int lungo);
    [DllImport("shell32.dll")] static extern int SHGetPropertyStoreForWindow(IntPtr h, ref Guid id, out IPropertyStore s);
    [DllImport("ole32.dll")] static extern int PropVariantClear(ref Valore v);
    [DllImport("kernel32.dll")] static extern IntPtr OpenProcess(int cosa, bool eredita, int id);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] static extern int GetApplicationUserModelId(IntPtr h, ref int lungo, StringBuilder id);

    static readonly Uso conto = new Uso(Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), @"Trova\clic.txt"));
    static readonly int io = Process.GetCurrentProcess().Id;
    static readonly byte[] dati = new byte[128];
    static DateTime salvato;

    public static List<KeyValuePair<string, double>> Clic() { return conto.Tutti(DateTime.Now); }

    public static void Ascolta()
    {
        var filo = new Thread(() =>
        {
            var w = new HwndSource(new HwndSourceParameters("TrovaClic") { ParentWindow = new IntPtr(-3) /* solo messaggi, invisibile */, WindowStyle = 0 });
            w.AddHook(Messaggio);
            // INPUTSINK: arrivano anche i clic fatti nelle altre finestre
            if (RegisterRawInputDevices(new[] { new Dispositivo { pagina = 1, uso = 2, come = 0x100, finestra = w.Handle } }, 1, Marshal.SizeOf(typeof(Dispositivo)))) Dispatcher.Run();
        }) { IsBackground = true, Priority = ThreadPriority.BelowNormal };
        filo.SetApartmentState(ApartmentState.STA);
        filo.Start();
    }

    static IntPtr Messaggio(IntPtr h, int msg, IntPtr w, IntPtr l, ref bool fatto)
    {
        if (msg != 0xFF /* WM_INPUT */) return IntPtr.Zero;
        var lungo = dati.Length;
        if (GetRawInputData(l, 0x10000003, dati, ref lungo, 24) >= 30 && (BitConverter.ToUInt16(dati, 28) & 0x15 /* giù: sinistro, destro, centrale */) != 0)
            try { Segna(); } catch (Exception e) { Debug.WriteLine(e); }        // un clic non contato non deve fermare niente
        return IntPtr.Zero;
    }

    static void Segna()
    {
        Punto p;
        GetCursorPos(out p);
        var chi = Chi(GetAncestor(WindowFromPoint(p), 3 /* la finestra che possiede menu e dialoghi */));
        if (chi == null) return;
        var ora = DateTime.Now;
        conto.Aperto(chi, "", ora, false);
        if (ora - salvato > TimeSpan.FromMinutes(1)) Salva();
    }

    public static void Salva()
    {
        salvato = DateTime.Now;
        try { conto.Salva(); }
        catch (IOException e) { Debug.WriteLine(e); }
        catch (UnauthorizedAccessException e) { Debug.WriteLine(e); }
    }

    // «nome dell'app per Windows|programma». null = non è un'app: noi, la barra, il desktop.
    static string Chi(IntPtr h)
    {
        int processo;
        if (h == IntPtr.Zero || GetWindowThreadProcessId(h, out processo) == 0 || processo == io) return null;
        var exe = Sfondo.Programma(processo);
        if (exe == null) return null;
        exe = Path.GetFileNameWithoutExtension(exe).ToLowerInvariant();
        if (exe == "explorer")
        {
            var classe = new StringBuilder(64);
            GetClassName(h, classe, 64);
            return classe.ToString() == "CabinetWClass" ? "Microsoft.Windows.Explorer|explorer" : null;
        }
        return (DellaFinestra(h) ?? DelProcesso(processo) ?? "") + "|" + exe;
    }

    static string DellaFinestra(IntPtr h)
    {
        var id = typeof(IPropertyStore).GUID;
        IPropertyStore s;
        if (SHGetPropertyStoreForWindow(h, ref id, out s) != 0) return null;
        var k = new Chiave { gruppo = new Guid("9F4C2855-9F79-4B39-A8D0-E1D42DE1D5F3"), numero = 5 };       // PKEY_AppUserModel_ID
        Valore v;
        var nome = s.GetValue(ref k, out v) == 0 && v.tipo == 31 ? Marshal.PtrToStringUni(v.dato) : null;
        PropVariantClear(ref v);
        Marshal.ReleaseComObject(s);
        return nome;
    }

    static string DelProcesso(int processo)
    {
        var h = OpenProcess(0x1000, false, processo);
        if (h == IntPtr.Zero) return null;
        var n = 256;
        var b = new StringBuilder(n);
        var ok = GetApplicationUserModelId(h, ref n, b) == 0;
        CloseHandle(h);
        return ok ? b.ToString() : null;
    }

    // Dai clic (e dalle aperture da Start, che ne valgono dieci) alle app più usate, dalla prima in giù.
    public static List<string> PiuUsate(IList<string> app, Func<string, string> exe, IEnumerable<KeyValuePair<string, double>> clic, IEnumerable<KeyValuePair<string, double>> aperte, int quante)
    {
        var punti = app.ToDictionary(a => a, a => 0.0);
        var perNome = app.ToLookup(a => a.Substring(a.IndexOf('\\') + 1), StringComparer.OrdinalIgnoreCase);
        var perExe = app.ToLookup(exe);
        foreach (var c in clic)
        {
            var q = c.Key.Split('|');
            var chi = perNome[q[0]].FirstOrDefault() ?? perExe[q[q.Length - 1]].FirstOrDefault();
            if (chi != null) punti[chi] += c.Value;
        }
        foreach (var a in aperte) if (punti.ContainsKey(a.Key)) punti[a.Key] += 10 * a.Value;
        return punti.Where(x => x.Value > 0).OrderByDescending(x => x.Value).Take(quante).Select(x => x.Key).ToList();
    }
}
