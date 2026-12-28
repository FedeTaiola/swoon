// Gli eventi di Google Calendar, in sola lettura, dagli «indirizzi segreti in formato iCal» (uno per calendario).
// Quell'indirizzo vale come una password: resta cifrato per l'utente di Windows, non si scrive nei diari e non si mostra.
using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Net;
using System.Security.Cryptography;
using System.Text;

class Evento
{
    public DateTime Inizio, Fine;       // Fine esclusa
    public bool Intero;                 // tutto il giorno
    public string Nome = "", Dove = "";
    public int Conta;                   // l'ordine del suo calendario, vedi Personale.Conta
    public string Colore = "#4285F4", Calendario = "";

    // Da che ora a che ora, una volta sola; tutto il giorno non si scrive (si vede dalla riga piena), se dura più giorni si dice fino a quando.
    public string Ore()
    {
        var it = new CultureInfo("it-IT");
        if (Intero) return Fine > Inizio.AddDays(1) ? "fino a " + Fine.AddDays(-1).ToString("ddd d MMM", it) : "";
        if (Fine <= Inizio) return Inizio.ToString("HH:mm");
        if (Fine - Inizio < TimeSpan.FromDays(1)) return Inizio.ToString("HH:mm") + " – " + Fine.ToString("HH:mm");
        return Inizio.ToString("ddd d, HH:mm", it) + " – " + Fine.ToString("ddd d, HH:mm", it);
    }
}

