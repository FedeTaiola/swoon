// Regole, ricerca vera con Everything e salto in una finestra Salva vera.
using System;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;
using System.Threading;
using System.Windows.Forms;
using System.Windows.Threading;

static class Prova
{
    [DllImport("user32.dll")] static extern bool PostMessage(IntPtr h, int msg, IntPtr w, IntPtr l);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr FindWindow(string c, string t);

    static int falliti;
    static void Vero(bool ok, string cosa)
    {
        Console.WriteLine((ok ? "ok  " : "NO  ") + cosa);
        if (!ok) falliti++;
    }

    [STAThread]
    static int Main()
    {
        Vero(Cercatore.Voto("Brave", "brave") == 100 && Cercatore.Voto("Note spese.xlsx", "spese") == 70 && Cercatore.Voto("Brave", "zzz") == 0, "nome esatto, inizio di parola, non c'entra");
        Vero(Cercatore.Voto("Visual Studio Code", "vsc") == 60 && Cercatore.Voto("Attività", "attivita") == 100, "iniziali e accenti");
        Vero(Cercatore.Voto("Prompt dei comandi", "cmd", "cmd", Cercatore.Parole("Prompt dei comandi", "cmd")) == 96
            && Cercatore.Voto("Prompt dei comandi", "linea di comando", "cmd", Cercatore.Parole("Prompt dei comandi", "cmd")) == 66
            && Cercatore.Voto("Prompt dei comandi", "terminale", "cmd", Cercatore.Parole("Prompt dei comandi", "cmd")) > 0, "cmd e linea di comando trovano Prompt dei comandi");
        Vero(Cercatore.Quasi("Adobe Photoshop 2020", "phtoshop") && Cercatore.Quasi("Spotify", "spotfy") && !Cercatore.Quasi("Spotify", "word"), "errori di battitura");
        Vero(Cercatore.Voto("Adobe Photoshop 2020", "ps", "photoshop") == 98 && Cercatore.Voto("Windows PowerShell", "ps", "powershell", Cercatore.Parole("Windows PowerShell", "powershell")) < 98 && Cercatore.Voto("ps photoshop bozza.txt", "ps") < 98, "ps = Photoshop, prima di PowerShell e dei file");
        Vero(Cercatore.Voto("WhatsApp", "wa", "?") == 98 && Cercatore.Voto("LibreOffice Calc", "lo", "scalc") == 60, "iniziali dentro le parole");
        Vero(Cercatore.Abbreviato("Adobe Premiere Pro 2026", "prmr") > 0 && Cercatore.Abbreviato("Adobe Photoshop 2020", "phsp") > Cercatore.Abbreviato("Panorama Helper Sport Plus", "phtsp") && Cercatore.Abbreviato("Spotify", "ps") == 0, "abbreviazioni libere");
        Vero(Cercatore.Capisci("pdf di ieri") == "ext:pdf dm:yesterday" && Cercatore.Capisci("fattura pdf") == "fattura ext:pdf" && Cercatore.Capisci("pdf") == null && Cercatore.Capisci("note spese") == null, "frasi: tipo e periodo");
        Vero(Sfondo.Vero("{6D809377-6AF0-444B-8957-A3773F02200E}\\Everything\\Everything.exe").EndsWith(@"Program Files\Everything\Everything.exe") && Sfondo.Vero(@"C:\a.exe") == @"C:\a.exe", "percorsi delle app in background");
        Vero(Sfondo.Famiglia(@"C:\Program Files\WindowsApps\5319275A.WhatsAppDesktop_2.2649.103.0_x64__cv1g1gvanyjgm\WhatsApp.Root.exe") == "5319275A.WhatsAppDesktop_cv1g1gvanyjgm" && Sfondo.Famiglia(@"C:\a\b.exe") == null, "famiglia delle app dello Store");
        Icone();
        Usate();
        var accese = Sfondo.Accese();
        foreach (var a in accese) Console.WriteLine("    sfondo: {0} | {1} | {2} MB{3}", a.Nome, a.Cosa, a.Memoria / 1048576, a.Serve ? " | serve" : "");
        Vero(accese.Any(a => a.Nome == "Everything" && a.Serve) && accese.All(a => a.Processi.Count > 0 && a.Nome.Length > 0), "app accese in background");
        Vero(Cercatore.Tipo("a.PDF", false) == "Documenti" && Cercatore.Tipo("b.mp4", false) == "Video" && Cercatore.Tipo("c", true) == "Cartelle" && Cercatore.Tipo("d.boh", false) == "Altro", "tipi di file");
        Console.WriteLine("    conti: " + string.Join(" ", new[] { "12,5*4", "(2+3)x4=", "10/4", "1/0", "23-12-2026" }.Select(c => Cercatore.Conto(c) ?? "null").ToArray()));
        Vero(Cercatore.Conto("12,5*4") == "50" && Cercatore.Conto("(2+3)x4=") == "20" && Cercatore.Conto("10/4").Replace('.', ',') == "2,5" && Cercatore.Conto("1/0") == null && Cercatore.Conto("23-12-2026") == null && Cercatore.Conto("trova") == null, "conti");
        var fileUso = Path.Combine(Path.GetTempPath(), "trova-prova-uso.txt");
        File.Delete(fileUso);
        var uso = new Uso(fileUso);
        uso.Aperto("x", "cm", new DateTime(2026, 12, 1));
        uso = new Uso(fileUso);
        Vero(uso.Bonus("x", "c", new DateTime(2026, 12, 1)) == 48 && uso.Bonus("x", "z", new DateTime(2027, 6, 1)) == 0 && uso.Bonus("y", "c", DateTime.Now) == 0, "quello che usi sale, quello vecchio scende");
        File.Delete(fileUso);
        Vero(Regole.Tue("a").Contains("!\"\\AppData\\\"") && Regole.Nascoste("a").Contains("<\":\\Windows\\\"|"), "le due domande sono complementari");

        var ora = new DateTime(2026, 12, 23, 14, 30, 0);
        Vero(Regole.Fa(ora.AddMinutes(-5), ora) == "5 min fa" && Regole.Fa(ora.AddHours(-3), ora) == "oggi alle 11:30" && Regole.Fa(ora.AddHours(-20), ora) == "ieri alle 18:30", "quanto tempo fa");

        Vero(Regole.Festa(new DateTime(2026, 4, 5)) == "Pasqua" && Regole.Festa(new DateTime(2027, 3, 29)) == "Pasquetta" && Regole.Festa(new DateTime(2026, 12, 23)) == null, "feste");
        Vero(Regole.NomeSuono("Speaker (Realtek(R) Audio)") == "Speaker" && Regole.NomeSuono("Cuffie (WH-1000XM4)") == "WH-1000XM4", "nome breve dell'uscita audio");
        var spenta = "43 42 01 00 0A 02 01 00 2A 06 86 E1 93 D9 06 2A 2B 0E 13 43 42 01 00 D0 0A 02 C6 14 A2 B1 99 E4 AD D9 E3 EE 01 00 00 00 00".Split(' ').Select(x => Convert.ToByte(x, 16)).ToArray();
        var accesa = Comandi.Tinta(spenta, true, ora);
        Vero(accesa.Length == 43 && accesa[18] == 0x15 && accesa[23] == 0x10 && accesa[25] == 0xD0 && accesa[14] == 6 && Comandi.Tinta(accesa, false, ora).Skip(15).SequenceEqual(spenta.Skip(15))
            && Comandi.Tinta(new byte[43], true, ora) == null && Comandi.Tinta(null, true, ora) == null, "luce calda: accesa, spenta, formato ignoto non toccato");
        Vero(Energia.Scritta(64, false, false, false) == "" && Energia.Scritta(20, false, false, false) == "Conviene collegarlo" && Energia.Scritta(14, false, false, true) == "In risparmio energetico" && Energia.Scritta(64, true, true, false) == "In carica" && Energia.Scritta(99, true, false, false) == "Carica completa" && Energia.Scritta(80, true, false, false) == "Collegato, non carica", "batteria: scritta solo se serve");
        Vero(Energia.Racconta(60, false, false, 11400) == "Ti bastano per 3 h 10 min" && Energia.Racconta(15, false, false, -1) == "Conviene collegarlo" && Energia.Breve(82, false, false) == "Non in carica" && Energia.Breve(82, true, true) == "In carica", "batteria a parole");
        var consumo = Consumi.Leggi("Current session: 63% used · 1h 36m of 5h · resets Dec 23, 9:40pm (Europe/Rome)\nCurrent week (all models): 20% used · day 1 of 7 · resets Dec 30, 1pm (Europe/Rome)\n", ora);
        Vero(consumo.Ore == 63 && consumo.OreFine == new DateTime(2026, 12, 23, 21, 40, 0) && consumo.Settimana == 20 && consumo.SettimanaFine == new DateTime(2026, 12, 30, 13, 0, 0), "Claude: uso letto");
        consumo = Consumi.Leggi("Current session: 0% used\nCurrent week (all models): 95% used · resets Jan 2, 1pm (Europe/Rome)", ora);
        Vero(consumo.Ore == 0 && consumo.OreFine == null && consumo.SettimanaFine == new DateTime(2027, 1, 2, 13, 0, 0), "Claude: finestra vuota e cambio d'anno");
        Vero(Consumi.Prossimo(new DateTime(2026, 7, 19), new DateTime(2026, 12, 23)) == new DateTime(2027, 1, 19) && Consumi.Prossimo(new DateTime(2026, 7, 19), new DateTime(2026, 12, 19)) == new DateTime(2026, 12, 19) && Consumi.Prossimo(new DateTime(2026, 1, 31), new DateTime(2026, 2, 10)) == new DateTime(2026, 2, 28), "Claude: rinnovo");
        Vero(Regole.DaChi("WhatsApp", "x") == 0 && Regole.DaChi("Claude", "x") == 1 && Regole.DaChi("Microsoft OneDrive", "x") == 2 && Regole.DaChi("Altro", null) == 2 && Regole.Distanza(ora.AddDays(5), ora) == "tra 5 giorni", "notifiche: prima le persone; distanza dei giorni");
        Calendario();
        Vero(Barra.Tipo(true, 5, false) == 4 && Barra.Tipo(true, 0, false) == 1 && Barra.Tipo(true, 2, false) == 2 && Barra.Tipo(false, 0, true) == 5 && Barra.Tipo(false, 0, false) == 6, "barra: tacche del Wi-Fi e cavo");
        Vero(Barra.Assente(true, false) == 7 && Barra.Assente(false, false) == 8 && Barra.Assente(false, true) == 0 && Barra.Assente(false, null) == 0, "barra: aereo, Wi-Fi spento, nessuna rete");
        Vero(Barra.Internet(true, 1000, 0, 9999) == 1 && Barra.Internet(true, 1000, 0, 10001) == 0 && Barra.Internet(false, 1000, 0, 1001) == 0 && Barra.Internet(true, -1, 0, 100) == 2 && Barra.Internet(true, -1, 0, 6000) == 0, "barra: online solo con una risposta recente");
        Personale.Leggi("{\"nome\":\" Ada \",\"rinnovoClaude\":\"2026-07-19\",\"calendari\":[{\"cerca\":\"ada@|ada rossi\",\"colore\":\"#85C700\"},{\"cerca\":\"Lavoro\"},{\"cerca\":\"@gmail.com\",\"colore\":\"#33B679\",\"altri\":true}]}");
        Vero(Personale.Nome == "Ada" && Personale.RinnovoClaude == new DateTime(2026, 7, 19) && new[] { "bob@gmail.com", "Boh", "\u270D lavoro 26/27", "ada@gmail.com" }.OrderBy(Personale.Conta).SequenceEqual(new[] { "ada@gmail.com", "\u270D lavoro 26/27", "Boh", "bob@gmail.com" })
            && Personale.Conta("Boh") < Personale.DiAltri && Personale.Conta("bob@gmail.com") >= Personale.DiAltri, "personale: nome, rinnovo, calendari in ordine");
        Vero(Personale.Colore("Ada Rossi") == "#85C700" && Personale.Colore("Lavoro") == "#4285F4" && Personale.Colore("Boh") == "#4285F4", "personale: colori dei calendari");
        var rotti = new[] { "{", "{\"nome\":\"X\",\"rinnovoClaude\":\"29/12\"}", "{\"nome\":\"X\",\"calendari\":[{\"cerca\":\"a\",\"colore\":\"verdino\"}]}" }.Count(t => { try { Personale.Leggi(t); return false; } catch (Exception) { return true; } });
        Vero(rotti == 3 && Personale.Nome == "Ada", "personale: un file sbagliato non lascia le cose a metà");
        Personale.Leggi(File.ReadAllText("personale.esempio.json"));
        Vero(Personale.Nome == "Ada" && Personale.RinnovoClaude == null, "personale: il modello si legge");
        var coda = Spotify.Leggi("{\"queue\":[{\"id\":\"a\",\"name\":\"Uno\",\"artists\":[{\"name\":\"X\"},{\"name\":\"Y\"}],\"album\":{\"images\":[{\"url\":\"g\",\"width\":640},{\"url\":\"m\",\"width\":300},{\"url\":\"p\",\"width\":64}]}},{\"id\":\"b\",\"name\":\"Puntata\",\"show\":{\"name\":\"Podcast\",\"images\":[]}}]}", "queue");
        Vero(coda.Count == 2 && coda[0].Artista == "X, Y" && coda[0].Immagine == "m" && coda[1].Artista == "Podcast" && Spotify.Leggi("{\"items\":[{\"track\":{\"id\":\"a\",\"name\":\"Uno\",\"artists\":[],\"album\":{\"images\":[{\"url\":\"s\",\"width\":null}]}}}]}", "items")[0].Immagine == "s" && Spotify.Leggi("", "queue").Count == 0, "Spotify: coda, podcast e già sentiti");
        Vero(Spotify.Codice("GET /?code=ab%2Fc&state=s HTTP/1.1", "s") == "ab/c" && Spotify.Codice("GET /?code=ab&state=altro HTTP/1.1", "s") == null && Spotify.Codice("GET /favicon.ico HTTP/1.1", "s") == null, "Spotify: risposta accettata solo se è la nostra");
        var pesi = Sfondo.Pesanti(3);
        Vero(pesi.Count == 3 && pesi[0].Memoria >= pesi[2].Memoria && pesi.All(a => a.Nome.Length > 0), "chi usa più memoria: " + string.Join(", ", pesi.Select(a => a.Nome).ToArray()));
        // Vetro: su schermo tutto bianco, tutto nero o a colori il testo si legge sempre (contrasto 4,5 almeno).
        foreach (var fondo in new[] { 0xFFFFFF, 0, 0x0078D4, 0xFF7A2F })
        {
            var punti = System.Linq.Enumerable.ToArray(System.Linq.Enumerable.Repeat(fondo, 60 * 40));
            Vero(System.Linq.Enumerable.Min(Vetro.Lavora(punti, 60, 40, 4, false, true), p => Contrasto(p, 0xFFFFFF)) >= 4.5
                && System.Linq.Enumerable.Min(Vetro.Lavora(punti, 60, 40, 4, true, true), p => Contrasto(p, 0x0F1B2A)) >= 4.5, "vetro leggibile su " + fondo.ToString("X6"));
        }
        var tempo = Meteo.Leggi("{\"current\":{\"temperature_2m\":7.2,\"apparent_temperature\":5.5,\"relative_humidity_2m\":85,\"is_day\":1,\"weather_code\":3,\"wind_speed_10m\":3.3},"
            + "\"hourly\":{\"time\":[\"2026-12-23T13:00\",\"2026-12-23T14:00\",\"2026-12-23T15:00\"],\"temperature_2m\":[6,7,8],\"precipitation_probability\":[90,10,null]},"
            + "\"daily\":{\"temperature_2m_max\":[8],\"temperature_2m_min\":[4],\"sunrise\":[\"2026-12-23T07:57\",\"2026-12-24T07:58\"],\"sunset\":[\"2026-12-23T16:39\"]}}", ora);
        Vero(tempo.Frase == "Coperto" && tempo.Ore.Count == 2 && tempo.Pioggia == 10 && tempo.Sole == "Tramonto" && tempo.SoleOra == "16:39", "meteo letto, ore passate escluse");
        bool muto;
        var v = Suono.Volume(out muto);
        Vero(v >= -1 && v <= 1 && (v < 0 || Suono.Uscite().Exists(u => u.Attiva)), "volume e uscita audio leggibili");

        // Everything vero
        Everything.Avvia();
        for (var i = 0; i < 50 && !Everything.Pronto; i++) Thread.Sleep(100);
        var e = new Everything();
        var tue = Chiedi(e, Regole.Tue("trova"));
        var altre = Chiedi(e, Regole.Nascoste("trova"));
        var tutte = Chiedi(e, "trova");
        Console.WriteLine("    'trova': {0} tue, {1} di sistema, {2} in tutto", tue, altre, tutte);
        Vero(tue > 0 && tutte >= tue && Math.Abs(tutte - tue - altre) <= tutte / 20 + 5, "Everything risponde e le due metà tornano");

        int anno = Chiedi(e, Regole.Tue("trova dm:last365days")), mese = Chiedi(e, Regole.Tue("trova dm:last30days")), oggi = Chiedi(e, Regole.Tue("trova dm:today")), cartelle = Chiedi(e, Regole.Tue("trova folder:"));
        Console.WriteLine("    anno {0}, mese {1}, oggi {2}, cartelle {3}", anno, mese, oggi, cartelle);
        Vero(anno <= tue && mese <= anno && oggi <= mese && oggi >= 0 && cartelle > 0 && cartelle < tue, "filtri per data e per tipo");

        Salva();
        return falliti;
    }

