// Zona di prova delle animazioni: le finestre vere di Trova con i numeri di Moto da regolare, senza installare niente.
// Si apre con tools/zona.ps1. I valori restano in bin\zona.txt; quelli scelti si copiano in Moto (src/Vetrata.cs).
using System;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Threading;

static class Zona
{
    static readonly string file = Path.Combine(AppDomain.CurrentDomain.BaseDirectory, "zona.txt");
    static readonly string[] voci = { "Entra|Entrata|200|1200|ms", "Esce|Uscita|100|700|ms", "Cascata|Distanza tra i pezzi|0|120|ms", "Rimbalzo|Rimbalzo|0|0.5|" };
    static readonly string[] menu = { "Start", "Sinistra", "Destra" };

    // chiave = «Start.Entra»
    static object Di(string chiave) { return typeof(Moto).GetField(chiave.Split('.')[0]).GetValue(null); }
    static double Leggi(string chiave) { return (double)typeof(Moto).GetField(chiave.Split('.')[1]).GetValue(Di(chiave)); }
    static void Scrivi(string chiave, double v) { typeof(Moto).GetField(chiave.Split('.')[1]).SetValue(Di(chiave), v); }

    // Nome, valore e cursore uno sotto l'altro.
    static Slider Cursore(Panel dove, string nome, double da, double a, string unita, double vale, Action<double> cambia)
    {
        var riga = new DockPanel();
        var testo = new TextBlock();
        DockPanel.SetDock(testo, Dock.Right);
        riga.Children.Add(testo);
        riga.Children.Add(new TextBlock { Text = nome });
        var c = new Slider { Minimum = da, Maximum = a, TickFrequency = a <= 1 ? 0.01 : a < 10 ? 1 : 10, IsSnapToTickEnabled = true, Margin = new Thickness(0, 2, 0, 12) };
        System.Windows.Automation.AutomationProperties.SetName(c, nome);
        Action scrivi = () => testo.Text = a <= 1 ? Math.Round(c.Value * 100) + "%" : Math.Round(c.Value) + " " + unita;
        c.Value = vale;
        scrivi();
        c.ValueChanged += (s, e) => { cambia(Math.Round(c.Value, 2)); scrivi(); };
        dove.Children.Add(riga);
        dove.Children.Add(c);
        return c;
    }

    [STAThread]
    static void Main()
    {
        // Spotify cambia chiave a ogni rinnovo: due Trova insieme se la ruberebbero, e resterebbe scollegato. Qui è spento.
        typeof(Spotify).GetField("app", BindingFlags.NonPublic | BindingFlags.Static).SetValue(null, "");
        if (Spotify.Pronto) throw new InvalidOperationException("Spotify non si è spento");

        try { Personale.Carica(); } catch (Exception e) { Console.WriteLine(e.Message); }
        var prima = menu.SelectMany(m => voci.Select(v => m + "." + v.Split('|')[0])).ToDictionary(k => k, Leggi);
        if (File.Exists(file))
            foreach (var r in File.ReadAllLines(file).Select(r => r.Split('='))) if (r.Length == 2 && prima.ContainsKey(r[0])) Scrivi(r[0], double.Parse(r[1], CultureInfo.InvariantCulture));

        var app = new Application();
        app.DispatcherUnhandledException += (s, e) => { Console.WriteLine(e.Exception); e.Handled = true; };
        var start = new Finestra();
        var sinistra = new Sinistra();
        var oggi = new Oggi();

        var foglio = new StackPanel { Margin = new Thickness(22) };
        var w = new Window { Title = "Trova, zona di prova", Content = foglio, Width = 430, SizeToContent = SizeToContent.Height, ResizeMode = ResizeMode.NoResize, FontSize = 14, WindowStartupLocation = WindowStartupLocation.CenterScreen };
        foglio.Children.Add(new TextBlock { Text = "Ogni menu ha i suoi valori. Apri, poi clicca fuori per vederlo uscire.", TextWrapping = TextWrapping.Wrap, Margin = new Thickness(0, 0, 0, 12) });
        var schede = new TabControl { IsEnabled = false, Margin = new Thickness(0, 0, 0, 14) };
        foreach (var m in menu)
        {
            var nome = m;
            var p = new StackPanel { Margin = new Thickness(14) };
            var apri = new Button { Content = "Apri " + nome, Padding = new Thickness(16, 8, 16, 8), Margin = new Thickness(0, 0, 0, 14) };
            apri.Click += (s, e) => { if (nome == "Start") start.DalPulsante(); else if (nome == "Destra") oggi.Alterna(); else sinistra.Alterna(); };
            p.Children.Add(apri);
            var cursori = voci.Select(v =>
            {
                var q = v.Split('|');
                var chiave = nome + "." + q[0];
                return new { chiave, c = Cursore(p, q[1], double.Parse(q[2], CultureInfo.InvariantCulture), double.Parse(q[3], CultureInfo.InvariantCulture), q[4], Leggi(chiave), x =>
                {
                    Scrivi(chiave, x);
                    File.WriteAllLines(file, prima.Keys.Select(k => k + "=" + Leggi(k).ToString(CultureInfo.InvariantCulture)));
                }) };
            }).ToList();
            var torna = new Button { Content = "Valori di partenza", Padding = new Thickness(12, 6, 12, 6), HorizontalAlignment = HorizontalAlignment.Center };
            torna.Click += (s, e) => cursori.ForEach(x => x.c.Value = prima[x.chiave]);
            p.Children.Add(torna);
            schede.Items.Add(new TabItem { Header = nome, Content = p, Padding = new Thickness(16, 6, 16, 6) });
        }
        foglio.Children.Add(schede);
        Cursore(foglio, "Rallentatore, per tutti (solo per guardare)", 1, 8, "volte", 1, x => Moto.Lento = x);

        w.Closed += (s, e) => app.Shutdown();
        w.Show();
        w.Dispatcher.BeginInvoke(new Action(() => { sinistra.Prepara(); oggi.Prepara(); start.Prepara(); schede.IsEnabled = true; }), DispatcherPriority.ApplicationIdle);
        app.Run();
    }
}
