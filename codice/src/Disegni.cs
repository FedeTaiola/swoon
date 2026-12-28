// I pezzi disegnati a mano dei pannelli: copertine in 3D, onda del suono, curva delle ore, cielo del meteo.
using System;
using System.Collections.Generic;
using System.Globalization;
using System.Linq;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using System.Windows.Media.Animation;
using System.Windows.Media.Imaging;
using System.Windows.Media.Media3D;
using System.Windows.Shapes;

// Copertine in prospettiva vera: al centro il brano, a sinistra quello di prima, a destra il prossimo (vetro vuoto se non si sa). Le due più esterne servono solo a scorrere.
class Dischi
{
    class Disco
    {
        public readonly AxisAngleRotation3D Gira = new AxisAngleRotation3D(new Vector3D(0, 1, 0), 0);
        public readonly TranslateTransform3D Sposta = new TranslateTransform3D();
        public readonly ImageBrush Pelle = new ImageBrush();
        public readonly GeometryModel3D Modello;
        public Disco()
        {
            var piano = new MeshGeometry3D
            {
                Positions = new Point3DCollection { new Point3D(-1, 1, 0), new Point3D(-1, -1, 0), new Point3D(1, -1, 0), new Point3D(1, 1, 0) },
                TextureCoordinates = new PointCollection { new Point(0, 0), new Point(0, 1), new Point(1, 1), new Point(1, 0) },
                TriangleIndices = new Int32Collection { 0, 1, 2, 0, 2, 3 }
            };
            Modello = new GeometryModel3D(piano, new DiffuseMaterial(Pelle)) { Transform = new Transform3DGroup { Children = { new RotateTransform3D(Gira), Sposta } } };
        }
    }

    public readonly Viewport3D Vista = new Viewport3D { IsHitTestVisible = false, ClipToBounds = false };
    readonly Disco[] dischi = Enumerable.Range(0, 5).Select(i => new Disco()).ToArray();   // 0,1 sinistra · 2 centro · 3,4 destra
    readonly List<ImageSource> storia = new List<ImageSource>();
    static readonly ImageSource vuoto = Pelle(null);

    public Dischi()
    {
        Vista.Camera = new PerspectiveCamera(new Point3D(0, 0, 6.2), new Vector3D(0, 0, -1), new Vector3D(0, 1, 0), 70);
        RenderOptions.SetEdgeMode(Vista, EdgeMode.Aliased);       // l'orlo trasparente della pelle basta: senza GPU le scalette costano troppo
        var tutto = new Model3DGroup();
        tutto.Children.Add(new AmbientLight(Colors.White));
        foreach (var i in new[] { 0, 4, 1, 3, 2 }) tutto.Children.Add(dischi[i].Modello);       // da dietro in avanti: gli angoli sono trasparenti
        Vista.Children.Add(new ModelVisual3D { Content = tutto });
        for (var i = 0; i < 5; i++) Metti(i, i - 2, 0);
        Mostra(null);
    }

    static double X(double posto) { var a = Math.Abs(posto); return Math.Sign(posto) * (a <= 1 ? 2.4 * a : 2.4 + 0.8 * (a - 1)); }
    static double Z(double posto) { return -0.75 * Math.Abs(posto); }
    static double Angolo(double posto) { return -34 * Math.Max(-1, Math.Min(1, posto)); }

    void Metti(int i, double da, int ms)
    {
        var d = dischi[i];
        double a = i - 2;
        Vai(d.Sposta, TranslateTransform3D.OffsetXProperty, X(da), X(a), ms);
        Vai(d.Sposta, TranslateTransform3D.OffsetZProperty, Z(da), Z(a), ms);
        Vai(d.Gira, AxisAngleRotation3D.AngleProperty, Angolo(da), Angolo(a), ms);
    }

    static void Vai(Animatable cosa, DependencyProperty quale, double da, double a, int ms)
    {
        cosa.SetValue(quale, a);
        if (ms == 0) return;
        var m = new DoubleAnimationUsingKeyFrames { FillBehavior = FillBehavior.Stop };
        m.KeyFrames.Add(new DiscreteDoubleKeyFrame(da, KeyTime.FromTimeSpan(TimeSpan.Zero)));
        m.KeyFrames.Add(new SplineDoubleKeyFrame(a, KeyTime.FromTimeSpan(TimeSpan.FromMilliseconds(ms)), new KeySpline(0.1, 0.9, 0.2, 1)));
        cosa.BeginAnimation(quale, m);
    }

