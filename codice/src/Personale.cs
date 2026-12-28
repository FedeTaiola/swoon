// Ciò che cambia da persona a persona, fuori dal codice: %APPDATA%\Trova\personale.json (modello: personale.esempio.json) e, accanto, foto.png.
// Senza file si parte lo stesso: nome dell'utente di Windows, niente foto, calendari tutti uguali.
using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using Windows.Data.Json;

static class Personale
{
    class Calendario { public string[] Cerca; public string Colore; public bool Altri; }

    static readonly string casa = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), "Trova");
    public static readonly string Foto = Path.Combine(casa, "foto.png");
    public static string Nome = Environment.UserName;
    public static DateTime? RinnovoClaude;          // un giorno di rinnovo qualsiasi: i successivi si contano di mese in mese
    static List<Calendario> calendari = new List<Calendario>();

    public static void Carica()
    {
        var file = Path.Combine(casa, "personale.json");
        if (File.Exists(file)) Leggi(File.ReadAllText(file));
    }

    // Un errore di battitura nel file si annota nel diario e valgono i valori di partenza: prima si legge tutto, poi si assegna.
    public static void Leggi(string json)
    {
        var j = JsonObject.Parse(json);
        var nome = j.GetNamedString("nome", "").Trim();
        var data = j.GetNamedString("rinnovoClaude", "");
        var rinnovo = data == "" ? (DateTime?)null : DateTime.ParseExact(data, "yyyy-MM-dd", CultureInfo.InvariantCulture);
        var lista = j.GetNamedArray("calendari", new JsonArray()).Select(v => v.GetObject()).Select(c => new Calendario
        {
            Cerca = c.GetNamedString("cerca").ToLowerInvariant().Split('|'), Colore = c.GetNamedString("colore", Blu), Altri = c.GetNamedBoolean("altri", false)
        }).ToList();
        foreach (var c in lista) System.Windows.Media.ColorConverter.ConvertFromString(c.Colore);      // un colore scritto male si scopre qui, non disegnando
        if (nome != "") Nome = nome;
        RinnovoClaude = rinnovo;
        calendari = lista;
    }

    const string Blu = "#4285F4";
    public const int DiAltri = 1000;        // da qui in su: calendari di altre persone, in fondo al giorno

    static int Quale(string calendario) { var n = calendario.ToLowerInvariant(); return calendari.FindIndex(c => c.Cerca.Any(n.Contains)); }

    // Quanto conta un calendario: l'ordine è quello del file, poi quelli non scritti, poi quelli di altre persone.
    public static int Conta(string calendario)
    {
        var i = Quale(calendario);
        return i < 0 ? DiAltri - 1 : calendari[i].Altri ? DiAltri + i : i;
    }

    // Nel link iCal di Google il colore non c'è: per questo sta nel file.
    public static string Colore(string calendario) { var i = Quale(calendario); return i < 0 ? Blu : calendari[i].Colore; }
}
