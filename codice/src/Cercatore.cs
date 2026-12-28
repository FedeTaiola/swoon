// Il cervello della ricerca: che tipo di cosa è, quanto c'entra, cosa usi di più. Solo logica, provata da tests\Prova.cs.
// Ordine come nei cercatori migliori (Raycast, Spotlight): nome in codice esatto, nome, parole chiave, e in più quello che apri spesso.
using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;

static class Cercatore
{
    // nome | domanda a Everything
    public static readonly string[][] Tipi = {
        new[] { "Tutto", "" }, new[] { "App", null },
        new[] { "Cartelle", "folder:" },
        new[] { "Documenti", "ext:pdf;doc;docx;odt;rtf;txt;md;xls;xlsx;csv;ods;ppt;pptx;odp;epub;pages;key" },
        new[] { "Immagini", "ext:png;jpg;jpeg;gif;webp;svg;heic;bmp;tif;tiff;psd;ai;raw;cr2;ico" },
        new[] { "Video", "ext:mp4;mov;mkv;avi;webm;m4v;prproj;drp;aep;mp3;wav;m4a;flac;aac;ogg" },
        new[] { "Codice", "ext:cs;js;ts;tsx;jsx;py;java;c;cpp;h;html;css;json;xml;xaml;sql;sh;ps1;bat;yml;yaml;ipynb;php;go;rs;kt;m;v;vhd" },
        new[] { "Altro", null }, new[] { "Impostazioni", null } };
    static readonly Dictionary<string, string> diEstensione = Tipi.Where(t => t[1] != null && t[1].StartsWith("ext:"))
        .SelectMany(t => t[1].Substring(4).Split(';').Select(e => new { e, t })).ToDictionary(x => "." + x.e, x => x.t[0]);

    public static string Tipo(string nome, bool cartella)
    {
        string t;
        return cartella ? "Cartelle" : diEstensione.TryGetValue(Path.GetExtension(nome).ToLowerInvariant(), out t) ? t : "Altro";
    }

    // Come la gente chiama le app di Windows, per nome del programma.
    static readonly Dictionary<string, string> altriNomi = new Dictionary<string, string> {
        { "cmd", "linea di comando riga di comando prompt terminale console dos shell" }, { "powershell", "terminale console shell ps" }, { "terminale", "terminal wt console shell riga linea di comando" },
        { "regedit", "registro" }, { "taskmgr", "task manager processi attivita" }, { "notepad", "blocco note testo" }, { "blocco note", "notepad testo" }, { "calcolatrice", "calc calculator conti" },
        { "paint", "disegno mspaint" }, { "strumento di cattura", "snipping screenshot schermata cattura" }, { "esplora file", "explorer cartelle" }, { "control", "pannello di controllo control panel" },
        { "impostazioni", "settings opzioni" }, { "fotocamera", "camera webcam" }, { "winword", "word documento" }, { "excel", "foglio calcolo" }, { "powerpnt", "powerpoint presentazione slide" },
        { "code", "vscode vs code editor" }, { "photoshop", "ps foto" }, { "brave", "browser internet" }, { "chrome", "browser internet" }, { "msedge", "browser internet" } };

    public static string Parole(string nome, string exe)
    {
        string a, b;
        altriNomi.TryGetValue(exe ?? "", out a);
        altriNomi.TryGetValue(nome.ToLowerInvariant(), out b);
        return (a + " " + b).Trim();
    }

    // Le sigle che usano tutti: scritte così vincono su qualunque file. «ps» = Photoshop.
    static readonly Dictionary<string, string> sigle = "ps photoshop,pr premiere,pp premiere,ae after effects,ai illustrator,id indesign,lr lightroom,ame media encoder,au audition,xd adobe xd,dr davinci,davinci davinci,vs visual studio,vsc visual studio code,vscode visual studio code,wa whatsapp,wp whatsapp,yt youtube,ig instagram,tg telegram,dc discord,sp spotify,gpt chatgpt,wt terminale,ff firefox,gc chrome,np blocco note,xl excel,ppt powerpoint,obs obs studio,ag antigravity,cc claude,tm gestione attività"
        .Split(',').ToDictionary(x => x.Split(' ')[0], x => x.Substring(x.IndexOf(' ') + 1));