    // Brano nuovo: quello di prima scivola a sinistra.
    public void Nuovo(BitmapSource copertina, bool scorri)
    {
        if (scorri && dischi[2].Pelle.ImageSource != null) { storia.Insert(0, dischi[2].Pelle.ImageSource); if (storia.Count > 2) storia.RemoveAt(2); }
        Mostra(copertina);
        if (scorri) for (var i = 0; i < 5; i++) Metti(i, i - 1, 520);
    }

    void Mostra(BitmapSource copertina)
    {
        dischi[2].Pelle.ImageSource = Pelle(copertina ?? (object)"nota");
        dischi[1].Pelle.ImageSource = storia.Count > 0 ? storia[0] : vuoto;
        dischi[0].Pelle.ImageSource = storia.Count > 1 ? storia[1] : vuoto;
        dischi[3].Pelle.ImageSource = dischi[4].Pelle.ImageSource = vuoto;
        lato1 = lato3 = null;
        for (var i = 0; i < 5; i++) dischi[i].Pelle.Opacity = i == 2 ? 1 : i == 1 || i == 3 ? 0.9 : 0;
    }

    // Quelli ai lati, quando li dice Spotify. null = lascia com'è (a sinistra) o vetro vuoto (a destra).
    BitmapSource lato1, lato3;
    public void Lati(BitmapSource prima, BitmapSource dopo)
    {
        if (prima != null && prima != lato1) { lato1 = prima; dischi[1].Pelle.ImageSource = Pelle(prima); }
        if (dopo != lato3) { lato3 = dopo; dischi[3].Pelle.ImageSource = Pelle(dopo); }
    }

    // null = vetro vuoto, "nota" = copertina nostra, altrimenti l'immagine ritagliata quadrata. Bordo trasparente: niente scalette in 3D.
    static ImageSource Pelle(object cosa)
    {
        const int lato = 288, orlo = 4;
        var v = new DrawingVisual();
        using (var c = v.RenderOpen())
        {
            var r = new Rect(orlo, orlo, lato - 2 * orlo, lato - 2 * orlo);
            var img = cosa as BitmapSource;
            Brush fondo;
            if (img != null) fondo = new ImageBrush(img) { Stretch = Stretch.UniformToFill };
            else if (cosa != null) fondo = new LinearGradientBrush(Color.FromRgb(0x4C, 0xC2, 0xFF), Color.FromRgb(0x00, 0x67, 0xC0), 60);
            else fondo = new LinearGradientBrush(Color.FromArgb(0x50, 0xFF, 0xFF, 0xFF), Color.FromArgb(0x1C, 0xFF, 0xFF, 0xFF), 60);
            var penna = new Pen(new LinearGradientBrush(Color.FromArgb(0xC0, 0xFF, 0xFF, 0xFF), Color.FromArgb(0x30, 0xFF, 0xFF, 0xFF), 60), 3);
            c.DrawRoundedRectangle(fondo, penna, r, 40, 40);
            if (cosa is string)
            {
                var t = Testi.Fai("\uE8D6", 104, Brushes.White, "Segoe Fluent Icons");
                c.DrawText(t, new Point((lato - t.Width) / 2, (lato - t.Height) / 2));
            }
        }
        var b = new RenderTargetBitmap(lato, lato, 96, 96, PixelFormats.Pbgra32);
        b.Render(v);
        b.Freeze();
        return b;
    }
}

static class Testi
{
    public static FormattedText Fai(string testo, double corpo, Brush colore, string carattere = "Poppins, Segoe UI")
    {
        return new FormattedText(testo, CultureInfo.CurrentUICulture, FlowDirection.LeftToRight,
            new Typeface(new FontFamily(carattere), FontStyles.Normal, FontWeights.Normal, FontStretches.Normal), corpo, colore);
    }
}

// Le barre ai lati dei comandi: il suono vero di adesso parte dal centro e scorre verso i bordi.
class Onda : FrameworkElement
{
    readonly double[] valori = new double[13];
    static readonly Brush colore = new SolidColorBrush(Color.FromRgb(0xFC, 0xAD, 0x51));

    public void Batti(double forza)
    {
        Array.Copy(valori, 0, valori, 1, valori.Length - 1);
        valori[0] = forza;
        InvalidateVisual();
    }

