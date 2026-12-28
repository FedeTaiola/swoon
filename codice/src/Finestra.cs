// La finestra: pagina Start se non scrivi, risultati se scrivi.
using System;
using System.Collections.Generic;
using System.Collections.ObjectModel;
using System.Diagnostics;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Runtime.InteropServices;
using System.Threading;
using System.Windows;
using System.Windows.Automation;
using System.Windows.Controls;
using System.Windows.Data;
using System.Windows.Input;
using System.Windows.Interop;
using System.Windows.Media;
using System.Windows.Media.Animation;
using System.Windows.Media.Imaging;
using System.Windows.Threading;

// Una riga (o una casella): app, file, o il pulsante che apre i risultati di sistema.
class Voce
{
    public string Titolo { get; set; }
    public string Sotto { get; set; }
    public string Percorso { get; set; }
    public string Quando { get; set; }
    public Action Azione;
    public string Gruppo { get; set; }          // in «Tutte le app»: le più usate, o tutte
    public string Segno { get; set; }           // disegno al posto dell'icona (impostazioni, azioni)
    public bool Testata { get; set; }           // titolo di un gruppo
    public bool Migliore { get; set; }          // il primo risultato, più grande
    public string Tipo;
    public DateTime Modificato;
    public int Punti;
    public ImageSource Icona { get { return Percorso == null || Segno != null ? null : Shell.Icona(Percorso); } }
}

