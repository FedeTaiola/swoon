// Una finestra di vetro: Start e i due pannelli nascono da qui, così lo stile è uno solo (Pannelli.xaml).
using System;
using System.Collections.Generic;
using System.Linq;
using System.Reflection;
using System.Runtime.InteropServices;
using System.Threading.Tasks;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Interop;
using System.Windows.Markup;
using System.Windows.Media;
using System.Windows.Media.Animation;
using System.Windows.Threading;
using Microsoft.Win32;

// Chiaro o scuro per tutto Windows, come in Impostazioni, Personalizzazione, Colori.
static class Tema
{
    const string Chiave = @"HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr SendMessageTimeout(IntPtr h, int msg, IntPtr w, string l, int come, int ms, out IntPtr esito);

    public static bool Chiaro { get { return (int)(Registry.GetValue(Chiave, "AppsUseLightTheme", 1) ?? 1) != 0; } }

    public static void Metti(bool chiaro)
    {
        foreach (var n in new[] { "AppsUseLightTheme", "SystemUsesLightTheme" }) Registry.SetValue(Chiave, n, chiaro ? 1 : 0);
        IntPtr esito;       // avvisa le finestre aperte; chi non risponde si salta
        Task.Run(() => SendMessageTimeout(new IntPtr(0xFFFF), 0x1A /* WM_SETTINGCHANGE */, IntPtr.Zero, "ImmersiveColorSet", 2 /* salta le bloccate */, 200, out esito)).Forget();
    }
}

// I numeri del movimento, in millisecondi, uno per finestra. Si scelgono guardando: tools/zona.ps1 apre le finestre vere con questi cursori.
class Moto
{
    public static readonly Moto Start = new Moto { Entra = 320, Esce = 290, Cascata = 60, Rimbalzo = 0.27 },
        Sinistra = new Moto { Entra = 420, Esce = 300, Cascata = 60, Rimbalzo = 0.25 },
        Destra = new Moto { Entra = 420, Esce = 310, Cascata = 60, Rimbalzo = 0.25 };
    public static double Lento = 1;             // il rallentatore della zona di prova
    public double Entra, Esce, Cascata, Rimbalzo;
    public static int Ms(double ms) { return SystemParameters.ClientAreaAnimation ? (int)(ms * Lento) : 0; }
}

// La molla di Apple: quanto dura e quanto rimbalza (0 = per niente). L'animazione dura 1,2 volte tanto, per farla fermare.
class Molla : EasingFunctionBase
{
    public const double Coda = 1.2;
    readonly double rimbalzo;
    public Molla(double rimbalzo) { this.rimbalzo = rimbalzo; EasingMode = EasingMode.EaseIn; }
    protected override Freezable CreateInstanceCore() { return new Molla(rimbalzo); }
    protected override double EaseInCore(double t) { return Valore(t * Coda) + t * (1 - Valore(Coda)); }
    double Valore(double t)
    {
        double w = 2 * Math.PI, z = Math.Min(0.999, 1 - rimbalzo), d = w * Math.Sqrt(1 - z * z);
        return 1 - Math.Exp(-z * w * t) * (Math.Cos(d * t) + z * w / d * Math.Sin(d * t));
    }
}

// Un pezzo che si compone: da dove parte (spostamento e grandezza), attorno a quale punto cresce, il suo turno.
class Pezzo
{
    public FrameworkElement Cosa;
    public Vector Da;
    public double Scala = 1, Turno;
    public Point Perno = new Point(0.5, 0.5);
    public bool Vetro;                  // un vetro intero: è lui che se ne va, con dentro il resto
}

abstract class Vetrata
{
    [DllImport("dwmapi.dll")] static extern int DwmSetWindowAttribute(IntPtr h, int cosa, ref int valore, int lungo);
    [DllImport("user32.dll")] static extern IntPtr GetWindowLongPtr(IntPtr h, int quale);
    [DllImport("user32.dll")] static extern IntPtr SetWindowLongPtr(IntPtr h, int quale, IntPtr valore);