    protected override void OnRender(DrawingContext c)
    {
        double meta = ActualWidth / 2, vuoto = 82, passo = (meta - vuoto) / valori.Length;
        for (var i = 0; i < valori.Length; i++)
        {
            var h = 4 + valori[i] * (ActualHeight - 4) * (1 - 0.35 * i / valori.Length);
            c.PushOpacity(1 - 0.75 * i / valori.Length);
            foreach (var x in new[] { meta + vuoto + i * passo, meta - vuoto - i * passo - 3.5 })
                c.DrawRoundedRectangle(colore, null, new Rect(x, (ActualHeight - h) / 2, 3.5, h), 1.75, 1.75);
            c.Pop();
        }
    }
}

// Temperatura delle prossime ore. Passandoci sopra dice ora, gradi e pioggia di quel punto.
class Curva : FrameworkElement
{
    List<OraMeteo> ore = new List<OraMeteo>();
    int sopra = -1;

    public Curva()
    {
        MouseMove += (s, e) => Sopra((int)Math.Round((e.GetPosition(this).X - Lato) / Passo));
        MouseLeave += (s, e) => Sopra(-1);
    }

    const double Lato = 18;
    double Passo { get { return Math.Max(1, (ActualWidth - 2 * Lato) / Math.Max(1, ore.Count - 1)); } }
    void Sopra(int i) { i = i < 0 ? -1 : Math.Min(i, ore.Count - 1); if (i != sopra) { sopra = i; InvalidateVisual(); } }
    public void Metti(List<OraMeteo> nuove) { ore = nuove; InvalidateVisual(); }

    protected override void OnRender(DrawingContext c)
    {
        c.DrawRectangle(Brushes.Transparent, null, new Rect(RenderSize));       // prende il mouse ovunque
        if (ore.Count < 2) return;
        Brush testo = (Brush)FindResource("Testo"), spento = (Brush)FindResource("Spento"), accento = (Brush)FindResource("Accento");
        double min = ore.Min(o => o.Gradi), max = Math.Max(min + 2, ore.Max(o => o.Gradi)), su = 26, giu = ActualHeight - 26;
        var p = ore.Select((o, i) => new Point(Lato + i * Passo, giu - (o.Gradi - min) / (max - min) * (giu - su))).ToList();
        var linea = new StreamGeometry();
        using (var g = linea.Open()) { g.BeginFigure(p[0], false, false); Morbida(g, p); }
        var area = new StreamGeometry();
        using (var g = area.Open())
        {
            g.BeginFigure(new Point(p[0].X, giu + 8), true, true);
            g.LineTo(p[0], false, false);
            Morbida(g, p);
            g.LineTo(new Point(p[p.Count - 1].X, giu + 8), false, false);
        }
        c.DrawGeometry(new LinearGradientBrush(Color.FromArgb(0x60, 0x2E, 0x9B, 0xEF), Color.FromArgb(0, 0x2E, 0x9B, 0xEF), 90), null, area);
        c.DrawGeometry(null, new Pen(accento, 2.5) { StartLineCap = PenLineCap.Round, EndLineCap = PenLineCap.Round }, linea);
        for (var i = 0; i < ore.Count; i += 3)
        {
            Scrivi(c, ore[i].Quando.ToString("HH"), 10.5, spento, p[i].X, ActualHeight - 16);
            if (sopra < 0) Scrivi(c, Math.Round(ore[i].Gradi) + "°", 11.5, testo, p[i].X, p[i].Y - 21);
        }
        if (sopra < 0) { c.DrawEllipse(Brushes.White, new Pen(accento, 2.5), p[0], 4.5, 4.5); return; }
        c.DrawLine(new Pen(spento, 1) { DashStyle = DashStyles.Dash }, new Point(p[sopra].X, su - 6), new Point(p[sopra].X, giu + 6));
        c.DrawEllipse(Brushes.White, new Pen(accento, 2.5), p[sopra], 5, 5);
        var dice = Testi.Fai(ore[sopra].Quando.ToString("HH:mm") + "   " + Math.Round(ore[sopra].Gradi) + "°   pioggia " + ore[sopra].Pioggia + "%", 11, Brushes.White);
        var x = Math.Max(0, Math.Min(ActualWidth - dice.Width - 20, p[sopra].X - dice.Width / 2 - 10));
        c.DrawRoundedRectangle(new SolidColorBrush(Color.FromRgb(0x0F, 0x1B, 0x2A)), null, new Rect(x, 0, dice.Width + 20, 22), 11, 11);
        c.DrawText(dice, new Point(x + 10, 3));
    }