    // «pdf di ieri», «foto settimana natale»: tipo e periodo detti a parole. Diventa una domanda in più, non toglie mai i risultati normali.
    static readonly string[] diTipo = { "pdf|ext:pdf", "foto immagine immagini screenshot|" + Tipi[4][1], "video filmato filmati|ext:mp4;mov;mkv;avi;webm;m4v", "musica audio canzone canzoni|ext:mp3;wav;m4a;flac;aac;ogg",
        "word|ext:doc;docx", "excel foglio fogli|ext:xls;xlsx;csv", "presentazione presentazioni slide powerpoint|ext:ppt;pptx", "documento documenti|" + Tipi[3][1], "cartella cartelle|folder:", "codice script|" + Tipi[6][1], "zip archivio archivi|ext:zip;rar;7z" };
    static readonly string[] diTempo = { "oggi|dm:today", "ieri|dm:yesterday", "settimana|dm:last7days", "mese|dm:last30days", "anno|dm:last365days" };
    static readonly string[] dette = { "di", "del", "della", "dello", "dei", "delle", "da", "il", "la", "le", "i", "gli", "questa", "questo", "quest'anno", "ultima", "ultimo", "ultime", "ultimi", "scorsa", "scorso", "modificati", "modificate", "fatti", "fatte" };

    // La domanda per Everything, o null se la frase non dice niente del genere.
    public static string Capisci(string testo)
    {
        var filtri = new List<string>();
        var resto = new List<string>();
        var parole = Liscio(testo).Split(new[] { ' ' }, StringSplitOptions.RemoveEmptyEntries);
        bool tempo = false, tipo = false;
        foreach (var p in parole)
        {
            Func<string[], string> trova = lista => lista.Where(r => r.Split('|')[0].Split(' ').Contains(p)).Select(r => r.Split('|')[1]).FirstOrDefault();
            string a = tipo ? null : trova(diTipo), b = tempo ? null : trova(diTempo);
            if (a != null) { filtri.Add(a); tipo = true; }
            else if (b != null) { filtri.Add(b); tempo = true; }
            else if (!dette.Contains(p)) resto.Add(p);
        }
        return parole.Length < 2 || !(tipo || tempo) || (!tipo && resto.Count == 0) ? null : string.Join(" ", resto.Concat(filtri).ToArray());
    }

    // Pagine delle Impostazioni e strumenti di Windows: nome | cosa aprire | altre parole
    public static readonly string[] Pagine = {
        "Wi-Fi|ms-settings:network-wifi|rete internet wireless", "Bluetooth e dispositivi|ms-settings:bluetooth|cuffie mouse", "Schermo|ms-settings:display|monitor risoluzione scala luminosita display",
        "Luce notturna|ms-settings:nightlight|night light", "Audio|ms-settings:sound|suono volume microfono casse", "Notifiche|ms-settings:notifications|avvisi non disturbare", "Alimentazione e batteria|ms-settings:powersleep|energia sospensione standby power",
        "Archiviazione|ms-settings:storagesense|spazio disco pulizia storage", "Multitasking|ms-settings:multitasking|finestre snap desktop", "Attivazione|ms-settings:activation|licenza", "Informazioni sul PC|ms-settings:about|sistema specifiche ram processore about",
        "Stampanti e scanner|ms-settings:printers|printer stampa", "Mouse|ms-settings:mousetouchpad|puntatore", "Touchpad|ms-settings:devices-touchpad|gesti", "Tastiera e lingua|ms-settings:regionlanguage|keyboard layout", "Sfondo|ms-settings:personalization-background|wallpaper desktop",
        "Colori e tema|ms-settings:colors|scuro chiaro dark", "Barra delle applicazioni|ms-settings:taskbar|taskbar", "App installate|ms-settings:appsfeatures|disinstalla uninstall programmi", "App predefinite|ms-settings:defaultapps|default", "App all'avvio|ms-settings:startupapps|startup esecuzione automatica",
        "Data e ora|ms-settings:dateandtime|orologio fuso", "Account|ms-settings:yourinfo|utente profilo", "Opzioni di accesso|ms-settings:signinoptions|password pin impronta hello", "Privacy e sicurezza|ms-settings:privacy|permessi", "Posizione|ms-settings:privacy-location|gps",
        "Windows Update|ms-settings:windowsupdate|aggiornamenti aggiorna", "Ripristino|ms-settings:recovery|reset", "Accessibilità|ms-settings:easeofaccess|testo grande", "VPN|ms-settings:network-vpn|rete", "Proxy|ms-settings:network-proxy|rete", "Hotspot|ms-settings:network-mobilehotspot|tethering",
        "Sicurezza di Windows|windowsdefender:|antivirus defender firewall", "Gestione dispositivi|devmgmt.msc|driver device manager", "Gestione disco|diskmgmt.msc|partizioni disk", "Servizi|services.msc|services", "Utilità di pianificazione|taskschd.msc|task scheduler", "Visualizzatore eventi|eventvwr.msc|event viewer log",
        "Pannello di controllo|control.exe|control panel", "Variabili d'ambiente|rundll32.exe sysdm.cpl,EditEnvironmentVariables|path environment", "Informazioni di sistema|msinfo32.exe|system information", "Connessioni di rete|ncpa.cpl|schede ethernet adattatori", "Programmi e funzionalità|appwiz.cpl|disinstalla" };

