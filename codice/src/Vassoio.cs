// Il menu che ogni app aveva sulla sua icona accanto all'orologio. Il menu lo disegna l'app: Windows le manda solo «qui hanno premuto il destro».
// A chi mandarlo Windows non lo dice, ma l'app sì, ogni volta che rimette l'icona. Quando serve si chiede solo a lei di rimetterla
// (TaskbarCreated, come dopo un riavvio di explorer): per un attimo una nostra finestra nascosta sta davanti alla barra, legge e passa tutto alla barra vera.
using System;
using System.Collections.Generic;
using System.Linq;
using System.Runtime.InteropServices;
using System.Threading;

class IconaBarra
{
    public IntPtr Finestra;
    public uint Id, Messaggio, Versione;
}

static class Vassoio
{
    delegate IntPtr Procedura(IntPtr h, uint msg, IntPtr w, IntPtr l);
    delegate bool Una(IntPtr h, IntPtr l);
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)]
    struct Classe { public int style; public Procedura proc; public int extra, extraWnd; public IntPtr modulo, icona, cursore, sfondo; public string menu, nome; }
    [StructLayout(LayoutKind.Sequential)] struct Copia { public IntPtr tipo; public int lungo; public IntPtr dati; }
    [StructLayout(LayoutKind.Sequential)] struct Punto { public int x, y; }
    [StructLayout(LayoutKind.Sequential)] struct Msg { public IntPtr h; public uint msg; public IntPtr w, l; public uint quando; public Punto dove; public uint altro; }

    [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)] static extern ushort RegisterClass(ref Classe c);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern bool UnregisterClass(string nome, IntPtr modulo);
    [DllImport("user32.dll", CharSet = CharSet.Unicode, SetLastError = true)] static extern IntPtr CreateWindowEx(int ex, string classe, string titolo, int stile, int x, int y, int cx, int cy, IntPtr padre, IntPtr menu, IntPtr modulo, IntPtr p);
    [DllImport("user32.dll")] static extern bool DestroyWindow(IntPtr h);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr DefWindowProc(IntPtr h, uint msg, IntPtr w, IntPtr l);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr FindWindow(string classe, string titolo);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern uint RegisterWindowMessage(string nome);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr SendMessageTimeout(IntPtr h, uint msg, IntPtr w, IntPtr l, int come, int ms, out IntPtr esito);
    [DllImport("user32.dll")] static extern bool PostMessage(IntPtr h, uint msg, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] static extern bool SetWindowPos(IntPtr h, IntPtr dopo, int x, int y, int cx, int cy, int come);
    [DllImport("user32.dll")] static extern bool EnumWindows(Una f, IntPtr l);
    [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr h, out int processo);
    [DllImport("user32.dll")] static extern bool PeekMessage(out Msg m, IntPtr h, uint da, uint a, int togli);
    [DllImport("user32.dll")] static extern IntPtr DispatchMessage(ref Msg m);
    [DllImport("user32.dll")] static extern bool IsWindow(IntPtr h);
    [DllImport("user32.dll")] static extern bool GetCursorPos(out Punto p);
    [DllImport("user32.dll")] static extern bool AllowSetForegroundWindow(int processo);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] static extern IntPtr GetModuleHandle(string n);

    const string Barra = "Shell_TrayWnd";
    static readonly Dictionary<string, IconaBarra> note = new Dictionary<string, IconaBarra>(StringComparer.OrdinalIgnoreCase);     // per programma

    // Il pacchetto che shell32 manda alla barra: firma, cosa fare, poi NOTIFYICONDATA a 32 bit. null = non dice a chi rispondere.
    // «prima» è quello che si sapeva già della stessa icona: la versione arriva in un pacchetto a parte.
    public static IconaBarra Leggi(byte[] p, IconaBarra prima)
    {
        if (p.Length < 28 || BitConverter.ToUInt32(p, 0) != 0x34753423) return prima;
        var cosa = BitConverter.ToUInt32(p, 4);
        var h = new IntPtr(BitConverter.ToInt32(p, 12));
        var id = BitConverter.ToUInt32(p, 16);
        if (cosa <= 1 /* NIM_ADD, NIM_MODIFY */ && (BitConverter.ToUInt32(p, 20) & 1 /* NIF_MESSAGE */) != 0)
            return new IconaBarra { Finestra = h, Id = id, Messaggio = BitConverter.ToUInt32(p, 24), Versione = prima != null && prima.Finestra == h && prima.Id == id ? prima.Versione : 0 };
        if (cosa == 4 /* NIM_SETVERSION */ && p.Length >= 812 && prima != null && prima.Finestra == h && prima.Id == id) prima.Versione = BitConverter.ToUInt32(p, 808);
        return prima;
    }

    // Quello che Windows manda a un'icona quando si preme il destro. Dalla versione 4 il punto sta in w e il numero dell'icona in l.
    public static List<KeyValuePair<IntPtr, IntPtr>> Destro(IconaBarra i, int x, int y)
    {
        var gesti = new List<int> { 0x204 /* WM_RBUTTONDOWN */, 0x205 /* WM_RBUTTONUP */ };
        if (i.Versione >= 3) gesti.Add(0x7B /* WM_CONTEXTMENU */);
        return gesti.Select(g => i.Versione >= 4
            ? new KeyValuePair<IntPtr, IntPtr>(new IntPtr((y << 16) | (x & 0xFFFF)), new IntPtr((int)(i.Id << 16) | g))
            : new KeyValuePair<IntPtr, IntPtr>(new IntPtr(i.Id), new IntPtr(g))).ToList();
    }

    // L'icona di questo programma, o null se non ne ha una che risponde (o è di amministratore). La prima volta ci mette fino a mezzo secondo: mai dal filo della finestra.
    public static IconaBarra Trova(InSfondo a)
    {
        lock (note)
        {
            IconaBarra i;
            if (note.TryGetValue(a.Exe, out i) && IsWindow(i.Finestra)) return i;
            IconaBarra trovata = null;
            var filo = new Thread(() => { try { trovata = Ascolta(a.Processi); } catch (Exception e) { System.Diagnostics.Debug.WriteLine(e); } }) { IsBackground = true };
            filo.Start();
            filo.Join();
            if (trovata != null) note[a.Exe] = trovata;
            return trovata;
        }
    }

    static IconaBarra Ascolta(List<int> processi)
    {
        var vera = FindWindow(Barra, null);
        if (vera == IntPtr.Zero) return null;
        IconaBarra trovata = null;
        Procedura proc = (h, msg, w, l) =>
        {
            if (msg != 0x4A /* WM_COPYDATA */) return DefWindowProc(h, msg, w, l);
            var c = (Copia)Marshal.PtrToStructure(l, typeof(Copia));
            if (c.tipo.ToInt64() == 1 && c.lungo > 0 && c.lungo < 4096)
            {
                var p = new byte[c.lungo];
                Marshal.Copy(c.dati, p, 0, p.Length);
                int di;
                if (p.Length >= 16 && GetWindowThreadProcessId(new IntPtr(BitConverter.ToInt32(p, 12)), out di) != 0 && processi.Contains(di)) trovata = Leggi(p, trovata);
            }
            IntPtr esito;           // la barra vera riceve sempre tutto, anche dagli altri programmi
            SendMessageTimeout(vera, msg, w, l, 2 /* salta se bloccata */, 1000, out esito);
            return esito;
        };
        var modulo = GetModuleHandle(null);
        var classe = new Classe { proc = proc, modulo = modulo, nome = Barra };
        if (RegisterClass(ref classe) == 0) return null;
        var nostra = CreateWindowEx(0x08000088 /* sempre davanti, fuori dalla barra, mai attiva */, Barra, "", unchecked((int)0x80000000), 0, 0, 0, 0, IntPtr.Zero, IntPtr.Zero, modulo, IntPtr.Zero);
        try
        {
            if (nostra == IntPtr.Zero) return null;
            SetWindowPos(nostra, new IntPtr(-1), 0, 0, 0, 0, 0x13 /* non spostare, non ridimensionare, non attivare */);
            var rinasce = RegisterWindowMessage("TaskbarCreated");
            EnumWindows((h, l) => { int di; GetWindowThreadProcessId(h, out di); if (processi.Contains(di)) PostMessage(h, rinasce, IntPtr.Zero, IntPtr.Zero); return true; }, IntPtr.Zero);
            int inizio = Environment.TickCount, visto = 0;
            // Trovata, si aspetta ancora un attimo: la versione arriva subito dopo.
            while (Environment.TickCount - inizio < 500 && (visto == 0 || Environment.TickCount - visto < 80))
            {
                Msg m;
                while (PeekMessage(out m, IntPtr.Zero, 0, 0, 1)) DispatchMessage(ref m);
                if (trovata != null && visto == 0) visto = Environment.TickCount | 1;
                Thread.Sleep(5);
            }
            return trovata;
        }
        finally
        {
            if (nostra != IntPtr.Zero) DestroyWindow(nostra);
            UnregisterClass(Barra, modulo);
            GC.KeepAlive(proc);
        }
    }

    // Va chiamato finché siamo noi in primo piano: solo così Windows ci lascia passarlo all'app, e il suo menu si chiude cliccando fuori.
    public static void Cedi(IconaBarra i) { int di; GetWindowThreadProcessId(i.Finestra, out di); AllowSetForegroundWindow(di); }

    public static void ApriMenu(IconaBarra i)
    {
        Punto p;
        GetCursorPos(out p);
        foreach (var m in Destro(i, p.x, p.y)) PostMessage(i.Finestra, i.Messaggio, m.Key, m.Value);
    }
}