    static void Scrivi(DrawingContext c, string cosa, double corpo, Brush colore, double x, double y)
    {
        var t = Testi.Fai(cosa, corpo, colore);
        c.DrawText(t, new Point(x - t.Width / 2, y));
    }

    // Curva che passa per tutti i punti senza inventare massimi: maniglie orizzontali.
    static void Morbida(StreamGeometryContext g, List<Point> p)
    {
        for (var i = 1; i < p.Count; i++)
        {
            var m = (p[i].X - p[i - 1].X) / 2;
            g.BezierTo(new Point(p[i - 1].X + m, p[i - 1].Y), new Point(p[i].X - m, p[i].Y), p[i], true, true);
        }
    }
}

// Il cielo della scheda meteo: sole o luna, nuvole, pioggia o neve, su piani diversi che si spostano con il mouse.
class Cielo
{
    readonly Canvas posto;
    readonly List<KeyValuePair<TranslateTransform, double>> piani = new List<KeyValuePair<TranslateTransform, double>>();

    public Cielo(Canvas posto) { this.posto = posto; }

    public static Brush Sfondo(string tempo, bool giorno)
    {
        var c = !giorno ? new[] { "#2C62AE", "#0C1A38" } : tempo == "sole" ? new[] { "#4FB0F5", "#0A62BE" } : tempo == "pioggia" || tempo == "temporale" ? new[] { "#5C7196", "#2A3150" }
            : tempo == "neve" ? new[] { "#7E93B4", "#46547A" } : new[] { "#6E97C2", "#2C4A72" };
        return new LinearGradientBrush((Color)ColorConverter.ConvertFromString(c[0]), (Color)ColorConverter.ConvertFromString(c[1]), 55);
    }

    // Ogni piano ha la sua profondità: più è vicino, più si muove.
    public void Aggiungi(UIElement cosa, double profondita, double x, double y)
    {
        var t = new TranslateTransform();
        cosa.RenderTransform = t;
        cosa.IsHitTestVisible = false;
        Canvas.SetLeft(cosa, x);
        Canvas.SetTop(cosa, y);
        posto.Children.Add(cosa);
        Segui(t, profondita);
    }

    public void Segui(TranslateTransform t, double profondita) { piani.Add(new KeyValuePair<TranslateTransform, double>(t, profondita)); }

    public void Disegna(string tempo, bool giorno, params KeyValuePair<TranslateTransform, double>[] altri)
    {
        posto.Children.Clear();
        piani.Clear();
        piani.AddRange(altri);
        var nuvole = tempo == "sole" ? 0 : tempo == "poco" ? 1 : 2;
        if (tempo == "sole" || tempo == "poco" || tempo == "nuvole" || tempo == "nebbia")
        {
            var alone = new RadialGradientBrush(giorno ? Color.FromArgb(0xB0, 0xFF, 0xE2, 0x9A) : Color.FromArgb(0x70, 0xBF, 0xDB, 0xFF), Colors.Transparent);
            Aggiungi(new Ellipse { Width = 220, Height = 220, Fill = alone }, -3, 160, -42);
            var disco = giorno ? new LinearGradientBrush(Color.FromRgb(0xFF, 0xF3, 0xCF), Color.FromRgb(0xFF, 0xB8, 0x4D), 90) : new LinearGradientBrush(Color.FromRgb(0xFF, 0xFF, 0xFF), Color.FromRgb(0xA9, 0xC4, 0xF0), 60);
            Aggiungi(new Ellipse { Width = 92, Height = 92, Fill = disco }, -6, 224, 22);
        }
        if (!giorno) for (var i = 0; i < 16; i++) Aggiungi(new Ellipse { Width = 1.5 + i % 3, Height = 1.5 + i % 3, Fill = Brushes.White, Opacity = 0.3 + 0.12 * (i % 5) }, -2, (i * 83 + 20) % 330, (i * 47 + 12) % 120);
        if (nuvole > 1) Aggiungi(Nuvola(0.8, tempo), 5, 140, 58);
        if (nuvole > 0) Aggiungi(Nuvola(1.1, tempo), 10, 186, 72);
        if (tempo == "nebbia") for (var i = 0; i < 3; i++) Aggiungi(new Border { Width = 190 - 30 * i, Height = 7, CornerRadius = new CornerRadius(3.5), Background = Brushes.White, Opacity = 0.42 - 0.08 * i }, 14, 160 + 22 * i, 146 + 15 * i);
        if (tempo == "pioggia" || tempo == "temporale" || tempo == "neve")
            for (var i = 0; i < 11; i++)
                Aggiungi(tempo == "neve" ? (Shape)new Ellipse { Width = 6, Height = 6, Fill = Brushes.White, Opacity = 0.85 }
                    : new Line { X1 = 5, X2 = 0, Y1 = 0, Y2 = 15, Stroke = Brushes.White, StrokeThickness = 2, Opacity = 0.65, StrokeStartLineCap = PenLineCap.Round, StrokeEndLineCap = PenLineCap.Round }, 14, 176 + i * 14, 146 + (i * 29) % 44);
        if (tempo == "temporale")
            Aggiungi(new Path { Data = Geometry.Parse("M18,0 L0,30 L13,30 L7,54 L30,20 L16,20 L24,0 Z"), Fill = new SolidColorBrush(Color.FromRgb(0xFF, 0xD2, 0x5E)) }, 16, 250, 132);
    }

