// Lo stato vero di internet, volume e batteria per la barra delle applicazioni: qui si misura, la mod (windhawk/crea-mod-barra.py)
// lo disegna leggendo questa memoria condivisa. Se Trova è spenta il battito si ferma e la barra rimette le icone di Windows.
using System;
using System.IO.MemoryMappedFiles;
using System.Linq;
using System.Net;
using System.Net.NetworkInformation;
using System.Runtime.InteropServices;
using System.Threading;
using Windows.Networking.Connectivity;

static class Barra
{
    static MemoryMappedFile memoria;            // tenuta viva: senza nessuno che la apre sparisce
    static readonly AutoResetEvent subito = new AutoResetEvent(false);
    static long ultimoSi = -1, partita;         // Stopwatch in ms: quando internet ha risposto davvero l'ultima volta

    static volatile bool rete;                  // chiederlo costa 8 ms: solo a ogni prova e quando la rete cambia
    static volatile int tipo, lente;            // che rete è (vedi Tipo); quante prove lente di fila

    const int Ogni = 4000, Vale = 9000;         // si prova ogni 4 s; senza una risposta buona da 9 s non è più «Online»

    public static void Avvia()
    {
        memoria = MemoryMappedFile.CreateOrOpen("TrovaStato", 32);
        partita = Ora;
        rete = NetworkInterface.GetIsNetworkAvailable();
        NetworkChange.NetworkAddressChanged += (s, e) => { rete = NetworkInterface.GetIsNetworkAvailable(); ultimoSi = -1; partita = Ora; subito.Set(); };     // rete cambiata: si ricontrolla da capo
        new Thread(Prova) { IsBackground = true, Name = "internet" }.Start();
        new Thread(() => { for (; ; Thread.Sleep(10000)) try { Notifiche.Leggi().Wait(); } catch (AggregateException) { } }) { IsBackground = true, Name = "notifiche" }.Start();     // Windows non avvisa i programmi come questo quando ne arriva una
        new Thread(Scrivi) { IsBackground = true, Name = "barra" }.Start();
    }

    static long Ora { get { return System.Diagnostics.Stopwatch.GetTimestamp() * 1000 / System.Diagnostics.Stopwatch.Frequency; } }

    // 1 funziona, 0 no, 2 lo sto controllando
    public static int Internet(bool rete, long ultimoSi, long partita, long ora)
    {
        if (!rete) return 0;
        if (ultimoSi >= 0 && ora - ultimoSi < Vale) return 1;
        return ultimoSi < 0 && ora - partita < 5000 ? 2 : 0;
    }

    // 0 nessuna, 1-4 tacche del Wi-Fi, 5 cavo, 6 altro, 7 modalità aereo, 8 Wi-Fi spento
    public static int Tipo(bool wifi, int tacche, bool cavo) { return wifi ? Math.Max(1, Math.Min(4, tacche)) : cavo ? 5 : 6; }

    // Senza rete: per scelta (radio spente) o perché non ce n'è una
    public static int Assente(bool aereo, bool? wifi) { return aereo ? 7 : wifi == false ? 8 : 0; }

    static int LeggiTipo()
    {
        try
        {
            var p = NetworkInformation.GetInternetConnectionProfile()        // null se la rete c'è ma non porta a internet
                ?? NetworkInformation.GetConnectionProfiles().FirstOrDefault(x => x.GetNetworkConnectivityLevel() != NetworkConnectivityLevel.None);
            return p == null ? Assente(Comandi.Aereo().Result, RadioPc.Accesa(false).Result) : Tipo(p.IsWlanConnectionProfile, p.GetSignalBars() ?? 0, p.NetworkAdapter != null && p.NetworkAdapter.IanaInterfaceType == 6);
        }
        catch (Exception) { return 6; }        // la rete sta cambiando: si rilegge tra 4 secondi
    }

    static void Prova()
    {
        for (; ; )
        {
            tipo = LeggiTipo();
            var da = Ora;
            // La pagina di prova di Windows, letta fino in fondo: il portale di un Wi-Fi pubblico risponde con altro e non conta. Google di riserva.
            if (Risponde("http://www.msftconnecttest.com/connecttest.txt", "Microsoft Connect Test") || Risponde("http://connectivitycheck.gstatic.com/generate_204", null))
            {
                ultimoSi = Ora;
                lente = Ora - da > 1500 ? lente + 1 : 0;        // di solito meno di 100 ms; una volta sola può capitare
            }
            subito.WaitOne(Ogni);
            rete = NetworkInterface.GetIsNetworkAvailable();
        }
    }

    static bool Risponde(string dove, string atteso)
    {
        try
        {
            var r = (HttpWebRequest)WebRequest.Create(dove);
            r.Proxy = null;
            r.Timeout = r.ReadWriteTimeout = 2500;
            r.AllowAutoRedirect = false;
            r.CachePolicy = new System.Net.Cache.RequestCachePolicy(System.Net.Cache.RequestCacheLevel.BypassCache);
            using (var risposta = (HttpWebResponse)r.GetResponse())
            {
                if (atteso == null) return risposta.StatusCode == HttpStatusCode.NoContent;
                using (var t = new System.IO.StreamReader(risposta.GetResponseStream())) return t.ReadToEnd() == atteso;
            }
        }
        catch (WebException) { return false; }
        catch (System.IO.IOException) { return false; }
    }

    static void Scrivi()
    {
        using (var v = memoria.CreateViewAccessor())
            for (; ; Thread.Sleep(500))
            {
                try
                {
                    Energia.Frase();
                    v.Write(4, Internet(rete, ultimoSi, partita, Ora));
                    bool muto;
                    var volume = Suono.Volume(out muto);
                    v.Write(8, muto || volume < 0 ? -1 : (int)Math.Round(volume * 100));
                    v.Write(12, Energia.Percento);
                    v.Write(16, Energia.Collegato ? 1 : 0);
                    v.Write(20, Notifiche.Quante);
                    v.Write(24, (Energia.Risparmio() ? 1 : 0) | (Energia.Carica ? 2 : 0));
                    v.Write(28, tipo | (lente >= 2 ? 16 : 0));          // l'ultimo posto: la memoria è di 32 byte
                }
                catch (COMException) { }                // uscita audio che cambia: al prossimo giro
                v.Write(0, Environment.TickCount);      // il battito, per ultimo
            }
    }
}