static class Agenda
{
    static readonly string file = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), @"Programs\Trova\calendario.dat");
    public static List<Evento> Eventi = new List<Evento>();
    public static DateTime Letto;
    public static bool Collegata { get { return File.Exists(file); } }

    // Solo indirizzi di Google Calendar: da qui non si scarica altro.
    public static bool Valido(string link)
    {
        Uri u;
        return Uri.TryCreate(link, UriKind.Absolute, out u) && u.Scheme == "https" && u.Host == "calendar.google.com" && u.AbsolutePath.StartsWith("/calendar/ical/") && u.AbsolutePath.EndsWith(".ics");
    }

    class Calendario { public string Nome = ""; public List<Evento> Eventi; }
    static readonly Dictionary<string, Calendario> letti = new Dictionary<string, Calendario>();        // per indirizzo
    static readonly object turno = new object();

    static List<string> Indirizzi()
    {
        if (!Collegata) return new List<string>();
        return Encoding.UTF8.GetString(ProtectedData.Unprotect(File.ReadAllBytes(file), null, DataProtectionScope.CurrentUser)).Split('\n').ToList();
    }

    public static List<string> Nomi() { lock (letti) return letti.Values.Select(c => c.Nome).OrderBy(n => Personale.Conta(n)).ThenBy(n => n).ToList(); }

    // Prova l'indirizzo prima di salvarlo: se non si legge, resta tutto com'era. Torna il nome del calendario.
    public static string Collega(string link)
    {
        lock (turno)
        {
            var c = Prendi(link);
            var tutti = Indirizzi();
            if (!tutti.Contains(link)) tutti.Add(link);
            Directory.CreateDirectory(Path.GetDirectoryName(file));
            File.WriteAllBytes(file, ProtectedData.Protect(Encoding.UTF8.GetBytes(string.Join("\n", tutti.ToArray())), null, DataProtectionScope.CurrentUser));
            lock (letti) letti[link] = c;
            Unisci();
            return c.Nome;
        }
    }

    public static void Scollega() { File.Delete(file); lock (letti) letti.Clear(); Eventi = new List<Evento>(); Letto = DateTime.MinValue; }

    // Un calendario che non risponde tiene gli eventi di prima; gli altri si aggiornano lo stesso.
    public static void Aggiorna()
    {
        lock (turno)
        {
            if (!Collegata || DateTime.Now - Letto < TimeSpan.FromMinutes(5)) return;
            Exception errore = null;
            System.Threading.Tasks.Parallel.ForEach(Indirizzi(), link =>
            {
                try { var c = Prendi(link); lock (letti) letti[link] = c; }
                catch (Exception e) { errore = e; }
            });
            if (!Collegata) { Scollega(); return; }         // scollegato mentre scaricava
            if (letti.Count == 0 && errore != null) throw errore;
            Unisci();
            if (errore != null) throw errore;
        }
    }

    static Calendario Prendi(string link)
    {
        var ics = Scarica(link);
        var nome = ics.Split('\n').FirstOrDefault(r => r.StartsWith("X-WR-CALNAME:"));
        var c = new Calendario { Nome = nome == null ? "Calendario" : nome.Substring(13).Trim().Replace("\\,", ","), Eventi = Leggi(ics, DateTime.Today.AddMonths(-4), DateTime.Today.AddYears(2)) };
        foreach (var e in c.Eventi) { e.Conta = Personale.Conta(c.Nome); e.Colore = Personale.Colore(c.Nome); e.Calendario = c.Nome; }
        return c;
    }

    static void Unisci()
    {
        lock (letti) Eventi = letti.Values.SelectMany(c => c.Eventi).GroupBy(e => e.Nome + "|" + e.Inizio.Ticks + "|" + e.Fine.Ticks).Select(g => g.OrderBy(e => e.Conta).First()).ToList();     // lo stesso evento in due calendari si vede una volta
        Letto = DateTime.Now;
    }

    static string Scarica(string link)
    {
        ServicePointManager.SecurityProtocol |= SecurityProtocolType.Tls12;
        var r = (HttpWebRequest)WebRequest.Create(link);
        r.Timeout = 15000;
        r.AutomaticDecompression = DecompressionMethods.GZip;
        using (var risposta = r.GetResponse())
        using (var testo = new StreamReader(risposta.GetResponseStream(), Encoding.UTF8)) return testo.ReadToEnd();
    }

    // Dentro un giorno: prima i calendari tuoi, poi quelli di altri; in alto quelli di tutto il giorno, poi per ora. Le feste le scrive già il titolo del giorno.
    static List<Evento> Ordina(IEnumerable<Evento> quelli, DateTime giorno)
    {
        var festa = Regole.Festa(giorno);
        var lista = quelli.ToList();
        var conOra = new HashSet<string>(lista.Where(e => !e.Intero).Select(e => e.Nome.Trim()), StringComparer.OrdinalIgnoreCase);
        // Lo stesso evento segnato due volte, tutto il giorno e con l'ora: basta quello con l'ora.
        return lista.Where(e => !e.Intero || (!string.Equals(e.Nome, festa, StringComparison.OrdinalIgnoreCase) && (e.Fine > e.Inizio.AddDays(1) || !conOra.Contains(e.Nome.Trim()))))
            .OrderBy(e => e.Conta >= Personale.DiAltri).ThenBy(e => !e.Intero).ThenBy(e => e.Inizio).ThenBy(e => e.Conta).ToList();
    }

    public static List<Evento> Del(DateTime giorno)
    {
        return Ordina(Eventi.Where(e => e.Inizio < giorno.Date.AddDays(1) && (e.Fine > giorno.Date || e.Inizio >= giorno.Date)), giorno);
    }

    // Da adesso in poi, giorno per giorno. Chi dura più giorni sta solo nel primo; quelli già finiti non ci sono.
    public static List<KeyValuePair<DateTime, List<Evento>>> Prossimi(DateTime ora, int quanti)
    {
        var esce = new List<KeyValuePair<DateTime, List<Evento>>>();
        foreach (var g in Eventi.Where(e => (e.Fine > ora || e.Inizio >= ora) && e.Inizio < ora.AddDays(90)).GroupBy(e => e.Inizio < ora.Date ? ora.Date : e.Inizio.Date).OrderBy(g => g.Key))
        {
            if (quanti <= 0) break;
            var lista = Ordina(g, g.Key);
            if (lista.Count > 0) esce.Add(new KeyValuePair<DateTime, List<Evento>>(g.Key, lista));
            quanti -= lista.Count;
        }
        return esce;
    }

    class Voce { public string Nome, Zona, Valore; public bool Giorno; }

    // Il formato iCalendar (RFC 5545), la parte che Google usa: eventi singoli, ripetuti, spostati e annullati.
    public static List<Evento> Leggi(string ics, DateTime da, DateTime a)
    {
        if (!ics.StartsWith("BEGIN:VCALENDAR")) throw new InvalidDataException("Il link non porta a un calendario");
        var righe = ics.Replace("\r\n", "\n").Replace("\n ", "").Replace("\n\t", "").Split('\n');
        var lista = new List<Evento>();
        var spostati = new HashSet<string>();       // «uid|quando era»: la ripetizione cambiata a mano sostituisce quella della serie
        var serie = new List<List<Voce>>();
        List<Voce> qui = null;
        var dentro = 0;                             // promemoria annidati nell'evento: si saltano
        foreach (var r in righe)
        {
            if (r == "BEGIN:VEVENT") { qui = new List<Voce>(); dentro = 0; continue; }
            if (qui == null) continue;
            if (r == "END:VEVENT") { serie.Add(qui); qui = null; continue; }
            if (r.StartsWith("BEGIN:")) dentro++;
            else if (r.StartsWith("END:")) dentro--;
            else if (dentro == 0) { var v = Spezza(r); if (v != null) qui.Add(v); }
        }
        foreach (var s in serie)
        {
            var era = Una(s, "RECURRENCE-ID");
            if (era != null) spostati.Add(Testo(s, "UID") + "|" + Quando(era).Ticks);
        }
        foreach (var s in serie)
        {
            var inizio = Una(s, "DTSTART");
            if (inizio == null || Testo(s, "STATUS") == "CANCELLED") continue;
            DateTime primo = Quando(inizio), fine;
            var dtend = Una(s, "DTEND");
            var durata = Testo(s, "DURATION");
            if (dtend != null) fine = Quando(dtend);
            else if (durata.Length > 0) fine = primo + System.Xml.XmlConvert.ToTimeSpan(durata);
            else fine = inizio.Giorno ? primo.AddDays(1) : primo;
            var lungo = fine - primo;
            var regola = Testo(s, "RRULE");
            var saltati = new HashSet<long>(s.Where(v => v.Nome == "EXDATE").SelectMany(v => v.Valore.Split(',').Select(x => Quando(new Voce { Valore = x, Zona = v.Zona, Giorno = v.Giorno }).Ticks)));
            var uid = Testo(s, "UID");
            foreach (var q in regola.Length == 0 ? new[] { primo } : Ripeti(primo, regola, a))
            {
                if (q >= a || q + lungo < da || saltati.Contains(q.Ticks)) continue;
                if (regola.Length > 0 && spostati.Contains(uid + "|" + q.Ticks)) continue;
                lista.Add(new Evento { Inizio = q, Fine = q + lungo, Intero = inizio.Giorno, Nome = Pulito(Testo(s, "SUMMARY"), "Occupato"), Dove = Pulito(Testo(s, "LOCATION"), "") });
            }
        }
        return lista.OrderBy(e => e.Inizio).ToList();
    }

    static Voce Una(List<Voce> s, string nome) { return s.FirstOrDefault(v => v.Nome == nome); }
    static string Testo(List<Voce> s, string nome) { var v = Una(s, nome); return v == null ? "" : v.Valore; }
    static string Pulito(string t, string vuoto) { t = t.Replace("\\n", " ").Replace("\\N", " ").Replace("\\,", ",").Replace("\\;", ";").Replace("\\\\", "\\").Trim(); return t.Length == 0 ? vuoto : t; }

    // «DTSTART;TZID=Europe/Rome:20261223T183000»
    static Voce Spezza(string riga)
    {
        int i = 0;
        for (var virgolette = false; i < riga.Length && (riga[i] != ':' || virgolette); i++) if (riga[i] == '"') virgolette = !virgolette;
        if (i >= riga.Length) return null;
        var testa = riga.Substring(0, i).Split(';');
        var zona = testa.FirstOrDefault(t => t.StartsWith("TZID="));
        return new Voce { Nome = testa[0], Valore = riga.Substring(i + 1), Zona = zona == null ? null : zona.Substring(5).Trim('"'), Giorno = testa.Contains("VALUE=DATE") };
    }

    static DateTime Quando(Voce v)
    {
        var c = CultureInfo.InvariantCulture;
        if (v.Valore.Length == 8) return DateTime.ParseExact(v.Valore, "yyyyMMdd", c);
        var q = DateTime.ParseExact(v.Valore.TrimEnd('Z'), "yyyyMMdd'T'HHmmss", c);
        if (v.Valore.EndsWith("Z")) return DateTime.SpecifyKind(DateTime.SpecifyKind(q, DateTimeKind.Utc).ToLocalTime(), DateTimeKind.Unspecified);
        return v.Zona == null || v.Zona == "Europe/Rome" ? q : DaZona(q, v.Zona);
    }

    // .NET Framework non conosce i nomi «America/New_York», Windows sì.
    static DateTime DaZona(DateTime q, string zona)
    {
        try
        {
            var c = new Windows.Globalization.Calendar(new[] { "en-US" }, "GregorianCalendar", "24HourClock", zona);
            c.Day = 1;                  // con il 31 di oggi, passare a febbraio non sarebbe valido
            c.Year = q.Year; c.Month = q.Month; c.Day = q.Day; c.Hour = q.Hour; c.Minute = q.Minute; c.Second = q.Second; c.Nanosecond = 0;
            return DateTime.SpecifyKind(c.GetDateTime().LocalDateTime, DateTimeKind.Unspecified);
        }
        catch (ArgumentException) { return q; }     // zona inventata dal programma che ha creato l'evento
    }

    // shortcut: BYSETPOS, BYWEEKNO e BYYEARDAY non ci sono (Google non li crea dalla sua pagina); aggiungerli se un evento importato non torna.
    static IEnumerable<DateTime> Ripeti(DateTime primo, string regola, DateTime limite)
    {
        var r = regola.Split(';').Select(p => p.Split('=')).Where(p => p.Length == 2).ToDictionary(p => p[0], p => p[1]);
        string v;
        var passo = r.TryGetValue("INTERVAL", out v) ? Math.Max(1, int.Parse(v)) : 1;
        var restano = r.TryGetValue("COUNT", out v) ? int.Parse(v) : int.MaxValue;
        var fino = r.TryGetValue("UNTIL", out v) ? Quando(new Voce { Valore = v }) : DateTime.MaxValue;
        if (v != null && v.Length == 8) fino = fino.AddDays(1).AddTicks(-1);
        var giorni = r.TryGetValue("BYDAY", out v) ? v.Split(',') : new string[0];
        var numeri = r.TryGetValue("BYMONTHDAY", out v) ? v.Split(',').Select(int.Parse).ToArray() : new int[0];
        var mesi = r.TryGetValue("BYMONTH", out v) ? v.Split(',').Select(int.Parse).ToArray() : new int[0];
        var ogni = r["FREQ"];
        for (var giro = 0; ; giro++)
        {
            var qui = new List<DateTime>();
            DateTime capo;
            if (ogni == "DAILY") { capo = primo.AddDays(giro * passo); if (giorni.Length == 0 || giorni.Contains(Sigla(capo))) qui.Add(capo); }
            else if (ogni == "WEEKLY")
            {
                capo = primo.AddDays(giro * passo * 7 - ((int)primo.DayOfWeek + 6) % 7);       // il lunedì di quella settimana
                for (var i = 0; i < 7; i++) if (giorni.Length == 0 ? capo.AddDays(i).DayOfWeek == primo.DayOfWeek : giorni.Contains(Sigla(capo.AddDays(i)))) qui.Add(capo.AddDays(i));
            }
            else if (ogni == "MONTHLY" || ogni == "YEARLY")
            {
                capo = new DateTime(primo.Year, primo.Month, 1).Add(primo.TimeOfDay).AddMonths(giro * passo * (ogni == "YEARLY" ? 12 : 1));
                foreach (var m in ogni == "YEARLY" && mesi.Length > 0 ? mesi.Select(x => new DateTime(capo.Year, x, 1).Add(primo.TimeOfDay)) : new[] { capo }) qui.AddRange(NelMese(m, primo.Day, giorni, numeri));
            }
            else { yield return primo; yield break; }       // ogni ora o meno: non è roba da calendario
            if (capo > limite || capo > fino) yield break;
            foreach (var q in qui.OrderBy(x => x))
            {
                if (q < primo || (mesi.Length > 0 && !mesi.Contains(q.Month))) continue;
                if (q > fino || restano-- <= 0) yield break;
                yield return q;
            }
        }
    }

    static string Sigla(DateTime g) { return new[] { "SU", "MO", "TU", "WE", "TH", "FR", "SA" }[(int)g.DayOfWeek]; }

    static IEnumerable<DateTime> NelMese(DateTime capo, int giorno, string[] giorni, int[] numeri)
    {
        var quanti = DateTime.DaysInMonth(capo.Year, capo.Month);
        var tutti = Enumerable.Range(0, quanti).Select(i => capo.AddDays(i)).ToList();
        if (giorni.Length == 0)
            return (numeri.Length == 0 ? new[] { giorno } : numeri.Select(n => n < 0 ? quanti + 1 + n : n)).Where(n => n >= 1 && n <= quanti).Select(n => capo.AddDays(n - 1));
        return giorni.SelectMany(s =>
        {
            var stessi = tutti.Where(g => Sigla(g) == s.Substring(s.Length - 2)).ToList();
            if (s.Length == 2) return stessi.Where(g => numeri.Length == 0 || numeri.Contains(g.Day));
            var n = int.Parse(s.Substring(0, s.Length - 2));        // «2MO» il secondo lunedì, «-1FR» l'ultimo venerdì
            var i = n > 0 ? n - 1 : stessi.Count + n;
            return i >= 0 && i < stessi.Count ? new[] { stessi[i] } : new DateTime[0];
        });
    }
}