    // La copertina di Start: cerchi d'acqua che si allargano da dietro la foto, un nastro arancione e onde in basso. Il colore segue il saluto. Torna lo sfondo della scheda.
    public Brush Copertina(string saluto, params KeyValuePair<TranslateTransform, double>[] altri)
    {
        posto.Children.Clear();
        piani.Clear();
        piani.AddRange(altri);
        var c = saluto == "Buongiorno" ? new[] { "#5AB4F7", "#0A5FC0" } : saluto == "Buon pomeriggio" ? new[] { "#2B95EE", "#0A4C9E" } : saluto == "Buonasera" ? new[] { "#3A6CC8", "#152A63" } : new[] { "#24458F", "#0A1330" };
        const double x = 578, y = 118;          // il centro sta dietro la foto
        foreach (var r in new[] { 330.0, 250, 178, 114 })
            Aggiungi(new Ellipse { Width = 2 * r, Height = 2 * r, Fill = new LinearGradientBrush(Color.FromArgb(0x30, 0xFF, 0xFF, 0xFF), Color.FromArgb(0x06, 0xFF, 0xFF, 0xFF), 65),
                Stroke = new LinearGradientBrush(Color.FromArgb(0x70, 0xFF, 0xFF, 0xFF), Color.FromArgb(0, 0xFF, 0xFF, 0xFF), 65), StrokeThickness = 1 }, r / -60, x - r, y - r);
        Aggiungi(Onda("M0,96 C120,20 230,150 370,84 C500,24 600,60 720,0 L720,190 L0,190 Z", 0x2E), 4, -16, 74);
        Aggiungi(new Path { Data = Geometry.Parse("M0,92 C110,130 210,28 350,64 C470,96 560,20 720,34"), StrokeThickness = 3.5, StrokeStartLineCap = PenLineCap.Round,
            Stroke = new LinearGradientBrush(new GradientStopCollection { new GradientStop(Color.FromArgb(0, 0xFC, 0xAD, 0x51), 0.25), new GradientStop(Color.FromRgb(0xFE, 0xC2, 0x79), 0.7), new GradientStop(Color.FromRgb(0xE4, 0x80, 0x38), 1) }, 0) }, 8, -16, 66);
        Aggiungi(Onda("M0,60 C140,110 240,10 380,44 C520,80 620,10 720,30 L720,120 L0,120 Z", 0x3C), 11, -16, 116);
        return new LinearGradientBrush((Color)ColorConverter.ConvertFromString(c[0]), (Color)ColorConverter.ConvertFromString(c[1]), 35);
    }

    static Path Onda(string forma, byte forza)
    {
        return new Path { Data = Geometry.Parse(forma), Fill = new LinearGradientBrush(Color.FromArgb((byte)(forza / 3), 0xFF, 0xFF, 0xFF), Color.FromArgb(forza, 0xFF, 0xFF, 0xFF), 0) };
    }