class Finestra : Vetrata
{
    [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll", CharSet = CharSet.Unicode)] static extern IntPtr FindWindow(string classe, string titolo);

    readonly TextBox cerca;
    readonly ListBox risultati, griglia;
    readonly FrameworkElement ricerche, inizio, tutte, invito, centro;
    readonly TextBlock stato;
    readonly Cielo cielo;
    static readonly Uso uso = new Uso(Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), @"Trova\uso.txt"));
    readonly Everything mie = new Everything(), altre = new Everything();
    readonly DispatcherTimer attesa = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(60) };
    readonly string fileFissati = Path.Combine(Environment.GetFolderPath(Environment.SpecialFolder.ApplicationData), @"Trova\fissati.txt");

    List<KeyValuePair<string, string>> app = new List<KeyValuePair<string, string>>();
    List<string> fissati = new List<string>();
    IntPtr dialogo;                     // finestra Salva/Apri da cui sei partito, se c'era
    bool tutteAperte, nascosteAperte;
    DateTime chiusa, caricate;
    int altrove;                        // quanti risultati di sistema
    List<Trovato> trovati = new List<Trovato>(), diSistema = new List<Trovato>();

    const int Colonne = 6;              // come in Pannelli.xaml, Griglia

    public Finestra() : base("Start", Moto.Start)
    {
        cerca = Trova<TextBox>("Cerca");
        risultati = Trova<ListBox>("Risultati");
        griglia = Trova<ListBox>("Griglia");
        inizio = Trova<FrameworkElement>("Inizio");
        tutte = Trova<FrameworkElement>("Tutte");
        ricerche = Trova<FrameworkElement>("Ricerche");
        Pagine("Inizio", "Tutte", "Ricerche");
        Filtri();
        invito = Trova<FrameworkElement>("Invito");
        centro = Trova<FrameworkElement>("Centro");
        stato = Trova<TextBlock>("Stato");
        SempreScure("TestiCopertina");
        var canvas = Trova<Canvas>("CieloStart");
        cielo = new Cielo(canvas);
        canvas.SizeChanged += (s, e) => canvas.Clip = new RectangleGeometry(new Rect(e.NewSize), 16, 16);
        W.MouseMove += (s, e) => { var p = e.GetPosition(W); cielo.Guarda(p.X / W.ActualWidth * 2 - 1, p.Y / W.ActualHeight * 2 - 1); };
        Ritratto();
        Copertina();

        attesa.Tick += (s, e) => { attesa.Stop(); Domanda(); };
        cerca.TextChanged += (s, e) =>
        {
            invito.Visibility = cerca.Text.Length == 0 ? Visibility.Visible : Visibility.Hidden;
            nascosteAperte = false;
            if (cerca.Text.Length == 0) { filtro = "Tutto"; quando = 0; ordine = 0; }
            attesa.Stop();
            if (cerca.Text.Trim().Length == 0) PaginaStart();
            else { diSistema.Clear(); altrove = 0; scelto = false; Elenca(); attesa.Start(); }
        };
        W.PreviewKeyDown += Tastiera;
        W.Deactivated += (s, e) => { if (Aperta) { chiusa = DateTime.Now; Esci(); } };
        W.Closing += (s, e) => { e.Cancel = true; Chiudi(); };
        foreach (var lista in new[] { risultati, griglia })
        {
            var l = lista;
            l.PreviewMouseLeftButtonUp += (s, e) => { var v = SottoIlMouse(e); if (v != null) Scegli(v, false); };
            l.PreviewMouseRightButtonUp += (s, e) => { var v = SottoIlMouse(e); if (v != null && v.Percorso != null) Menu(v); };
        }
        Tube();
        Trova<Button>("TutteLeApp").Click += (s, e) => { tutteAperte = !tutteAperte; InCima(); PaginaStart(); cerca.Focus(); };
        Trova<Button>("ClaudeApri").Click += (s, e) => Scegli(new Voce { Percorso = Shell.Tutte.First(a => a.Key == "Claude").Value }, false);
        foreach (var b in Trova<Panel>("Bottoni").Children.OfType<Button>().Where(b => b.Tag != null)) b.Click += Bottone;

        new WindowInteropHelper(W).EnsureHandle();
        Ricarica();
    }

    // ---------- apertura e chiusura ----------

    // Il clic sulla barra prima toglie il primo piano a Trova (che si chiude) e poi la richiama: non va riaperta.
    public void DalPulsante() { if (DateTime.Now - chiusa > TimeSpan.FromMilliseconds(400)) Alterna(); }

    public void Alterna()
    {
        if (Aperta) { Esci(); return; }
        var davanti = GetForegroundWindow();
        dialogo = Dialogo.E(davanti) ? davanti : IntPtr.Zero;
        // È già disegnata da quando si è chiusa. Il resto dopo che è entrata: chi scrive subito non aspetta.
        Mostra(() =>
        {
            Everything.Avvia();
            if (cerca.Text.Length == 0) PaginaStart();
            Usate();
            LeggiConsumi();
            CercaPulsante();
        });
        W.Activate();
        SetForegroundWindow(new WindowInteropHelper(W).Handle);
        Keyboard.Focus(cerca);
    }

    // YouTube: cerca e i quattro posti di sempre.
    void Tube()
    {
        var tube = Trova<TextBox>("Tube");
        Action<string> vai = dove => { Chiudi(); Shell.Apri(dove); };
        Action trova = () => { if (tube.Text.Trim().Length > 0) vai("https://www.youtube.com/results?search_query=" + Uri.EscapeDataString(tube.Text.Trim())); else tube.Focus(); };
        tube.TextChanged += (s, e) => Trova<TextBlock>("TubeInvito").Visibility = tube.Text.Length == 0 ? Visibility.Visible : Visibility.Hidden;
        tube.KeyDown += (s, e) => { if (e.Key == Key.Enter) trova(); };
        Trova<Button>("TubeCerca").Click += (s, e) => trova();
        foreach (var t in new[] { "\uE80F|Home|https://www.youtube.com/", "\uE8EA|Shorts|https://www.youtube.com/shorts", "\uE8F1|Iscrizioni|https://www.youtube.com/feed/subscriptions", "\uE9D2|Studio|https://studio.youtube.com/" })
        {
            var q = t.Split('|');
            var d = new StackPanel { VerticalAlignment = VerticalAlignment.Center };
            d.Children.Add(new TextBlock { Text = q[0], Style = Stile("Segno"), FontSize = 18 });
            d.Children.Add(new TextBlock { Text = q[1], FontSize = 11, HorizontalAlignment = HorizontalAlignment.Center, Margin = new Thickness(0, 3, 0, 0) });
            var b = new Button { Content = d, Style = Stile("Riga"), Height = double.NaN, Margin = new Thickness(3, 0, 3, 0), Tag = "si" };
            System.Windows.Automation.AutomationProperties.SetName(b, "YouTube " + q[1]);
            b.Click += (s, e) => vai(q[2]);
            Trova<Panel>("TubePosti").Children.Add(b);
        }
    }

    protected override void Aggiorna() { PaginaStart(); CercaPulsante(); }

    // Dov'è il pulsante Start sulla barra: tutto nasce da lì. Si chiede a Windows da un altro filo (8-43 ms), per la volta dopo.
    static Rect pulsante;
    static void CercaPulsante()
    {
        System.Threading.Tasks.Task.Run(() =>
        {
            try
            {
                var barra = AutomationElement.FromHandle(FindWindow("Shell_TrayWnd", null));
                pulsante = barra.FindFirst(TreeScope.Descendants, new PropertyCondition(AutomationElement.AutomationIdProperty, "StartButton")).Current.BoundingRectangle;
            }
            catch (Exception e) { Debug.WriteLine(e); }       // barra che riparte o pulsante non trovato: vale l'ultimo posto, o il centro
        });
    }

    protected override IEnumerable<Pezzo> Pezzi()
    {
        var da = pulsante.Width > 0 ? radice.PointFromScreen(new Point(pulsante.X + pulsante.Width / 2, pulsante.Y + pulsante.Height / 2)) : new Point(radice.ActualWidth / 2, radice.ActualHeight + 40);
        var turno = 0;
        foreach (var n in new[] { "Ricerca", "VetroCentro", "Preferite" })
        {
            var c = Trova<FrameworkElement>(n);
            yield return new Pezzo { Cosa = c, Da = da - (Point)(VisualTreeHelper.GetOffset(c) + new Vector(c.ActualWidth / 2, c.ActualHeight / 2)), Scala = 0.12, Turno = turno++, Vetro = true };
        }
        yield return new Pezzo { Cosa = Trova<FrameworkElement>("CieloStart"), Scala = 0.6, Turno = 4 };
        yield return new Pezzo { Cosa = Trova<FrameworkElement>("Cornice"), Scala = 0.7, Perno = new Point(0.5, 1), Turno = 5 };       // la foto si alza dalla cornice
        yield return new Pezzo { Cosa = Trova<FrameworkElement>("SchedaTube"), Scala = 0.65, Perno = new Point(0.5, 1), Turno = 5 };
        yield return new Pezzo { Cosa = Trova<FrameworkElement>("SchedaClaude"), Scala = 0.65, Perno = new Point(0.5, 1), Turno = 6 };
        turno = 5;
        foreach (FrameworkElement i in Trova<Panel>("AppMie").Children) yield return new Pezzo { Cosa = i, Scala = 0.3, Turno = turno++ };
    }

    protected override void Posto()
    {
        var area = SystemParameters.WorkArea;
        W.Left = area.Left + (area.Width - W.ActualWidth) / 2;
        W.Top = area.Bottom - W.ActualHeight + Orlo;
        Posa();
    }

    // ---------- copertina ----------

    // Nome e foto (già scontornata) di chi la usa. Senza foto, o se non è un'immagine, il posto resta vuoto.
    void Ritratto()
    {
        Trova<TextBlock>("NomeStart").Text = Personale.Nome;
        if (!File.Exists(Personale.Foto)) return;
        try { using (var s = File.OpenRead(Personale.Foto)) Trova<Image>("Ritratto").Source = BitmapFrame.Create(s, BitmapCreateOptions.None, BitmapCacheOption.OnLoad); }
        catch (Exception e) { Debug.WriteLine(e); }
    }

    string momento;
    void Copertina()
    {
        var saluto = Regole.Saluto(DateTime.Now.Hour);
        if (momento == saluto) return;          // rifarla uguale vorrebbe dire ridisegnarla tutta
        momento = saluto;
        Trova<TextBlock>("SalutoStart").Text = saluto;
        Trova<Border>("SchedaCopertina").Background = cielo.Copertina(saluto, new KeyValuePair<TranslateTransform, double>((TranslateTransform)Trova<FrameworkElement>("Foto").RenderTransform, 14),
            new KeyValuePair<TranslateTransform, double>((TranslateTransform)Trova<FrameworkElement>("TestiCopertina").RenderTransform, -5));
    }

    void Chiudi() { if (Aperta) Nascondi(false, Pulisci); }
    void Esci() { if (Aperta) Nascondi(true, Pulisci); }

    void Pulisci()
    {
        // La pagina di partenza si rimette adesso, da coperta: alla prossima apertura è già lì.
        cerca.Text = "";
        Trova<TextBox>("Tube").Text = "";
        filtro = "Tutto"; quando = ordine = totaleMie = 0;
        tutteAperte = false;
        PaginaStart();
        risultati.ItemsSource = null;
        trovati.Clear();
        perNome.Clear();
        intesi.Clear();
        diSistema.Clear();
        W.Dispatcher.BeginInvoke(new Action(Ricarica), DispatcherPriority.ApplicationIdle);   // pronta per la prossima volta
    }

    // ---------- pagina Start ----------

    void Ricarica()
    {
        // Chiedere le app a Windows costa memoria: ogni 10 minuti basta.
        if (DateTime.Now - caricate < TimeSpan.FromMinutes(10)) { GC.Collect(); return; }
        caricate = DateTime.Now;
        var filo = new Thread(() =>
        {
            try
            {
                var lista = Shell.App();
                W.Dispatcher.BeginInvoke(new Action(() => Pronte(lista)));
            }
            catch (Exception e) { Debug.WriteLine(e); }
        }) { IsBackground = true };
        filo.SetApartmentState(ApartmentState.STA);
        filo.Start();
    }

    void Pronte(List<KeyValuePair<string, string>> lista)
    {
        // Rifare la griglia uguale fermerebbe tutto per un paio di secondi.
        if (app.Count > 0 && lista.SequenceEqual(app)) return;
        app = lista;
        if (File.Exists(fileFissati)) fissati = File.ReadAllLines(fileFissati).Where(r => r.Length > 0).ToList();
        else
        {
            var soliti = new[] { "WhatsApp", "Claude", "Esplora file" };      // di partenza, se ci sono; le altre con il tasto destro, Fissa
            fissati = soliti.Select(n => app.FirstOrDefault(a => a.Key == n).Value).Where(p => p != null).ToList();
        }
        foreach (var p in fissati) Shell.Icona(p);      // già pronte al primo Win
        Preferite();
        caselle = null;
        Usate();
        if (cerca.Text.Length == 0) PaginaStart();
    }

    // «Tutte le app»: in cima le dodici più usate, poi tutte quelle da mostrare. Se le più usate cambiano si toccano solo le loro caselle.
    ObservableCollection<Voce> caselle;
    int cime;
    void Usate()
    {
        if (app.Count == 0) return;
        var visibili = app.Where(a => !Shell.Nascoste.Contains(a.Value) || fissati.Contains(a.Value)).ToList();
        List<string> prime;
        lock (Shell.Exe) prime = Abitudini.PiuUsate(visibili.Select(a => a.Value).ToList(), p => { string exe; return Shell.Exe.TryGetValue(p, out exe) ? exe : ""; }, Abitudini.Clic(), uso.Tutti(DateTime.Now), 2 * Colonne);
        var sopra = prime.Select(p => new Voce { Titolo = visibili.First(a => a.Value == p).Key, Percorso = p, Gruppo = "Le più usate" }).ToList();
        if (caselle != null && cime == sopra.Count)
        {
            for (var i = 0; i < cime; i++) if (caselle[i].Percorso != sopra[i].Percorso) caselle[i] = sopra[i];
            return;
        }
        cime = sopra.Count;
        caselle = new ObservableCollection<Voce>(sopra.Concat(visibili.Select(a => new Voce { Titolo = a.Key, Percorso = a.Value, Gruppo = "Tutte le app" })));
        var vista = new ListCollectionView(caselle);
        vista.GroupDescriptions.Add(new PropertyGroupDescription("Gruppo"));
        griglia.ItemsSource = vista;
    }

    void InCima()
    {
        if (VisualTreeHelper.GetChildrenCount(griglia) > 0) ((ScrollViewer)((Border)VisualTreeHelper.GetChild(griglia, 0)).Child).ScrollToTop();
    }

    // Le app di sempre: solo l'icona, il nome compare fermandosi sopra.
    void Preferite()
    {
        var posto = Trova<Panel>("AppMie").Children;
        posto.Clear();
        foreach (var a in fissati.Select(p => app.FirstOrDefault(x => x.Value == p)).Where(x => x.Value != null).Take(6))
        {
            var v = new Voce { Titolo = a.Key, Percorso = a.Value };
            var b = new Button { Content = new Image { Source = v.Icona, Width = 34, Height = 34 }, Style = Stile("Icona"), Width = 54, Height = 54, Margin = new Thickness(0, posto.Count == 0 ? 0 : 4, 0, 0), ToolTip = v.Titolo };
            b.Click += (s, e) => Scegli(v, false);
            b.MouseRightButtonUp += (s, e) => Menu(v);
            posto.Add(b);
        }
    }

    void PaginaStart()
    {
        inizio.Visibility = tutteAperte ? Visibility.Hidden : Visibility.Visible;     // Hidden: la griglia resta impaginata e compare subito
        tutte.Visibility = tutteAperte ? Visibility.Visible : Visibility.Hidden;
        ricerche.Visibility = Visibility.Collapsed;
        Trova<Button>("TutteLeApp").Tag = tutteAperte ? "si" : null;
        griglia.SelectedIndex = -1;
        Copertina();
        MostraConsumi();
        stato.Text = dialogo != IntPtr.Zero ? "Scegli una cartella: la finestra Salva/Apri ci va" : "";
    }

    // ---------- Claude ----------

    static readonly CultureInfo it = new CultureInfo("it-IT");
    Consumi consumi;
    bool chiedoConsumi;

    void MostraConsumi()
    {
        var icona = Trova<Image>("ClaudeIcona");
        var app = icona.Source != null ? null : Shell.Tutte.FirstOrDefault(a => a.Key == "Claude").Value;
        if (app != null) icona.Source = Shell.Icona(app);
        Trova<Button>("ClaudeApri").IsHitTestVisible = icona.Source != null;        // senza l'app non c'è niente da aprire
        var c = consumi ?? (consumi = Consumi.Ultimi());
        if (c == null) c = new Consumi();
        Consumo("Ore", c.Ore, c.OreFine);
        Consumo("Settimana", c.Settimana, c.SettimanaFine);
        var r = Personale.RinnovoClaude;
        Trova<FrameworkElement>("RigaRinnovo").Visibility = r == null ? Visibility.Hidden : Visibility.Visible;
        if (r != null) Trova<TextBlock>("ClaudeRinnovo").Text = Consumi.Prossimo(r.Value, DateTime.Today).ToString("d MMMM", it);
        Trova<TextBlock>("ClaudeLetto").Text = !Consumi.Presente ? "Claude Code non installato" : chiedoConsumi ? "aggiorno…" : c.Letto == DateTime.MinValue ? "" : Regole.Fa(c.Letto, DateTime.Now);
    }

    void Consumo(string quale, int usato, DateTime? fine)
    {
        if (fine != null && fine < DateTime.Now) { usato = 0; fine = null; }        // finestra già scaduta: si riparte da zero
        Trova<TextBlock>("Claude" + quale).Text = usato < 0 ? "–" : usato + "%";
        Trova<TextBlock>("Claude" + quale + "Fine").Text = fine == null ? "" : "riparte " + (fine.Value.Date == DateTime.Today ? "alle " : fine.Value.Date == DateTime.Today.AddDays(1) ? "domani alle " : fine.Value.ToString("ddd d MMM, ", it)) + fine.Value.ToString("H:mm");
        var barra = Trova<Border>("Claude" + quale + "Barra");
        barra.Width = Math.Max(0, Math.Min(100, usato)) / 100.0 * Trova<FrameworkElement>("Claude" + quale + "Giro").ActualWidth;
        if (usato >= 80) barra.Background = new SolidColorBrush(Color.FromRgb(0xE4, 0x80, 0x38));       // sta finendo
        else barra.SetResourceReference(Border.BackgroundProperty, "Accento");
    }

    async void LeggiConsumi()
    {
        if (!Consumi.Presente || chiedoConsumi || (consumi != null && DateTime.Now - consumi.Letto < TimeSpan.FromMinutes(2))) return;
        chiedoConsumi = true;
        MostraConsumi();
        try { consumi = await System.Threading.Tasks.Task.Run(() => Consumi.Chiedi()) ?? consumi; }
        catch (Exception) { }           // resta l'ultima risposta, con la sua ora
        chiedoConsumi = false;
        MostraConsumi();
    }

    // ---------- ricerca ----------

    string filtro = "Tutto";
    int quando, ordine;
    bool scelto;                // l'utente ha già mosso la scelta: i risultati che arrivano dopo non la spostano
    int totaleMie;
    List<Trovato> perNome = new List<Trovato>();
    readonly Everything nomi = new Everything(), aParole = new Everything();
    List<Trovato> intesi = new List<Trovato>();         // «pdf di ieri»
    static readonly string[] tempi = { "Sempre|", "Oggi|dm:today", "Ultimi 7 giorni|dm:last7days", "Ultimo mese|dm:last30days", "Ultimo anno|dm:last365days" };
    static readonly string[] ordini = { "Più pertinenti", "Più recenti", "Nome" };
    readonly DispatcherTimer guarda = new DispatcherTimer { Interval = TimeSpan.FromMilliseconds(90) };

    void Filtri()
    {
        foreach (var t in Cercatore.Tipi)
        {
            var nome = t[0];
            var b = new Button { Content = nome, CommandParameter = nome, Style = Stile("Tasto"), Height = 34 };
            b.Click += (s, e) => { Filtra(nome); cerca.Focus(); };
            Trova<Panel>("Filtri").Children.Add(b);
        }
        Scelte("Quando", tempi.Select(t => t.Split('|')[0]).ToArray(), i => { quando = i; Filtra(filtro); });
        Scelte("Ordine", ordini, i => { ordine = i; Elenca(); });
        guarda.Tick += (s, e) => { guarda.Stop(); Dettaglio(risultati.SelectedItem as Voce); };
        risultati.SelectionChanged += (s, e) => { guarda.Stop(); guarda.Start(); };
    }

    void Scelte(string nome, string[] voci, Action<int> scegli)
    {
        Trova<Button>(nome).Click += (s, e) =>
        {
            var m = NuovoMenu();
            m.PlacementTarget = (Button)s;
            m.Placement = System.Windows.Controls.Primitives.PlacementMode.Bottom;
            for (var i = 0; i < voci.Length; i++)
            {
                var quale = i;
                var v = VoceMenu(voci[i]);
                v.Click += (o, a) => { scegli(quale); cerca.Focus(); };
                m.Items.Add(v);
            }
            m.IsOpen = true;
        };
    }

    void Filtra(string nome)
    {
        filtro = nome;
        scelto = false;
        Elenca();
        Domanda();
    }

    void Domanda()
    {
        var testo = cerca.Text.Trim();
        var tipo = Cercatore.Tipi.First(t => t[0] == filtro)[1];
        if (testo.Length < 2) { trovati.Clear(); perNome.Clear(); intesi.Clear(); totaleMie = 0; Elenca(); return; }      // una lettera costa a Everything quasi 1 s: bastano le app
        var in_piu = " " + tipo + " " + tempi[quando].Split('|')[1];
        Func<bool> vecchia = () => cerca.Text.Trim() != testo || !Aperta;
        // Prima chi comincia così (i nomi giusti, anche vecchi), poi tutto il resto dal più recente.
        nomi.Cerca(Regole.Tue("startwith:\"" + testo.Replace("\"", "") + "\"" + in_piu), 80, (lista, totale) => { if (!vecchia()) { perNome = lista; Elenca(); } });
        var frase = filtro == "Tutto" && quando == 0 ? Cercatore.Capisci(testo) : null;
        if (frase == null) intesi.Clear();
        else aParole.Cerca(Regole.Tue(frase), 60, (lista, totale) => { if (!vecchia()) { intesi = lista; Elenca(); } });
        var ok = mie.Cerca(Regole.Tue(testo + in_piu), 1000, (lista, totale) =>
        {
            if (vecchia()) return;
            trovati = lista;
            totaleMie = totale;
            Elenca();
            Conta(testo);                 // dopo, così i tuoi file non aspettano
        });
        if (!ok) stato.Text = "Everything non risponde: per ora solo le app";
    }

    void Conta(string testo)
    {
        altre.Cerca(Regole.Nascoste(testo), nascosteAperte ? 100 : 0, (lista, totale) =>
        {
            if (cerca.Text.Trim() != testo) return;
            altrove = totale;
            diSistema = lista;
            Elenca();
        });
    }

    List<Voce> Candidati(string testo)
    {
        var ora = DateTime.Now;
        var voci = new List<Voce>();
        if (dialogo == IntPtr.Zero)     // dentro Salva/Apri le app non servono
        {
            var a = app.Select(x =>
            {
                string exe;
                lock (Shell.Exe) if (!Shell.Exe.TryGetValue(x.Value, out exe)) exe = "";
                return new Voce { Titolo = x.Key, Sotto = "App", Percorso = x.Value, Tipo = "App", Punti = Math.Max(Cercatore.Voto(x.Key, testo, exe.Length > 0 ? exe : "?", Cercatore.Parole(x.Key, exe)), Cercatore.Abbreviato(x.Key, testo)) };
            }).ToList();
            if (a.All(v => v.Punti == 0)) foreach (var v in a) if (Cercatore.Quasi(v.Titolo, testo)) v.Punti = 30;
            foreach (var v in a) if (v.Punti > 0) v.Punti += 12 + (fissati.Contains(v.Percorso) ? 6 : 0);
            voci.AddRange(a.Where(v => v.Punti > 0));
            voci.AddRange(Cercatore.Pagine.Select(p => p.Split('|')).Select(p => new Voce { Titolo = p[0], Sotto = p[1].StartsWith("ms-settings") ? "Impostazioni di Windows" : "Strumento di Windows", Percorso = p[1], Segno = "\uE713", Tipo = "Impostazioni", Punti = Cercatore.Voto(p[0], testo, "", p[2]) }).Where(v => v.Punti > 0));
        }
        voci.AddRange(intesi.Select(t => Con(Riga(t), 58)));
        voci.AddRange(perNome.Concat(trovati).GroupBy(t => t.Percorso, StringComparer.OrdinalIgnoreCase).Select(g => g.First()).Select(t =>
        {
            var v = Riga(t);
            v.Punti = Cercatore.Voto(t.Nome, testo);
            if (v.Punti == 0) return testo.IndexOfAny(new[] { ':', '*', '"', '\\', '|', '<' }) >= 0 ? Con(v, 20) : null;       // scrittura di Everything (ext:, size:, *.pdf): si fida di lui
            var giorni = (ora - t.Modificato).TotalDays;
            return Con(v, v.Punti + (giorni < 2 ? 8 : giorni < 14 ? 5 : giorni < 60 ? 2 : 0) + (t.ECartella ? 4 : 0) - (Regole.Tecnico(t.Cartella) ? 30 : 0));
        }).Where(v => v != null));
        foreach (var v in voci) v.Punti += uso.Bonus(v.Percorso, testo, ora);
        return voci.GroupBy(v => v.Percorso, StringComparer.OrdinalIgnoreCase).Select(g => g.OrderByDescending(v => v.Punti).First()).ToList();
    }

    static Voce Con(Voce v, int punti) { v.Punti = punti; return v; }

    void Elenca()
    {
        var testo = cerca.Text.Trim();
        if (testo.Length == 0) return;
        inizio.Visibility = tutte.Visibility = Visibility.Collapsed;
        ricerche.Visibility = Visibility.Visible;
        var prima = risultati.SelectedItem as Voce;
        var tutti = Candidati(testo);
        var gruppi = tutti.GroupBy(v => v.Tipo).ToDictionary(g => g.Key, g => (ordine == 1 ? g.OrderByDescending(v => v.Modificato) : ordine == 2 ? g.OrderBy(v => v.Titolo, StringComparer.CurrentCultureIgnoreCase)
            : g.OrderByDescending(v => v.Punti).ThenByDescending(v => v.Modificato)).ToList());
        var voci = new List<Voce>();
        var conto = filtro == "Tutto" ? Cercatore.Conto(testo) : null;
        if (conto != null) voci.Add(new Voce { Titolo = conto, Sotto = "Invio copia il risultato", Segno = "\uE8EF", Migliore = true, Tipo = "Conto", Percorso = conto, Azione = () => { Clipboard.SetText(conto); Chiudi(); } });
        if (filtro == "Tutto")
        {
            var migliore = conto != null ? null : gruppi.Values.SelectMany(g => g).OrderByDescending(v => v.Punti).ThenByDescending(v => v.Modificato).FirstOrDefault();
            if (migliore != null) { migliore.Migliore = true; migliore.Sotto = (migliore.Tipo == "App" || migliore.Tipo == "Impostazioni" ? "" : Singolare(migliore.Tipo) + " in ") + migliore.Sotto; voci.Add(migliore); }
            // Prima le app, poi i gruppi in ordine di quanto c'entra il loro primo risultato.
            foreach (var g in gruppi.Select(g => new { g.Key, voci = g.Value.Where(v => v != migliore).ToList() }).Where(g => g.voci.Count > 0).OrderByDescending(g => g.voci.Max(v => v.Punti) + (g.Key == "App" ? 1000 : g.Key == "Altro" ? -30 : g.Key == "Codice" ? -12 : 0)))
            {
                var nome = g.Key;
                var quanti = nome == "App" ? 4 : nome == "Impostazioni" ? 3 : gruppi.Count < 4 ? 6 : 4;
                voci.Add(new Voce { Testata = true, Titolo = nome, Quando = g.voci.Count > quanti ? "Mostra tutto" : "", Azione = () => Filtra(nome) });
                voci.AddRange(g.voci.Take(quanti));
            }
        }
        else if (gruppi.ContainsKey(filtro)) voci.AddRange(gruppi[filtro].Take(200));
        if (filtro == "Tutto")
        {
            voci.Add(new Voce { Testata = true, Titolo = "Cerca altrove", Azione = () => { } });
            voci.Add(new Voce { Titolo = "Cerca «" + testo + "» sul web", Sotto = "Nel browser", Segno = "\uE774", Azione = () => { Chiudi(); Shell.Apri("https://www.google.com/search?q=" + Uri.EscapeDataString(testo)); } });
            voci.Add(new Voce { Titolo = "Cerca «" + testo + "» su YouTube", Sotto = "Nel browser", Segno = "\uE714", Azione = () => { Chiudi(); Shell.Apri("https://www.youtube.com/results?search_query=" + Uri.EscapeDataString(testo)); } });
            if (altrove > 0) voci.Add(new Voce
            {
                Titolo = (nascosteAperte ? "Nascondi" : "Mostra") + " " + altrove.ToString("N0") + " risultati nei file di sistema",
                Sotto = "Windows, programmi, AppData, cartelle tecniche", Segno = "\uE7B8",
                Azione = () => { nascosteAperte = !nascosteAperte; diSistema.Clear(); Elenca(); Conta(cerca.Text.Trim()); }
            });
            if (nascosteAperte) voci.AddRange(diSistema.Select(Riga));
        }
        // I numeri sui filtri; quando ce n'è uno acceso gli altri tipi non sono stati chiesti e restano senza numero.
        foreach (Button b in Trova<Panel>("Filtri").Children)
        {
            var nome = (string)b.CommandParameter;
            List<Voce> g;
            var n = nome == "Tutto" ? 0 : gruppi.TryGetValue(nome, out g) ? g.Count : 0;
            b.Tag = nome == filtro ? "si" : null;
            if (filtro == "Tutto") b.Visibility = nome == "Tutto" || n > 0 ? Visibility.Visible : Visibility.Collapsed;
            b.Content = nome + (n == 0 || (filtro != "Tutto" && nome != filtro) ? "" : "  " + (totaleMie > trovati.Count && nome != "App" && nome != "Impostazioni" ? n + "+" : n.ToString()));
        }
        Trova<Button>("Quando").Content = quando == 0 ? "Data" : tempi[quando].Split('|')[0];
        Trova<Button>("Quando").Tag = quando > 0 ? "si" : null;
        Trova<Button>("Ordine").Content = ordini[ordine];
        Trova<Button>("Ordine").Tag = ordine > 0 ? "si" : null;
        stato.Text = totaleMie > 0 ? totaleMie.ToString("N0") + " file" : "";
        risultati.ItemsSource = voci;
        var stesso = scelto && prima != null ? voci.FindIndex(v => !v.Testata && v.Titolo == prima.Titolo && v.Percorso == prima.Percorso) : -1;
        risultati.SelectedIndex = stesso >= 0 ? stesso : voci.FindIndex(v => !v.Testata);
        if (voci.Count == 0) Dettaglio(null);
    }

    static string Singolare(string tipo) { return tipo == "Cartelle" ? "Cartella" : tipo == "Documenti" ? "Documento" : tipo == "Immagini" ? "Immagine" : tipo == "Altro" ? "File" : tipo; }

    // A destra: com'è fatta la cosa scelta e cosa ci puoi fare.
    async void Dettaglio(Voce v)
    {
        var foto = Trova<Image>("DettaglioFoto");
        var azioni = Trova<Panel>("Azioni").Children;
        azioni.Clear();
        foto.Source = null;
        Trova<TextBlock>("DettaglioNome").Text = v == null ? "Niente qui" : v.Titolo;
        Trova<TextBlock>("DettaglioInfo").Text = v == null ? "Prova con meno lettere o con un altro filtro" : v.Azione != null || v.Tipo == null ? v.Sotto : "";
        if (v == null) return;
        Action<string, string, Action> aggiungi = (nome, tasti, fai) =>
        {
            var d = new DockPanel();
            var k = new TextBlock { Text = tasti, Style = Stile("Piccolo"), VerticalAlignment = VerticalAlignment.Center };
            DockPanel.SetDock(k, Dock.Right);
            d.Children.Add(k);
            d.Children.Add(new TextBlock { Text = nome, FontSize = 12.5, VerticalAlignment = VerticalAlignment.Center });
            var b = new Button { Content = d, Style = Stile("Riga"), Height = 34, Tag = azioni.Count == 0 ? "si" : null };
            System.Windows.Automation.AutomationProperties.SetName(b, nome);
            b.Click += (s, e) => fai();
            azioni.Add(b);
        };
        if (v.Azione != null) { aggiungi(v.Tipo == "Conto" ? "Copia" : "Vai", "Invio", v.Azione); return; }
        var p = v.Percorso;
        var file = v.Tipo != "App" && v.Tipo != "Impostazioni";
        aggiungi(dialogo != IntPtr.Zero ? "Vai qui nella finestra" : "Apri", "Invio", () => Scegli(v, false));
        if (file)
        {
            aggiungi("Mostra nella cartella", "Ctrl Invio", () => Scegli(v, true));
            aggiungi("Copia percorso", "", () => { Clipboard.SetText(p); stato.Text = "Percorso copiato"; });
            aggiungi("Terminale qui", "", () => { Segna(v); Chiudi(); Process.Start(new ProcessStartInfo("powershell.exe", "-NoExit") { UseShellExecute = true, WorkingDirectory = v.Tipo == "Cartelle" ? p : Path.GetDirectoryName(p) }); });
        }
        if (v.Tipo == "App")
        {
            aggiungi("Come amministratore", "Ctrl Maiusc Invio", () => Amministratore(v));
            aggiungi(fissati.Contains(p) ? "Togli dalle preferite" : "Metti tra le preferite", "", () => { Fissa(p); Dettaglio(v); });
        }
        if (v.Segno != null) return;
        var chiesto = await System.Threading.Tasks.Task.Run(() =>
        {
            long peso = -1;
            var dentro = -1;
            try
            {
                if (file && v.Tipo != "Cartelle") peso = new FileInfo(p).Length;
                else if (file) dentro = Directory.EnumerateFileSystemEntries(p).Take(1000).Count();
            }
            catch (IOException) { }
            catch (UnauthorizedAccessException) { }
            return new { peso, dentro, foto = Shell.Anteprima(p) };
        });
        if (risultati.SelectedItem != v) return;
        foto.Source = chiesto.foto;
        Trova<TextBlock>("DettaglioInfo").Text = !file ? v.Sotto : (chiesto.peso >= 0 ? Peso(chiesto.peso) + ", " : chiesto.dentro >= 0 ? (chiesto.dentro == 1000 ? "oltre 1000" : chiesto.dentro.ToString()) + " elementi, " : "")
            + "modificato " + Regole.Fa(v.Modificato, DateTime.Now) + "\n" + Corto(Path.GetDirectoryName(p));
    }

    static string Peso(long b) { return b < 1024 ? b + " byte" : b < 1048576 ? (b / 1024.0).ToString("0") + " KB" : b < 1073741824 ? (b / 1048576.0).ToString("0.#") + " MB" : (b / 1073741824.0).ToString("0.##") + " GB"; }

    void Amministratore(Voce v) { if (v.Tipo != "App") return; Segna(v); Chiudi(); Shell.ComeAmministratore(v.Percorso); }

    // Quello che apri sale nelle prossime ricerche.
    void Segna(Voce v)
    {
        try { uso.Aperto(v.Percorso, cerca.Text.Trim(), DateTime.Now); }
        catch (IOException e) { Debug.WriteLine(e); }
        catch (UnauthorizedAccessException e) { Debug.WriteLine(e); }
    }

    void Fissa(string percorso)
    {
        if (!fissati.Remove(percorso)) fissati.Add(percorso);
        Directory.CreateDirectory(Path.GetDirectoryName(fileFissati));
        File.WriteAllLines(fileFissati, fissati);
        Preferite();
    }

    static Voce Riga(Trovato t)
    {
        return new Voce { Titolo = t.Nome, Sotto = Corto(t.Cartella), Percorso = t.Percorso, Tipo = Cercatore.Tipo(t.Nome, t.ECartella), Modificato = t.Modificato, Quando = Regole.Fa(t.Modificato, DateTime.Now) };
    }

    static readonly string casaMia = Environment.GetFolderPath(Environment.SpecialFolder.UserProfile);
    static string Corto(string cartella)
    {
        if (cartella == null) return "";
        return cartella.StartsWith(casaMia, StringComparison.OrdinalIgnoreCase) ? "~" + cartella.Substring(casaMia.Length) : cartella;
    }

    // ---------- scelta ----------

    void Scegli(Voce v, bool nellaCartella)
    {
        if (v.Azione != null) { v.Azione(); return; }
        var d = dialogo;
        var p = v.Percorso;
        Segna(v);
        Chiudi();
        if (p.StartsWith("shell:") || v.Tipo == "Impostazioni") Shell.Apri(p);
        else if (d != IntPtr.Zero)
        {
            // Ctrl+Invio su un file = vai alla sua cartella.
            if (!Dialogo.Vai(d, nellaCartella ? Path.GetDirectoryName(p) : p)) Shell.Apri(p);
        }
        else if (nellaCartella) Shell.Mostra(p);
        else Shell.Apri(p);
    }

    void Tastiera(object s, KeyEventArgs e)
    {
        var lista = ricerche.Visibility == Visibility.Visible ? risultati : tutteAperte ? griglia : null;
        var passo = e.Key == Key.Down ? (lista == griglia ? Colonne : 1) : e.Key == Key.Up ? (lista == griglia ? -Colonne : -1)
                  : lista == griglia && e.Key == Key.Right ? 1 : lista == griglia && e.Key == Key.Left ? -1 : 0;
        if (e.Key == Key.Escape) { Esci(); }
        else if (Keyboard.FocusedElement != cerca && !(Keyboard.FocusedElement is Window) && Keyboard.FocusedElement != null) return;      // YouTube, cursori e pulsanti usano i tasti per conto loro
        else if (lista == null) return;
        else if (passo != 0 && lista.Items.Count > 0)
        {
            var i = lista.SelectedIndex + passo;
            while (i >= 0 && i < lista.Items.Count && ((Voce)lista.Items[i]).Testata) i += passo;       // i titoli dei gruppi si saltano
            if (i < 0 || i >= lista.Items.Count) i = passo < 0 ? lista.SelectedIndex : lista.Items.Count - 1;
            scelto = true;
            lista.SelectedIndex = Math.Max(0, i);
            lista.ScrollIntoView(lista.SelectedItem);
        }
        else if (e.Key == Key.Tab && lista == risultati)
        {
            var visibili = Trova<Panel>("Filtri").Children.OfType<Button>().Where(b => b.Visibility == Visibility.Visible).Select(b => (string)b.CommandParameter).ToList();
            var qui = visibili.IndexOf(filtro) + ((Keyboard.Modifiers & ModifierKeys.Shift) != 0 ? -1 : 1);
            Filtra(visibili[(qui + visibili.Count) % visibili.Count]);
        }
        else if (e.Key == Key.Enter && lista == risultati && lista.SelectedItem != null && Keyboard.Modifiers == (ModifierKeys.Control | ModifierKeys.Shift)) Amministratore((Voce)lista.SelectedItem);
        else if (e.Key == Key.Enter && lista.SelectedItem != null) Scegli((Voce)lista.SelectedItem, (Keyboard.Modifiers & ModifierKeys.Control) != 0);
        else return;
        e.Handled = true;
    }

    static Voce SottoIlMouse(MouseButtonEventArgs e)
    {
        var x = e.OriginalSource as DependencyObject;
        while (x != null && !(x is ListBoxItem)) x = VisualTreeHelper.GetParent(x);
        return x == null ? null : (Voce)((ListBoxItem)x).DataContext;
    }

    void Menu(Voce v)
    {
        var m = NuovoMenu();
        Action<string, Action> aggiungi = (testo, azione) =>
        {
            var i = VoceMenu(testo);
            i.Click += (s, e) => azione();
            m.Items.Add(i);
        };
        aggiungi("Apri", () => Scegli(v, false));
        if (v.Percorso.StartsWith("shell:"))
            aggiungi(fissati.Contains(v.Percorso) ? "Rimuovi dai fissati" : "Fissa", () => Fissa(v.Percorso));
        else
        {
            aggiungi("Apri il percorso  (Ctrl+Invio)", () => Scegli(v, true));
            aggiungi("Copia percorso", () => Clipboard.SetText(v.Percorso));
        }
        m.IsOpen = true;
    }

    void Bottone(object s, RoutedEventArgs e)
    {
        var profilo = Environment.GetFolderPath(Environment.SpecialFolder.UserProfile);
        switch ((string)((Button)s).Tag)
        {
            case "impostazioni": Chiudi(); Shell.Apri("ms-settings:"); break;
            default:
                var m = MenuSpegni();
                m.PlacementTarget = (Button)s;
                m.IsOpen = true;
                break;
        }
    }

    ContextMenu MenuSpegni()
    {
        var m = NuovoMenu();
        foreach (var voce in new[] { "Sospendi|\uE708|rundll32.exe|powrprof.dll,SetSuspendState 0,1,0", "Riavvia|\uE72C|shutdown.exe|/r /t 0", "Spegni|\uE7E8|shutdown.exe|/s /t 0", "Chiudi Trova|\uE711|" })
        {
            var p = voce.Split('|');
            var i = VoceMenu(p[0], p[1]);
            i.Click += (o, a) =>
            {
                if (p[2].Length == 0) Application.Current.Shutdown();
                else Process.Start(new ProcessStartInfo(p[2], p[3]) { UseShellExecute = false, CreateNoWindow = true });
            };
            m.Items.Add(i);
        }
        return m;
    }

    // Fotografa la finestra vera in un PNG: resta a schermo circa un secondo, senza prendere la tastiera (--foto).
    public void Foto(string testo, string png)
    {
        Dopo(2000, () =>                    // il tempo di caricare le app
        {
            new WindowInteropHelper(W).EnsureHandle();
            PaginaStart();
            Mostra();
            cerca.Text = testo;
            Dopo(1200, () =>
            {
                var a = W.PointToScreen(new Point(0, 0));
                var b = W.PointToScreen(new Point(W.ActualWidth, W.ActualHeight));
                using (var img = new System.Drawing.Bitmap((int)(b.X - a.X), (int)(b.Y - a.Y)))
                {
                    using (var g = System.Drawing.Graphics.FromImage(img)) g.CopyFromScreen((int)a.X, (int)a.Y, 0, 0, img.Size);
                    img.Save(png);
                }
                Application.Current.Shutdown();
            });
        });
    }
}
