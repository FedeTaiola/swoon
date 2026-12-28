// L'icona vicino all'orologio: fa vedere che Trova è accesa e permette di comandarla.
using System;
using System.Diagnostics;
using System.Drawing;
using System.IO;
using System.Linq;
using System.Windows.Forms;
using Microsoft.Win32;

static class Icona
{
    public static NotifyIcon Crea(Action apri, Action chiudi, string errori)
    {
        var menu = new ContextMenu();
        menu.MenuItems.Add(new MenuItem("Apri Trova", (s, e) => apri()) { DefaultItem = true });
        menu.MenuItems.Add("Diario degli errori", (s, e) => Diari(errori));
        menu.MenuItems.Add("-");
        menu.MenuItems.Add("Emergenza: torna a Windows normale...", (s, e) => Emergenza());
        menu.MenuItems.Add("Chiudi Trova fino al prossimo accesso", (s, e) => chiudi());
        var icona = new NotifyIcon { Text = "Trova è accesa", Icon = Disegna(), ContextMenu = menu, Visible = true };
        icona.MouseClick += (s, e) => { if (e.Button == MouseButtons.Left) apri(); };
        return icona;
    }

    static Icon Disegna()
    {
        var lato = SystemInformation.SmallIconSize.Width;
        using (var b = new Bitmap(lato, lato))
        using (var g = Graphics.FromImage(b))
        using (var blu = new SolidBrush(Color.FromArgb(0, 120, 212)))
        using (var penna = new Pen(Color.White, lato / 9f) { EndCap = System.Drawing.Drawing2D.LineCap.Round })
        {
            g.SmoothingMode = System.Drawing.Drawing2D.SmoothingMode.AntiAlias;
            g.FillEllipse(blu, 0, 0, lato - 1, lato - 1);
            g.DrawEllipse(penna, lato * .27f, lato * .25f, lato * .32f, lato * .32f);
            g.DrawLine(penna, lato * .56f, lato * .54f, lato * .72f, lato * .71f);
            return Icon.FromHandle(b.GetHicon());      // una sola per tutta la vita del programma
        }
    }

    static void Diari(string errori)
    {
        var guardiano = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ProgramFiles), @"Trova\diario.log");
        var ci = new[] { guardiano, errori }.Where(File.Exists).ToList();
        if (ci.Count == 0) MessageBox.Show("Nessun errore registrato.", "Trova");
        foreach (var f in ci) Process.Start("notepad.exe", "\"" + f + "\"");
    }

    static void Emergenza()
    {
        var script = Path.Combine((string)Registry.GetValue(@"HKEY_CURRENT_USER\Software\Trova", "Codice", null) ?? "", "emergenza.ps1");
        if (!File.Exists(script)) { MessageBox.Show("Non trovo emergenza.ps1: la cartella del progetto è stata spostata?", "Trova"); return; }
        if (MessageBox.Show("Barra, cartelle e tasto Windows tornano quelli originali. Non si cancella niente.\nWindows chiederà un «Sì».", "Trova", MessageBoxButtons.OKCancel, MessageBoxIcon.Question) == DialogResult.OK)
            Process.Start("powershell.exe", "-NoProfile -ExecutionPolicy Bypass -File \"" + script + "\"");
    }
}