    static Path Nuvola(double grande, string tempo)
    {
        var g = new GeometryGroup { FillRule = FillRule.Nonzero };
        g.Children.Add(new EllipseGeometry(new Point(36, 48), 26, 24));
        g.Children.Add(new EllipseGeometry(new Point(70, 34), 34, 33));
        g.Children.Add(new EllipseGeometry(new Point(106, 46), 27, 26));
        g.Children.Add(new RectangleGeometry(new Rect(12, 46, 120, 27), 13, 13));
        g.Transform = new ScaleTransform(grande, grande);
        g.Freeze();
        var cupa = tempo == "pioggia" || tempo == "temporale";
        return new Path { Data = g, Fill = new LinearGradientBrush(Color.FromArgb(0xF4, 0xFF, 0xFF, 0xFF), cupa ? Color.FromArgb(0xC0, 0x9D, 0xAC, 0xCC) : Color.FromArgb(0xB0, 0xCF, 0xE0, 0xF4), 90) };
    }

    // x, y da -1 a 1: dove sta il mouse sul pannello.
    public void Guarda(double x, double y)
    {
        foreach (var p in piani)
        {
            p.Key.BeginAnimation(TranslateTransform.XProperty, Verso(-x * p.Value));
            p.Key.BeginAnimation(TranslateTransform.YProperty, Verso(-y * p.Value * 0.5));
        }
    }

    static DoubleAnimation Verso(double a) { return new DoubleAnimation(a, TimeSpan.FromMilliseconds(320)) { EasingFunction = new CubicEase { EasingMode = EasingMode.EaseOut } }; }
}

// Un mese alla volta, grande quanto lo spazio che c'è. Rotellina, touchpad e frecce portano a quello prima o dopo.
class Mesi : FrameworkElement
{
    const int Indietro = 3, Avanti = 24;                 // fin dove si leggono gli eventi
    static readonly DependencyProperty Dove = DependencyProperty.Register("Dove", typeof(double), typeof(Mesi), new FrameworkPropertyMetadata(0.0, FrameworkPropertyMetadataOptions.AffectsRender));
    int mese;                                            // quello che si vede: 0 = questo
    DateTime sopra;
    public DateTime Scelto;                              // MinValue = nessuno
    public Func<DateTime, IList<Brush>> Colori = g => null;      // i calendari con qualcosa quel giorno
    public Action<DateTime> Tocca = g => { };
    public Action<DateTime> Cambia = m => { };           // il mese che si vede

    public Mesi()
    {
        Focusable = true;
        FocusVisualStyle = null;
        ClipToBounds = true;
        System.Windows.Automation.AutomationProperties.SetName(this, "Calendario");
        MouseWheel += (s, e) => { e.Handled = true; Rotella(e.Delta); };
        MouseMove += (s, e) => Sopra(Giorno(e.GetPosition(this)));
        MouseLeave += (s, e) => Sopra(DateTime.MinValue);
        MouseLeftButtonUp += (s, e) => { var g = Giorno(e.GetPosition(this)); if (g != DateTime.MinValue) { Focus(); Tocca(g); } };
        KeyDown += (s, e) =>
        {
            var passo = e.Key == System.Windows.Input.Key.Left ? -1 : e.Key == System.Windows.Input.Key.Right ? 1 : e.Key == System.Windows.Input.Key.Up ? -7 : e.Key == System.Windows.Input.Key.Down ? 7 : 0;
            if (passo == 0) return;
            e.Handled = true;
            var g = (Scelto == DateTime.MinValue ? DateTime.Today : Scelto).AddDays(passo);
            if (Lontano(g) >= -Indietro && Lontano(g) <= Avanti) Tocca(g);
        };
    }

    static DateTime Mese(int i) { return new DateTime(DateTime.Today.Year, DateTime.Today.Month, 1).AddMonths(i); }
    static int Lontano(DateTime g) { return (g.Year - DateTime.Today.Year) * 12 + g.Month - DateTime.Today.Month; }
    static int Vuoti(DateTime mese) { return ((int)mese.DayOfWeek + 6) % 7; }
    static int Settimane(DateTime m) { return (Vuoti(m) + DateTime.DaysInMonth(m.Year, m.Month) + 6) / 7; }

    public void Mostra(DateTime g) { Vai(Lontano(g), true); }
    public void Scorri(int quanti) { Vai(mese + quanti, true); }
    public void AOggi(bool piano) { Vai(0, piano); }