    static string Liscio(string s)
    {
        if (s.All(c => c < 128)) return s.ToLowerInvariant();       // quasi sempre: molto più svelto
        var b = new StringBuilder();
        foreach (var c in s.ToLowerInvariant().Normalize(NormalizationForm.FormD)) if (CharUnicodeInfo.GetUnicodeCategory(c) != UnicodeCategory.NonSpacingMark) b.Append(c);
        return b.ToString();
    }

    static readonly char[] spazi = { ' ', '-', '_', '.', '(', ')', '[', ']', ',', '\'' };

    // 0 = non c'entra; più alto = più vicino. exe = nome del programma, parole = altri modi di chiamarla.
    public static int Voto(string nome, string testo, string exe = "", string parole = "")
    {
        string n = Liscio(nome), t = Liscio(testo.Trim());
        if (t.Length == 0) return 0;
        if (n == t || Path.GetFileNameWithoutExtension(n) == t) return 100;
        if (exe == t) return 96;
        string sigla;
        if (exe + parole != "" && sigle.TryGetValue(t, out sigla) && n.Contains(Liscio(sigla))) return 98;
        if (n.StartsWith(t)) return 84;
        var pezzi = n.Split(spazi, StringSplitOptions.RemoveEmptyEntries);
        var chiesti = t.Split(spazi, StringSplitOptions.RemoveEmptyEntries);
        if (chiesti.Length == 0) return n.Contains(t) ? 40 : 0;
        if (chiesti.All(c => pezzi.Any(p => p.StartsWith(c)))) return 70;
        var altre = parole.Split(' ');
        if (parole.Length > 0 && (" " + parole).Contains(" " + t)) return 66;
        if (t.Length > 1 && (new string(pezzi.Select(p => p[0]).ToArray()).StartsWith(t) || Gobbe(nome).StartsWith(t))) return 60;
        if (exe.Length > 0 && t.Length > 1 && exe.StartsWith(t)) return 56;
        if (chiesti.All(c => pezzi.Any(p => p.StartsWith(c)) || altre.Any(p => c.Length > 1 && p.StartsWith(c)))) return 50;
        if (chiesti.All(c => n.Contains(c))) return 40;
        return 0;
    }

    // Iniziali anche dentro le parole: WhatsApp → wa, LibreOffice Calc → loc.
    static string Gobbe(string nome)
    {
        var b = new StringBuilder();
        for (var i = 0; i < nome.Length; i++) if (char.IsLetterOrDigit(nome[i]) && (i == 0 || !char.IsLetterOrDigit(nome[i - 1]) || (char.IsUpper(nome[i]) && char.IsLower(nome[i - 1])))) b.Append(char.ToLowerInvariant(nome[i]));
        return Liscio(b.ToString());
    }

    // Abbreviazione libera, solo per le app: le lettere ci sono tutte, in ordine, e la prima apre una parola («phtsp», «prmr»). Più sono vicine o a inizio parola, più vale: 20-46.
    public static int Abbreviato(string nome, string testo)
    {
        string n = Liscio(nome), t = Liscio(testo).Replace(" ", "");
        var meglio = 0;
        if (t.Length < 3) return 0;         // con due lettere c'entra tutto: bastano sigle e iniziali
        for (var da = 0; da < n.Length; da++)
        {
            if (n[da] != t[0] || (da > 0 && char.IsLetterOrDigit(n[da - 1]))) continue;
            int i = da, k = 1, buchi = 0, inizi = 1;
            for (var j = da + 1; j < n.Length && k < t.Length; j++)
            {
                if (n[j] != t[k]) continue;
                var inizio = !char.IsLetterOrDigit(n[j - 1]);
                if (inizio) inizi++; else buchi += j - i - 1;
                i = j;
                k++;
            }
            if (k == t.Length && buchi <= 8) meglio = Math.Max(meglio, Math.Max(20, Math.Min(46, 38 - 2 * buchi + 4 * inizi)));
        }
        return meglio;
    }

    // Un errore di battitura o lettere saltate («phtshop»): solo per le app, e solo se comincia uguale.
    public static bool Quasi(string nome, string testo)
    {
        string n = Liscio(nome), t = Liscio(testo).Replace(" ", "");
        if (t.Length < 4) return false;
        return n.Split(spazi, StringSplitOptions.RemoveEmptyEntries).Any(p =>
        {
            if (p[0] != t[0] || p.Length > t.Length * 2) return false;
            var i = 0;
            foreach (var c in p) if (i < t.Length && c == t[i]) i++;
            return i == t.Length || Distanza(p, t) <= 1 + t.Length / 7;
        });
    }

