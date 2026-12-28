// Il vetro dei pannelli: lo sfondo del desktop rimpicciolito, sfocato e scurito una volta sola, come il materiale Mica di Windows 11.
// shortcut: non mostra le finestre che ha dietro; rifotografare lo schermo a ogni apertura costava 30-90 ms e un ridisegno intero.
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using System.Windows.Media.Animation;
using System.Windows.Media.Imaging;
using System.Windows.Shapes;

static class Vetro
{
    const int Meno = 8;                     // un punto di vetro ogni 8 dello schermo: sfocato non si vede, e costa 64 volte meno
    public const int Tetto = 88, Suolo = 190;      // oltre questi limiti il testo (bianco sul vetro scuro, scuro su quello chiaro) non si legge più

    static readonly string file = System.IO.Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), @"Microsoft\Windows\Themes\TranscodedWallpaper");
    static DateTime del;
    static Size misura;
    static int[] punti;
    static int largo;
    static readonly BitmapSource[] lastre = new BitmapSource[2];

    // Quella già pronta, finché sfondo e schermo sono gli stessi.
    public static BitmapSource Lastra(bool chiaro)
    {
        var area = SystemParameters.WorkArea;
        var ora = System.IO.File.GetLastWriteTimeUtc(file);
        if (punti == null || ora != del || area.Size != misura)
        {
            del = ora;
            misura = area.Size;
            lastre[0] = lastre[1] = null;
            punti = Desktop((int)area.X, (int)area.Y, (int)area.Width, (int)area.Height, out largo);
        }
        var i = chiaro ? 1 : 0;
        return lastre[i] ?? (lastre[i] = Immagine(Lavora(punti, largo, punti.Length / largo, 6, chiaro, true), largo, punti.Length / largo));
    }

    // I punti dello sfondo dietro l'area di lavoro. shortcut: lo stile «Riempi», il più comune; con gli altri il vetro è solo un po' diverso dal vero.
    static int[] Desktop(int x, int y, int larga, int alta, out int l)
    {
        l = Math.Max(1, larga / Meno);
        var a = Math.Max(1, alta / Meno);
        var esce = new int[l * a];
        using (var b = new System.Drawing.Bitmap(l, a, System.Drawing.Imaging.PixelFormat.Format32bppRgb))
        {
            using (var g = System.Drawing.Graphics.FromImage(b))
            {
                g.Clear(System.Drawing.SystemColors.Desktop);
                try
                {
                    using (var f = System.Drawing.Image.FromFile(file))
                    {
                        double sl = SystemParameters.PrimaryScreenWidth, sa = SystemParameters.PrimaryScreenHeight, k = Math.Max(sl / f.Width, sa / f.Height) / Meno;
                        g.DrawImage(f, (float)((sl / Meno - f.Width * k) / 2 - (double)x / Meno), (float)((sa / Meno - f.Height * k) / 2 - (double)y / Meno), (float)(f.Width * k), (float)(f.Height * k));
                    }
                }
                catch (Exception e) { System.Diagnostics.Debug.WriteLine(e); }     // sfondo a tinta unita o file occupato: resta il colore del desktop
            }
            var d = b.LockBits(new System.Drawing.Rectangle(0, 0, l, a), System.Drawing.Imaging.ImageLockMode.ReadOnly, b.PixelFormat);
            Marshal.Copy(d.Scan0, esce, 0, esce.Length);
            b.UnlockBits(d);
        }
        return esce;
    }

    // La copertina del disco come sfondo della sua scheda.
    public static BitmapSource Copertina(BitmapSource img)
    {
        const int lato = 32;
        var piccola = new FormatConvertedBitmap(new TransformedBitmap(img, new ScaleTransform((double)lato / img.PixelWidth, (double)lato / img.PixelHeight)), PixelFormats.Bgr32, null, 0);
        var punti = new int[piccola.PixelWidth * piccola.PixelHeight];
        piccola.CopyPixels(punti, piccola.PixelWidth * 4, 0);
        return Immagine(Lavora(punti, piccola.PixelWidth, piccola.PixelHeight, 2, false, false), piccola.PixelWidth, piccola.PixelHeight);
    }

    static BitmapSource Immagine(int[] punti, int l, int a)
    {
        var s = BitmapSource.Create(l, a, 96, 96, PixelFormats.Bgr32, null, punti, l * 4);
        s.Freeze();
        return s;
    }

    // Sfoca, ravviva i colori, scurisce o schiarisce quanto basta e (luci) aggiunge il riflesso blu e quello azzurro.
    public static int[] Lavora(int[] punti, int l, int a, int raggio, bool chiaro, bool luci)
    {
        var c = new float[3][];
        double media = 0;
        for (var k = 0; k < 3; k++)
        {
            c[k] = new float[punti.Length];
            for (var i = 0; i < punti.Length; i++) c[k][i] = (punti[i] >> (16 - 8 * k)) & 255;
            for (var giro = 0; giro < 3; giro++) { c[k] = Striscia(c[k], l, a, raggio, 1, l); c[k] = Striscia(c[k], a, l, raggio, l, 1); }
        }
        for (var i = 0; i < punti.Length; i++) media += Luce(c[0][i], c[1][i], c[2][i]);
        var scuro = Math.Min(0.8, 74 / Math.Max(1, media / punti.Length));
        var esce = new int[punti.Length];
        for (var i = 0; i < esce.Length; i++)
        {
            double r = c[0][i], g = c[1][i], b = c[2][i], luce = Luce(r, g, b);
            r = luce + (r - luce) * 1.5; g = luce + (g - luce) * 1.5; b = luce + (b - luce) * 1.5;
            if (chiaro) { r = 118 + r * 0.44; g = 114 + g * 0.44; b = 112 + b * 0.44; }
            else { r = r * scuro + 8; g = g * scuro + 7; b = b * scuro + 7; }
            if (luci)
            {
                double x = (double)(i % l) / l, y = (double)(i / l) / a;
                double blu = Macchia(x - 0.72, y - 0.78, 0.09), azzurro = Macchia(x - 0.2, y - 0.25, 0.08);
                if (chiaro) { r -= 44 * blu + 26 * azzurro; g -= 8 * blu; b += 22 * blu + 16 * azzurro; }
                else { r -= 6 * blu; g += 26 * blu + 18 * azzurro; b += 84 * blu + 44 * azzurro; }
            }
            r = Math.Max(0, r); g = Math.Max(0, g); b = Math.Max(0, b);
            for (var giro = 0; chiaro && giro < 4; giro++)      // più giri: un colore già pieno (255) non può salire, tocca agli altri
            {
                var manca = Math.Max(0, Suolo + 1 - Luce(Math.Min(255, r), Math.Min(255, g), Math.Min(255, b)));
                r += manca; g += manca; b += manca;
            }
            var troppa = chiaro ? 1 : Math.Min(1, Tetto / Math.Max(1, Luce(r, g, b)));
            var grana = ((i * 7919 + i / l * 104729) & 63) / 64.0 - (chiaro ? 0 : 1);       // senza, le sfumature lunghe fanno le strisce
            esce[i] = Byte(r * troppa + grana) << 16 | Byte(g * troppa + grana) << 8 | Byte(b * troppa + grana);
        }
        return esce;
    }

    static double Macchia(double x, double y, double larga) { return Math.Exp(-(x * x + y * y) / larga); }
    static int Byte(double v) { return (int)Math.Max(0, Math.Min(255, v)); }
    static double Luce(double r, double g, double b) { return 0.299 * r + 0.587 * g + 0.114 * b; }

    // Media mobile lungo le righe (passo 1) o le colonne (passo = larghezza); tre giri sembrano una sfocatura vera.
    static float[] Striscia(float[] da, int lunga, int quante, int raggio, int passo, int salto)
    {
        var a = new float[da.Length];
        for (var q = 0; q < quante; q++)
        {
            float somma = 0;
            int riga = q * salto, ultimo = lunga - 1;
            for (var i = -raggio; i <= raggio; i++) somma += da[riga + Math.Max(0, Math.Min(ultimo, i)) * passo];
            for (var i = 0; i < lunga; i++)
            {
                a[riga + i * passo] = somma / (2 * raggio + 1);
                somma += da[riga + Math.Min(ultimo, i + raggio + 1) * passo] - da[riga + Math.Max(0, i - raggio) * passo];
            }
        }
        return a;
    }
}
