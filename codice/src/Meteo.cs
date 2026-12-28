// Meteo di dove sei: posizione da Windows, tempo da Open-Meteo, nome del paese da BigDataCloud (gratuiti, senza chiave).
// Fuori dal PC va solo la posizione arrotondata a circa 1 km, e solo quando apri il pannello e i dati hanno più di 15 minuti.
using System;
using System.Collections.Generic;
using System.Globalization;
using System.Net;
using System.Text;
using System.Threading.Tasks;
using Windows.Data.Json;
using Windows.Devices.Geolocation;

class OraMeteo { public DateTime Quando; public double Gradi; public int Pioggia; }

class Meteo
{
    public double Gradi, Percepiti, Max, Min;
    public int Umidita, Vento, Pioggia;
    public bool Giorno;
    public string Tempo, Frase, Sole, SoleOra, Luogo = "";
    public DateTime Letto;
    public List<OraMeteo> Ore = new List<OraMeteo>();

    public static Meteo Ultimo;             // lo usano Start e Oggi: si chiede una volta per tutti e due
    static Geoposition dove;
    static DateTime trovato;

    // null = Windows non dà la posizione
    public static async Task<Meteo> Chiedi()
    {
        if (Ultimo != null && DateTime.Now - Ultimo.Letto < TimeSpan.FromMinutes(15)) return Ultimo;
        if (dove == null || DateTime.Now - trovato > TimeSpan.FromHours(1))
        {
            if (await Geolocator.RequestAccessAsync().Fine() != GeolocationAccessStatus.Allowed) return null;
            dove = await new Geolocator().GetGeopositionAsync(TimeSpan.FromHours(1), TimeSpan.FromSeconds(15)).Fine();
            trovato = DateTime.Now;
        }
        var c = CultureInfo.InvariantCulture;
        var qui = "latitude=" + dove.Coordinate.Point.Position.Latitude.ToString("0.00", c) + "&longitude=" + dove.Coordinate.Point.Position.Longitude.ToString("0.00", c);
        return Ultimo = await Task.Run(() =>
        {
            var m = Leggi(Scarica("https://api.open-meteo.com/v1/forecast?" + qui + "&timezone=auto&forecast_days=2"
                + "&current=temperature_2m,apparent_temperature,relative_humidity_2m,is_day,weather_code,wind_speed_10m"
                + "&hourly=temperature_2m,precipitation_probability&daily=temperature_2m_max,temperature_2m_min,sunrise,sunset"), DateTime.Now);
            try
            {
                var p = JsonObject.Parse(Scarica("https://api.bigdatacloud.net/data/reverse-geocode-client?" + qui + "&localityLanguage=it"));
                m.Luogo = p.GetNamedString("city", "");
                if (m.Luogo.Length == 0) m.Luogo = p.GetNamedString("locality", "");
            }
            catch (WebException) { }        // il nome è un di più: il meteo resta giusto
            return m;
        });
    }

    static string Scarica(string dove)
    {
        ServicePointManager.SecurityProtocol |= SecurityProtocolType.Tls12;
        var r = (HttpWebRequest)WebRequest.Create(dove);
        r.Timeout = 10000;
        using (var risposta = r.GetResponse())
        using (var testo = new System.IO.StreamReader(risposta.GetResponseStream(), Encoding.UTF8)) return testo.ReadToEnd();
    }

    public static Meteo Leggi(string json, DateTime adesso)
    {
        var tutto = JsonObject.Parse(json);
        JsonObject ora = tutto.GetNamedObject("current"), ore = tutto.GetNamedObject("hourly"), giorni = tutto.GetNamedObject("daily");
        var m = new Meteo
        {
            Letto = adesso, Gradi = ora.GetNamedNumber("temperature_2m"), Percepiti = ora.GetNamedNumber("apparent_temperature"),
            Umidita = (int)ora.GetNamedNumber("relative_humidity_2m"), Vento = (int)Math.Round(ora.GetNamedNumber("wind_speed_10m")), Giorno = ora.GetNamedNumber("is_day") > 0,
            Max = giorni.GetNamedArray("temperature_2m_max").GetNumberAt(0), Min = giorni.GetNamedArray("temperature_2m_min").GetNumberAt(0)
        };
        Racconta((int)ora.GetNamedNumber("weather_code"), out m.Tempo, out m.Frase);
        JsonArray quando = ore.GetNamedArray("time"), gradi = ore.GetNamedArray("temperature_2m"), pioggia = ore.GetNamedArray("precipitation_probability");
        for (uint i = 0; i < quando.Count && m.Ore.Count < 13; i++)
        {
            var q = Data(quando.GetStringAt(i));
            if (q <= adesso.AddHours(-1) || gradi[(int)i].ValueType != JsonValueType.Number) continue;
            var o = new OraMeteo { Quando = q, Gradi = gradi.GetNumberAt(i), Pioggia = pioggia[(int)i].ValueType == JsonValueType.Number ? (int)pioggia.GetNumberAt(i) : 0 };
            m.Ore.Add(o);
            m.Pioggia = Math.Max(m.Pioggia, o.Pioggia);
        }
        // Il prossimo tra alba e tramonto.
        DateTime alba = Data(giorni.GetNamedArray("sunrise").GetStringAt(0)), tramonto = Data(giorni.GetNamedArray("sunset").GetStringAt(0));
        m.Sole = adesso > alba && adesso < tramonto ? "Tramonto" : "Alba";
        m.SoleOra = (m.Sole == "Tramonto" ? tramonto : adesso < alba ? alba : Data(giorni.GetNamedArray("sunrise").GetStringAt(1))).ToString("HH:mm");
        return m;
    }

    static DateTime Data(string s) { return DateTime.Parse(s, CultureInfo.InvariantCulture); }

    // Codici WMO.
    static void Racconta(int codice, out string tempo, out string frase)
    {
        tempo = codice <= 1 ? "sole" : codice == 2 ? "poco" : codice == 3 ? "nuvole" : codice <= 48 ? "nebbia" : codice <= 67 ? "pioggia" : codice <= 77 ? "neve" : codice <= 82 ? "pioggia" : codice <= 86 ? "neve" : "temporale";
        frase = codice == 0 ? "Sereno" : codice == 1 ? "Quasi sereno" : codice == 2 ? "Poco nuvoloso" : codice == 3 ? "Coperto" : codice <= 48 ? "Nebbia" : codice <= 57 ? "Pioviggine"
            : codice <= 67 ? "Pioggia" : codice <= 77 ? "Neve" : codice <= 82 ? "Rovesci" : codice <= 86 ? "Rovesci di neve" : "Temporale";
    }
}