    static int Distanza(string a, string b)
    {
        var d = new int[a.Length + 1, b.Length + 1];
        for (var i = 0; i <= a.Length; i++) for (var j = 0; j <= b.Length; j++)
            {
                d[i, j] = i == 0 ? j : j == 0 ? i : Math.Min(Math.Min(d[i - 1, j], d[i, j - 1]) + 1, d[i - 1, j - 1] + (a[i - 1] == b[j - 1] ? 0 : 1));
                if (i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1]) d[i, j] = Math.Min(d[i, j], d[i - 2, j - 2] + 1);      // due lettere scambiate = un errore solo
            }
        return d[a.Length, b.Length];
    }

    // «12,5*4» → 50. null = non è un conto.
    public static string Conto(string testo)
    {
        var t = testo.Trim().TrimEnd('=').Replace(',', '.').Replace('x', '*').Replace(':', '/');
        if (!Regex.IsMatch(t, @"^[\d\s+\-*/().]+$") || !Regex.IsMatch(t, @"\d\s*[+\-*/]\s*[\d(\-]") || Regex.IsMatch(t, @"^\d{1,4}[-/]\d{1,2}[-/]\d{1,4}$")) return null;      // una data non è un conto
        try
        {
            // virgola nei numeri interi, o la divisione tra interi grandi trabocca
            var v = Convert.ToDouble(new System.Data.DataTable().Compute(Regex.Replace(t, @"(?<![\d.])(\d+)(?![\d.])", "$1.0"), ""), CultureInfo.InvariantCulture);
            return double.IsInfinity(v) || double.IsNaN(v) ? null : Math.Round(v, 8).ToString("#,0.########", new CultureInfo("it-IT"));
        }
        catch (System.Data.DataException) { return null; }
        catch (ArithmeticException) { return null; }
    }
}

// Cosa apri e quante volte: chi usi spesso sale. Resta sul PC, in %APPDATA%\Trova\uso.txt.
class Uso
{
    class Riga { public double Punti; public DateTime Quando; public string Testo = ""; }
    readonly Dictionary<string, Riga> righe = new Dictionary<string, Riga>(StringComparer.OrdinalIgnoreCase);
    readonly string file;

    public Uso(string file)
    {
        this.file = file;
        if (!File.Exists(file)) return;
        foreach (var r in File.ReadAllLines(file).Select(r => r.Split('\t')).Where(r => r.Length == 4))
        {
            double p; long q;
            if (double.TryParse(r[1], NumberStyles.Float, CultureInfo.InvariantCulture, out p) && long.TryParse(r[2], out q)) righe[r[0]] = new Riga { Punti = p, Quando = new DateTime(q), Testo = r[3] };
        }
    }

    // Dimezza ogni due settimane: conta quello che usi adesso.
    static double Oggi(Riga r, DateTime ora) { return r.Punti * Math.Pow(0.5, Math.Max(0, (ora - r.Quando).TotalDays) / 14); }

    public void Aperto(string cosa, string testo, DateTime ora, bool salva = true)
    {
        lock (righe)
        {
            Riga r;
            if (!righe.TryGetValue(cosa, out r)) righe[cosa] = r = new Riga();
            r.Punti = Oggi(r, ora) + 1;
            r.Quando = ora;
            r.Testo = testo.Replace('\t', ' ').ToLowerInvariant();
        }
        if (salva) Salva();
    }

    public void Salva()
    {
        lock (righe)
        {
            var ora = DateTime.Now;
            Directory.CreateDirectory(Path.GetDirectoryName(file));
            File.WriteAllLines(file, righe.OrderByDescending(x => Oggi(x.Value, ora)).Take(300)
                .Select(x => x.Key + "\t" + x.Value.Punti.ToString("0.###", CultureInfo.InvariantCulture) + "\t" + x.Value.Quando.Ticks + "\t" + x.Value.Testo).ToArray());
        }
    }

    // Quanto conta ogni cosa adesso.
    public List<KeyValuePair<string, double>> Tutti(DateTime ora) { lock (righe) return righe.Select(x => new KeyValuePair<string, double>(x.Key, Oggi(x.Value, ora))).ToList(); }

    // Fino a 24 punti per l'abitudine, più 40 se l'ultima volta l'hai scelta scrivendo proprio questo.
    public int Bonus(string cosa, string testo, DateTime ora)
    {
        Riga r;
        if (!righe.TryGetValue(cosa, out r)) return 0;
        var t = testo.Trim().ToLowerInvariant();
        return (int)Math.Min(24, 8 * Math.Log(1 + Oggi(r, ora), 2)) + (t.Length > 0 && r.Testo.StartsWith(t) ? 40 : 0);
    }
}
