// I pannelli che si aprono dalla barra. Finestre create una volta sola e tenute pronte: all'apertura mostrano l'ultimo stato
// conosciuto e poi si aggiornano. Mentre sono chiusi non fanno niente.
using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Threading;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Interop;
using System.Windows.Markup;
using System.Windows.Media;
using System.Windows.Threading;
using Microsoft.Win32;

// Scrive solo l'ultimo valore: trascinando un cursore ne arrivano decine, e i driver sono lenti.
class UltimoValore
{
    readonly Action<int> scrivi;
    int? vale;
    bool gira;
    public UltimoValore(Action<int> scrivi) { this.scrivi = scrivi; }

    public void Metti(int v)
    {
        lock (this) { vale = v; if (gira) return; gira = true; }
        ThreadPool.QueueUserWorkItem(x =>
        {
            for (; ; )
            {
                int ora;
                lock (this) { if (vale == null) { gira = false; return; } ora = vale.Value; vale = null; }
                try { scrivi(ora); } catch (COMException) { }
            }
        });
    }
}

abstract class Pannello : Vetrata
{
    [DllImport("user32.dll")] static extern bool SetForegroundWindow(IntPtr h);

    delegate IntPtr Gancio(int codice, IntPtr w, IntPtr l);
    [DllImport("user32.dll")] static extern IntPtr SetWindowsHookEx(int tipo, Gancio g, IntPtr modulo, int filo);
    [DllImport("user32.dll")] static extern bool UnhookWindowsHookEx(IntPtr h);
    [DllImport("user32.dll")] static extern IntPtr CallNextHookEx(IntPtr h, int codice, IntPtr w, IntPtr l);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] static extern IntPtr GetModuleHandle(string n);
    readonly Gancio gancio;             // tenuto qui, o il raccoglitore di memoria lo butta
    IntPtr mouse;

    readonly bool aDestra;
    readonly DispatcherTimer battito = new DispatcherTimer { Interval = TimeSpan.FromSeconds(1) };
    DateTime chiuso;
    protected string parte = "";        // l'elenco aperto dentro il pannello, "" = nessuno
    protected Pannello(string nome, bool aDestra) : base(nome, aDestra ? Moto.Destra : Moto.Sinistra)
    {
        this.aDestra = aDestra;
        gancio = Topo;
        W.Deactivated += (s, e) => { if (Aperta && !Resta) { chiuso = DateTime.Now; Esci(); } };
        W.Closing += (s, e) => { e.Cancel = true; Chiudi(); };
        W.PreviewKeyDown += (s, e) => { if (e.Key == System.Windows.Input.Key.Escape) Esci(); };
        battito.Tick += (s, e) => Batti();
    }

    // La colonna entra intera dal suo lato; le schede crescono da quel lato, una dopo l'altra: spostarle le farebbe uscire dal vetro.
    protected abstract Panel Schede { get; }
    protected override IEnumerable<Pezzo> Pezzi()
    {
        var verso = aDestra ? 1 : -1;
        yield return new Pezzo { Cosa = vetri[0], Da = new Vector(verso * (vetri[0].ActualWidth + 40), 0), Vetro = true };
        var turno = 1;
        foreach (FrameworkElement s in Schede.Children) yield return new Pezzo { Cosa = s, Scala = 0.65, Perno = new Point(aDestra ? 1 : 0, 0.5), Turno = turno++ };
    }

    protected override void Posto()
    {
        var area = SystemParameters.WorkArea;
        W.Left = aDestra ? area.Right - W.ActualWidth + Orlo : area.Left - Orlo;
        W.Top = area.Top - Orlo;
        radice.Height = (area.Height - 24) / Scala;       // una colonna alta quanto lo schermo libero, 12 di aria sopra e sotto
        Posa();
    }

    // I pulsanti della barra dallo stesso lato aprono la stessa colonna: uno qualsiasi apre, uno qualsiasi chiude.
    public void Alterna()
    {
        // Il clic sulla barra toglie il primo piano e chiude; poi arriva qui: voleva chiudere, non va riaperta.
        if (Aperta || DateTime.Now - chiuso < TimeSpan.FromMilliseconds(400)) { Esci(); chiuso = DateTime.MinValue; return; }
        Mostra(Aggiorna);               // è già disegnato; i dati nuovi quando è entrato
        Prima();
        battito.Start();
        if (mouse == IntPtr.Zero) mouse = SetWindowsHookEx(14 /* WH_MOUSE_LL */, gancio, GetModuleHandle(null), 0);
        W.Activate();
        SetForegroundWindow(new WindowInteropHelper(W).Handle);
    }

    public void Chiudi() { Via(false); }
    void Esci() { Via(true); }

    void Via(bool piano)
    {
        if (!Aperta) return;
        battito.Stop();
        if (mouse != IntPtr.Zero) { UnhookWindowsHookEx(mouse); mouse = IntPtr.Zero; }
        Nascondi(piano, Pulito);
    }

    // Un clic fuori dai vetri chiude sempre, anche se Windows non ci ha dato il primo piano. Il gancio vive solo a pannello aperto.
    IntPtr Topo(int codice, IntPtr w, IntPtr l)
    {
        var cosa = w.ToInt32();
        if (codice >= 0 && Aperta && !Resta && !nelMenu && (cosa == 0x201 || cosa == 0x204 || cosa == 0x207))
        {
            var p = new Point(Marshal.ReadInt32(l), Marshal.ReadInt32(l, 4));
            if (!SulVetro(p))
                W.Dispatcher.BeginInvoke(new Action(() => { if (Aperta) { chiuso = DateTime.Now; Esci(); } }), DispatcherPriority.Send);
        }
        return CallNextHookEx(IntPtr.Zero, codice, w, l);
    }

    protected bool nelMenu;                     // c'è un menu del tasto destro aperto: può uscire dal vetro, e un clic lì non è «fuori»
    protected virtual bool Resta { get { return false; } }      // aperto anche se si lavora altrove
    protected virtual void Pulito() { }         // appena chiuso: torna alla prima pagina, così è pronta
    protected virtual void Prima() { }          // subito, prima di mostrarsi: solo cose già in memoria
    protected virtual void Batti() { }          // ogni secondo, solo da aperto

    // Fuori dal filo della finestra e poi di nuovo dentro.
    protected async void Fuori<T>(Func<T> chiedi, Action<T> mostra) { mostra(await Task.Run(chiedi)); }

    protected Button Tasto(string testo, Action quando, string suggerimento = null)
    {
        var b = new Button { Content = testo, Style = Stile("Tasto"), ToolTip = suggerimento };
        System.Windows.Automation.AutomationProperties.SetName(b, testo);
        b.Click += (s, e) => quando();
        return b;
    }

    protected Button RigaTasto(string segno, string testo, string destra, bool accesa, Action quando)
    {
        var d = new DockPanel();
        d.Children.Add(new TextBlock { Text = segno, Style = Stile("Segno"), Width = 24 });
        if (destra != null)
        {
            var t = new TextBlock { Text = destra, Style = Stile("Piccolo"), VerticalAlignment = VerticalAlignment.Center };
            DockPanel.SetDock(t, Dock.Right);
            d.Children.Add(t);
        }
        d.Children.Add(new TextBlock { Text = testo, Margin = new Thickness(8, 0, 8, 0), VerticalAlignment = VerticalAlignment.Center, TextTrimming = TextTrimming.CharacterEllipsis });
        var b = new Button { Content = d, Style = Stile("Riga"), Tag = accesa ? "si" : null };
        System.Windows.Automation.AutomationProperties.SetName(b, destra == null ? testo : testo + ", " + destra);
        b.Click += (s, e) => quando();
        return b;
    }

    protected void Clic(string nome, Action fai) { Trova<Button>(nome).Click += (s, e) => fai(); }

    // Una scheda cambia altezza: da dov'è adesso, senza salti se si preme di nuovo a metà strada.
    protected static void Allarga(FrameworkElement cosa, double a, bool anima)
    {
        var da = cosa.ActualHeight;
        cosa.BeginAnimation(FrameworkElement.HeightProperty, null);
        cosa.Height = a;
        if (anima && da != a && SystemParameters.ClientAreaAnimation)
            cosa.BeginAnimation(FrameworkElement.HeightProperty, new System.Windows.Media.Animation.DoubleAnimation(da, a, TimeSpan.FromMilliseconds(230)) { FillBehavior = System.Windows.Media.Animation.FillBehavior.Stop, EasingFunction = new System.Windows.Media.Animation.CubicEase() });
    }

    // Campo per password e link segreti: quello che scrivi non si vede.
    protected Border Segreto(string nome, out PasswordBox p)
    {
        p = new PasswordBox { Background = Brushes.Transparent, BorderThickness = new Thickness(0), FontSize = 14, VerticalContentAlignment = VerticalAlignment.Center };
        p.SetResourceReference(Control.ForegroundProperty, "Testo");
        p.SetResourceReference(PasswordBox.CaretBrushProperty, "Testo");
        System.Windows.Automation.AutomationProperties.SetName(p, nome);
        var b = new Border { CornerRadius = new CornerRadius(11), Height = 40, Padding = new Thickness(14, 0, 14, 0), Child = p };
        b.SetResourceReference(Border.BackgroundProperty, "Fondo");
        return b;
    }
}

class Sinistra : Pannello
{
    readonly Slider volume, luce;
    readonly UltimoValore scriviVolume = new UltimoValore(v => Suono.Metti(v / 100f)), scriviLuce = new UltimoValore(Schermo.Metti);
    bool leggendo;              // i cursori si muovono da soli: non è l'utente
    bool muto;
    int modo = -1, giro;
    bool? wifi, blue;
    readonly Dischi dischi = new Dischi();
    readonly Onda onda = new Onda();
    readonly DispatcherTimer suono = new DispatcherTimer(DispatcherPriority.Render) { Interval = TimeSpan.FromMilliseconds(66) };
    readonly DispatcherTimer zitto = new DispatcherTimer { Interval = TimeSpan.FromSeconds(6) };
    readonly Brush senzaDisco = new LinearGradientBrush(Color.FromRgb(0x0F, 0x5F, 0xB8), Color.FromRgb(0x0B, 0x17, 0x30), 65);
    Brano brano;
    readonly List<Traccia> visti = new List<Traccia>();             // i brani passati mentre Trova guardava
    List<Traccia> dopo = new List<Traccia>(), sentiti = new List<Traccia>();    // da Spotify
    double forza;
    const string AppSpotify = "shell:AppsFolder\\SpotifyAB.SpotifyMusic_zpdnekdrzrea0!Spotify";