    // Il pacchetto di un'icona sulla barra, come lo manda shell32.
    static byte[] Pacchetto(int cosa, int finestra, int id, int come, int messaggio, int versione)
    {
        var p = new byte[964];
        foreach (var x in new[] { new[] { 0, 0x34753423 }, new[] { 4, cosa }, new[] { 12, finestra }, new[] { 16, id }, new[] { 20, come }, new[] { 24, messaggio }, new[] { 808, versione } }) BitConverter.GetBytes(x[1]).CopyTo(p, x[0]);
        return p;
    }

    static void Icone()
    {
        var i = Vassoio.Leggi(Pacchetto(0, 77, 5, 7, 0x8001, 0), null);
        Vero(i != null && i.Finestra == new IntPtr(77) && i.Id == 5 && i.Messaggio == 0x8001 && Vassoio.Leggi(Pacchetto(1, 77, 5, 2, 0, 0), null) == null && Vassoio.Leggi(new byte[964], null) == null, "icone: a chi mandare il clic destro");
        var vecchio = Vassoio.Destro(i, 100, 200);
        i = Vassoio.Leggi(Pacchetto(4, 77, 5, 0, 0, 4), i);
        var nuovo = Vassoio.Destro(Vassoio.Leggi(Pacchetto(1, 77, 5, 1, 0x8001, 0), i), 100, 200);
        Vero(vecchio.Count == 2 && vecchio[1].Key.ToInt64() == 5 && vecchio[1].Value.ToInt64() == 0x205 && nuovo.Count == 3 && nuovo[2].Key.ToInt64() == (200 << 16 | 100) && nuovo[2].Value.ToInt64() == (5 << 16 | 0x7B), "icone: messaggi vecchi e della versione 4");

        // Un'icona vera, nostra, su un altro filo: si trova a chi parla e il clic destro le arriva davvero. Nessun menu si apre.
        var arrivato = new ManualResetEvent(false);
        var pronta = new ManualResetEvent(false);
        ApplicationContext giro = null;
        var filo = new Thread(() =>
        {
            using (var n = new NotifyIcon { Text = "Prova di Trova", Icon = System.Drawing.SystemIcons.Application, Visible = true })
            {
                n.MouseUp += (s, e) => { if (e.Button == MouseButtons.Right) arrivato.Set(); };
                giro = new ApplicationContext();
                pronta.Set();
                Application.Run(giro);
            }
        });
        filo.SetApartmentState(ApartmentState.STA);
        filo.Start();
        pronta.WaitOne();
        Thread.Sleep(300);
        var io = System.Diagnostics.Process.GetCurrentProcess();
        var orologio = System.Diagnostics.Stopwatch.StartNew();
        var mia = Vassoio.Trova(new InSfondo { Exe = io.MainModule.FileName, Processi = { io.Id } });
        Console.WriteLine("    icona trovata in " + orologio.ElapsedMilliseconds + " ms");
        if (mia != null) Vassoio.ApriMenu(mia);
        Vero(mia != null && arrivato.WaitOne(1000), "icone: il clic destro arriva all'app");
        giro.ExitThread();
        filo.Join();
    }

