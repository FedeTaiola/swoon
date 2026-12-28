// Volume, Wi-Fi, luminosità, batteria e processore: tutto chiesto a Windows, senza permessi di amministratore.
// Tutto qui può metterci del tempo (servizi, driver): chiamare da un filo che non sia quello della finestra.
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Linq;
using System.Management;
using System.Runtime.InteropServices;
using System.Text;

class Uscita { public string Id, Nome; public bool Attiva; }
class SuonoApp { public string Nome; public float Volume; public int Processo; }

static class Suono
{
    [ComImport, Guid("BCDE0395-E52F-467C-8E3D-C4579291692E")] class Elenco { }
    [ComImport, Guid("A95664D2-9614-4F35-A746-DE8DB63617E6"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IElenco
    {
        [PreserveSig] int EnumAudioEndpoints(int verso, int stati, out ICollezione c);
        [PreserveSig] int GetDefaultAudioEndpoint(int verso, int ruolo, out IDispositivo d);
        [PreserveSig] int GetDevice([MarshalAs(UnmanagedType.LPWStr)] string id, out IDispositivo d);
    }
    [ComImport, Guid("0BD7A1BE-7A1A-44DB-8397-CC5392387B5E"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface ICollezione { [PreserveSig] int GetCount(out int n); [PreserveSig] int Item(int i, out IDispositivo d); }
    [ComImport, Guid("D666063F-1587-4E43-81F1-B948E807363F"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IDispositivo
    {
        [PreserveSig] int Activate(ref Guid id, int contesto, IntPtr p, [MarshalAs(UnmanagedType.IUnknown)] out object o);
        [PreserveSig] int OpenPropertyStore(int modo, out IProprieta p);
        [PreserveSig] int GetId([MarshalAs(UnmanagedType.LPWStr)] out string id);
    }
    [ComImport, Guid("886D8EEB-8CF2-4446-8D02-CDBA1DBDCF99"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IProprieta { [PreserveSig] int GetCount(out int n); [PreserveSig] int GetAt(int i, out Chiave k); [PreserveSig] int GetValue(ref Chiave k, out Valore v); }
    [StructLayout(LayoutKind.Sequential)] struct Chiave { public Guid Gruppo; public int Numero; }
    [StructLayout(LayoutKind.Explicit, Size = 24)] struct Valore { [FieldOffset(0)] public short Tipo; [FieldOffset(8)] public IntPtr P; }
    [ComImport, Guid("5CDF2C82-841E-4546-9722-0CF74078229A"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IVolume
    {
        [PreserveSig] int A1(IntPtr x); [PreserveSig] int A2(IntPtr x); [PreserveSig] int A3(out int n); [PreserveSig] int A4(float v, ref Guid g);
        [PreserveSig] int SetMasterVolumeLevelScalar(float v, ref Guid g);
        [PreserveSig] int A6(out float v);
        [PreserveSig] int GetMasterVolumeLevelScalar(out float v);
        [PreserveSig] int A8(int c, float v, ref Guid g); [PreserveSig] int A9(int c, float v, ref Guid g); [PreserveSig] int A10(int c, out float v); [PreserveSig] int A11(int c, out float v);
        [PreserveSig] int SetMute([MarshalAs(UnmanagedType.Bool)] bool m, ref Guid g);
        [PreserveSig] int GetMute([MarshalAs(UnmanagedType.Bool)] out bool m);
    }
    [ComImport, Guid("77AA99A0-1BD6-484F-8BC7-2C654C9A9B6F"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface ISessioni { [PreserveSig] int B1(IntPtr a, int b, out IntPtr c); [PreserveSig] int B2(IntPtr a, int b, out IntPtr c); [PreserveSig] int GetSessionEnumerator(out IGiroSessioni g); }
    [ComImport, Guid("E2F5BB11-0570-40CA-ACDD-3AA01277DEE8"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IGiroSessioni { [PreserveSig] int GetCount(out int n); [PreserveSig] int GetSession(int i, [MarshalAs(UnmanagedType.IUnknown)] out object s); }
    [ComImport, Guid("BFB7FF88-7239-4FC9-8FA2-07C950BE9C6D"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface ISessione
    {
        [PreserveSig] int GetState(out int s);
        [PreserveSig] int C2(out IntPtr p); [PreserveSig] int C3(IntPtr p, ref Guid g); [PreserveSig] int C4(out IntPtr p); [PreserveSig] int C5(IntPtr p, ref Guid g);
        [PreserveSig] int C6(out Guid g); [PreserveSig] int C7(ref Guid g, ref Guid h); [PreserveSig] int C8(IntPtr p); [PreserveSig] int C9(IntPtr p);
        [PreserveSig] int C10(out IntPtr p); [PreserveSig] int C11(out IntPtr p);
        [PreserveSig] int GetProcessId(out int id);
        [PreserveSig] int IsSystemSoundsSession();
    }
    [ComImport, Guid("87CE5498-68D6-44E5-9215-6DA47EF883D8"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IVolumeApp { [PreserveSig] int SetMasterVolume(float v, ref Guid g); [PreserveSig] int GetMasterVolume(out float v); }
    [ComImport, Guid("C02216F6-8C67-4B5B-9D00-D008E73E0064"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IMisura { [PreserveSig] int GetPeakValue(out float v); }
    // Non documentata da Microsoft (la usano EarTrumpet e altri): se un giorno cambia, si aprono le Impostazioni.
    [ComImport, Guid("870AF99C-171D-4F9E-AF0D-E63DF40C2BC9")] class Politica { }
    [ComImport, Guid("F8679F50-850A-41CF-9C72-430F290290C8"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IPolitica
    {
        [PreserveSig] int D1(); [PreserveSig] int D2(); [PreserveSig] int D3(); [PreserveSig] int D4(); [PreserveSig] int D5(); [PreserveSig] int D6(); [PreserveSig] int D7(); [PreserveSig] int D8(); [PreserveSig] int D9(); [PreserveSig] int D10();
        [PreserveSig] int SetDefaultEndpoint([MarshalAs(UnmanagedType.LPWStr)] string id, int ruolo);
    }
    [DllImport("ole32.dll")] static extern int PropVariantClear(ref Valore v);
    [ComImport, Guid("2A07407E-6497-4A18-9787-32F79BD0D98F"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface ITopologia { [PreserveSig] int GetConnectorCount(out int n); [PreserveSig] int GetConnector(int i, out IConnettore c); [PreserveSig] int E1(); [PreserveSig] int E2(); [PreserveSig] int E3(); [PreserveSig] int GetDeviceId([MarshalAs(UnmanagedType.LPWStr)] out string id); }
    [ComImport, Guid("9C2C4058-23F5-41DE-877A-DF3AF236A09E"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IConnettore { [PreserveSig] int F1(); [PreserveSig] int F2(); [PreserveSig] int F3(); [PreserveSig] int F4(); [PreserveSig] int F5(); [PreserveSig] int GetConnectedTo(out IConnettore c); [PreserveSig] int F7(); [PreserveSig] int GetDeviceIdConnectedTo([MarshalAs(UnmanagedType.LPWStr)] out string id); }
    [ComImport, Guid("28F54685-06FD-11D2-B27A-00A0C9223196"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IComando { [PreserveSig] int KsProperty(ref Proprieta p, int lunga, IntPtr dati, int quanti, out int scritti); }
    [StructLayout(LayoutKind.Sequential)] struct Proprieta { public Guid Gruppo; public int Numero, Opzioni; }

    // Chiede al driver audio Bluetooth di collegare (o staccare) cuffie e casse già abbinate: è l'unica strada, Windows non ne offre altre.
    public static bool Collega(string nome, bool si)
    {
        var elenco = (IElenco)new Elenco();
        ICollezione c;
        int n;
        var fatto = false;
        if (elenco.EnumAudioEndpoints(2 /* uscite e microfoni */, 1 | 8 /* attive e staccate */, out c) != 0) return false;
        c.GetCount(out n);
        for (var i = 0; i < n; i++)
        {
            IDispositivo d, scheda;
            IConnettore presa;
            string id;
            int scritti;
            if (c.Item(i, out d) != 0 || NomeDi(d).IndexOf(nome, StringComparison.OrdinalIgnoreCase) < 0) continue;
            var t = Attiva<ITopologia>(d);
            if (t == null || t.GetConnector(0, out presa) != 0 || presa.GetDeviceIdConnectedTo(out id) != 0 || elenco.GetDevice(id, out scheda) != 0) continue;
            var comando = Attiva<IComando>(scheda);
            var p = new Proprieta { Gruppo = new Guid("7FA06C40-B8F6-4C7E-8556-E8C33A12E54D") /* KSPROPSETID_BtAudio */, Numero = si ? 0 : 1, Opzioni = 1 /* GET */ };
            if (comando != null && comando.KsProperty(ref p, Marshal.SizeOf(p), IntPtr.Zero, 0, out scritti) == 0) fatto = true;
        }
        return fatto;
    }

    static string NomeDi(IDispositivo d)
    {
        IProprieta p;
        Valore v;
        if (d.OpenPropertyStore(0, out p) != 0) return "";
        var k = new Chiave { Gruppo = new Guid("a45c254e-df1c-4efd-8020-67d146a850e0"), Numero = 14 };   // nome per le persone
        if (p.GetValue(ref k, out v) != 0) return "";
        var nome = v.Tipo == 31 ? Marshal.PtrToStringUni(v.P) : "";
        PropVariantClear(ref v);
        return nome;
    }

    static Guid nessuno = Guid.Empty;

    static T Attiva<T>(IDispositivo d) where T : class
    {
        var id = typeof(T).GUID;
        object o;
        return d.Activate(ref id, 23, IntPtr.Zero, out o) == 0 ? (T)o : null;
    }

    static IDispositivo Predefinito()
    {
        IDispositivo d;
        return ((IElenco)new Elenco()).GetDefaultAudioEndpoint(0, 1, out d) == 0 ? d : null;
    }

    // -1 = nessuna uscita audio
    public static float Volume(out bool muto)
    {
        muto = false;
        var d = Predefinito();
        var v = d == null ? null : Attiva<IVolume>(d);
        float quanto = -1;
        if (v != null) { v.GetMasterVolumeLevelScalar(out quanto); v.GetMute(out muto); }
        return quanto;
    }

    // Quanto forte suona adesso l'uscita in uso, da 0 a 1. L'uscita si richiede ogni volta che si apre il pannello.
    static IMisura misura;
    public static void Ascolta() { var d = Predefinito(); misura = d == null ? null : Attiva<IMisura>(d); }
    public static float Forza() { float v = 0; return misura != null && misura.GetPeakValue(out v) == 0 ? v : 0; }

    public static void Metti(float quanto)
    {
        var d = Predefinito();
        var v = d == null ? null : Attiva<IVolume>(d);
        if (v == null) return;
        v.SetMasterVolumeLevelScalar(Math.Max(0, Math.Min(1, quanto)), ref nessuno);
        v.SetMute(quanto <= 0, ref nessuno);
    }

    public static void Muto(bool si)
    {
        var d = Predefinito();
        var v = d == null ? null : Attiva<IVolume>(d);
        if (v != null) v.SetMute(si, ref nessuno);
    }

    public static List<Uscita> Uscite()
    {
        var lista = new List<Uscita>();
        var io = Predefinito();
        string mio = null;
        if (io != null) io.GetId(out mio);
        ICollezione c;
        if (((IElenco)new Elenco()).EnumAudioEndpoints(0, 1 /* attive */, out c) != 0) return lista;
        int n;
        c.GetCount(out n);
        for (var i = 0; i < n; i++)
        {
            IDispositivo d;
            string id;
            if (c.Item(i, out d) != 0 || d.GetId(out id) != 0) continue;
            var nome = NomeDi(d);
            lista.Add(new Uscita { Id = id, Nome = nome.Length > 0 ? nome : "Uscita", Attiva = id == mio });
        }
        return lista;
    }

    public static bool Scegli(string id)
    {
        try
        {
            var p = (IPolitica)new Politica();
            return new[] { 0, 1, 2 }.All(r => p.SetDefaultEndpoint(id, r) == 0);
        }
        catch (InvalidCastException) { return false; }
        catch (COMException) { return false; }
    }

    static void Sessioni(Action<ISessione, IVolumeApp> fai)
    {
        var d = Predefinito();
        var s = d == null ? null : Attiva<ISessioni>(d);
        IGiroSessioni g;
        int n;
        if (s == null || s.GetSessionEnumerator(out g) != 0 || g.GetCount(out n) != 0) return;
        for (var i = 0; i < n; i++)
        {
            object o;
            if (g.GetSession(i, out o) == 0) fai((ISessione)o, (IVolumeApp)o);
        }
    }

    // Solo le app che stanno suonando adesso, una voce per programma.
    public static List<SuonoApp> App()
    {
        var lista = new List<SuonoApp>();
        Sessioni((s, v) =>
        {
            int stato, id;
            float quanto;
            if (s.GetState(out stato) != 0 || stato != 1 || s.IsSystemSoundsSession() == 0 || s.GetProcessId(out id) != 0) return;
            v.GetMasterVolume(out quanto);
            try
            {
                using (var p = Process.GetProcessById(id))
                    if (lista.All(x => !string.Equals(x.Nome, p.ProcessName, StringComparison.OrdinalIgnoreCase)))
                        lista.Add(new SuonoApp { Nome = p.ProcessName, Volume = quanto, Processo = id });
            }
            catch (ArgumentException) { }       // chiuso nel frattempo
        });
        return lista;
    }

    public static void MettiApp(int processo, float quanto)
    {
        Sessioni((s, v) => { int id; if (s.GetProcessId(out id) == 0 && id == processo) v.SetMasterVolume(quanto, ref nessuno); });
    }
}

class Rete { public string Nome, Profilo; public int Segnale; public bool Connessa, Protetta; }

static class WiFi
{
    [DllImport("wlanapi.dll")] static extern int WlanOpenHandle(int v, IntPtr r, out int n, out IntPtr h);
    [DllImport("wlanapi.dll")] static extern int WlanCloseHandle(IntPtr h, IntPtr r);
    [DllImport("wlanapi.dll")] static extern int WlanEnumInterfaces(IntPtr h, IntPtr r, out IntPtr l);
    [DllImport("wlanapi.dll")] static extern int WlanGetAvailableNetworkList(IntPtr h, ref Guid i, int f, IntPtr r, out IntPtr l);
    [DllImport("wlanapi.dll")] static extern int WlanScan(IntPtr h, ref Guid i, IntPtr s, IntPtr e, IntPtr r);
    [DllImport("wlanapi.dll")] static extern int WlanConnect(IntPtr h, ref Guid i, ref Richiesta p, IntPtr r);
    [DllImport("wlanapi.dll")] static extern int WlanDisconnect(IntPtr h, ref Guid i, IntPtr r);
    [DllImport("wlanapi.dll")] static extern void WlanFreeMemory(IntPtr p);
    [DllImport("wlanapi.dll", CharSet = CharSet.Unicode)] static extern int WlanSetProfile(IntPtr h, ref Guid i, int f, string xml, string sicurezza, bool sopra, IntPtr r, out int perche);
    [DllImport("wlanapi.dll", CharSet = CharSet.Unicode)] static extern int WlanDeleteProfile(IntPtr h, ref Guid i, string nome, IntPtr r);
    [StructLayout(LayoutKind.Sequential)]
    struct Richiesta { public int Modo; [MarshalAs(UnmanagedType.LPWStr)] public string Profilo; public IntPtr Ssid, Bssid; public int Tipo, Opzioni; }

    // Con la prima scheda Wi-Fi; false = non c'è o il servizio è spento.
    static bool Con(Func<IntPtr, Guid, bool> fai)
    {
        int n;
        IntPtr h, l;
        if (WlanOpenHandle(2, IntPtr.Zero, out n, out h) != 0) return false;
        try
        {
            if (WlanEnumInterfaces(h, IntPtr.Zero, out l) != 0) return false;
            try { return Marshal.ReadInt32(l) > 0 && fai(h, (Guid)Marshal.PtrToStructure(IntPtr.Add(l, 8), typeof(Guid))); }
            finally { WlanFreeMemory(l); }
        }
        finally { WlanCloseHandle(h, IntPtr.Zero); }
    }

    // null = Windows non lascia vedere le reti (serve il permesso Posizione) o niente scheda
    public static List<Rete> Reti()
    {
        List<Rete> reti = null;
        Con((h, i) =>
        {
            IntPtr l;
            if (WlanGetAvailableNetworkList(h, ref i, 0, IntPtr.Zero, out l) != 0) return false;
            reti = new List<Rete>();
            for (int k = 0, n = Marshal.ReadInt32(l); k < n; k++)
            {
                var r = IntPtr.Add(l, 8 + k * 628);     // WLAN_AVAILABLE_NETWORK
                var ssid = new byte[Math.Min(32, Marshal.ReadInt32(r, 512))];
                Marshal.Copy(IntPtr.Add(r, 516), ssid, 0, ssid.Length);
                if (ssid.Length == 0) continue;
                var stato = Marshal.ReadInt32(r, 620);
                reti.Add(new Rete { Nome = Encoding.UTF8.GetString(ssid), Profilo = Marshal.PtrToStringUni(r), Segnale = Marshal.ReadInt32(r, 604), Protetta = Marshal.ReadInt32(r, 608) != 0, Connessa = (stato & 1) != 0 });
            }
            WlanFreeMemory(l);
            return true;
        });
        return reti == null ? null : reti.GroupBy(r => r.Nome)
            .Select(g => g.OrderByDescending(r => r.Connessa).ThenByDescending(r => r.Profilo.Length > 0).ThenByDescending(r => r.Segnale).First())
            .OrderByDescending(r => r.Connessa).ThenByDescending(r => r.Profilo.Length > 0).ThenByDescending(r => r.Segnale).ToList();
    }

    // Rete mai usata: salva il profilo in Windows (la password resta solo lì) e si connette. password null = rete aperta.
    public static bool Nuova(string nome, string password)
    {
        var n = System.Security.SecurityElement.Escape(nome);
        var xml = "<?xml version=\"1.0\"?><WLANProfile xmlns=\"http://www.microsoft.com/networking/WLAN/profile/v1\"><name>" + n + "</name><SSIDConfig><SSID><name>" + n
            + "</name></SSID></SSIDConfig><connectionType>ESS</connectionType><connectionMode>auto</connectionMode><MSM><security><authEncryption><authentication>" + (password == null ? "open" : "WPA2PSK")
            + "</authentication><encryption>" + (password == null ? "none" : "AES") + "</encryption><useOneX>false</useOneX></authEncryption>"
            + (password == null ? "" : "<sharedKey><keyType>passPhrase</keyType><protected>false</protected><keyMaterial>" + System.Security.SecurityElement.Escape(password) + "</keyMaterial></sharedKey>")
            + "</security></MSM></WLANProfile>";
        return Con((h, i) => { int perche; return WlanSetProfile(h, ref i, 0, xml, null, true, IntPtr.Zero, out perche) == 0; }) && Connetti(nome);
    }

    public static void Dimentica(string nome) { Con((h, i) => WlanDeleteProfile(h, ref i, nome, IntPtr.Zero) == 0); }

    public static void Cerca() { Con((h, i) => WlanScan(h, ref i, IntPtr.Zero, IntPtr.Zero, IntPtr.Zero) == 0); }
    public static bool Connetti(string profilo) { return Con((h, i) => { var p = new Richiesta { Profilo = profilo, Tipo = 1 }; return WlanConnect(h, ref i, ref p, IntPtr.Zero) == 0; }); }
}

static class Schermo
{
    // -1 = schermo senza regolazione (per esempio uno esterno)
    public static int Luce()
    {
        try
        {
            using (var c = new ManagementObjectSearcher(@"root\wmi", "SELECT CurrentBrightness FROM WmiMonitorBrightness"))
                foreach (ManagementObject m in c.Get()) return (byte)m["CurrentBrightness"];
        }
        catch (ManagementException) { }
        return -1;
    }

    public static void Metti(int quanto)
    {
        try
        {
            using (var c = new ManagementObjectSearcher(@"root\wmi", "SELECT * FROM WmiMonitorBrightnessMethods"))
                foreach (ManagementObject m in c.Get()) m.InvokeMethod("WmiSetBrightness", new object[] { 0u, (byte)quanto });
        }
        catch (ManagementException) { }
    }
}

static class Energia
{
    [StructLayout(LayoutKind.Sequential)] struct Stato { public byte Corrente, Batteria, Percento, Risparmio; public int Restano, Pieno; }
    [DllImport("kernel32.dll")] static extern bool GetSystemPowerStatus(out Stato s);
    [DllImport("powrprof.dll")] static extern int PowerGetUserConfiguredACPowerMode(out Guid g);
    [DllImport("powrprof.dll")] static extern int PowerGetUserConfiguredDCPowerMode(out Guid g);
    [DllImport("powrprof.dll")] static extern int PowerSetUserConfiguredACPowerMode(ref Guid g);
    [DllImport("powrprof.dll")] static extern int PowerSetUserConfiguredDCPowerMode(ref Guid g);

    static readonly Guid[] modi = { new Guid("961cc777-2547-4f9d-8174-7d86181b8a7a"), Guid.Empty, new Guid("ded574b5-45a0-4f42-8737-46345c09c238") };

    public static int Percento; public static bool Collegato, Carica;

    public static string Frase()
    {
        Stato s;
        if (!GetSystemPowerStatus(out s) || s.Percento > 100) { Percento = -1; return "Nessuna batteria"; }
        Percento = s.Percento;
        Collegato = s.Corrente == 1;
        Carica = (s.Batteria & 8) != 0;
        return Racconta(s.Percento, Collegato, Carica, s.Restano);
    }

    public static string Breve(int percento, bool collegato, bool carica)
    {
        return !collegato ? "Non in carica" : percento >= 99 ? "Carica e collegata" : carica ? "In carica" : "Collegata, ferma";
    }

    // Sotto la batteria: solo quando c'è qualcosa da sapere.
    public static string Scritta(int percento, bool collegato, bool carica, bool risparmio)
    {
        if (collegato) return percento >= 99 ? "Carica completa" : !carica ? "Collegato, non carica" : risparmio ? "In carica, in risparmio" : "In carica";
        return risparmio ? "In risparmio energetico" : percento <= 20 ? "Conviene collegarlo" : "";
    }

    public static string Racconta(int percento, bool collegato, bool carica, int secondi)
    {
        if (collegato) return percento >= 99 ? "Carica" : carica ? "In carica" : "Collegato, non sta caricando";
        if (secondi <= 0) return percento <= 20 ? "Conviene collegarlo" : "A batteria";
        var m = secondi / 60;
        return "Ti bastano per " + (m >= 60 ? m / 60 + " h " : "") + m % 60 + " min";
    }

    // 0 risparmio, 1 bilanciata, 2 prestazioni; -1 non si sa
    public static int Modo()
    {
        Guid g;
        return (Collegato ? PowerGetUserConfiguredACPowerMode(out g) : PowerGetUserConfiguredDCPowerMode(out g)) == 0 ? Array.IndexOf(modi, g) : -1;
    }

    public static void Metti(int modo)
    {
        var g = modi[modo];
        if (Collegato) PowerSetUserConfiguredACPowerMode(ref g); else PowerSetUserConfiguredDCPowerMode(ref g);
    }

    // --- risparmio energetico (la fogliolina di Windows)
    delegate int Avviso(IntPtr contesto, int tipo, IntPtr dati);
    [StructLayout(LayoutKind.Sequential)] struct Iscrizione { public Avviso Chi; public IntPtr Contesto; }
    [DllImport("powrprof.dll")] static extern int PowerSettingRegisterNotification(ref Guid cosa, int come, ref Iscrizione chi, out IntPtr maniglia);
    [DllImport("powrprof.dll")] static extern int PowerGetActiveScheme(IntPtr radice, out IntPtr piano);
    [DllImport("powrprof.dll")] static extern int PowerSetActiveScheme(IntPtr radice, IntPtr piano);
    [DllImport("powrprof.dll")] static extern int PowerReadDCValueIndex(IntPtr radice, IntPtr piano, ref Guid gruppo, ref Guid voce, out uint valore);
    [DllImport("powrprof.dll")] static extern int PowerWriteDCValueIndex(IntPtr radice, IntPtr piano, ref Guid gruppo, ref Guid voce, uint valore);
    [DllImport("kernel32.dll")] static extern IntPtr LocalFree(IntPtr p);

    static Guid statoRisparmio = new Guid("550e8400-e29b-41d4-a716-446655440000"), gruppoRisparmio = new Guid("de830923-a562-41af-a086-e3a2c6bad2da"), soglia = new Guid("e69653ca-cf7f-4f05-aa73-cb833fa90ad4");
    static volatile int detto = -1;             // lo dice Windows quando cambia; GetSystemPowerStatus su Windows nuovi resta a 0 anche se è acceso
    static readonly Avviso ascolta = (c, tipo, dati) => { detto = Marshal.ReadInt32(dati, 20); return 0; };
    static readonly int iscritto = Ascolta();

    static int Ascolta()
    {
        var chi = new Iscrizione { Chi = ascolta };
        IntPtr maniglia;
        return PowerSettingRegisterNotification(ref statoRisparmio, 2, ref chi, out maniglia);
    }

    public static bool Risparmio()
    {
        Stato s;
        return detto > 0 || detto < 0 && GetSystemPowerStatus(out s) && s.Risparmio == 1;
    }

    // Windows non ha un comando per accenderlo: si porta la soglia di batteria a 100 (o a 0), lui obbedisce, e si rimette quella scelta dalla persona.
    public static bool MettiRisparmio(bool si)
    {
        IntPtr piano;
        if (PowerGetActiveScheme(IntPtr.Zero, out piano) != 0) return false;
        try
        {
            uint era;
            if (PowerReadDCValueIndex(IntPtr.Zero, piano, ref gruppoRisparmio, ref soglia, out era) != 0) return false;
            try
            {
                PowerWriteDCValueIndex(IntPtr.Zero, piano, ref gruppoRisparmio, ref soglia, si ? 100u : 0u);
                PowerSetActiveScheme(IntPtr.Zero, piano);
                for (var i = 0; i < 40 && Risparmio() != si; i++) System.Threading.Thread.Sleep(50);
            }
            finally { PowerWriteDCValueIndex(IntPtr.Zero, piano, ref gruppoRisparmio, ref soglia, era); }
            if (Risparmio() == si) return true;
            PowerSetActiveScheme(IntPtr.Zero, piano);           // non ha obbedito: tutto come prima
            return false;
        }
        finally { LocalFree(piano); }
    }
}

static class Carico
{
    [DllImport("kernel32.dll")] static extern bool GetSystemTimes(out long fermo, out long nucleo, out long utente);
    [StructLayout(LayoutKind.Sequential)] struct Memoria { public int Lungo, Percento; public long Tutta, Libera, a, b, c, d, e; }
    [DllImport("kernel32.dll")] static extern bool GlobalMemoryStatusEx(ref Memoria m);
    static long primaFermo, primaTutto;

    public static int Processore()
    {
        long f, n, u;
        GetSystemTimes(out f, out n, out u);
        var tutto = n + u;                      // il tempo «nucleo» comprende quello fermo
        var passo = tutto - primaTutto;
        var uso = passo <= 0 ? 0 : (int)(100 - 100 * (f - primaFermo) / passo);
        primaFermo = f; primaTutto = tutto;
        return Math.Max(0, Math.Min(100, uso));
    }

    public static int Ram()
    {
        var m = new Memoria { Lungo = Marshal.SizeOf(typeof(Memoria)) };
        return GlobalMemoryStatusEx(ref m) ? m.Percento : 0;
    }
}