    // Le schede dall'alto in basso e quanto sono alte a riposo; 0 = prende lo spazio che resta.
    static readonly KeyValuePair<string, double>[] schede = new[] { "Suona 0", "Reti 58", "Audio 116", "Schermo 46", "Pc 92", "App 80" }
        .Select(s => new KeyValuePair<string, double>(s.Split(' ')[0], double.Parse(s.Split(' ')[1]))).ToArray();
    const double Chiusa = 46, Aria = 8;

    protected override Panel Schede { get { return (Panel)Trova<Border>("Suona").Parent; } }

    public Sinistra() : base("Sinistra", false)
    {
        SempreScure("Suona");
        Pagine("Messaggio");
        Trova<Border>("Dischi").Child = dischi.Vista;
        Trova<Border>("Suona").Background = senzaDisco;
        Trova<Border>("Onda").Child = onda;
        zitto.Tick += (s, e) => Di("");
        suono.Tick += (s, e) =>
        {
            var ora = Math.Sqrt(Suono.Forza());                 // la radice avvicina alla forza che si sente
            forza = ora > forza ? ora : forza * 0.82;           // sale di colpo, scende piano
            onda.Batti(forza);
        };
        volume = Trova<Slider>("Volume");
        luce = Trova<Slider>("Luce");
        volume.ValueChanged += (s, e) =>
        {
            Trova<TextBlock>("VolumeNumero").Text = ((int)volume.Value).ToString();
            Trova<TextBlock>("AudioVal").Text = "Volume " + (int)volume.Value;
            if (leggendo) return;
            muto = volume.Value < 1;
            SegnoVolume();
            scriviVolume.Metti((int)volume.Value);
        };
        luce.ValueChanged += (s, e) =>
        {
            Trova<TextBlock>("LuceNumero").Text = ((int)luce.Value).ToString();
            if (!leggendo) scriviLuce.Metti((int)luce.Value);
        };
        volume.MouseWheel += (s, e) => volume.Value += e.Delta > 0 ? 2 : -2;
        luce.MouseWheel += (s, e) => luce.Value += e.Delta > 0 ? 5 : -5;

        Clic("Muto", () => { muto = !muto; SegnoVolume(); var m = muto; Task.Run(() => Suono.Muto(m)); });
        foreach (var a in new[] { "SuonaApri Suona", "SuonaMiniApri Suona", "WifiApri Rete", "BlueApri Blue", "AudioApri Audio", "SchermoApri Schermo", "SoleApri Schermo", "PcApri Pc", "PcMiniApri Pc", "AppApri App" })
        {
            var quale = a.Split(' ')[1];
            Clic(a.Split(' ')[0], () => Accanto(parte == quale ? "" : quale));
        }
        // I comandi rapidi di Windows. I primi quattro si accendono qui, gli altri aprono la finestra di Windows.
        Comando("Aereo", "\uE709", "Modalità aereo: spegne Wi-Fi e Bluetooth", async si => { var fatto = await Comandi.MettiAereo(si); Aggiorna(); return fatto; });
        Comando("Luce calda", "\uE708", "Luce calda: meno blu, per la sera", si => Task.Run(() => Comandi.MettiCalda(si)));
        Comando("Rotazione", "\uE755", "Blocca la rotazione dello schermo", si => Task.Run(() => Comandi.Blocca(si)));
        Comando("Hotspot", "\uE704", "Hotspot: divide internet con altri dispositivi", Comandi.MettiHotspot);
        Comando("Trasmetti", "\uEC15", "Trasmetti lo schermo senza fili", null, "ms-settings-connectabledevices:devicediscovery");
        Comando("Proietta", "\uEBC6", "Proietta su un altro schermo", null, System.IO.Path.Combine(Environment.SystemDirectory, "DisplaySwitch.exe"));
        Comando("Condividi", "\uE72D", "Condivisione con i PC vicini", null, "ms-settings:crossdevice");
        Comando("Accessibilità", "\uE776", "Lente, contrasto, sottotitoli", null, "ms-settings:easeofaccess");
        var risparmio = Trova<Button>("Risparmio");
        foreach (var b in new[] { Trova<Button>("TemaChiaro"), Trova<Button>("TemaScuro") }) Smussa(b);
        risparmio.Click += async (s, e) =>
        {
            if (cambia) return;
            if (Energia.Collegato) { ScuotiPila(); Di("Con il caricatore collegato Windows non lo accende da qui"); return; }
            vuole = !Energia.Risparmio();
            cambia = true;
            SegnaPila(Energia.Percento, false, false, vuole);           // prima si vede, poi si fa
            var fatto = await Task.Run(() => Energia.MettiRisparmio(vuole));
            cambia = false;
            if (!fatto) Di("Windows non lo permette");
            SegnaBatteria();
        };
        var gonfia = (ScaleTransform)((TransformGroup)Trova<FrameworkElement>("PilaDisegno").RenderTransform).Children[0];
        risparmio.MouseEnter += (s, e) => Cresci(gonfia, 1.07, 250, 0.15);
        risparmio.MouseLeave += (s, e) => Cresci(gonfia, 1, 250, 0.15);
        Clic("TemaChiaro", () => { Tema.Metti(true); Tinte(true); });
        Clic("TemaScuro", () => { Tema.Metti(false); Tinte(false); });
        Clic("WifiAcceso", () => CambiaRadio(false));
        Clic("BlueAcceso", () => CambiaRadio(true));
        Clic("Indietro", () => Comanda(-1));
        Clic("Avanti", () => Comanda(1));
        foreach (var p in new[] { "Play", "PlayMini" }) Clic(p, () => { if (brano == null) Vai(AppSpotify); else Comanda(0); });
        Trova<Border>("DiscoPrima").MouseLeftButtonUp += (s, e) => Comanda(-1);
        Trova<Border>("DiscoDopo").MouseLeftButtonUp += (s, e) => Comanda(1);

        Trova<TextBlock>("Batteria").MouseLeftButtonUp += (s, e) => Accanto(parte == "Pc" ? "" : "Pc");
        var modi = Trova<Panel>("Modi");
        foreach (var m in new[] { "Efficiente|Batteria più lunga, PC più lento", "Bilanciata|Decide Windows", "Prestazioni|PC più pronto, batteria più corta" })
        {
            var i = modi.Children.Count;
            var b = Tasto(m.Split('|')[0], () => { modo = i; SegnaModo(); Task.Run(() => Energia.Metti(i)); }, m.Split('|')[1]);
            b.Height = 26; Smussa(b); b.FontSize = 11; b.Padding = new Thickness(9, 0, 9, 0);
            modi.Children.Add(b);
        }

        Trova<FrameworkElement>("Avanza").MouseLeftButtonUp += async (s, e) =>
        {
            var r = Trova<FrameworkElement>("Righello");
            var x = Math.Max(0, Math.Min(1, e.GetPosition(r).X / r.ActualWidth));
            if (brano == null || brano.Durata <= TimeSpan.Zero) return;
            try { await Musica.Salta(TimeSpan.FromTicks((long)(brano.Durata.Ticks * x))); await Task.Delay(250); await LeggiMusica(); }
            catch (Exception errore) { Di(errore.Message); }
        };
        // Da chiusa guarda ogni tanto che brano c'è: così sa qual era quello di prima, e aprendo è già giusto.
        var intanto = new DispatcherTimer { Interval = TimeSpan.FromSeconds(20) };
        intanto.Tick += async (s, e) => { if (!Aperta) try { await LeggiMusica(); } catch (Exception) { } };     // si riprova tra poco
        intanto.Start();
    }

    // Apre una scheda (o le chiude tutte con ""): quella si allarga, le altre si stringono.
    public void Accanto(string quale)
    {
        parte = quale;
        scrive = false;
        Di("");
        Misura(true);
        if (quale == "Suona") Brani();
        else if (quale == "Rete") { LeggiReti(); Task.Run((Action)WiFi.Cerca).Forget(); }
        else if (quale == "Blue") ElencoBlue();
        else if (quale == "Audio") LeggiUscite();
        else if (quale == "Pc") LeggiPesi();
        else if (quale == "Schermo") LeggiComandi();
        else if (quale == "App") LeggiSfondo();
    }

    // I pulsanti bassi: lo stesso smusso, in proporzione.
    static void Smussa(Button b) { b.SetValue(Border.CornerRadiusProperty, new CornerRadius(Math.Round(b.Height * 0.3))); }

    bool cambia, vuole;     // il risparmio sta cambiando: per un attimo Windows dice ancora quello di prima
    readonly Dictionary<string, Button> comandi = new Dictionary<string, Button>();

    // Un cerchio con il nome sotto. «metti» lo accende o lo spegne; senza, apre qualcosa di Windows.
    void Comando(string nome, string segno, string spiega, Func<bool, Task<bool>> metti, string apre = null)
    {
        var b = new Button { Style = Stile("Icona"), Width = 36, Height = 36, Content = segno, ToolTip = spiega };
        b.SetResourceReference(Control.BackgroundProperty, "Fondo");
        System.Windows.Automation.AutomationProperties.SetName(b, nome);
        b.Click += async (s, e) =>
        {
            if (metti == null) { Vai(apre); return; }
            var si = b.Tag == null;
            b.Tag = si ? "si" : null;           // prima si vede, poi si fa
            b.IsHitTestVisible = false;
            var fatto = false;
            try { fatto = await metti(si); }
            catch (Exception) { }               // il messaggio di Windows qui è in codice: lo dice la riga sotto
            b.IsHitTestVisible = true;
            if (fatto) return;
            b.Tag = si ? null : "si";
            Di("Windows non lo permette");
        };
        comandi[nome] = b;
        var testo = new TextBlock { Text = nome, FontSize = 11, HorizontalAlignment = HorizontalAlignment.Center, Margin = new Thickness(0, 2, 0, 3) };
        testo.SetResourceReference(TextBlock.ForegroundProperty, "Testo");
        Trova<Panel>("Comandi").Children.Add(new StackPanel { Children = { b, testo } });
    }

    // Solo quando si apre la scheda: non cambiano da soli.
    void LeggiComandi()
    {
        Fuori(async () => new Dictionary<string, bool> { { "Aereo", await Comandi.Aereo() }, { "Luce calda", Comandi.Calda() }, { "Rotazione", Comandi.Bloccata() }, { "Hotspot", Comandi.Hotspot() } },
            async letti => { try { foreach (var c in await letti) comandi[c.Key].Tag = c.Value ? "si" : null; } catch (Exception e) { Di(e.Message); } });
    }

    static string Scheda(string parte) { return parte == "Rete" || parte == "Blue" ? "Reti" : parte; }