    static void Usate()
    {
        const string s = @"shell:AppsFolder\";
        Func<string, string> exe = a => a == s + "Brave" ? "brave" : a == s + "{x}\\vlc.exe" ? "vlc" : "";
        var app = new[] { s + "Brave", s + "Brave._crx_1", s + "Meta!App", s + "{x}\\vlc.exe", s + "Mai" };
        Func<string, double, System.Collections.Generic.KeyValuePair<string, double>> n = (k, v) => new System.Collections.Generic.KeyValuePair<string, double>(k, v);
        var prime = Abitudini.PiuUsate(app, exe, new[] { n("Brave.UserData.Default|brave", 50), n("Brave._crx_1|brave", 70), n("|vlc", 3), n("|sconosciuto", 900) }, new[] { n(s + "Meta!App", 6), n(@"C:\a.txt", 99) }, 3);
        Vero(prime.SequenceEqual(new[] { s + "Brave._crx_1", s + "Meta!App", s + "Brave" }), "app più usate: per nome, per programma, dalle aperture");
        const string w = @"C:\Windows\System32\";
        Vero(Regole.DaMostrare("WhatsApp", "x!App", null) && Regole.DaMostrare("Prompt dei comandi", "{1}\\cmd.exe", w + "cmd.exe") && Regole.DaMostrare("Gestione attività", "Microsoft.AutoGenerated.{1}", w + "taskmgr.exe") && Regole.DaMostrare("Esplora file", "Microsoft.Windows.Explorer", "::{52205FD8}") && Regole.DaMostrare("Lethal Company", "steam://rungameid/1", "steam://rungameid/1")
            && !Regole.DaMostrare("Console", "Microsoft.AutoGenerated.{1}", @"C:\Program Files\Tesseract-OCR\winpath.exe") && !Regole.DaMostrare("Developer Command Prompt for VS", "Microsoft.AutoGenerated.{1}", w + "cmd.exe") && !Regole.DaMostrare("Dokumentation", "x", @"C:\a\tesseract.1.html") && !Regole.DaMostrare("Diagnostica memoria Windows", "x", w + "MdSched.exe"), "tutte le app: programmi sì, pezzi e documenti no");
    }