    void Vai(int a, bool piano)
    {
        mese = Math.Max(-Indietro, Math.Min(Avanti, a));
        BeginAnimation(Dove, new DoubleAnimation(mese, TimeSpan.FromMilliseconds(piano && SystemParameters.ClientAreaAnimation ? 280 : 0)) { EasingFunction = new CubicEase() });
        InvalidateVisual();         // anche se il mese è lo stesso: può essere cambiato il giorno
        Cambia(Mese(mese));
    }

    // Uno scatto di mouse = un mese. Il touchpad manda tanti passi piccoli e continua per inerzia: un mese per gesto, poi si aspetta un attimo.
    int fatto, ultimo, girato;
    void Rotella(int quanto)
    {
        var ora = Environment.TickCount;
        if (ora - ultimo > 300 || Math.Sign(quanto) != Math.Sign(fatto)) fatto = 0;
        ultimo = ora;
        if (ora - girato < 200) return;
        fatto += quanto;
        if (Math.Abs(fatto) < 120) return;
        girato = ora;
        Scorri(-Math.Sign(fatto));
        fatto = 0;
    }

    void Sopra(DateTime g) { if (g == sopra) return; sopra = g; Cursor = g == DateTime.MinValue ? null : System.Windows.Input.Cursors.Hand; ToolTip = g == DateTime.MinValue ? null : Regole.Festa(g); InvalidateVisual(); }

    DateTime Giorno(Point p)
    {
        var m = Mese(mese);
        if (p.X < 0 || p.X >= ActualWidth || p.Y < 0 || p.Y >= ActualHeight) return DateTime.MinValue;
        var n = (int)(p.Y / (ActualHeight / Settimane(m))) * 7 + (int)(p.X / (ActualWidth / 7)) - Vuoti(m);
        return n < 0 || n >= DateTime.DaysInMonth(m.Year, m.Month) ? DateTime.MinValue : m.AddDays(n);
    }

    protected override void OnRender(DrawingContext c)
    {
        c.DrawRectangle(Brushes.Transparent, null, new Rect(RenderSize));       // prende il mouse ovunque
        var dove = (double)GetValue(Dove);
        for (var i = (int)Math.Floor(dove); i <= Math.Ceiling(dove); i++) Disegna(c, Mese(i), (i - dove) * ActualHeight);
    }

    void Disegna(DrawingContext c, DateTime mese, double su)
    {
        Brush testo = (Brush)FindResource("Testo"), festa = (Brush)FindResource("Festa"), accento = (Brush)FindResource("Accento"), passa = (Brush)FindResource("Sopra");
        double largo = ActualWidth / 7, alto = ActualHeight / Settimane(mese);
        for (var d = 0; d < DateTime.DaysInMonth(mese.Year, mese.Month); d++)
        {
            var n = d + Vuoti(mese);
            double x = n % 7 * largo, y = su + n / 7 * alto;
            var g = mese.AddDays(d);
            var oggi = g == DateTime.Today;
            var r = new Rect(x + 2, y + 1.5, Math.Max(0, largo - 4), Math.Max(0, alto - 3));
            if (oggi) c.DrawRoundedRectangle(accento, null, r, 11, 11);
            else if (g == sopra) c.DrawRoundedRectangle(passa, null, r, 11, 11);
            if (g == Scelto) c.DrawRoundedRectangle(null, new Pen(oggi ? testo : accento, 2), Rect.Inflate(r, -1, -1), 10, 10);
            var rosso = Regole.Festa(g) != null || g.DayOfWeek == DayOfWeek.Sunday;
            var colore = oggi ? (Tema.Chiaro ? Brushes.White : (Brush)FindResource("Scuro")) : rosso ? festa : testo;
            var t = Testi.Fai((d + 1).ToString(), 18, colore);
            c.DrawText(t, new Point(x + (largo - t.Width) / 2, y + (alto - t.Height) / 2 - 4));
            var tinte = Colori(g);
            var punti = tinte == null ? 0 : Math.Min(3, tinte.Count);
            for (var k = 0; k < punti; k++) c.DrawEllipse(oggi ? colore : tinte[k], null, new Point(x + largo / 2 + (k - (punti - 1) / 2.0) * 8, y + alto / 2 + 14), 2.6, 2.6);
        }
    }
}