    void Misura(bool anima)
    {
        var aperta = Scheda(parte);
        var tutto = radice.Height - 28 - Aria * (schede.Length - 1);
        if (double.IsNaN(tutto)) return;            // non ancora sullo schermo: ci pensa Posto
        var musica = tutto - schede.Sum(s => s.Value);
        Trova<FrameworkElement>("SuonaGrande").Height = musica;
        var alte = schede.ToDictionary(s => s.Key, s => s.Value);
        if (aperta.Length > 0)
        {
            // Dove ci sta, le icone delle app restano in vista; con lo schermo aperto resta intera la musica.
            foreach (var s in schede) alte[s.Key] = s.Key == aperta ? aperta == "Schermo" ? 208 : 0 : s.Key == "App" && aperta != "Schermo" && aperta != "Suona" ? s.Value : s.Key == "Suona" && aperta == "Schermo" ? 0 : Chiusa;
        }
        var resta = tutto - alte.Values.Sum();
        foreach (var s in schede)
        {
            var c = Trova<FrameworkElement>(s.Key);
            Allarga(c, alte[s.Key] == 0 ? resta : alte[s.Key], anima);
        }
        var mini = aperta.Length > 0 && aperta != "Suona" && aperta != "Schermo";
        Mostrala("SuonaMini", mini);
        Trova<FrameworkElement>("SuonaGrande").Visibility = mini ? Visibility.Hidden : Visibility.Visible;
        Trova<FrameworkElement>("Tessere").Height = aperta.Length > 0 ? Chiusa : 58;
        Mostrala("WifiStato", aperta.Length == 0);
        Mostrala("BlueStato", aperta.Length == 0);
        Mostrala("AudioVal", aperta.Length > 0 && aperta != "Audio");
        foreach (var n in new[] { "RigaVolume", "Uscite" }) Mostrala(n, aperta.Length == 0 || aperta == "Audio");      // chiusa, non deve spuntare il cursore
        Mostrala("PcGrande", aperta.Length == 0 || aperta == "Pc");
        Mostrala("PcMiniApri", aperta.Length > 0 && aperta != "Pc");
        Mostrala("AppIcone", aperta != "App");
        Mostrala("ScorriApp", aperta == "App");         // altrimenti la prima riga spunta sotto le icone
        if (aperta == "Suona") Trova<FrameworkElement>("ScorriSuona").Height = Math.Max(0, resta - musica - 6);
        if (aperta == "Reti") { Trova<FrameworkElement>("ScorriReti").Height = resta - Chiusa - 22; Mostrala("ListaReti", parte == "Rete"); Mostrala("ListaBlue", parte == "Blue"); }
        if (aperta == "App") Trova<FrameworkElement>("ScorriApp").Height = resta - 50;
        foreach (var a in new[] { "SuonaApri Suona", "WifiApri Rete", "BlueApri Blue", "AudioApri Audio", "SchermoApri Schermo", "PcApri Pc", "AppApri App" }) Trova<Button>(a.Split(' ')[0]).Tag = parte == a.Split(' ')[1] ? "si" : null;
        foreach (var p in Trova<Panel>("Modi").Children.OfType<Button>().Concat(comandi.Values).Concat(new[] { Trova<Button>("TemaChiaro"), Trova<Button>("TemaScuro") })) p.IsTabStop = aperta == "Pc" || aperta == "Schermo";      // Tab non finisce su cose tagliate via
    }

    protected override void Posto() { base.Posto(); Misura(false); }

    void Mostrala(string nome, bool si) { Trova<FrameworkElement>(nome).Visibility = si ? Visibility.Visible : Visibility.Collapsed; }

    void Nome(string quale, string testo) { Trova<TextBlock>(quale + "Nome").Text = testo; }

    void Di(string cosa)
    {
        zitto.Stop();
        Trova<TextBlock>("MessaggioTesto").Text = cosa;
        Mostrala("Messaggio", cosa.Length > 0);
        if (cosa.Length > 0) zitto.Start();
    }

    protected override void Tinte(bool chiaro)
    {
        base.Tinte(chiaro);
        Trova<Button>("TemaChiaro").Tag = chiaro ? "si" : null;
        Trova<Button>("TemaScuro").Tag = chiaro ? null : "si";
        if (pila.Length > 0) SegnaBatteria();       // i suoi colori non cambiano da soli
    }

    protected override void Pulito() { suono.Stop(); scrive = false; parte = ""; Di(""); Misura(false); }

    // L'onda lavora solo se qualcosa suona e il pannello si vede.
    void Suona()
    {
        var si = Aperta && brano != null && brano.Suona;
        if (si == suono.IsEnabled) return;
        if (si) suono.Start(); else { suono.Stop(); forza = 0; for (var i = 0; i < 13; i++) onda.Batti(0); }
    }

    void Vai(string dove) { Chiudi(); Shell.Apri(dove); }

    void SegnoVolume()
    {
        var v = volume.Value;
        Trova<Button>("Muto").Content = muto ? "\uE74F" : v < 1 ? "\uE992" : v < 34 ? "\uE993" : v < 67 ? "\uE994" : "\uE995";
    }

    void SegnaModo()
    {
        var modi = Trova<Panel>("Modi").Children;
        for (var i = 0; i < modi.Count; i++) ((Button)modi[i]).Tag = i == modo ? "si" : null;
    }

    public void CambiaRadio(bool bluetooth) { Radio(bluetooth, (bluetooth ? blue : wifi) != true); }

    async void Radio(bool bluetooth, bool accesa)
    {
        SegnaRadio(bluetooth, accesa);          // prima si vede, poi si fa
        var fatto = false;
        try { fatto = await RadioPc.Metti(bluetooth, accesa); }
        catch (Exception e) { Di(e.Message); }
        if (!fatto) { SegnaRadio(bluetooth, !accesa); Di("Windows non lo permette"); }
        else Aggiorna();
    }

    void SegnaRadio(bool bluetooth, bool? accesa)
    {
        if (bluetooth) blue = accesa; else wifi = accesa;
        if (bluetooth && accesa != true) Trova<Panel>("ListaBlue").Children.Clear();
        if (accesa != true) Nome(bluetooth ? "Blue" : "Wifi", accesa == null ? "Non c'è" : bluetooth ? "Bluetooth spento" : "Wi-Fi spento");
        Trova<Button>(bluetooth ? "BlueAcceso" : "WifiAcceso").Tag = accesa == true ? "si" : null;
        if (accesa != true) Trova<TextBlock>(bluetooth ? "BlueStato" : "WifiStato").Text = accesa == null ? "" : "Spento";
    }

    async void Comanda(int cosa)
    {
        try { await Musica.Comanda(cosa); await Task.Delay(250); await LeggiMusica(); }
        catch (Exception e) { Di(e.Message); }
    }

    async Task LeggiMusica()
    {
        var b = await Musica.Leggi(brano);
        var nuovo = b == null ? brano != null : brano == null || brano.Titolo != b.Titolo || brano.Artista != b.Artista;
        var copertina = b == null ? null : b.Copertina;
        var prima = brano;
        brano = b;
        if (nuovo || (prima != null && prima.Copertina != copertina))
        {
            if (nuovo && prima != null) { visti.Insert(0, new Traccia { Titolo = prima.Titolo, Artista = prima.Artista, Copertina = prima.Copertina }); if (visti.Count > 12) visti.RemoveAt(12); }
            dischi.Nuovo(copertina, nuovo && b != null && prima != null);
            Trova<Border>("Suona").Background = copertina == null ? senzaDisco : new ImageBrush(Vetro.Copertina(copertina)) { Stretch = Stretch.UniformToFill };
            if (nuovo) dopo = new List<Traccia>();
            Lati();
        }
        foreach (var t in new[] { "Titolo", "TitoloMini" }) Trova<TextBlock>(t).Text = b == null ? "Metti un po' di musica" : b.Titolo;
        foreach (var t in new[] { "Artista", "ArtistaMini" }) Trova<TextBlock>(t).Text = b == null ? "" : b.Artista;
        foreach (var t in new[] { "Play", "PlayMini" }) Trova<Button>(t).Content = b != null && b.Suona ? "\uF8AE" : "\uF5B0";
        Avanza();
        Suona();
        if (nuovo) LeggiCoda();
    }

    // Il brano prima e quello dopo, ai lati del disco grande.
    void Lati()
    {
        var p = visti.Count > 0 ? visti[0] : sentiti.FirstOrDefault(t => brano == null || t.Titolo != brano.Titolo);
        var d = dopo.FirstOrDefault();
        dischi.Lati(p == null ? null : p.Copertina, d == null ? null : d.Copertina);
        if (parte == "Suona") Brani();
    }

    async void LeggiCoda()
    {
        if (brano == null || !brano.DaSpotify || !Spotify.Collegato) return;
        var per = brano.Titolo;
        await Task.Delay(900);          // Spotify aggiorna la coda un attimo dopo aver cambiato brano
        if (brano == null || brano.Titolo != per) return;
        try
        {
            var x = await Task.Run(() => new { dopo = Spotify.Dopo(10), prima = Spotify.Prima(8) });
            if (brano == null || brano.Titolo != per) return;
            dopo = x.dopo;
            sentiti = x.prima;
            Lati();
        }
        catch (Exception e) { if (parte == "Suona") Di("Spotify non risponde: " + e.Message); }
    }

    void Brani()
    {
        var posto = Trova<Panel>("Sentiti").Children;
        posto.Clear();
        Action<string> titolo = t => posto.Add(new TextBlock { Text = t, Margin = new Thickness(10, 6, 0, 3) });
        if (!Spotify.Collegato && Spotify.Pronto) posto.Add(RigaTasto("\uE71B", "Collega Spotify: vedrai i prossimi brani", null, false, CollegaSpotify));
        else if (brano != null && !brano.DaSpotify && Spotify.Collegato) posto.Add(new TextBlock { Text = "I prossimi si vedono quando suona Spotify", Style = Stile("Piccolo"), Margin = new Thickness(10, 6, 0, 3) });
        if (dopo.Count > 0) titolo("Dopo questa");
        for (var i = 0; i < dopo.Count; i++) { var salti = i + 1; posto.Add(RigaBrano(dopo[i], () => Salta(salti))); }
        var gia = sentiti.Count > visti.Count ? sentiti : visti;
        if (gia.Count > 0) titolo("Sentiti prima");
        foreach (var t in gia) posto.Add(RigaBrano(t, null));
        if (posto.Count == 0) titolo("Qui compaiono i brani che senti");
    }