    public readonly Window W;
    readonly Grid foglio;               // tiene i nomi
    readonly ResourceDictionary stili;
    protected readonly FrameworkElement radice;
    protected readonly List<ContentControl> vetri;
    protected const double Scala = 0.92;        // grandezza di Start e dei due pannelli insieme
    protected const double Orlo = 20 * Scala - 12;      // il margine per l'ombra è 20: ne restano 12 di aria dal bordo dello schermo
    bool? chiaro;
    ImageSource lastra;                 // il vetro di adesso, ricavato dallo sfondo del desktop

    readonly Moto moto;

    protected Vetrata(string nome, Moto moto)
    {
        this.moto = moto;
        using (var s = Assembly.GetExecutingAssembly().GetManifestResourceStream("Pannelli.xaml")) foglio = (Grid)XamlReader.Load(s);
        stili = foglio.Resources;
        radice = (FrameworkElement)foglio.FindName(nome);
        foglio.Children.Clear();
        foglio.Resources = new ResourceDictionary();
        W = new Window
        {
            Title = nome, Content = new Border { Child = radice, LayoutTransform = new ScaleTransform(Scala, Scala) },     // sul contenitore: sulla radice taglierebbe ombre e foto
            SizeToContent = SizeToContent.WidthAndHeight, WindowStyle = WindowStyle.None, ResizeMode = ResizeMode.NoResize,
            AllowsTransparency = true, Background = Brushes.Transparent,
            ShowInTaskbar = false, Topmost = true, FontFamily = new FontFamily("Poppins, Segoe UI Variable Text, Segoe UI"), FontSize = 12, UseLayoutRounding = true, ShowActivated = false
        };
        W.Resources.MergedDictionaries.Add(stili);
        vetri = ((Panel)radice).Children.OfType<ContentControl>().ToList();
        foreach (var v in vetri) { v.SizeChanged += (s, e) => Posa(); }
        W.SizeChanged += (s, e) => Posto();
        // Cambia il tema o lo sfondo: si rifà subito, da chiusa, così la prossima apertura non aspetta.
        SystemEvents.UserPreferenceChanged += (s, e) => W.Dispatcher.BeginInvoke(new Action(() => { if (lastra != null) Vesti(); }), DispatcherPriority.Background);
    }

    // WPF sposta di tre righe a ogni segnale, e il touchpad ne manda decine: si scorre in proporzione al gesto.
    static Vetrata()
    {
        EventManager.RegisterClassHandler(typeof(ScrollViewer), UIElement.MouseWheelEvent, new System.Windows.Input.MouseWheelEventHandler((s, e) =>
        {
            var v = (ScrollViewer)s;
            if (v.CanContentScroll || v.ScrollableHeight <= 0) return;
            v.ScrollToVerticalOffset(v.VerticalOffset - e.Delta * 0.5);
            e.Handled = true;
        }));
        // Ogni pulsante cede sotto il dito e torna: pochi punti, uguali per quelli piccoli e per le righe larghe.
        EventManager.RegisterClassHandler(typeof(Button), UIElement.PreviewMouseLeftButtonDownEvent, new System.Windows.Input.MouseButtonEventHandler((s, e) => Premi((Button)s, true)));
        EventManager.RegisterClassHandler(typeof(Button), UIElement.LostMouseCaptureEvent, new System.Windows.Input.MouseEventHandler((s, e) => Premi((Button)s, false)));
    }

    static void Premi(Button b, bool giu)
    {
        var t = b.RenderTransform as ScaleTransform;
        if (t == null || t.IsFrozen)
        {
            if (!giu) return;
            b.RenderTransformOrigin = new Point(0.5, 0.5);
            b.RenderTransform = t = new ScaleTransform();
        }
        var a = giu ? Math.Max(0.92, 1 - 6 / Math.Max(1, b.ActualWidth)) : 1;
        foreach (var asse in new[] { ScaleTransform.ScaleXProperty, ScaleTransform.ScaleYProperty }) Anima(t, asse, a, giu ? 50 : 400, new Molla(0.15));
    }

