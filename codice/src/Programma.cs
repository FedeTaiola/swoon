// Avvio. Opzioni: --avvio (accesso a Windows: se è già accesa non fa niente), --install, --uninstall, --mostra, --errore, --foto <testo> <file.png>
using System;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;
using System.Threading;
using System.Windows;
using System.Windows.Interop;
using System.Windows.Media;
using Microsoft.Win32;

static class Programma
{
    static readonly string Posto = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.LocalApplicationData), @"Programs\Trova\Trova.exe");
    static readonly string Diario = Path.Combine(Path.GetDirectoryName(Posto), "errori.log");
    const string Run = @"Software\Microsoft\Windows\CurrentVersion\Run";

    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] static extern int RegisterApplicationRestart(string argomenti, int opzioni);

    [STAThread]
    static void Main(string[] args)
    {
        var opzione = args.Length > 0 ? args[0] : "";
        if (opzione == "--install" || opzione == "--uninstall") { Installa(opzione == "--install"); return; }

        try { Personale.Carica(); } catch (Exception e) { Annota("personale.json non letto", e); }
        var app = new Application { ShutdownMode = ShutdownMode.OnExplicitShutdown };
        if (opzione == "--foto" && args.Length == 3)
        {
            Everything.Avvia();
            new Finestra().Foto(args[1], Path.GetFullPath(args[2]));
            app.Run();
            return;
        }

        bool primo;
        using (var unico = new Mutex(true, "TrovaUnico", out primo))
        using (var richiamo = new EventWaitHandle(false, EventResetMode.AutoReset, "TrovaMostra"))
        {
            if (!primo) { if (opzione != "--avvio") richiamo.Set(); return; }
            Proteggi(app);
            Everything.Avvia();
            Barra.Avvia();
            Abitudini.Ascolta();
            app.Exit += (s, e) => Abitudini.Salva();
            var f = new Finestra();
            ThreadPool.RegisterWaitForSingleObject(richiamo, (s, scaduto) => f.W.Dispatcher.BeginInvoke(new Action(f.DalPulsante)), null, -1, false);
            var tasto = new TastoWin(fatto => f.W.Dispatcher.BeginInvoke(new Action(() => { fatto(); f.Alterna(); })));
            // I pannelli della barra: pronti qualche secondo dopo l'avvio, ognuno risponde al suo richiamo.
            f.W.Dispatcher.BeginInvoke(new Action(() =>
            {
                var sinistra = new Sinistra();
                var oggi = new Oggi();
                sinistra.Prepara();
                oggi.Prepara();
                f.W.Dispatcher.BeginInvoke(new Action(f.Prepara), System.Windows.Threading.DispatcherPriority.ApplicationIdle);
                foreach (var nome in new[] { "Rete", "Audio", "Energia", "Oggi" })
                {
                    var parte = nome;
                    var pannello = parte == "Oggi" ? (Pannello)oggi : sinistra;
                    ThreadPool.RegisterWaitForSingleObject(new EventWaitHandle(false, EventResetMode.AutoReset, "Trova" + parte),
                        (s, scaduto) => f.W.Dispatcher.BeginInvoke(new Action(pannello.Alterna)), null, -1, false);
                }
            }), System.Windows.Threading.DispatcherPriority.ApplicationIdle);
            if (opzione == "--errore")      // prova delle protezioni: il primo errore va nel diario, il secondo la fa cadere e Windows la riavvia
                foreach (var dopo in new[] { 65, 67 })
                {
                    var t = new System.Windows.Threading.DispatcherTimer { Interval = TimeSpan.FromSeconds(dopo) };
                    t.Tick += (s, e) => { t.Stop(); throw new InvalidOperationException("errore finto"); };
                    t.Start();
                }
            if (opzione == "--mostra") f.W.Dispatcher.BeginInvoke(new Action(f.Alterna));
            using (Icona.Crea(f.Alterna, app.Shutdown, Diario)) app.Run();
            GC.KeepAlive(tasto);
        }
    }

    // Un errore isolato finisce nel diario e Trova continua; due in 5 secondi la fanno cadere e Windows la riavvia
    // (lo fa solo se era accesa da almeno un minuto: così non può girare a vuoto).
    static void Proteggi(Application app)
    {
        RegisterApplicationRestart("", 4 | 8 /* non dopo aggiornamenti o riavvii: lì c'è già l'avvio automatico */);
        var ultimo = DateTime.MinValue;
        app.DispatcherUnhandledException += (s, e) =>
        {
            e.Handled = DateTime.Now - ultimo > TimeSpan.FromSeconds(5);
            ultimo = DateTime.Now;
            if (e.Handled) Annota("errore", e.Exception);
        };
        AppDomain.CurrentDomain.UnhandledException += (s, e) => Annota("CADUTA", e.ExceptionObject);
    }

    static void Annota(string cosa, object errore)
    {
        try
        {
            if (File.Exists(Diario) && new FileInfo(Diario).Length > 200000) File.Delete(Diario);
            File.AppendAllText(Diario, string.Format("{0:yyyy-MM-dd HH:mm:ss}  {1}\r\n{2}\r\n\r\n", DateTime.Now, cosa, errore));
        }
        catch (IOException) { }
        catch (UnauthorizedAccessException) { }
    }

    // Solo per l'utente corrente, senza permessi di amministratore.
    static void Installa(bool si)
    {
        foreach (var p in Process.GetProcessesByName("Trova").Where(p => p.Id != Process.GetCurrentProcess().Id)) { p.Kill(); p.WaitForExit(3000); }
        using (var chiave = Registry.CurrentUser.CreateSubKey(Run))
        {
            if (si)
            {
                Directory.CreateDirectory(Path.GetDirectoryName(Posto));
                var io = Process.GetCurrentProcess().MainModule.FileName;
                File.Copy(io, Posto, true);
                Registry.SetValue(@"HKEY_CURRENT_USER\Software\Trova", "Codice", Path.GetDirectoryName(Path.GetDirectoryName(io)));
                // Riserva: di solito l'ha già avviata l'attività «Trova avvio», che non aspetta gli altri programmi.
                chiave.SetValue("Trova", "\"" + Posto + "\" --avvio");
                Process.Start(Posto);
            }
            else
            {
                chiave.DeleteValue("Trova", false);
                if (File.Exists(Posto)) File.Delete(Posto);
            }
        }
        Console.WriteLine(si ? "Installato" : "Disinstallato");
    }
}