    UIElement RigaBrano(Traccia t, Action quando)
    {
        var d = new DockPanel();
        var foto = new Border { Width = 32, Height = 32, CornerRadius = new CornerRadius(8), Margin = new Thickness(0, 0, 12, 0), Background = t.Copertina == null ? senzaDisco : new ImageBrush(t.Copertina) { Stretch = Stretch.UniformToFill } };
        d.Children.Add(foto);
        var testi = new StackPanel { VerticalAlignment = VerticalAlignment.Center };
        testi.Children.Add(new TextBlock { Text = t.Titolo, TextTrimming = TextTrimming.CharacterEllipsis });
        testi.Children.Add(new TextBlock { Text = t.Artista, Style = Stile("Piccolo"), Margin = new Thickness(0, -2, 0, 0) });
        d.Children.Add(testi);
        var b = new Button { Content = d, Style = Stile("Riga"), Height = 44, IsHitTestVisible = quando != null, Focusable = quando != null, ToolTip = quando == null ? null : "Vai a questo brano" };
        System.Windows.Automation.AutomationProperties.SetName(b, t.Titolo + ", " + t.Artista);
        if (quando != null) b.Click += (s, e) => quando();
        return b;
    }

    // Per arrivare a un brano in coda si va avanti tante volte: così la coda resta com'è.
    async void Salta(int quanti)
    {
        try { for (var i = 0; i < quanti; i++) { await Musica.Comanda(1); await Task.Delay(300); } await LeggiMusica(); }
        catch (Exception e) { Di(e.Message); }
    }

    async void CollegaSpotify()
    {
        Chiudi();
        try { await Task.Run(() => Spotify.Collega(Shell.Apri)); LeggiCoda(); }
        catch (Exception e) { Di("Spotify non collegato: " + e.Message); }
    }

    void Avanza()
    {
        var si = brano != null && brano.Durata > TimeSpan.Zero;
        Trova<FrameworkElement>("Avanza").Visibility = si ? Visibility.Visible : Visibility.Hidden;
        if (!si) return;
        var quota = brano.Adesso.TotalSeconds / brano.Durata.TotalSeconds;
        Trova<ColumnDefinition>("Passato").Width = new GridLength(quota, GridUnitType.Star);
        Trova<ColumnDefinition>("Manca").Width = new GridLength(1 - quota, GridUnitType.Star);
        Trova<TextBlock>("PassatoTesto").Text = Minuti(brano.Adesso);
        Trova<TextBlock>("DurataTesto").Text = Minuti(brano.Durata);
    }

    static string Minuti(TimeSpan t) { return (int)t.TotalMinutes + ":" + t.Seconds.ToString("00"); }

    protected override void Prima()
    {
        Di("");
        Suono.Ascolta();
        Suona();
        Avanza();
        Carico.Processore();        // riparte da adesso: tra un secondo dice il carico di questo secondo
    }

    protected override async void Aggiorna()
    {
        LeggiVolume();
        Fuori(Schermo.Luce, l =>
        {
            Trova<FrameworkElement>("RigaLuce").Visibility = l < 0 ? Visibility.Hidden : Visibility.Visible;
            if (l >= 0 && !luce.IsMouseCaptureWithin) Leggi(luce, l);
        });
        SegnaBatteria();
        SegnaCarico();
        // L'elenco delle reti accende l'icona «posizione in uso»: si chiede solo se lo stai guardando.
        if (parte == "Rete") LeggiReti(); else Fuori(RetePc.Mia, SegnaRete);
        LeggiUscite();
        LeggiSfondo();
        try
        {
            SegnaRadio(false, await RadioPc.Accesa(false));
            SegnaRadio(true, await RadioPc.Accesa(true));
            if (blue == true) await LeggiVicini();
            await LeggiMusica();
            if (dopo.Count == 0) LeggiCoda();
        }
        catch (Exception e) { Di(e.Message); }
    }

    protected override async void Batti()
    {
        giro++;
        SegnaCarico();
        SegnaBatteria();
        LeggiVolume();
        Avanza();
        if (parte == "Rete" && giro % 4 == 0) LeggiReti();
        if (parte == "Pc" && giro % 5 == 0) LeggiPesi();
        if (giro % 2 == 0) try { await LeggiMusica(); } catch (Exception e) { Di(e.Message); }
    }

    void SegnaBatteria()
    {
        Fuori(() => new { frase = Energia.Frase(), modo = Energia.Modo(), risparmio = Energia.Risparmio() }, e =>
        {
            var p = Energia.Percento;
            Mostrala("Pila", p >= 0);
            var stato = Energia.Breve(p, Energia.Collegato, Energia.Carica);
            Trova<TextBlock>("BatteriaMini").Text = p < 0 ? "PC" : p + "%, " + stato.ToLower();
            SegnaPila(p, Energia.Collegato, Energia.Carica, cambia ? vuole : e.risparmio);
            Trova<TextBlock>("BatteriaFrase").Text = e.frase == Trova<TextBlock>("BatteriaStato").Text ? "" : e.frase;
            modo = e.modo;
            SegnaModo();
        });
    }

    string pila = "";       // com'è disegnata: si muove solo quando cambia

    // Gialla con la foglia = risparmio, blu con il fulmine = corrente, arancione = poca. La scritta sotto compare solo se serve, e il numero le fa posto.
    void SegnaPila(int percento, bool collegato, bool carica, bool risparmio)
    {
        var nuova = percento + " " + collegato + " " + carica + " " + risparmio + " " + Tema.Chiaro;
        if (nuova == pila || percento < 0) return;
        pila = nuova;
        var ms = Aperta ? 420 : 0;
        Trova<TextBlock>("Batteria").Text = percento + "%";

        var piena = Trova<Border>("PilaPiena");
        var testo = ((SolidColorBrush)W.FindResource("Testo")).Color;
        var colore = risparmio ? (Tema.Chiaro ? Color.FromRgb(0xF5, 0xB8, 0) : Color.FromRgb(0xFF, 0xD2, 0x1F)) : collegato ? ((SolidColorBrush)W.FindResource("Accento")).Color : percento <= 20 ? Color.FromRgb(0xE4, 0x80, 0x38) : testo;
        var bordo = !risparmio ? testo : Tema.Chiaro ? Color.FromRgb(0xB9, 0x80, 0) : colore;      // anche il contorno: con poca carica il giallo dentro è una fettina
        Colora(piena, Border.BackgroundProperty, colore, ms);
        Colora(Trova<Border>("PilaGuscio"), Border.BorderBrushProperty, bordo, ms);
        Colora(Trova<Border>("PilaPunta"), Border.BackgroundProperty, bordo, ms);
        Anima(piena, FrameworkElement.WidthProperty, 43 * Math.Max(0.14, percento / 100.0), ms, new Molla(0.15));

        // I segni stanno in mezzo: scuri o bianchi se il colore arriva fin lì, altrimenti come il testo.
        var sopra = percento < 50 ? bordo : risparmio || !Tema.Chiaro ? Color.FromRgb(0x0F, 0x1B, 0x2A) : Colors.White;
        foreach (var x in new[] { new { nome = "PilaFulmine", si = collegato }, new { nome = "PilaFoglia", si = risparmio && !collegato } })
        {
            var segno = Trova<TextBlock>(x.nome);
            segno.Foreground = new SolidColorBrush(sopra);
            Cresci((ScaleTransform)segno.RenderTransform, x.si ? 1 : 0, x.si ? ms : ms * 0.5, x.si ? 0.4 : 0);
        }

        var sotto = Trova<TextBlock>("BatteriaStato");
        var scritta = Energia.Scritta(percento, collegato, carica, risparmio);
        if (scritta.Length > 0) sotto.Text = scritta;           // sparendo tiene le parole di prima finché non è sfumata
        Anima(sotto, UIElement.OpacityProperty, scritta.Length > 0 ? 1 : 0, ms * 0.5, new System.Windows.Media.Animation.CubicEase());
        Anima((TranslateTransform)sotto.RenderTransform, TranslateTransform.YProperty, scritta.Length > 0 ? 0 : 8, ms, new Molla(0.25));
        Anima((TranslateTransform)Trova<FrameworkElement>("PilaRiga").RenderTransform, TranslateTransform.YProperty, scritta.Length > 0 ? -9 : 0, ms, new Molla(0.25));

        var b = Trova<Button>("Risparmio");
        System.Windows.Automation.AutomationProperties.SetName(b, "Risparmio energetico, " + (risparmio ? "acceso" : "spento"));
        b.ToolTip = risparmio ? "Spegni il risparmio energetico" : "Accendi il risparmio energetico";
    }

    static void Colora(Border b, DependencyProperty dove, Color colore, double ms)
    {
        var tinta = b.GetValue(dove) as SolidColorBrush;
        if (tinta == null || tinta.IsFrozen) b.SetValue(dove, tinta = new SolidColorBrush(colore));
        tinta.BeginAnimation(SolidColorBrush.ColorProperty, new System.Windows.Media.Animation.ColorAnimation(colore, TimeSpan.FromMilliseconds(Moto.Ms(ms * 0.7))));
    }

    static void Cresci(ScaleTransform t, double a, double ms, double rimbalzo)
    {
        foreach (var asse in new[] { ScaleTransform.ScaleXProperty, ScaleTransform.ScaleYProperty }) Anima(t, asse, a, ms, new Molla(rimbalzo));
    }

    // «No»: con il caricatore collegato non si può accendere.
    void ScuotiPila()
    {
        var a = new System.Windows.Media.Animation.DoubleAnimationUsingKeyFrames { Duration = TimeSpan.FromMilliseconds(Moto.Ms(350)) };
        foreach (var x in new[] { -4.0, 4, -2, 0 }) a.KeyFrames.Add(new System.Windows.Media.Animation.EasingDoubleKeyFrame(x));
        ((TransformGroup)Trova<FrameworkElement>("PilaDisegno").RenderTransform).Children[1].BeginAnimation(TranslateTransform.XProperty, a);
    }

    void SegnaCarico()
    {
        int cpu = Carico.Processore(), ram = Carico.Ram();
        Trova<TextBlock>("PcVal").Text = "CPU " + cpu + "  RAM " + ram;
        foreach (var x in new[] { new { n = "Cpu", v = cpu }, new { n = "Ram", v = ram } })
        {
            Trova<TextBlock>(x.n).Text = x.v + "%";
            var barra = Trova<Border>(x.n + "Barra");
            var largo = Math.Max(6, ((FrameworkElement)barra.Parent).ActualWidth * x.v / 100);
            barra.BeginAnimation(FrameworkElement.WidthProperty, new System.Windows.Media.Animation.DoubleAnimation(double.IsNaN(barra.Width) ? 0 : barra.ActualWidth, largo, TimeSpan.FromMilliseconds(Aperta ? 400 : 0)) { EasingFunction = new System.Windows.Media.Animation.CubicEase() });
        }
    }