    static void Calendario()
    {
        var ics = string.Join("\r\n", "BEGIN:VCALENDAR",
            "BEGIN:VEVENT", "UID:1", "DTSTART;TZID=Europe/Rome:20261223T183000", "DTEND;TZID=Europe/Rome:20261223T200000", "SUMMARY:Palestra\\, gam", " be", "BEGIN:VALARM", "SUMMARY:no", "END:VALARM", "END:VEVENT",
            "BEGIN:VEVENT", "UID:2", "DTSTART;VALUE=DATE:20261228", "DTEND;VALUE=DATE:20261230", "SUMMARY:Montagna", "END:VEVENT",
            "BEGIN:VEVENT", "UID:3", "DTSTART;TZID=Europe/Rome:20261201T100000", "DTEND;TZID=Europe/Rome:20261201T110000", "RRULE:FREQ=WEEKLY;BYDAY=TU,TH;COUNT=5", "EXDATE;TZID=Europe/Rome:20261203T100000", "SUMMARY:Lezione", "END:VEVENT",
            "BEGIN:VEVENT", "UID:3", "RECURRENCE-ID;TZID=Europe/Rome:20261208T100000", "DTSTART;TZID=Europe/Rome:20261209T150000", "DTEND;TZID=Europe/Rome:20261209T160000", "SUMMARY:Lezione spostata", "END:VEVENT",
            "BEGIN:VEVENT", "UID:4", "DTSTART;TZID=America/New_York:20261215T090000", "DTEND;TZID=America/New_York:20261215T100000", "SUMMARY:Call", "END:VEVENT",
            "BEGIN:VEVENT", "UID:5", "DTSTART;VALUE=DATE:20200131", "RRULE:FREQ=MONTHLY;BYDAY=-1FR;UNTIL=20270131", "SUMMARY:Affitto", "END:VEVENT",
            "BEGIN:VEVENT", "UID:6", "DTSTART:20261224T190000Z", "DTEND:20261224T210000Z", "STATUS:CANCELLED", "SUMMARY:Annullato", "END:VEVENT", "END:VCALENDAR");
        var e = Agenda.Leggi(ics, new DateTime(2026, 12, 1), new DateTime(2027, 6, 1));
        Func<string, string> quando = n => string.Join(" ", e.Where(x => x.Nome == n).Select(x => x.Inizio.ToString("d/M/H")).ToArray());
        Agenda.Eventi = e;
        Vero(quando("Palestra, gambe") == "23/12/18" && quando("Lezione") == "1/12/10 10/12/10 15/12/10" && quando("Lezione spostata") == "9/12/15" && quando("Affitto") == "25/12/0 29/1/0" && quando("Annullato") == "", "calendario: singoli, ripetuti, saltati, spostati");
        Vero(TimeZoneInfo.Local.BaseUtcOffset.TotalHours != 1 || quando("Call") == "15/12/15", "calendario: ora di New York");
        Vero(Agenda.Del(new DateTime(2026, 12, 29)).Count == 1 && Agenda.Del(new DateTime(2026, 12, 30)).Count == 0 && Agenda.Prossimi(new DateTime(2026, 12, 23, 19, 0, 0), 2).Select(g => g.Key.Day).SequenceEqual(new[] { 23, 25 }), "calendario: giorno e prossimi");
        Func<int, int, int, int, bool, string> ore = (g1, h1, g2, h2, intero) => new Evento { Inizio = new DateTime(2026, 12, g1, h1, 0, 0), Fine = new DateTime(2026, 12, g2, h2, 0, 0), Intero = intero }.Ore();
        Vero(ore(23, 18, 23, 20, false) == "18:00 – 20:00" && ore(23, 21, 24, 1, false) == "21:00 – 01:00" && ore(23, 9, 23, 9, false) == "09:00" && ore(23, 0, 24, 0, true) == "" && ore(28, 0, 30, 0, true) == "fino a mar 29 dic", "calendario: orari senza doppioni");
        Agenda.Eventi = new System.Collections.Generic.List<Evento> { new Evento { Nome = "Natale", Intero = true, Inizio = new DateTime(2026, 12, 25), Fine = new DateTime(2026, 12, 26) } };
        Vero(Agenda.Del(new DateTime(2026, 12, 25)).Count == 0, "calendario: la festa non si ripete");
        Agenda.Eventi = new System.Collections.Generic.List<Evento> { new Evento { Nome = "Cena", Intero = true, Inizio = new DateTime(2026, 12, 23), Fine = new DateTime(2026, 12, 24) }, new Evento { Nome = "cena ", Inizio = new DateTime(2026, 12, 23, 19, 30, 0), Fine = new DateTime(2026, 12, 23, 23, 0, 0) } };
        Vero(Agenda.Del(new DateTime(2026, 12, 23)).Count == 1 && !Agenda.Del(new DateTime(2026, 12, 23))[0].Intero, "calendario: segnato due volte, si vede una volta");
        Vero(Agenda.Valido("https://calendar.google.com/calendar/ical/x%40gmail.com/private-1/basic.ics") && !Agenda.Valido("https://calendar.google.com.altro.it/calendar/ical/x.ics") && !Agenda.Valido("http://calendar.google.com/calendar/ical/x.ics"), "calendario: solo link di Google");
        Agenda.Eventi = new System.Collections.Generic.List<Evento>();
    }

