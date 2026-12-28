// I brani dopo e quelli già sentiti: Windows non li dice, Spotify sì. Sola lettura, con l'accesso ufficiale (OAuth con PKCE, senza chiavi segrete nel programma).
// Il permesso resta cifrato per l'utente di Windows.
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Net;
using System.Net.Sockets;
using System.Security.Cryptography;
using System.Text;
using System.Windows.Media.Imaging;
using Windows.Data.Json;

class Traccia { public string Id = "", Titolo, Artista, Immagine; public BitmapSource Copertina; }

static class Spotify
{
    static readonly string casa = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), @"Programs\Trova\");
    static readonly string file = casa + "spotify.dat", app = casa + "spotify-app.txt";      // il permesso, cifrato; e il numero dell'app, che non è segreto
    const int Porta = 8766;
    static string accesso;
    static DateTime scade;
    static readonly object turno = new object();
    static readonly Dictionary<string, BitmapSource> copertine = new Dictionary<string, BitmapSource>();

    public static bool Pronto { get { return File.Exists(app); } }
    public static bool Collegato { get { return File.Exists(file) && Pronto; } }
    static string Numero { get { return File.ReadAllText(app).Trim(); } }

    // Apre la pagina di Spotify nel browser e aspetta il tuo sì, al massimo tre minuti.
    public static void Collega(Action<string> apri)
    {
        string prova = Caso(), stato = Caso(), sfida;
        using (var s = SHA256.Create()) sfida = Base64(s.ComputeHash(Encoding.ASCII.GetBytes(prova)));
        var torna = "http://127.0.0.1:" + Porta + "/";
        var ascolta = new TcpListener(IPAddress.Loopback, Porta);
        ascolta.Start();
        try
        {
            apri("https://accounts.spotify.com/authorize?response_type=code&client_id=" + Numero + "&scope=" + Uri.EscapeDataString("user-read-playback-state user-read-recently-played")
                + "&redirect_uri=" + Uri.EscapeDataString(torna) + "&state=" + stato + "&code_challenge_method=S256&code_challenge=" + sfida);
            var fino = DateTime.Now.AddMinutes(3);
            while (DateTime.Now < fino)
            {
                if (!ascolta.Pending()) { System.Threading.Thread.Sleep(150); continue; }
                string codice;
                using (var c = ascolta.AcceptTcpClient())
                {
                    c.ReceiveTimeout = 3000;
                    var flusso = c.GetStream();
                    string riga;
                    try { riga = new StreamReader(flusso).ReadLine() ?? ""; } catch (IOException) { continue; }
                    codice = Codice(riga, stato);
                    var testo = Encoding.UTF8.GetBytes("<!doctype html><meta charset=utf-8><title>Trova</title><body style='font:20px Segoe UI;text-align:center;margin-top:20vh'>" + (codice == null ? "Collegamento non riuscito." : "Fatto: Spotify è collegato a Trova. Puoi chiudere questa pagina."));
                    var capo = Encoding.ASCII.GetBytes("HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: " + testo.Length + "\r\nConnection: close\r\n\r\n");
                    flusso.Write(capo, 0, capo.Length);
                    flusso.Write(testo, 0, testo.Length);
                }
                if (codice == null) continue;
                Chiave("grant_type=authorization_code&code=" + Uri.EscapeDataString(codice) + "&redirect_uri=" + Uri.EscapeDataString(torna) + "&code_verifier=" + prova);
                return;
            }
            throw new TimeoutException("Spotify non ha risposto: riprova");
        }
        finally { ascolta.Stop(); }
    }

    // «GET /?code=…&state=… HTTP/1.1» → il codice, solo se lo stato è il nostro.
    public static string Codice(string riga, string stato)
    {
        var pezzi = riga.Split(' ');
        if (pezzi.Length < 2 || pezzi[0] != "GET" || !pezzi[1].StartsWith("/?")) return null;
        var p = pezzi[1].Substring(2).Split('&').Select(x => x.Split(new[] { '=' }, 2)).Where(x => x.Length == 2).GroupBy(x => x[0]).ToDictionary(g => g.Key, g => Uri.UnescapeDataString(g.First()[1]));
        string s, c;
        return p.TryGetValue("state", out s) && s == stato && p.TryGetValue("code", out c) ? c : null;
    }

    static string Caso() { var b = new byte[48]; using (var r = RandomNumberGenerator.Create()) r.GetBytes(b); return Base64(b); }
    static string Base64(byte[] b) { return Convert.ToBase64String(b).TrimEnd('=').Replace('+', '-').Replace('/', '_'); }

    static void Chiave(string domanda)
    {
        ServicePointManager.SecurityProtocol |= SecurityProtocolType.Tls12;
        var r = (HttpWebRequest)WebRequest.Create("https://accounts.spotify.com/api/token");
        r.Method = "POST";
        r.Timeout = 10000;
        r.ContentType = "application/x-www-form-urlencoded";
        var dati = Encoding.ASCII.GetBytes(domanda + "&client_id=" + Numero);
        using (var s = r.GetRequestStream()) s.Write(dati, 0, dati.Length);
        var j = JsonObject.Parse(Testo(r));
        accesso = j.GetNamedString("access_token");
        scade = DateTime.Now.AddSeconds(j.GetNamedNumber("expires_in") - 60);
        var nuovo = j.GetNamedString("refresh_token", "");      // Spotify può cambiarlo a ogni rinnovo: vale solo l'ultimo
        if (nuovo.Length > 0) File.WriteAllBytes(file, ProtectedData.Protect(Encoding.UTF8.GetBytes(nuovo), null, DataProtectionScope.CurrentUser));
    }

    static string Testo(HttpWebRequest r)
    {
        using (var risposta = r.GetResponse())
        using (var t = new StreamReader(risposta.GetResponseStream(), Encoding.UTF8)) return t.ReadToEnd();
    }

    static string Chiedi(string cosa)
    {
        lock (turno)
            if (accesso == null || DateTime.Now > scade)
                try { Chiave("grant_type=refresh_token&refresh_token=" + Uri.EscapeDataString(Encoding.UTF8.GetString(ProtectedData.Unprotect(File.ReadAllBytes(file), null, DataProtectionScope.CurrentUser)))); }
                catch (WebException e)
                {
                    var no = e.Response as HttpWebResponse;
                    if (no != null && no.StatusCode == HttpStatusCode.BadRequest) File.Delete(file);       // permesso tolto da Spotify: si torna a «Collega»
                    throw;
                }
        ServicePointManager.SecurityProtocol |= SecurityProtocolType.Tls12;
        var r = (HttpWebRequest)WebRequest.Create("https://api.spotify.com/v1/me/player/" + cosa);
        r.Timeout = 10000;
        r.Headers["Authorization"] = "Bearer " + accesso;
        return Testo(r);
    }

    public static List<Traccia> Dopo(int quanti) { return Con(Leggi(Chiedi("queue"), "queue").Take(quanti)); }
    public static List<Traccia> Prima(int quanti) { return Con(Leggi(Chiedi("recently-played?limit=20"), "items").GroupBy(t => t.Id).Select(g => g.First()).Take(quanti)); }

    public static List<Traccia> Leggi(string json, string dove)
    {
        var lista = new List<Traccia>();
        if (json.Length == 0) return lista;         // niente in riproduzione
        foreach (var v in JsonObject.Parse(json).GetNamedArray(dove, new JsonArray()))
        {
            var t = v.GetObject();
            if (t.ContainsKey("track")) t = t.GetNamedObject("track");
            var album = t.ContainsKey("album") ? t.GetNamedObject("album") : t.ContainsKey("show") ? t.GetNamedObject("show") : t;       // brano o puntata di un podcast
            var artisti = t.ContainsKey("artists") ? string.Join(", ", t.GetNamedArray("artists").Select(a => a.GetObject().GetNamedString("name", "")).ToArray()) : album.GetNamedString("name", "");
            var immagini = album.GetNamedArray("images", new JsonArray()).Select(i => i.GetObject()).OrderBy(i => Largo(i)).ToList();
            var una = immagini.FirstOrDefault(i => Largo(i) >= 200) ?? immagini.LastOrDefault();
            lista.Add(new Traccia { Id = t.GetNamedString("id", t.GetNamedString("name", "")), Titolo = t.GetNamedString("name", ""), Artista = artisti, Immagine = una == null ? "" : una.GetNamedString("url", "") });
        }
        return lista;
    }

    static double Largo(JsonObject i) { return i.ContainsKey("width") && i["width"].ValueType == JsonValueType.Number ? i.GetNamedNumber("width") : 0; }

    static List<Traccia> Con(IEnumerable<Traccia> tracce)
    {
        var lista = tracce.ToList();
        foreach (var t in lista.Where(t => t.Immagine.StartsWith("https://")))
        {
            lock (copertine) if (copertine.TryGetValue(t.Immagine, out t.Copertina)) continue;
            try
            {
                var r = (HttpWebRequest)WebRequest.Create(t.Immagine);
                r.Timeout = 6000;
                var dati = new MemoryStream();
                using (var risposta = r.GetResponse()) risposta.GetResponseStream().CopyTo(dati);
                dati.Position = 0;
                var img = new BitmapImage();
                img.BeginInit(); img.DecodePixelWidth = 200; img.CacheOption = BitmapCacheOption.OnLoad; img.StreamSource = dati; img.EndInit();
                img.Freeze();
                t.Copertina = img;
                lock (copertine) { if (copertine.Count > 40) copertine.Clear(); copertine[t.Immagine] = img; }
            }
            catch (WebException) { }        // senza copertina il brano si legge lo stesso
            catch (NotSupportedException) { }
        }
        return lista;
    }
}