    void LeggiPesi()
    {
        Fuori(() => Sfondo.Pesanti(3).Select(a => new { a, icona = Shell.Icona(DelloStore(a) ?? a.Exe) }).ToList(), lista =>
        {
            var posto = Trova<Panel>("Pesi").Children;
            posto.Clear();
            foreach (var x in lista)
            {
                var d = new DockPanel { Height = 40 };
                d.Children.Add(new Image { Source = x.icona, Width = 26, Height = 26, Margin = new Thickness(0, 0, 12, 0) });
                var m = new TextBlock { Text = Peso(x.a.Memoria), Style = Stile("Piccolo"), VerticalAlignment = VerticalAlignment.Center };
                DockPanel.SetDock(m, Dock.Right);
                d.Children.Add(m);
                var n = new TextBlock { Text = x.a.Nome, TextTrimming = TextTrimming.CharacterEllipsis, VerticalAlignment = VerticalAlignment.Center };
                n.SetResourceReference(TextBlock.ForegroundProperty, "Testo");
                d.Children.Add(n);
                posto.Add(d);
            }
        });
    }

    static string Peso(long byti) { var mb = byti / 1048576.0; return mb >= 1000 ? (mb / 1024).ToString("0.0", new CultureInfo("it-IT")) + " GB" : (int)mb + " MB"; }

    void Leggi(Slider s, double v) { leggendo = true; s.Value = v; leggendo = false; }

    void LeggiVolume()
    {
        if (volume.IsMouseCaptureWithin) return;
        Fuori(() => { bool m; var v = Suono.Volume(out m); return new { v, m }; }, x =>
        {
            if (x.v < 0 || volume.IsMouseCaptureWithin) return;
            muto = x.m;
            Leggi(volume, Math.Round(x.v * 100));
            SegnoVolume();
        });
    }

    void SegnaRete(Rete mia)
    {
        if (wifi == false) return;
        Nome("Wifi", mia == null ? "Nessuna rete" : mia.Nome);
        Trova<TextBlock>("WifiStato").Text = mia == null ? "Non connesso" : "Segnale " + mia.Segnale + "%";
    }

    void LeggiReti()
    {
        Fuori(WiFi.Reti, reti =>
        {
            SegnaRete(reti == null ? null : reti.FirstOrDefault(r => r.Connessa));
            if (parte != "Rete" || scrive) return;
            var posto = Trova<Panel>("ListaReti").Children;
            posto.Clear();
            if (reti == null) posto.Add(RigaTasto("\uE72E", "Windows non mostra le reti: permesso Posizione", "Apri", false, () => Vai("ms-settings:privacy-location")));
            else foreach (var r in reti.Take(6))
                {
                    var q = r;
                    var segno = r.Segnale > 75 ? "\uE701" : r.Segnale > 50 ? "\uE874" : r.Segnale > 25 ? "\uE873" : "\uE872";
                    posto.Add(RigaTasto(segno, r.Nome, r.Connessa ? "Connessa" : r.Profilo.Length > 0 ? "Conosciuta" : r.Protetta ? "Protetta" : "Aperta", r.Connessa, () => { if (q.Connessa) return; if (q.Profilo.Length > 0 || !q.Protetta) Connetti(q, null); else Password(q); }));
                }
            posto.Add(RigaTasto("\uE712", "Altre impostazioni di rete", null, false, () => Vai("ms-settings:network-wifi")));
        });
    }

    bool scrive;                // sta scrivendo la password: l'elenco non si rifà sotto le dita

    void Password(Rete r)
    {
        scrive = true;
        var posto = Trova<Panel>("ListaReti").Children;
        posto.Clear();
        posto.Add(new TextBlock { Text = "Password di " + r.Nome, Style = Stile("Piccolo"), FontSize = 12, Margin = new Thickness(10, 0, 10, 6) });
        PasswordBox p;
        posto.Add(Segreto("Password di " + r.Nome, out p));
        Action vai = () => { if (p.Password.Length < 8) { Di("La password ha almeno 8 caratteri"); return; } scrive = false; Connetti(r, p.Password); };
        p.KeyDown += (s, e) => { if (e.Key == System.Windows.Input.Key.Enter) vai(); };
        var riga = new StackPanel { Orientation = Orientation.Horizontal, Margin = new Thickness(0, 8, 0, 0) };
        riga.Children.Add(Tasto("Connetti", vai));
        riga.Children.Add(Tasto("Annulla", () => { scrive = false; Di(""); LeggiReti(); }));
        posto.Add(riga);
        p.Focus();
    }

    async void Connetti(Rete r, string password)
    {
        Di("Mi connetto a " + r.Nome + "…");
        LeggiReti();
        var nuova = r.Profilo.Length == 0;
        var si = await Task.Run(() => nuova ? WiFi.Nuova(r.Nome, password) : WiFi.Connetti(r.Profilo));
        for (var i = 0; si && i < 24; i++)
        {
            await Task.Delay(500);
            var mia = await Task.Run((Func<Rete>)RetePc.Mia);
            if (mia != null && mia.Nome == r.Nome) { Di("Connesso a " + r.Nome); SegnaRete(mia); LeggiReti(); return; }
        }
        if (nuova) await Task.Run(() => WiFi.Dimentica(r.Nome));        // una password sbagliata non resta salvata
        Di(nuova && r.Protetta ? "Non entra: controlla la password" : "Non riesco a connettermi a " + r.Nome);
        LeggiReti();
    }

    async Task LeggiVicini()
    {
        var lista = await Vicini.Tutti();
        var qui = lista.Where(v => v.Connesso).ToList();
        if (blue != true) return;
        Nome("Blue", qui.Count == 0 ? "Bluetooth" : qui[0].Nome + (qui.Count > 1 ? " +" + (qui.Count - 1) : ""));
        Trova<TextBlock>("BlueStato").Text = qui.Count == 0 ? "Niente collegato" : qui.Count == 1 ? "Collegato" : qui.Count + " collegati";
        if (parte != "Blue") return;
        var posto = Trova<Panel>("ListaBlue").Children;
        posto.Clear();
        if (lista.Count == 0) posto.Add(new TextBlock { Text = "Nessun dispositivo abbinato", Style = Stile("Piccolo"), Margin = new Thickness(10, 0, 10, 6) });
        foreach (var v in lista.OrderByDescending(v => v.Connesso).ThenBy(v => v.Nome).Take(8))
        {
            var q = v;
            posto.Add(RigaTasto("\uE702", v.Nome, v.Connesso ? "Collegato" : "Abbinato", v.Connesso, () => Collega(q)));
        }
        posto.Add(RigaTasto("\uE710", "Aggiungi un dispositivo", null, false, () => Vai("ms-settings:bluetooth")));       // il codice di abbinamento lo chiede Windows
    }

    // Cuffie e casse si collegano e scollegano da qui; mouse e tastiere si collegano da soli quando li accendi.
    async void Collega(Vicino v)
    {
        Di((v.Connesso ? "Scollego " : "Collego ") + v.Nome + "…");
        if (!await Task.Run(() => Suono.Collega(v.Nome, !v.Connesso))) { Di(v.Connesso ? v.Nome + " non si scollega da qui" : "Accendi " + v.Nome + ": si collega da solo"); return; }
        for (var i = 0; i < 16; i++)
        {
            await Task.Delay(500);
            if ((await Vicini.Tutti()).Any(x => x.Nome == v.Nome && x.Connesso != v.Connesso)) { Di(""); await LeggiVicini(); LeggiUscite(); return; }
        }
        Di(v.Nome + " non risponde: è acceso e vicino?");
    }

    async void ElencoBlue()
    {
        try { await LeggiVicini(); } catch (Exception e) { Di(e.Message); }
    }

    void LeggiSfondo()
    {
        Fuori(() => Sfondo.Accese().Select(a => new { a, icona = Shell.Icona(DelloStore(a) ?? a.Exe) }).ToList(), lista =>
        {
            Trova<TextBlock>("AppNome").Text = lista.Count + " app in background";
            Trova<TextBlock>("AppVal").Text = Peso(lista.Sum(x => x.a.Memoria));
            var icone = Trova<Panel>("AppIcone").Children;
            icone.Clear();
            foreach (var x in lista.OrderBy(x => x.a.Serve).Take(8))
            {
                var a = x.a;
                var b = new Button { Content = new Image { Source = x.icona, Width = 20, Height = 20 }, Style = Stile("Icona"), Width = 32, Height = 32, ToolTip = a.Nome + ", " + Peso(a.Memoria) };
                System.Windows.Automation.AutomationProperties.SetName(b, a.Nome);
                b.Click += (s, e) => ApriSfondo(a);
                b.MouseRightButtonUp += (s, e) => MenuSfondo(a);
                icone.Add(b);
            }
            if (parte != "App") return;
            var posto = Trova<Panel>("ListaSfondo").Children;
            posto.Clear();
            foreach (var x in lista) posto.Add(RigaSfondo(x.a, x.icona));
            if (lista.Count == 0) posto.Add(new TextBlock { Text = "Nessuna app in background", Style = Stile("Piccolo"), Margin = new Thickness(10, 0, 10, 6) });
        });
    }

    void ApriSfondo(InSfondo a) { Vai(a.Apre != a.Exe ? a.Apre : DelloStore(a) ?? a.Exe); }

    // Tasto destro su un'app in background: apri, il menu che l'app aveva sulla barra, chiudi (che prima chiede).
    async void MenuSfondo(InSfondo a)
    {
        var icona = Task.Run(() => Vassoio.Trova(a));       // intanto che il menu si apre
        var m = NuovoMenu();
        var apri = VoceMenu("Apri " + a.Nome, "\uE8A7");
        apri.Click += (s, e) => ApriSfondo(a);
        m.Items.Add(apri);
        var suo = VoceMenu("Menu di " + a.Nome, "\uE700");
        suo.Click += async (s, e) =>
        {
            var i = await icona;
            if (i == null) return;
            Vassoio.Cedi(i);
            Chiudi();
            Vassoio.ApriMenu(i);
        };
        m.Items.Add(suo);
        if (!a.Serve)
        {
            var chiudi = VoceMenu("Chiudi " + a.Nome, "\uE711");
            chiudi.StaysOpenOnClick = true;
            var sicuro = false;
            chiudi.Click += (s, e) =>
            {
                if (!sicuro) { sicuro = true; Scrivi(chiudi, "Sicuro? Chiudi", "\uE7BA"); chiudi.SetResourceReference(Control.ForegroundProperty, "Festa"); return; }
                m.IsOpen = false;
                ChiudiSfondo(a);
            };
            m.Items.Add(chiudi);
        }
        m.Closed += (s, e) => nelMenu = false;
        nelMenu = true;
        m.IsOpen = true;
        if (await icona != null) return;
        suo.IsEnabled = false;                              // spento, non tolto: le voci non saltano sotto il mouse
        Scrivi(suo, "Nessun menu da " + a.Nome, "\uE700");
    }

