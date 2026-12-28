// Quanto hai usato di Claude: lo dice il comando ufficiale «claude -p /usage», che non consuma niente. Ci mette circa 7 secondi:
// si chiede solo aprendo Start, e intanto si vede l'ultima risposta.
using System;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Text;
using System.Text.RegularExpressions;
using Windows.Data.Json;

class Consumi
{
    public int Ore = -1, Settimana = -1;            // percento usato; -1 = non detto
    public DateTime? OreFine, SettimanaFine;
    public DateTime Letto;

    static readonly string file = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), @"Programs\Trova\claude.txt");
    // installato con npm, oppure con il programma di installazione di Anthropic
    static readonly string claude = new[] { Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), @"npm\node_modules\@anthropic-ai\claude-code\bin\claude.exe"),
        Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.UserProfile), @".local\bin\claude.exe") }.FirstOrDefault(File.Exists);
    public static bool Presente { get { return claude != null; } }

    public static Consumi Ultimi()
    {
        return File.Exists(file) ? Leggi(File.ReadAllText(file), File.GetLastWriteTime(file)) : null;
    }

    // Bloccante. null = Claude Code non c'è o non risponde.
    public static Consumi Chiedi()
    {
        if (claude == null) return null;
        var p = new ProcessStartInfo(claude, "-p \"/usage\" --output-format json --no-session-persistence --setting-sources=")
        {
            UseShellExecute = false, CreateNoWindow = true, RedirectStandardInput = true, RedirectStandardOutput = true,
            StandardOutputEncoding = Encoding.UTF8, WorkingDirectory = Path.GetDirectoryName(file)
        };
        using (var c = Process.Start(p))
        {
            c.StandardInput.Close();
            var risposta = c.StandardOutput.ReadToEndAsync();
            if (!c.WaitForExit(40000)) { c.Kill(); return null; }
            JsonObject j;
            if (!JsonObject.TryParse(risposta.Result, out j)) return null;
            var testo = j.GetNamedString("result", "");
            var letti = Leggi(testo, DateTime.Now);
            if (letti.Ore < 0 && letti.Settimana < 0) return null;
            File.WriteAllText(file, testo);
            return letti;
        }
    }

    public static Consumi Leggi(string testo, DateTime quando)
    {
        var c = new Consumi { Letto = quando };
        foreach (Match m in Regex.Matches(testo, @"Current (session|week \(all models\)): (\d+)% used[^\n]*?(?:resets ([^(\n]+))?(?:\(|\r?\n|$)"))
        {
            var fine = m.Groups[3].Success ? Data(m.Groups[3].Value.Trim(), quando) : null;
            if (m.Groups[1].Value == "session") { c.Ore = int.Parse(m.Groups[2].Value); c.OreFine = fine; }
            else { c.Settimana = int.Parse(m.Groups[2].Value); c.SettimanaFine = fine; }
        }
        return c;
    }

    // «Dec 23, 9:40pm», «Dec 30, 1pm» o solo «9:40pm»: senza anno, è la prima volta che capita da adesso.
    static DateTime? Data(string t, DateTime ora)
    {
        DateTime d;
        var en = CultureInfo.InvariantCulture;
        if (DateTime.TryParseExact(t, new[] { "h:mmtt", "htt" }, en, DateTimeStyles.None, out d))
        {
            d = ora.Date + d.TimeOfDay;
            return d < ora ? d.AddDays(1) : d;
        }
        if (!DateTime.TryParseExact(ora.Year + " " + t, new[] { "yyyy MMM d, h:mmtt", "yyyy MMM d, htt" }, en, DateTimeStyles.None, out d)) return null;
        return d < ora.AddMonths(-6) ? d.AddYears(1) : d;
    }

    // shortcut: vale per l'abbonamento mensile; con quello annuale servirebbe anche la durata.
    public static DateTime Prossimo(DateTime inizio, DateTime oggi)
    {
        var mesi = (oggi.Year - inizio.Year) * 12 + oggi.Month - inizio.Month;
        var d = inizio.AddMonths(mesi);
        return d < oggi ? inizio.AddMonths(mesi + 1) : d;
    }
}
