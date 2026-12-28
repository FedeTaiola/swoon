// Domande a Everything via WM_COPYDATA (IPC "query2" del suo SDK): l'indice resta suo, noi non indicizziamo niente.
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
using System.Windows.Interop;

class Trovato
{
    public string Nome, Cartella;
    public bool ECartella;
    public DateTime Modificato;
    public string Percorso { get { return Path.Combine(Cartella, Nome); } }
}

// Una finestrella per tipo di domanda: Everything tiene una sola domanda aperta per finestra.
class Everything : IDisposable
{
    const int WM_COPYDATA = 0x4A, DOMANDA_W = 18, PER_DATA_DECRESCENTE = 14, NOME = 1, PERCORSO = 2, DATA = 0x40;

    [StructLayout(LayoutKind.Sequential)]
    struct CopyData { public IntPtr dwData; public int cbData; public IntPtr lpData; }

    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr FindWindow(string c, string t);
    [DllImport("user32.dll")] static extern IntPtr SendMessageTimeout(IntPtr h, int msg, IntPtr w, ref CopyData l, int flags, int ms, out IntPtr r);

    readonly HwndSource finestra;
    static readonly object fila = new object();
    volatile int numero;
    Action<List<Trovato>, int> risposta;

    public Everything()
    {
        finestra = new HwndSource(new HwndSourceParameters("TrovaRisposte") { ParentWindow = new IntPtr(-3), WindowStyle = 0 });
        finestra.AddHook(Ricevi);
    }

    public static bool Pronto { get { return FindWindow("EVERYTHING_TASKBAR_NOTIFICATION", null) != IntPtr.Zero; } }

    public static void Avvia()
    {
        if (Pronto) return;
        var exe = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles), @"Everything\Everything.exe");
        if (File.Exists(exe)) Process.Start(exe, "-startup");
    }

    // false = Everything non c'è: chi chiama lo dice all'utente.
    public bool Cerca(string testo, int quanti, Action<List<Trovato>, int> quando)
    {
        var everything = FindWindow("EVERYTHING_TASKBAR_NOTIFICATION", null);
        if (everything == IntPtr.Zero) return false;
        risposta = quando;
        var ms = new MemoryStream();
        var w = new BinaryWriter(ms);
        w.Write((int)finestra.Handle.ToInt64());
        w.Write(++numero);
        w.Write(0);                 // nessuna opzione di ricerca
        w.Write(0);                 // dal primo
        w.Write(quanti);
        w.Write(NOME | PERCORSO | DATA);
        w.Write(PER_DATA_DECRESCENTE);
        w.Write(Encoding.Unicode.GetBytes(testo + "\0"));
        var dati = ms.ToArray();
        // Everything lavora prima di rispondere al messaggio (anche 1 s): si aspetta su un altro filo, mai su quello della finestra.
        int mio = numero;
        IntPtr casa = finestra.Handle;
        ThreadPool.QueueUserWorkItem(x => { lock (fila) if (mio == numero) Manda(everything, casa, dati); });
        return true;
    }

    static void Manda(IntPtr everything, IntPtr casa, byte[] dati)
    {
        var h = GCHandle.Alloc(dati, GCHandleType.Pinned);
        try
        {
            var cd = new CopyData { dwData = new IntPtr(DOMANDA_W), cbData = dati.Length, lpData = h.AddrOfPinnedObject() };
            IntPtr r;
            SendMessageTimeout(everything, WM_COPYDATA, casa, ref cd, 2, 2000, out r);
        }
        finally { h.Free(); }
    }

    IntPtr Ricevi(IntPtr hwnd, int msg, IntPtr wParam, IntPtr lParam, ref bool fatto)
    {
        if (msg != WM_COPYDATA) return IntPtr.Zero;
        var cd = (CopyData)Marshal.PtrToStructure(lParam, typeof(CopyData));
        if ((int)cd.dwData.ToInt64() != numero || cd.cbData < 20) return IntPtr.Zero;   // risposta a una lettera vecchia
        var dati = new byte[cd.cbData];
        Marshal.Copy(cd.lpData, dati, 0, cd.cbData);
        fatto = true;
        int totale;
        var lista = Leggi(dati, out totale);
        var quando = risposta;
        finestra.Dispatcher.BeginInvoke(new Action(() => quando(lista, totale)));   // libera subito Everything
        return new IntPtr(1);
    }

    static List<Trovato> Leggi(byte[] d, out int totale)
    {
        totale = BitConverter.ToInt32(d, 0);
        var n = BitConverter.ToInt32(d, 4);
        var lista = new List<Trovato>(n);
        for (var i = 0; i < n; i++)
        {
            var flag = BitConverter.ToInt32(d, 20 + i * 8);
            var o = BitConverter.ToInt32(d, 24 + i * 8);
            var t = new Trovato { ECartella = (flag & 1) != 0 };
            t.Nome = Testo(d, ref o);
            t.Cartella = Testo(d, ref o);
            if (t.Cartella.EndsWith(":")) t.Cartella += "\\";
            var data = BitConverter.ToInt64(d, o);
            if (data > 0 && data < DateTime.MaxValue.ToFileTime()) t.Modificato = DateTime.FromFileTime(data);
            lista.Add(t);
        }
        return lista;
    }

    static string Testo(byte[] d, ref int o)
    {
        var lungo = BitConverter.ToInt32(d, o);
        var s = Encoding.Unicode.GetString(d, o + 4, lungo * 2);
        o += 4 + (lungo + 1) * 2;
        return s;
    }

    public void Dispose() { finestra.Dispose(); }
}