    void ChiudiSfondo(InSfondo a)
    {
        Fuori(() => { var ok = Sfondo.Chiudi(a); Thread.Sleep(700); return ok; }, ok => { LeggiSfondo(); if (!ok) Di(a.Nome + " è ancora aperta: ha una finestra o vuole l'amministratore"); });
    }

    // Le app dello Store hanno icona e avvio nell'elenco di Start, non nel loro exe. null = programma normale.
    static string DelloStore(InSfondo a)
    {
        var f = Sfondo.Famiglia(a.Exe);
        return f == null ? null : Shell.Tutte.Select(t => t.Value).FirstOrDefault(v => v.IndexOf(f + "!", StringComparison.OrdinalIgnoreCase) >= 0);
    }

    UIElement RigaSfondo(InSfondo a, ImageSource icona)
    {
        var testi = new StackPanel { VerticalAlignment = VerticalAlignment.Center };
        testi.Children.Add(new TextBlock { Text = a.Nome, FontSize = 13, TextTrimming = TextTrimming.CharacterEllipsis });
        testi.Children.Add(new TextBlock { Text = a.Cosa, Style = Stile("Piccolo"), Margin = new Thickness(0, -2, 0, 0) });
        var d = new DockPanel();
        d.Children.Add(new Image { Source = icona, Width = 20, Height = 20, Margin = new Thickness(0, 0, 12, 0) });
        var peso = new TextBlock { Text = Peso(a.Memoria), Style = Stile("Piccolo"), VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(8, 0, 0, 0) };
        DockPanel.SetDock(peso, Dock.Right);
        d.Children.Add(peso);
        d.Children.Add(testi);
        var apri = new Button { Content = d, Style = Stile("Riga"), Height = 42, ToolTip = "Apri " + a.Nome };
        System.Windows.Automation.AutomationProperties.SetName(apri, a.Nome + ", " + a.Cosa);
        apri.Click += (s, e) => ApriSfondo(a);
        var riga = new DockPanel();
        if (!a.Serve)
        {
            // Due clic: il primo chiede, il secondo chiude.
            var x = new Button { Content = "Chiudi", Style = Stile("Pillola"), Height = 30, Width = 74, Padding = new Thickness(0), ToolTip = "Chiudi " + a.Nome };
            var sicuro = false;
            x.Click += (s, e) =>
            {
                if (!sicuro) { sicuro = true; x.Content = "Sicuro?"; x.Tag = "si"; return; }
                ChiudiSfondo(a);
            };
            DockPanel.SetDock(x, Dock.Right);
            riga.Children.Add(x);
        }
        riga.Children.Add(apri);
        riga.MouseRightButtonUp += (s, e) => MenuSfondo(a);
        return riga;
    }

    void LeggiUscite()
    {
        var tutto = parte == "Audio";
        Fuori(() => new { uscite = Suono.Uscite(), app = tutto ? Suono.App().Select(a => new { a, icona = IconaDi(a.Processo) }).ToList() : null }, x =>
        {
            var mia = x.uscite.FirstOrDefault(u => u.Attiva);
            Nome("Suono", mia == null ? "Nessuna uscita" : Regole.NomeSuono(mia.Nome));
            Trova<Button>("AudioApri").Uid = mia != null && Cuffie(mia.Nome) ? "\uE7F6" : "\uE7F5";
            var posto = Trova<Panel>("Uscite").Children;
            posto.Clear();
            foreach (var u in x.uscite)
            {
                var q = u;
                var b = Tasto(Regole.NomeSuono(u.Nome), () => Fuori(() => Suono.Scegli(q.Id), si => { if (si) { Suono.Ascolta(); LeggiUscite(); LeggiVolume(); } else Vai("ms-settings:sound"); }), u.Nome);
                b.Style = Stile("Pillola");
                b.Height = 29; Smussa(b); b.Padding = new Thickness(13, 0, 13, 0); b.Margin = new Thickness(0, 0, 7, 6); b.Tag = u.Attiva ? "si" : null;
                posto.Add(b);
            }
            if (x.app == null) return;
            var app = Trova<Panel>("VolumiApp").Children;
            app.Clear();
            if (x.app.Count == 0) app.Add(new TextBlock { Text = "Nessuna app sta suonando adesso", Style = Stile("Piccolo"), Margin = new Thickness(0, 4, 0, 0) });
            foreach (var a in x.app.Take(4))
            {
                var q = a.a;
                var d = new DockPanel { Height = 40 };
                d.Children.Add(new Image { Source = a.icona, Width = 26, Height = 26, Margin = new Thickness(0, 0, 12, 0) });
                var nome = CultureInfo.CurrentCulture.TextInfo.ToTitleCase(q.Nome);
                var n = new TextBlock { Text = nome, Width = 86, VerticalAlignment = VerticalAlignment.Center, TextTrimming = TextTrimming.CharacterEllipsis };
                n.SetResourceReference(TextBlock.ForegroundProperty, "Testo");
                d.Children.Add(n);
                var s = new Slider { Maximum = 100, Value = q.Volume * 100 };
                System.Windows.Automation.AutomationProperties.SetName(s, "Volume di " + nome);
                var scrivi = new UltimoValore(v => Suono.MettiApp(q.Processo, v / 100f));
                s.ValueChanged += (o, e) => scrivi.Metti((int)e.NewValue);
                d.Children.Add(s);
                app.Add(d);
            }
        });
    }

    static bool Cuffie(string nome) { return new[] { "cuffi", "head", "airpods", "buds", "auricolar" }.Any(c => nome.IndexOf(c, StringComparison.OrdinalIgnoreCase) >= 0); }
    static ImageSource IconaDi(int processo) { var exe = Sfondo.Programma(processo); return exe == null ? null : Shell.Icona(DelloStore(new InSfondo { Exe = exe }) ?? exe); }
}