    static double Contrasto(int a, int b) { double x = Lume(a), y = Lume(b); return (Math.Max(x, y) + 0.05) / (Math.Min(x, y) + 0.05); }
    static double Lume(int c)
    {
        Func<int, double> f = v => { var s = v / 255.0; return s <= 0.03928 ? s / 12.92 : Math.Pow((s + 0.055) / 1.055, 2.4); };
        return 0.2126 * f((c >> 16) & 255) + 0.7152 * f((c >> 8) & 255) + 0.0722 * f(c & 255);
    }

    static int Chiedi(Everything e, string testo)
    {
        var quadro = new DispatcherFrame();
        var totale = -1;
        var limite = new DispatcherTimer { Interval = TimeSpan.FromSeconds(5) };
        limite.Tick += (s, a) => quadro.Continue = false;
        e.Cerca(testo, 5, (l, t) => { totale = t; quadro.Continue = false; });
        limite.Start();
        Dispatcher.PushFrame(quadro);
        limite.Stop();
        return totale;
    }

    // Apre un "Salva" in temp, ci fa saltare in una sottocartella e controlla dove finisce il file.
    static void Salva()
    {
        var radice = Path.Combine(Path.GetTempPath(), "trova-prova");
        var meta = Path.Combine(radice, "destinazione");
        Directory.CreateDirectory(meta);
        var guida = new Thread(() =>
        {
            var d = IntPtr.Zero;
            for (var i = 0; i < 50 && (d == IntPtr.Zero || !Dialogo.E(d)); i++) { Thread.Sleep(100); d = FindWindow("#32770", "ProvaTrova"); }
            Thread.Sleep(500);
            var andato = Dialogo.Vai(d, meta);
            Console.WriteLine("    salto inviato: " + andato);
            Thread.Sleep(1200);
            PostMessage(d, 0x111, new IntPtr(1), IntPtr.Zero);      // Salva: messaggi alla finestra, mai tasti a chi sta davanti
            Thread.Sleep(1500);
            if (FindWindow("#32770", "ProvaTrova") != IntPtr.Zero) PostMessage(d, 0x111, new IntPtr(2), IntPtr.Zero);   // Annulla
        }) { IsBackground = true };
        using (var salva = new SaveFileDialog { Title = "ProvaTrova", InitialDirectory = radice, FileName = "nota.txt", OverwritePrompt = false })
        {
            guida.Start();
            var esito = salva.ShowDialog();
            Vero(esito == DialogResult.OK && string.Equals(salva.FileName, Path.Combine(meta, "nota.txt"), StringComparison.OrdinalIgnoreCase),
                 "Salva salta nella cartella e tiene il nome del file (" + (esito == DialogResult.OK ? salva.FileName : esito.ToString()) + ")");
        }
        Directory.Delete(radice, true);
    }
}