    // ---------- movimento ----------

    // Senza «da» parte da dov'è adesso, così si può interrompere a metà. Con le animazioni spente in Windows arriva subito.
    protected static void Anima(IAnimatable cosa, DependencyProperty quale, double a, double ms, IEasingFunction come, double? da = null, double dopo = 0)
    {
        cosa.BeginAnimation(quale, new DoubleAnimation(a, TimeSpan.FromMilliseconds(Moto.Ms(ms * (come is Molla ? Molla.Coda : 1)))) { From = da, BeginTime = TimeSpan.FromMilliseconds(Moto.Ms(dopo)), EasingFunction = come });
    }

    protected static void Dopo(int ms, Action cosa)
    {
        var t = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(ms) };
        t.Tick += (s, e) => { t.Stop(); cosa(); };
        t.Start();
    }

    // Le pagine dentro la finestra: quella che compare sale sfumando.
    protected void Pagine(params string[] nomi)
    {
        foreach (var n in nomi)
        {
            var p = Trova<FrameworkElement>(n);
            var t = new TranslateTransform();
            p.RenderTransform = t;
            p.IsVisibleChanged += (s, e) =>
            {
                if (!Aperta || !p.IsVisible) return;
                Anima(t, TranslateTransform.YProperty, 0, moto.Entra * 0.7, new Molla(moto.Rimbalzo), 28);
                Anima(p, UIElement.OpacityProperty, 1, moto.Entra * 0.3, dritta, 0);
            };
        }
    }

    protected virtual void Aggiorna() { }       // i dati, senza fermare la finestra
    protected abstract void Posto();            // dove sta sullo schermo; alla fine chiama Posa

    // Aprire dev'essere istantaneo: la finestra resta sempre disegnata, coperta (cloak) invece che nascosta. Aprire = scoprirla.
    // Prima si vedeva per un attimo il disegno vecchio e poi rientrava quello nuovo: sembrava un lampeggio.
    public bool Aperta { get; private set; }
    protected abstract IEnumerable<Pezzo> Pezzi();      // come si compone, nell'ordine
    const double Quasi = 0.01;          // trasparente ma non del tutto: a 0 WPF non la terrebbe disegnata
    Action pulisci;                     // sta uscendo: cosa rimettere a posto quando non si vede più
    int giro;                           // i timer di un'apertura già finita non contano più
    static readonly IEasingFunction dritta = new PowerEase { Power = 1 }, accelera = new CubicEase { EasingMode = EasingMode.EaseIn };

    void Copri(bool si)
    {
        var h = new WindowInteropHelper(W).EnsureHandle();
        var v = si ? 1 : 0;
        DwmSetWindowAttribute(h, 13 /* DWMWA_CLOAK */, ref v, 4);
        var stile = GetWindowLongPtr(h, -20).ToInt64();         // da coperta non deve ricevere il primo piano quando si chiude un'altra finestra
        SetWindowLongPtr(h, -20, new IntPtr(si ? stile | 0x08000000 /* WS_EX_NOACTIVATE */ : stile & ~0x08000000L));
    }

    public void Prepara()
    {
        if (Aperta) return;             // l'utente è stato più veloce
        Copri(true);
        Vesti();
        W.Show();
        Posto();
        Aggiorna();
        W.UpdateLayout();
        Parti();
    }

    static readonly DependencyProperty[] cresce = { ScaleTransform.ScaleXProperty, ScaleTransform.ScaleYProperty }, va = { TranslateTransform.XProperty, TranslateTransform.YProperty };

    // Pronta a entrare: ogni pezzo al suo punto di partenza. Il disegno di ognuno resta in memoria: muoverlo non lo ridisegna.
    void Parti()
    {
        var fitto = HwndSource.FromHwnd(new WindowInteropHelper(W).Handle).CompositionTarget.TransformToDevice.M11 * Scala;
        foreach (var p in Pezzi())
        {
            var c = p.Cosa;
            if (!(c.RenderTransform is TransformGroup)) c.RenderTransform = new TransformGroup { Children = { new ScaleTransform(), new TranslateTransform() } };
            c.RenderTransformOrigin = p.Perno;
            if (c.CacheMode == null) c.CacheMode = new BitmapCache(fitto);
            foreach (var asse in cresce) { Grande(c).BeginAnimation(asse, null); Grande(c).SetValue(asse, p.Scala); }
            foreach (var asse in va) Sposta(c).BeginAnimation(asse, null);
            Sposta(c).X = p.Da.X;
            Sposta(c).Y = p.Da.Y;
            c.BeginAnimation(UIElement.OpacityProperty, null);
            c.Opacity = Quasi;
        }
    }

    static ScaleTransform Grande(FrameworkElement c) { return (ScaleTransform)((TransformGroup)c.RenderTransform).Children[0]; }
    static TranslateTransform Sposta(FrameworkElement c) { return (TranslateTransform)((TransformGroup)c.RenderTransform).Children[1]; }

    // poi: il lavoro che può aspettare la fine del movimento, sennò lo farebbe andare a scatti.
    protected void Mostra(Action poi = null)
    {
        Sparisci();                     // richiamata mentre usciva
        Vesti();
        Aperta = true;
        if (!W.IsVisible) W.Show();
        Posto();
        Parti();                        // il pulsante Start può essersi spostato, un'icona essere nuova
        Copri(false);
        double fine = 0;
        var molla = new Molla(moto.Rimbalzo);
        foreach (var p in Pezzi())
        {
            var aspetta = p.Turno * moto.Cascata;
            foreach (var asse in cresce) Anima(Grande(p.Cosa), asse, 1, moto.Entra, molla, p.Scala, aspetta);
            Anima(Sposta(p.Cosa), va[0], 0, moto.Entra, molla, p.Da.X, aspetta);
            Anima(Sposta(p.Cosa), va[1], 0, moto.Entra, molla, p.Da.Y, aspetta);
            Anima(p.Cosa, UIElement.OpacityProperty, 1, moto.Entra * 0.3, dritta, Quasi, aspetta);
            fine = Math.Max(fine, aspetta + moto.Entra);
        }
        var mio = ++giro;
        if (poi != null) Dopo(Moto.Ms(fine), () => { if (Aperta && mio == giro) W.Dispatcher.BeginInvoke(poi, DispatcherPriority.ApplicationIdle); });
    }

    // piano: torna da dov'è venuta. Chi apre un programma no: l'avvio fermerebbe il movimento a metà.
    protected void Nascondi(bool piano, Action poi)
    {
        Aperta = false;
        pulisci = poi;
        var mio = ++giro;
        if (!piano || Moto.Ms(1000) == 0) { Sparisci(); return; }
        var ultimo = 0.0;
        foreach (var p in Pezzi().Where(p => p.Vetro).OrderByDescending(p => p.Turno))      // l'ultimo arrivato parte per primo
        {
            var ms = moto.Esce + ultimo++ * moto.Cascata;
            foreach (var asse in cresce) Anima(Grande(p.Cosa), asse, p.Scala, ms, accelera);
            Anima(Sposta(p.Cosa), va[0], p.Da.X, ms, accelera);
            Anima(Sposta(p.Cosa), va[1], p.Da.Y, ms, accelera);
            Anima(p.Cosa, UIElement.OpacityProperty, Quasi, ms, accelera);
        }
        Dopo(Moto.Ms(moto.Esce + (ultimo - 1) * moto.Cascata), () => { if (mio == giro) Sparisci(); });
    }

    // Hide ridà il primo piano alla finestra di prima; poi torna su, coperta, pronta per la prossima volta.
    void Sparisci()
    {
        if (pulisci == null) return;
        var poi = pulisci;
        pulisci = null;
        Copri(true);
        W.Hide();
        W.Show();
        Parti();
        poi();
    }

    // Tema e sfondo: non costa niente se non sono cambiati.
    void Vesti()
    {
        Tinte(Tema.Chiaro);
        var nuova = Vetro.Lastra(chiaro.Value);
        if (nuova == lastra) return;
        lastra = nuova;
        Posa();
    }

    protected bool SulVetro(Point schermo) { return vetri.Any(v => v.IsVisible && new Rect(v.RenderSize).Contains(v.PointFromScreen(schermo))); }

    protected T Trova<T>(string nome) where T : class { return (T)foglio.FindName(nome); }
    protected Style Stile(string nome) { return (Style)stili[nome]; }

    protected ContextMenu NuovoMenu()
    {
        var m = new ContextMenu();
        m.Resources.MergedDictionaries.Add(W.Resources);
        m.Style = Stile("Menu");
        return m;
    }

    protected MenuItem VoceMenu(string testo, string segno = null)
    {
        var i = new MenuItem { Style = Stile("VoceMenu") };
        Scrivi(i, testo, segno);
        return i;
    }

    protected void Scrivi(MenuItem i, string testo, string segno)
    {
        System.Windows.Automation.AutomationProperties.SetName(i, testo);
        if (segno == null) { i.Header = testo; return; }
        var riga = new StackPanel { Orientation = Orientation.Horizontal };
        riga.Children.Add(new TextBlock { Text = segno, Style = Stile("Segno"), FontSize = 15, Width = 18, TextAlignment = TextAlignment.Center, Margin = new Thickness(0, 0, 12, 0) });
        riga.Children.Add(new TextBlock { Text = testo, VerticalAlignment = VerticalAlignment.Center });
        i.Header = riga;
    }

    // Queste schede restano scure (testo bianco) anche con il tema chiaro.
    protected void SempreScure(params string[] nomi) { foreach (var n in nomi) Trova<FrameworkElement>(n).Resources.MergedDictionaries.Add(stili); }

    // Ogni pezzo di vetro mostra il tratto di sfondo che ha dietro.
    protected void Posa()
    {
        if (lastra == null) return;
        var dove = SystemParameters.WorkArea;
        foreach (var v in vetri.Where(v => v.IsVisible))
        {
            var p = VisualTreeHelper.GetOffset(v);         // il suo posto, anche mentre si muove
            v.Background = new ImageBrush(lastra) { ViewportUnits = BrushMappingMode.Absolute, Stretch = Stretch.Fill,
                Viewport = new Rect((dove.X - W.Left) / Scala - radice.Margin.Left - p.X, (dove.Y - W.Top) / Scala - radice.Margin.Top - p.Y, dove.Width / Scala, dove.Height / Scala) };
        }
    }

    protected virtual void Tinte(bool chiaro)
    {
        if (this.chiaro == chiaro) return;
        this.chiaro = chiaro;
        if (!chiaro) W.Resources.Keys.Cast<object>().ToList().ForEach(W.Resources.Remove);        // tornano quelli del file
        else foreach (var c in new[] { "Testo #0F1B2A", "Spento #D80F1B2A", "Accento #0067C0", "Festa #9A380E", "Sopra #50FFFFFF", "Casella #48FFFFFF", "Fondo #26000000", "Volante #F3F8FD" })
                W.Resources[c.Split(' ')[0]] = new SolidColorBrush((Color)ColorConverter.ConvertFromString(c.Split(' ')[1]));
        lastra = Vetro.Lastra(chiaro);
        Posa();
    }
}