class Oggi : Pannello
{
    static readonly CultureInfo it = new CultureInfo("it-IT");
    readonly DispatcherTimer ripensaci = new DispatcherTimer { Interval = TimeSpan.FromSeconds(5) };
    List<Avviso> avvisi = new List<Avviso>(), daTogliere;
    readonly HashSet<string> interi = new HashSet<string>();        // le app di cui si vedono tutte le notifiche
    bool aperti, chiede, nelCielo;       // la pagina aperta: notifiche o meteo per esteso
    bool collega;                        // al posto degli eventi c'è l'aiuto per collegare Google
    readonly DispatcherTimer appunti = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(500) };      // vivo solo mentre si raccolgono gli indirizzi
    DateTime appuntiFine;
    uint appuntiVisti;
    string esito = "";
    [DllImport("user32.dll")] static extern uint GetClipboardSequenceNumber();
    protected override bool Resta { get { return appunti.IsEnabled; } }
    DateTime disegnato = DateTime.Today;
    readonly Mesi mesi;
    Dictionary<DateTime, List<Brush>> conta = new Dictionary<DateTime, List<Brush>>();     // i colori dei calendari, giorno per giorno
    DateTime scritti;                    // quando si è riempito l'elenco degli eventi
    readonly Curva curva = new Curva();
    readonly Cielo cielo;
    static Meteo meteo { get { return Meteo.Ultimo; } }

    protected override Panel Schede { get { return Trova<Panel>("TuttoOggi"); } }

    public Oggi() : base("Oggi", true)
    {
        SempreScure("CieloTesti", "StrisciaCielo");
        Pagine("TuttoOggi", "Accanto2", "MeteoPiu");
        Trova<Border>("Curva").Child = curva;
        cielo = new Cielo(Trova<Canvas>("Cielo"));
        Trova<Canvas>("Cielo").SizeChanged += (s, e) => Trova<Canvas>("Cielo").Clip = new RectangleGeometry(new Rect(e.NewSize), 16, 16);
        W.MouseMove += (s, e) =>
        {
            if (!nelCielo) return;
            var p = e.GetPosition(W);
            cielo.Guarda(p.X / W.ActualWidth * 2 - 1, p.Y / W.ActualHeight * 2 - 1);
        };
        MostraMeteo();
        foreach (var g in "LMMGVSD") Trova<Panel>("Iniziali").Children.Add(new TextBlock { Text = g.ToString(), Style = Stile("Piccolo"), TextAlignment = TextAlignment.Center });
        mesi = new Mesi();
        Trova<Border>("PostoMese").Child = mesi;
        mesi.Cambia = m =>
        {
            Trova<TextBlock>("MeseNome").Text = it.TextInfo.ToTitleCase(m.ToString("MMMM yyyy", it));
            Trova<Button>("TornaOggi").Visibility = m.Year == DateTime.Today.Year && m.Month == DateTime.Today.Month ? Visibility.Hidden : Visibility.Visible;
        };
        Clic("MesePrima", () => mesi.Scorri(-1));
        Clic("MeseDopo", () => mesi.Scorri(1));
        mesi.Colori = g => { List<Brush> c; return conta.TryGetValue(g, out c) ? c : null; };
        mesi.Tocca = g => { mesi.Scelto = mesi.Scelto == g ? DateTime.MinValue : g; collega = false; Eventi(); mesi.Mostra(g); };
        mesi.AOggi(false);
        Clic("TornaOggi", () => { mesi.Scelto = DateTime.MinValue; collega = false; Eventi(); mesi.AOggi(true); });
        Clic("ImpostaOra", () => { Chiudi(); Shell.Apri("ms-settings:notifications"); });
        foreach (var n in new[] { "CasaAvvisi", "CasaMeteo" }) Clic(n, () => { aperti = nelCielo = false; interi.Clear(); MostraAvvisi(); });
        Clic("MeteoApri", () => { nelCielo = true; MostraAvvisi(); });
        Clic("AvvisiApri", () => { aperti = true; MostraAvvisi(); });
        // Dopo la cancellazione Windows non le ridà: cinque secondi per ripensarci, poi si tolgono solo quelle viste.
        Clic("Pulisci", () =>
        {
            if (ripensaci.IsEnabled) { ripensaci.Stop(); Aggiorna(); return; }
            daTogliere = avvisi;
            avvisi = new List<Avviso>();
            ripensaci.Start();
            MostraAvvisi();
        });
        appunti.Tick += (s, e) => Appunti();
        ripensaci.Tick += (s, e) => { ripensaci.Stop(); foreach (var a in daTogliere) Togli(a.Id); Aggiorna(); };
        Eventi();
        MostraAvvisi();
    }

    protected override void Pulito()
    {
        appunti.Stop();
        esito = "";
        aperti = nelCielo = collega = false;
        interi.Clear();
        MostraAvvisi();
        mesi.Scelto = DateTime.MinValue;
        Eventi();
        mesi.AOggi(false);
    }

    protected override void Tinte(bool chiaro)
    {
        base.Tinte(chiaro);
        curva.InvalidateVisual();
        if (mesi != null) mesi.InvalidateVisual();
    }

    void Scrivi(string nome, string testo) { Trova<TextBlock>(nome).Text = testo; Trova<TextBlock>(nome + "B").Text = testo; }

    void MostraMeteo()
    {
        var m = meteo;
        string tempo = m == null ? "poco" : m.Tempo;
        var giorno = m == null ? DateTime.Now.Hour > 7 && DateTime.Now.Hour < 18 : m.Giorno;
        Trova<Border>("SchedaCielo").Background = Trova<Border>("StrisciaCielo").Background = Cielo.Sfondo(tempo, giorno);
        cielo.Disegna(tempo, giorno, new KeyValuePair<TranslateTransform, double>(testi, -4));
        if (m == null) return;
        Scrivi("Gradi", Math.Round(m.Gradi) + "°");
        Scrivi("TempoFrase", m.Frase);
        Trova<TextBlock>("Luogo").Text = m.Luogo;
        Trova<TextBlock>("LuogoB").Text = "Da " + Math.Round(m.Min) + "° a " + Math.Round(m.Max) + "°";
        Trova<TextBlock>("Percepiti").Text = "Percepiti " + Math.Round(m.Percepiti) + "°\nOggi da " + Math.Round(m.Min) + "° a " + Math.Round(m.Max) + "°";
        foreach (var t in new[] { "Pioggia|" + m.Pioggia + "%|pioggia 12 ore", "Vento|" + m.Vento + "|km/h di vento", "Umidita|" + m.Umidita + "%|umidità", "Sole|" + m.SoleOra + "|" + m.Sole.ToLower() })
        {
            var q = t.Split('|');
            Trova<TextBlock>(q[0]).Text = q[1];
            Trova<TextBlock>(q[0] + "Nome").Text = q[2];
        }
        curva.Metti(m.Ore);
    }
    TranslateTransform testi { get { return (TranslateTransform)Trova<FrameworkElement>("CieloTesti").RenderTransform; } }

    async void LeggiMeteo()
    {
        if (chiede) return;
        chiede = true;
        try
        {
            var m = await Meteo.Chiedi();
            if (m != null) MostraMeteo();
            else { Scrivi("TempoFrase", "Meteo spento"); Scrivi("Luogo", "Accendi la posizione in Windows"); }
        }
        catch (Exception)       // niente rete o posizione non trovata: resta l'ultimo, con l'ora a cui era vero
        {
            Scrivi("TempoFrase", meteo == null ? "Meteo non raggiungibile" : meteo.Frase + " alle " + meteo.Letto.ToString("HH:mm"));
            if (meteo == null) Scrivi("Luogo", "Riprovo alla prossima apertura");
        }
        finally { chiede = false; }
    }

    protected override void Prima()
    {
        if (disegnato == DateTime.Today) return;
        disegnato = DateTime.Today;
        mesi.AOggi(false);
        Eventi();
    }

    protected override async void Aggiorna()
    {
        LeggiMeteo();
        if (!collega && DateTime.Now - scritti > TimeSpan.FromMinutes(1)) Eventi();      // quelli finiti nel frattempo spariscono
        LeggiEventi();
        if (ripensaci.IsEnabled) return;
        if (legge) { rileggi = true; return; }      // letture sovrapposte (clic a raffica) lasciano fili di Windows accesi per sempre
        legge = true;
        try
        {
            do
            {
                rileggi = false;
                var nuovi = await Notifiche.Leggi();
                if (ripensaci.IsEnabled) break;     // «Pulisci» premuto mentre leggeva: comanda lui
                avvisi = nuovi;
                MostraAvvisi();
            } while (rileggi);
        }
        catch (Exception e) { Trova<TextBlock>("AvvisiRiga").Text = "Notifiche non leggibili: " + e.Message; }
        finally { legge = false; }
    }
    bool legge, rileggi;

    async void LeggiEventi()
    {
        var prima = Agenda.Letto;
        string errore = null;
        try { await Task.Run((Action)Agenda.Aggiorna); }
        catch (Exception e) { errore = e.Message; }         // senza rete restano quelli letti prima
        if (Agenda.Letto == prima && (errore == null || Agenda.Letto != DateTime.MinValue)) return;
        Conta();
        if (!collega) Eventi(errore == null ? null : "Google Calendar non risponde. Riprovo alla prossima apertura");
    }

    void Conta()
    {
        var c = new Dictionary<DateTime, List<Brush>>();
        foreach (var e in Agenda.Eventi.OrderBy(e => e.Conta))
            for (var g = e.Inizio.Date; g == e.Inizio.Date || g < e.Fine; g = g.AddDays(1))
            {
                List<Brush> quelli;
                if (!c.TryGetValue(g, out quelli)) c[g] = quelli = new List<Brush>();
                var b = Tinta(e.Colore);
                if (!quelli.Contains(b)) quelli.Add(b);
            }
        conta = c;
        mesi.InvalidateVisual();
    }

    static readonly Dictionary<string, SolidColorBrush> tinte = new Dictionary<string, SolidColorBrush>();
    static SolidColorBrush Tinta(string colore)
    {
        SolidColorBrush b;
        if (tinte.TryGetValue(colore, out b)) return b;
        b = new SolidColorBrush((Color)ColorConverter.ConvertFromString(colore));
        b.Freeze();
        return tinte[colore] = b;
    }

    // Sotto il calendario, alto uguale: i prossimi eventi giorno per giorno, quelli del giorno toccato, o il modulo per collegare Google.
    void Eventi(string avviso = null)
    {
        scritti = DateTime.Now;
        var posto = Trova<Panel>("Eventi").Children;
        posto.Clear();
        Trova<ScrollViewer>("ScorriEventi").ScrollToTop();
        mesi.InvalidateVisual();
        if (collega) { Modulo(posto); return; }
        if (avviso != null) posto.Add(Nota(avviso));
        if (mesi.Scelto != DateTime.MinValue)
        {
            var quelli = Agenda.Del(mesi.Scelto);
            posto.Add(Capo(mesi.Scelto, true));
            foreach (var e in quelli) posto.Add(RigaEvento(e));
            if (quelli.Count == 0 && Agenda.Collegata) posto.Add(Nota("Giornata libera"));
        }
        else if (Agenda.Collegata)
        {
            var prossimi = Agenda.Prossimi(DateTime.Now, 20);
            if (prossimi.Count == 0 && avviso == null) posto.Add(Nota(Agenda.Letto == DateTime.MinValue ? "Leggo Google Calendar" : "Niente in programma"));
            foreach (var g in prossimi)
            {
                posto.Add(Capo(g.Key, false));
                foreach (var e in g.Value) posto.Add(RigaEvento(e));
            }
        }
        if (!Agenda.Collegata) posto.Add(RigaTasto("\uE71B", "Collega Google Calendar", null, false, () => { collega = true; Eventi(); }));
    }

    TextBlock Nota(string testo) { return new TextBlock { Text = testo, Style = Stile("Piccolo"), TextWrapping = TextWrapping.Wrap, Margin = new Thickness(6, 8, 6, 8) }; }

    // Il titolo di un giorno. I pulsanti stanno solo sul primo: nuovo evento, e collegamento o chiudi.
    UIElement Capo(DateTime g, bool scelto)
    {
        var primo = scelto || Trova<Panel>("Eventi").Children.Count == 0;
        var d = new DockPanel { Height = primo ? 32 : 28, Margin = new Thickness(6, primo ? 0 : 6, 0, 2) };
        Action<string, string, Action> bottone = (segno, dice, fai) =>
        {
            var b = new Button { Style = Stile("Icona"), Content = segno, FontSize = 13, Width = 30, Height = 30, ToolTip = dice };
            System.Windows.Automation.AutomationProperties.SetName(b, dice);
            b.Click += (s, e) => fai();
            DockPanel.SetDock(b, Dock.Right);
            d.Children.Add(b);
        };
        if (scelto) bottone("\uE711", "Torna ai prossimi eventi", () => { mesi.Scelto = DateTime.MinValue; Eventi(); });
        else if (primo) bottone("\uE713", "Calendari collegati", () => { collega = true; Eventi(); });
        if (primo) bottone("\uE710", "Nuovo evento in Google Calendar", () =>
        {
            Chiudi();
            Shell.Apri("https://calendar.google.com/calendar/render?action=TEMPLATE&dates=" + g.ToString("yyyyMMdd") + "/" + g.AddDays(1).ToString("yyyyMMdd"));
        });
        var tra = (g - DateTime.Today).Days;
        var nome = tra == 0 ? "Oggi" : tra == 1 ? "Domani" : g.ToString("dddd d MMMM", it);
        d.Children.Add(new TextBlock { Text = nome.Substring(0, 1).ToUpper(it) + nome.Substring(1), Style = Stile("Titolo"), FontSize = primo ? 15 : 13, VerticalAlignment = VerticalAlignment.Center });
        var festa = Regole.Festa(g);
        var accanto = new TextBlock { Text = festa ?? (scelto && Math.Abs(tra) > 1 ? Regole.Distanza(g, DateTime.Today) : ""), Style = Stile("Piccolo"), VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(9, 1, 0, 0) };
        if (festa != null) accanto.SetResourceReference(TextBlock.ForegroundProperty, "Festa");
        d.Children.Add(accanto);
        return d;
    }

    // Come in Google: riga piena del colore del calendario se dura tutto il giorno, filo colorato con gli orari se ha un'ora.
    UIElement RigaEvento(Evento e)
    {
        var colore = Tinta(e.Colore);
        var ore = e.Ore();
        var dice = e.Nome + (ore.Length > 0 ? "\n" + ore : "") + (e.Dove.Length > 0 ? "\n" + e.Dove : "") + (e.Calendario.Length > 0 ? "\nCalendario: " + e.Calendario : "");
        if (e.Intero)
        {
            var c = colore.Color;
            var sopra = 0.299 * c.R + 0.587 * c.G + 0.114 * c.B > 135 ? new SolidColorBrush(Color.FromRgb(0x10, 0x18, 0x24)) : Brushes.White;
            var riga = new DockPanel { Margin = new Thickness(10, 0, 10, 0) };
            var fino = new TextBlock { Text = ore, FontSize = 11.5, Foreground = sopra, VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(8, 0, 0, 0) };
            DockPanel.SetDock(fino, Dock.Right);
            riga.Children.Add(fino);
            riga.Children.Add(new TextBlock { Text = e.Nome, FontSize = 12.5, Foreground = sopra, TextTrimming = TextTrimming.CharacterEllipsis, VerticalAlignment = VerticalAlignment.Center });
            return new Border { Height = 28, CornerRadius = new CornerRadius(9), Background = colore, Margin = new Thickness(2, 2, 2, 3), Child = riga, ToolTip = dice };
        }
        // Prima l'ora, in colonna, poi cosa: una riga sola, il luogo sta nel suggerimento.
        var d = new DockPanel { Height = 28, Margin = new Thickness(6, 0, 4, 2), Background = Brushes.Transparent, ToolTip = dice };
        d.Children.Add(new Border { Width = 4, CornerRadius = new CornerRadius(2), Margin = new Thickness(0, 4, 9, 4), Background = colore });
        d.Children.Add(new TextBlock { Text = ore, Style = Stile("Piccolo"), MinWidth = 82, VerticalAlignment = VerticalAlignment.Center, Margin = new Thickness(0, 0, 8, 0) });
        d.Children.Add(new TextBlock { Text = e.Nome, Style = Stile("Titolo"), FontSize = 12.5, VerticalAlignment = VerticalAlignment.Center });
        return d;
    }

    // Google dà un indirizzo segreto per ogni calendario: basta copiarli uno dopo l'altro, Trova li prende dagli appunti.
    void Modulo(UIElementCollection posto)
    {
        posto.Add(new TextBlock { Text = appunti.IsEnabled ? "Ora scegli un calendario a sinistra, scendi fino a «Indirizzo segreto in formato iCal» e premi il simbolo della copia. Ripeti per ogni calendario." : "Trova legge gli eventi e non può cambiarli. Gli indirizzi restano cifrati su questo PC.", Style = Stile("Piccolo"), TextWrapping = TextWrapping.Wrap, Margin = new Thickness(10, 8, 10, 4) });
        if (esito.Length > 0)
        {
            var t = new TextBlock { Text = esito, TextWrapping = TextWrapping.Wrap, Margin = new Thickness(10, 2, 10, 2) };
            t.SetResourceReference(TextBlock.ForegroundProperty, "Accento");
            posto.Add(t);
        }
        var nomi = Agenda.Nomi();
        if (nomi.Count > 0) posto.Add(new TextBlock { Text = (nomi.Count == 1 ? "1 collegato: " : nomi.Count + " collegati: ") + string.Join(", ", nomi.ToArray()), Style = Stile("Piccolo"), TextWrapping = TextWrapping.Wrap, MaxHeight = 54, Margin = new Thickness(10, 2, 10, 4) });
        var riga = new StackPanel { Orientation = Orientation.Horizontal, Margin = new Thickness(6, 4, 0, 6) };
        Action<string, Action> bottone = (nome, fai) =>
        {
            var b = Tasto(nome, fai);
            b.Style = Stile("Pillola"); b.Height = 32; b.Padding = new Thickness(14, 0, 14, 0); b.Margin = new Thickness(0, 0, 7, 0);
            riga.Children.Add(b);
        };
        if (appunti.IsEnabled) bottone("Fatto", () => { appunti.Stop(); collega = false; esito = ""; Eventi(); });
        else
        {
            bottone(Agenda.Collegata ? "Aggiungi" : "Comincia", () =>
            {
                appuntiVisti = GetClipboardSequenceNumber();        // quello che c'era già non si guarda
                appuntiFine = DateTime.Now.AddMinutes(15);
                appunti.Start();
                Shell.Apri("https://calendar.google.com/calendar/r/settings");
                Eventi();
            });
            if (Agenda.Collegata) bottone("Scollega tutti", () => { Agenda.Scollega(); collega = false; Conta(); Eventi(); });
            bottone("Annulla", () => { collega = false; Eventi(); });
        }
        posto.Add(riga);
    }

    async void Appunti()
    {
        if (DateTime.Now > appuntiFine) { appunti.Stop(); Eventi(); return; }
        var ora = GetClipboardSequenceNumber();
        if (ora == appuntiVisti) return;
        string link;
        try { link = Clipboard.ContainsText() ? Clipboard.GetText().Trim() : ""; }
        catch (ExternalException) { return; }           // un altro programma li sta usando: si riprova tra mezzo secondo
        appuntiVisti = ora;
        if (!Agenda.Valido(link)) return;
        esito = "Leggo il calendario…";
        Eventi();
        try
        {
            var nome = await Task.Run(() => Agenda.Collega(link));
            esito = "Aggiunto: " + nome;
            try { if (GetClipboardSequenceNumber() == ora) Clipboard.Clear(); } catch (ExternalException) { }      // vale come una password: non resta negli appunti
        }
        catch (Exception e) { esito = "Non riesco a leggerlo: " + e.Message; }
        Conta();
        if (collega) Eventi();
    }

    void Togli(uint id) { try { Notifiche.Togli(id); } catch (Exception) { } }     // già tolta altrove

    // Prima le persone, poi le app, poi Windows; dentro ogni app la più recente in alto, due alla volta.
    void MostraAvvisi()
    {
        var tutti = avvisi ?? new List<Avviso>();
        Trova<FrameworkElement>("Accanto2").Visibility = aperti ? Visibility.Visible : Visibility.Hidden;
        Trova<FrameworkElement>("MeteoPiu").Visibility = nelCielo ? Visibility.Visible : Visibility.Hidden;
        Trova<FrameworkElement>("TuttoOggi").Visibility = aperti || nelCielo ? Visibility.Hidden : Visibility.Visible;
        var persone = tutti.Count(a => Regole.DaChi(a.App, a.AppId) == 0);
        Trova<TextBlock>("AvvisiBreve").Text = avvisi == null ? "Notifiche spente" : tutti.Count == 0 ? "Nessuna notifica" : tutti.Count == 1 ? "1 notifica" : tutti.Count + " notifiche";
        Trova<TextBlock>("AvvisiPersone").Text = persone == 0 ? "" : persone + " da persone";
        Trova<FrameworkElement>("AvvisiPersone").Visibility = persone == 0 ? Visibility.Collapsed : Visibility.Visible;
        Trova<Button>("Pulisci").Content = ripensaci.IsEnabled ? "Annulla" : "Cancella tutte";
        Trova<Button>("Pulisci").Visibility = tutti.Count > 0 || ripensaci.IsEnabled ? Visibility.Visible : Visibility.Collapsed;
        Trova<TextBlock>("AvvisiRiga").Text = ripensaci.IsEnabled ? "Ne tolgo " + daTogliere.Count + "…" : "Notifiche";

        var posto = Trova<Panel>("Avvisi").Children;
        posto.Clear();
        if (!aperti) return;
        if (tutti.Count == 0) posto.Add(new TextBlock { Text = avvisi == null ? "Windows non dà il permesso di leggerle:\nPrivacy, Accesso alle notifiche" : "Hai visto tutto", Style = Stile("Piccolo"), FontSize = 13, TextAlignment = TextAlignment.Center, Margin = new Thickness(0, 90, 0, 0) });
        foreach (var chi in tutti.GroupBy(a => Regole.DaChi(a.App, a.AppId)).OrderBy(x => x.Key))
        {
            posto.Add(new TextBlock { Text = new[] { "Persone", "App", "Windows e servizi" }[chi.Key], Style = Stile("Titolo"), Margin = new Thickness(5, posto.Count == 0 ? 2 : 8, 0, 6) });
            foreach (var gruppo in chi.GroupBy(a => a.App)) posto.Add(SchedaAvvisi(gruppo.Key, gruppo.ToList(), chi.Key == 0));
        }
    }

    UIElement SchedaAvvisi(string nome, List<Avviso> loro, bool persone)
    {
        var dentro = new StackPanel();
        var capo = new DockPanel { Margin = new Thickness(10, 7, 10, 3) };
        var icona = loro[0].AppId == null ? null : Shell.Icona(@"shell:AppsFolder\" + loro[0].AppId);
        var lato = persone ? 28 : 20;
        if (icona != null) capo.Children.Add(new Image { Source = icona, Width = lato, Height = lato, Margin = new Thickness(0, 0, 10, 0) });
        if (loro.Count > 1)
        {
            var quante = new TextBlock { Text = loro.Count.ToString(), Style = Stile("Piccolo"), VerticalAlignment = VerticalAlignment.Center };
            DockPanel.SetDock(quante, Dock.Right);
            capo.Children.Add(quante);
        }
        capo.Children.Add(new TextBlock { Text = nome, Style = Stile(persone ? "Titolo" : "Piccolo"), FontSize = persone ? 13 : 12, VerticalAlignment = VerticalAlignment.Center });
        dentro.Children.Add(capo);
        foreach (var a in loro.Take(interi.Contains(nome) ? 30 : 2))
        {
            var q = a;
            var testa = new DockPanel();
            var fa = new TextBlock { Text = Regole.Fa(a.Quando, DateTime.Now), Style = Stile("Piccolo"), Margin = new Thickness(10, 1, 0, 0) };
            DockPanel.SetDock(fa, Dock.Right);
            testa.Children.Add(fa);
            testa.Children.Add(new TextBlock { Text = a.Titolo, FontSize = persone ? 13.5 : 12.5, TextTrimming = TextTrimming.CharacterEllipsis });
            var riga = new StackPanel();
            riga.Children.Add(testa);
            if (a.Testo.Length > 0) riga.Children.Add(new TextBlock { Text = a.Testo.Replace('\n', ' '), Style = Stile("Piccolo"), FontSize = 12, TextWrapping = TextWrapping.Wrap, MaxHeight = persone ? 36 : 18 });
            var b = new Button { Content = riga, Style = Stile("Riga"), Height = double.NaN, MinHeight = 44, Margin = new Thickness(0, 0, 0, 3), ToolTip = "Apri " + nome };
            System.Windows.Automation.AutomationProperties.SetName(b, nome + ", " + a.Titolo + ", " + a.Testo);
            b.Click += (s, e) => { Togli(q.Id); avvisi.Remove(q); Chiudi(); MostraAvvisi(); if (q.AppId != null) Shell.Apri(@"shell:AppsFolder\" + q.AppId); };
            dentro.Children.Add(b);
        }
        if (loro.Count > 2 && !interi.Contains(nome))
        {
            var altre = Tasto(loro.Count == 3 ? "Mostra anche l'altra" : "Mostra le altre " + (loro.Count - 2), () => { interi.Add(nome); MostraAvvisi(); });
            altre.Height = 28;
            altre.HorizontalAlignment = HorizontalAlignment.Left;
            altre.SetResourceReference(Control.ForegroundProperty, "Accento");
            dentro.Children.Add(altre);
        }
        return new Border { Style = Stile("Carta"), Padding = new Thickness(2, 0, 2, 3), Child = dentro };
    }
}

static class Compiti { public static void Forget(this Task t) { } }
