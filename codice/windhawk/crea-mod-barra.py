"""Crea la nostra mod della barra da «Windows 11 Taskbar Styler» 1.11.2 di m417z (GPL v3).

Aggiunge agli stili la variabile Piena: 0 sul desktop, 1 con una finestra massimizzata o affiancata, con passaggio animato.
Gli stili (barra-docklike.json) la leggono con Tag=>Piena su un elemento nascosto della barra.
Gli elementi con ActualWidth=>ApreTrova (Start), =>ApreSinistra (rete, volume, batteria) e =>ApreOggi (orologio) aprono
i pannelli di Trova; se Trova e' spenta si aprono quelli di Windows. Il clic destro resta sempre di Windows.
    python -X utf8 crea-mod-barra.py originale.wh.cpp barra-docklike.wh.cpp
Originale: https://mods.windhawk.net/mods/windows-11-taskbar-styler/1.11.2.wh.cpp
"""
import sys

def uno(s, a, b):
    assert s.count(a) == 1, (s.count(a), a)
    return s.replace(a, b)

s = open(sys.argv[1], encoding='utf-8').read().replace('\r\n', '\n')
s = uno(s, '// @id              windows-11-taskbar-styler\n', '// @id              barra-docklike\n')
s = uno(s, '#include <winrt/Windows.UI.Core.h>\n', '#include <winrt/Windows.UI.Core.h>\n#include <winrt/Windows.UI.Input.h>\n#include <winrt/Windows.UI.Xaml.Input.h>\n')
s = uno(s, '#include <d2d1_1.h>\n', '#include <d2d1_1.h>\n#include <dwmapi.h>\n')
s = uno(s, '// @name            Windows 11 Taskbar Styler\n', '// @name            Barra DockLike\n')
s = uno(s, '// ==/WindhawkMod==\n', '// ==/WindhawkMod==\n\n// Versione modificata di «Windows 11 Taskbar Styler» 1.11.2 di m417z, dicembre 2026, per Trova. Le modifiche sono in crea-mod-barra.py.\n')
i = s.index('// ==WindhawkModReadme=='); s = s[:i] + s[s.index('// ==WindhawkModSettings=='):]
# niente conteggio degli utenti verso GitHub
s = uno(s, '    StartStatsTimer();\n\n', '')
s = uno(s, '    StopStatsTimer();\n\n', '')

s = uno(s, 'void SetUpCapturesForElement(StyleVariableState* state,\n', r'''// ---------- Piena ----------
std::atomic<bool> g_piena;                       // c'è una finestra che arriva fino alla barra
thread_local std::vector<winrt::weak_ref<FrameworkElement>> g_pienaElementi;
thread_local winrt::Windows::UI::Xaml::DispatcherTimer g_pienaTimer{nullptr};
thread_local double g_pienaValore, g_pienaDa;
thread_local ULONGLONG g_pienaInizio;

void ScriviPiena(double valore) {
    g_pienaValore = valore;
    std::erase_if(g_pienaElementi, [&](auto const& debole) {
        auto elemento = debole.get();
        if (elemento) {
            elemento.Tag(winrt::box_value(valore));
        }
        return !elemento;
    });
}

// Sul filo della barra. Il timer vive solo durante il passaggio.
void AnimaPiena() {
    constexpr double kMs = 220;
    BOOL animazioni = TRUE;
    SystemParametersInfo(SPI_GETCLIENTAREAANIMATION, 0, &animazioni, 0);
    if (!animazioni) {
        ScriviPiena(g_piena ? 1 : 0);
        return;
    }
    g_pienaDa = g_pienaValore;
    g_pienaInizio = GetTickCount64();
    if (!g_pienaTimer) {
        g_pienaTimer = winrt::Windows::UI::Xaml::DispatcherTimer();
        g_pienaTimer.Interval(std::chrono::milliseconds(15));
        g_pienaTimer.Tick([](auto&&, auto&&) {
            double t = std::min((GetTickCount64() - g_pienaInizio) / kMs, 1.0);
            double curva = 1 - (1 - t) * (1 - t) * (1 - t);
            double arrivo = g_piena ? 1 : 0;
            ScriviPiena(t >= 1 ? arrivo
                               : g_pienaDa + (arrivo - g_pienaDa) * curva);
            if (t >= 1) {
                g_pienaTimer.Stop();
            }
        });
    }
    g_pienaTimer.Start();
}

thread_local std::vector<std::pair<winrt::weak_ref<UIElement>, winrt::event_token>> g_pulsantiTrova;

void TrovaIcone(DependencyObject const& padre, std::vector<UIElement>& icone) {
    int quanti = Media::VisualTreeHelper::GetChildrenCount(padre);
    for (int i = 0; i < quanti; i++) {
        auto figlio = Media::VisualTreeHelper::GetChild(padre, i);
        if (winrt::get_class_name(figlio) == L"SystemTray.IconView") {
            icone.push_back(figlio.as<UIElement>());
        } else {
            TrovaIcone(figlio, icone);
        }
    }
}

// Rete, volume e batteria sono un pulsante solo: conta l'ultima icona che comincia prima del puntatore.
PCWSTR ParteSinistra(UIElement const& elemento, double x) {
    constexpr PCWSTR kParti[] = {L"TrovaRete", L"TrovaAudio", L"TrovaEnergia"};
    std::vector<UIElement> icone;
    TrovaIcone(elemento, icone);
    size_t quale = 0;
    for (size_t i = 0; i < icone.size() && i < ARRAYSIZE(kParti); i++) {
        if (icone[i].TransformToVisual(elemento).TransformPoint({0, 0}).X <= x) {
            quale = i;
        }
    }
    return kParti[quale];
}

// Rete, volume, batteria e orologio non aprono alla pressione ma al rilascio, e ignorano Handled: senza fermarli si aprono
// due pannelli. Clic, doppio clic e inoltro di OmniButton passano tutti da OnClicked (visto nel codice di SystemTray.dll).
std::atomic<bool> g_clicAgganciato;
thread_local ULONGLONG g_nostroFinoA;

using IconaClic_t = bool(WINAPI*)(void*, void*, bool, bool, int);
IconaClic_t IconaClic_Original;
bool WINAPI IconaClic_Hook(void* io, void* punto, bool a, bool b, int tipo) {
    ULONGLONG ora = GetTickCount64();
    if (ora < g_nostroFinoA) {
        // lo stesso clic può arrivare due volte di fila (orologio); quelli dopo sono di altri
        g_nostroFinoA = std::min(g_nostroFinoA, ora + 100);
        return true;
    }
    return IconaClic_Original(io, punto, a, b, tipo);
}

bool AgganciaClic() {
    static std::atomic<bool> provato;
    HMODULE modulo = GetModuleHandle(L"SystemTray.dll");
    if (!modulo || provato.exchange(true)) {
        return false;
    }
    // SystemTray.dll
    WindhawkUtils::SYMBOL_HOOK ganci[] = {
        {{LR"(protected: bool __cdecl winrt::SystemTray::implementation::IconView::OnClicked(struct winrt::Windows::Foundation::Point const &,bool,bool,enum winrt::Windows::Devices::Input::PointerDeviceType))"},
         &IconaClic_Original,
         IconaClic_Hook},
    };
    g_clicAgganciato = WindhawkUtils::HookSymbols(modulo, ganci, ARRAYSIZE(ganci));
    return g_clicAgganciato;
}

// Il clic diventa il richiamo di Trova; se Trova è spenta passa a Windows come sempre.
void CollegaTrova(UIElement elemento, PCWSTR nome) {
    auto gettone = elemento.PointerPressed(
        [nome](winrt::Windows::Foundation::IInspectable const& chi,
               winrt::Windows::UI::Xaml::Input::PointerRoutedEventArgs const& e) {
            if (e.Handled() || !e.GetCurrentPoint(nullptr).Properties().IsLeftButtonPressed()) {
                return;
            }
            PCWSTR quale = nome;
            bool start = nome && !wcscmp(nome, L"TrovaMostra");
            if (!start && !g_clicAgganciato) {
                return;  // meglio solo il pannello di Windows che due insieme
            }
            if (!quale) {
                try {
                    auto pulsante = chi.as<UIElement>();
                    quale = ParteSinistra(pulsante, e.GetCurrentPoint(pulsante).Position().X);
                } catch (winrt::hresult_error const&) {
                    return;  // un errore qui farebbe cadere la barra: meglio il pannello di Windows
                }
            }
            HANDLE richiamo = OpenEvent(EVENT_MODIFY_STATE, FALSE, quale);
            if (!richiamo) {
                return;
            }
            AllowSetForegroundWindow(ASFW_ANY);
            SetEvent(richiamo);
            CloseHandle(richiamo);
            if (!start) {
                g_nostroFinoA = GetTickCount64() + 2000;
            }
            e.Handled(true);
        });
    g_pulsantiTrova.emplace_back(winrt::make_weak(elemento), gettone);
}

// ---------- Stato: internet, volume e batteria disegnati da noi ----------
// Li misura Trova (codice/src/Barra.cs) e li scrive in una memoria condivisa. Senza il suo battito tornano le icone di Windows.
struct StatoTrova {
    DWORD battito;
    int internet, volume, batteria, corrente, avvisi;
    int energia;        // 1 = risparmio energetico, 2 = sta caricando
    int rete;           // 0 nessuna, 1-4 tacche del Wi-Fi, 5 cavo, 6 altro, 7 modalità aereo, 8 Wi-Fi spento; +16 = risponde piano
};
thread_local winrt::weak_ref<Controls::Grid> g_statoCasa;
thread_local FrameworkElement g_stato{nullptr};
thread_local winrt::Windows::UI::Xaml::DispatcherTimer g_statoTimer{nullptr};
thread_local StatoTrova g_statoVisto;
thread_local bool g_statoAcceso;

// La maniglia resta aperta: tiene vivo il nome, così Trova quando riparte ritrova la stessa memoria.
thread_local HANDLE g_statoManiglia;
thread_local const StatoTrova* g_statoMemoria;

bool LeggiStato(StatoTrova& s) {
    if (!g_statoMemoria) {
        HANDLE h = OpenFileMapping(FILE_MAP_READ, FALSE, L"TrovaStato");
        if (!h) {
            return false;
        }
        g_statoMemoria = static_cast<const StatoTrova*>(MapViewOfFile(h, FILE_MAP_READ, 0, 0, sizeof(StatoTrova)));
        if (!g_statoMemoria) {
            CloseHandle(h);
            return false;
        }
        g_statoManiglia = h;
    }
    s = *g_statoMemoria;
    return s.battito && GetTickCount() - s.battito < 4000;
}

template <typename T>
T Pezzo(PCWSTR nome) {
    return g_stato.FindName(nome).as<T>();
}

// Ora, data e campanella in una scheda larga come quella di sinistra. Windows può rifare la casa: si controlla a ogni giro.
thread_local winrt::weak_ref<FrameworkElement> g_avvisiCasa;
thread_local winrt::weak_ref<Controls::Grid> g_orologioCasa;
thread_local FrameworkElement g_orologio{nullptr};
thread_local int g_orologioVisto[3];             // secondo, giorno, avvisi

void TogliOrologio() {
    if (auto casa = g_orologioCasa.get(); casa && g_orologio) {
        uint32_t dove;
        if (casa.Children().IndexOf(g_orologio, dove)) {
            casa.Children().RemoveAt(dove);
        }
        for (auto const& figlio : casa.Children()) {
            figlio.Opacity(1);
            figlio.IsHitTestVisible(true);
        }
        casa.MinWidth(0);
    }
    g_orologio = nullptr;
    g_orologioCasa = nullptr;
}

void AggiornaOrologio(bool acceso, int avvisi, double largo) {
    auto elemento = g_avvisiCasa.get();
    auto casa = elemento ? elemento.try_as<Controls::Grid>() : nullptr;
    if (!acceso || !casa) {
        TogliOrologio();
        return;
    }
    if (!g_orologio || g_orologioCasa.get() != casa) {
        TogliOrologio();
        g_orologio = Markup::XamlReader::Load(LR"(
<Grid xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation" xmlns:x="http://schemas.microsoft.com/winfx/2006/xaml" Padding="12,0,8,0" ColumnSpacing="10" Background="Transparent">
  <Grid.Resources><ResourceDictionary><ResourceDictionary.ThemeDictionaries>
      <ResourceDictionary x:Key="Light"><SolidColorBrush x:Key="Vivo" Color="#0067C0"/><SolidColorBrush x:Key="SuVivo" Color="White"/></ResourceDictionary>
      <ResourceDictionary x:Key="Default"><SolidColorBrush x:Key="Vivo" Color="#4CC2FF"/><SolidColorBrush x:Key="SuVivo" Color="#10202E"/></ResourceDictionary>
    </ResourceDictionary.ThemeDictionaries>
    <Style TargetType="TextBlock"><Setter Property="FontFamily" Value="Segoe UI Variable Text, Segoe UI"/><Setter Property="FontSize" Value="12"/><Setter Property="VerticalAlignment" Value="Center"/><Setter Property="Typography.NumeralAlignment" Value="Tabular"/><Setter Property="Foreground" Value="{ThemeResource SystemControlForegroundBaseHighBrush}"/></Style>
  </ResourceDictionary></Grid.Resources>
  <Grid.ColumnDefinitions><ColumnDefinition Width="Auto"/><ColumnDefinition Width="*"/><ColumnDefinition Width="Auto"/></Grid.ColumnDefinitions>
  <StackPanel Orientation="Horizontal" VerticalAlignment="Center">
    <Canvas Width="20" Height="20" VerticalAlignment="Center">
      <Ellipse Canvas.Left="1.4" Canvas.Top="1.4" Width="17.2" Height="17.2" StrokeThickness="1.1" Stroke="{ThemeResource SystemControlForegroundBaseHighBrush}"/>
      <Path Data="M10,10 L10,6" StrokeThickness="1.1" StrokeStartLineCap="Round" StrokeEndLineCap="Round" Stroke="{ThemeResource SystemControlForegroundBaseHighBrush}"><Path.RenderTransform><RotateTransform x:Name="Ore" CenterX="10" CenterY="10"/></Path.RenderTransform></Path>
      <Path Data="M10,10 L10,4" StrokeThickness="1.1" StrokeStartLineCap="Round" StrokeEndLineCap="Round" Stroke="{ThemeResource Vivo}"><Path.RenderTransform><RotateTransform x:Name="Minuti" CenterX="10" CenterY="10"/></Path.RenderTransform></Path></Canvas>
    <TextBlock x:Name="Ora" FontSize="15" Margin="7,0,0,1"/>
    <TextBlock x:Name="Secondi" FontSize="11" Margin="3,2,0,0" Opacity="0.55"/></StackPanel>
  <TextBlock x:Name="Data" Grid.Column="1" HorizontalAlignment="Center"/>
  <Grid Grid.Column="2" Width="28" Height="26" VerticalAlignment="Center">
    <Canvas Width="20" Height="20" HorizontalAlignment="Left" VerticalAlignment="Center">
      <Path Data="M10,2.4 A5.6,5.6 0 0 0 4.4,8 L4.4,11.2 L2.8,14.4 L17.2,14.4 L15.6,11.2 L15.6,8 A5.6,5.6 0 0 0 10,2.4 Z M8,17 A2.2,2.2 0 0 0 12,17" StrokeThickness="1.1" StrokeStartLineCap="Round" StrokeEndLineCap="Round" StrokeLineJoin="Round" Fill="Transparent" Stroke="{ThemeResource SystemControlForegroundBaseHighBrush}"/></Canvas>
    <Border x:Name="Bolla" Background="{ThemeResource Vivo}" CornerRadius="7" Height="14" MinWidth="14" Padding="4,0,4,0" HorizontalAlignment="Right" VerticalAlignment="Top" Visibility="Collapsed"><TextBlock x:Name="Numero" FontSize="9.5" Foreground="{ThemeResource SuVivo}" HorizontalAlignment="Center"/></Border></Grid>
</Grid>)").as<FrameworkElement>();
        g_orologioCasa = winrt::make_weak(casa);
        std::fill_n(g_orologioVisto, 3, -9);
        for (auto const& figlio : casa.Children()) {
            figlio.Opacity(0);
            figlio.IsHitTestVisible(false);
        }
        casa.Children().Append(g_orologio);
    }
    if (std::abs(casa.MinWidth() - largo) > 0.5) {
        casa.MinWidth(largo);
    }

    SYSTEMTIME t;
    GetLocalTime(&t);
    auto testo = [](PCWSTR nome, winrt::hstring const& cosa) { g_orologio.FindName(nome).as<Controls::TextBlock>().Text(cosa); };
    if (std::exchange(g_orologioVisto[0], t.wSecond) != t.wSecond) {
        WCHAR s[16];
        swprintf_s(s, L"%02d:%02d", t.wHour, t.wMinute);
        testo(L"Ora", s);
        swprintf_s(s, L"%02d", t.wSecond);
        testo(L"Secondi", s);
        g_orologio.FindName(L"Ore").as<Media::RotateTransform>().Angle((t.wHour % 12) * 30 + t.wMinute * 0.5);
        g_orologio.FindName(L"Minuti").as<Media::RotateTransform>().Angle(t.wMinute * 6);
    }
    if (std::exchange(g_orologioVisto[1], t.wDay) != t.wDay) {
        WCHAR s[80];
        GetDateFormatEx(LOCALE_NAME_USER_DEFAULT, 0, &t, L"ddd d MMM", s, ARRAYSIZE(s), nullptr);
        testo(L"Data", s);
        GetDateFormatEx(LOCALE_NAME_USER_DEFAULT, DATE_LONGDATE, &t, nullptr, s, ARRAYSIZE(s), nullptr);
        Controls::ToolTipService::SetToolTip(g_orologio, winrt::box_value(winrt::hstring(s)));
    }
    if (std::exchange(g_orologioVisto[2], avvisi) != avvisi) {
        g_orologio.FindName(L"Bolla").as<UIElement>().Visibility(avvisi > 0 ? Visibility::Visible : Visibility::Collapsed);
        testo(L"Numero", avvisi > 9 ? winrt::hstring(L"9+") : winrt::to_hstring(avvisi));
    }
}

void AggiornaStato() {
    auto casa = g_statoCasa.get();
    if (!casa || !g_stato) {
        return;
    }
    StatoTrova s{};
    bool acceso = LeggiStato(s);
    if (acceso != g_statoAcceso) {
        g_statoAcceso = acceso;
        for (auto const& figlio : casa.Children()) {
            if (figlio != g_stato) {
                figlio.Opacity(acceso ? 0 : 1);
                figlio.IsHitTestVisible(!acceso);
            }
        }
        g_stato.Visibility(acceso ? Visibility::Visible : Visibility::Collapsed);
        g_statoVisto = {.internet = -9};
    }
    AggiornaOrologio(acceso, s.avvisi, casa.ActualWidth());
    if (!acceso) {
        return;
    }
    s.battito = 0;
    if (!memcmp(&s, &g_statoVisto, sizeof(s))) {
        return;
    }
    g_statoVisto = s;

    using winrt::Windows::UI::Xaml::Controls::TextBlock;
    using winrt::Windows::UI::Xaml::Controls::ToolTipService;
    auto vedi = [](bool si) { return si ? Visibility::Visible : Visibility::Collapsed; };
    int tipo = s.rete & 15;
    bool lenta = (s.rete & 16) != 0;
    bool cavo = tipo == 5;
    bool aereo = s.internet != 1 && tipo == 7;
    bool spento = s.internet != 1 && tipo == 8;
    bool nessuna = s.internet == 0 && tipo == 0;
    bool staccata = aereo || spento || nessuna;              // non è un guasto: niente arancione
    bool no = s.internet == 0 && !staccata;
    bool fiacca = s.internet == 1 && (lenta || tipo == 1);   // funziona, ma male
    int tacche = s.internet == 0 || staccata ? 0 : tipo >= 1 && tipo <= 4 ? tipo : 4;
    Pezzo<UIElement>(L"ReteOnde").Visibility(vedi(!cavo && !aereo));
    Pezzo<UIElement>(L"ReteAereo").Visibility(vedi(aereo));
    Pezzo<UIElement>(L"ReteCroce").Visibility(vedi(nessuna));
    Pezzo<UIElement>(L"Vuote").Opacity(nessuna ? 0.4 : 0.25);
    Pezzo<UIElement>(L"ReteCavo").Visibility(vedi(cavo));
    PCWSTR vive[] = {L"Tacca1", L"Tacca2", L"Tacca3", L"Tacca4"}, fiacche[] = {L"Fiacca1", L"Fiacca2", L"Fiacca3", L"Fiacca4"};
    for (int i = 0; i < 4; i++) {
        Pezzo<UIElement>(vive[i]).Opacity(i < tacche && !fiacca ? 1 : 0);
        Pezzo<UIElement>(fiacche[i]).Opacity(i < tacche && fiacca ? 1 : 0);
    }
    double prova = s.internet == 2 ? 0.4 : 1;                // mentre controlla è sbiadita
    Pezzo<UIElement>(L"Tacca").Opacity(prova);
    Pezzo<UIElement>(L"CavoVivo").Opacity(s.internet == 0 || fiacca ? 0 : prova);
    Pezzo<UIElement>(L"CavoFiacco").Opacity(fiacca ? 1 : 0);
    Pezzo<UIElement>(L"ReteNo").Visibility(vedi(no));
    bool allarme = no || fiacca;
    Pezzo<UIElement>(L"ReteTesto").Visibility(vedi(!allarme));
    Pezzo<UIElement>(L"ReteNoTesto").Visibility(vedi(allarme));
    Pezzo<TextBlock>(L"ReteTesto").Text(aereo ? L"Modalità aereo" : spento ? L"Wi-Fi spento" : nessuna ? L"Nessuna rete" : s.internet == 1 ? L"Online" : L"Controllo");
    Pezzo<TextBlock>(L"ReteNoTesto").Text(no ? L"Senza internet" : lenta ? L"Lento" : L"Debole");
    ToolTipService::SetToolTip(Pezzo<DependencyObject>(L"Rete"), winrt::box_value(
        aereo ? L"Wi-Fi e Bluetooth sono spenti" : spento ? L"Il Wi-Fi è spento" : nessuna ? L"Non sei collegato a nessuna rete" : no ? L"La rete c'è, ma internet non risponde" : s.internet == 2 ? L"Sto provando internet"
        : lenta ? L"Internet funziona, ma risponde piano" : tipo == 1 ? L"Internet funziona, ma il segnale Wi-Fi è debole"
        : L"Internet funziona: provato negli ultimi 9 secondi"));

    // Tre livelli e basta; muto o a zero è un'altra cosa: la croce.
    bool muto = s.volume <= 0;
    int livello = muto ? 0 : s.volume < 34 ? 1 : s.volume < 67 ? 2 : 3;
    PCWSTR onde[] = {L"Onda1", L"Onda2", L"Onda3"};
    for (int i = 0; i < 3; i++) {
        Pezzo<UIElement>(onde[i]).Opacity(i < livello ? 1 : 0);
    }
    Pezzo<UIElement>(L"Croce").Opacity(muto ? 1 : 0);
    Pezzo<UIElement>(L"OndeSpente").Opacity(muto ? 0 : 0.2);
    PCWSTR dice[] = {L"Volume spento", L"Volume basso", L"Volume medio", L"Volume alto"};
    ToolTipService::SetToolTip(Pezzo<DependencyObject>(L"Volume"), winrt::box_value(dice[livello]));

    Pezzo<UIElement>(L"Batteria").Visibility(vedi(s.batteria >= 0));
    // Come nel pannello di Trova: gialla con la foglia = risparmio, blu con il fulmine = corrente, arancione = poca.
    bool corrente = s.corrente != 0;
    bool risparmio = (s.energia & 1) != 0;
    bool poca = !corrente && !risparmio && s.batteria <= 20;
    Pezzo<UIElement>(L"Guscio").Visibility(vedi(!risparmio));
    Pezzo<UIElement>(L"GuscioRisparmio").Visibility(vedi(risparmio));
    PCWSTR piene[] = {L"PienaRisparmio", L"PienaCarica", L"PienaPoca", L"PienaScarica"};
    int quale = risparmio ? 0 : corrente ? 1 : poca ? 2 : 3;
    double largo = 19.8 * std::clamp(s.batteria, 8, 100) / 100;
    for (int i = 0; i < 4; i++) {
        Pezzo<UIElement>(piene[i]).Visibility(vedi(i == quale));
        Pezzo<FrameworkElement>(piene[i]).Width(largo);
    }
    // Il segno cambia colore dove finisce la carica: sotto quello chiaro, sopra quello scuro tagliato lì.
    Media::RectangleGeometry taglio;
    taglio.Rect({0, 0, static_cast<float>(3.4 + largo), 20});
    Pezzo<UIElement>(L"Sopra").Clip(taglio);
    for (PCWSTR nome : {L"Fulmine", L"FulmineSopra"}) {
        Pezzo<UIElement>(nome).Visibility(vedi(corrente));
    }
    for (PCWSTR nome : {L"Foglia", L"FogliaSopra"}) {
        Pezzo<UIElement>(nome).Visibility(vedi(risparmio && !corrente));
    }
    Pezzo<TextBlock>(L"BatteriaTesto").Text(winrt::to_hstring(s.batteria) + L"%");
    ToolTipService::SetToolTip(Pezzo<DependencyObject>(L"Batteria"), winrt::box_value(
        corrente ? s.batteria >= 99 ? L"Carica completa" : !(s.energia & 2) ? L"Collegato, non carica" : risparmio ? L"In carica, in risparmio energetico" : L"In carica"
        : risparmio ? L"In risparmio energetico" : poca ? L"Conviene collegarlo" : L"Non in carica"));
}

void DisegnaStato(FrameworkElement const& elemento) {
    auto casa = elemento.try_as<Controls::Grid>();
    if (!casa || g_stato) {
        return;
    }
    try {
        // Una famiglia sola: griglia alta 20, tratto 1.1 del colore del testo, blu ciò che è attivo, giallo il risparmio, arancione solo i problemi.
        g_stato = Markup::XamlReader::Load(LR"(
<StackPanel xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation" xmlns:x="http://schemas.microsoft.com/winfx/2006/xaml"
    Orientation="Horizontal" VerticalAlignment="Center" HorizontalAlignment="Left" Margin="12,0,10,0" Background="Transparent" Visibility="Collapsed">
  <StackPanel.Resources><ResourceDictionary><ResourceDictionary.ThemeDictionaries>
      <ResourceDictionary x:Key="Light"><SolidColorBrush x:Key="Vivo" Color="#0067C0"/><SolidColorBrush x:Key="Allarme" Color="#C8501A"/><SolidColorBrush x:Key="Risparmio" Color="#B98000"/><SolidColorBrush x:Key="Giallo" Color="#F5B800"/><SolidColorBrush x:Key="SuVivo" Color="White"/></ResourceDictionary>
      <ResourceDictionary x:Key="Default"><SolidColorBrush x:Key="Vivo" Color="#4CC2FF"/><SolidColorBrush x:Key="Allarme" Color="#FF9A4D"/><SolidColorBrush x:Key="Risparmio" Color="#FFD21F"/><SolidColorBrush x:Key="Giallo" Color="#FFD21F"/><SolidColorBrush x:Key="SuVivo" Color="#10202E"/></ResourceDictionary>
    </ResourceDictionary.ThemeDictionaries>
    <Style TargetType="TextBlock"><Setter Property="FontFamily" Value="Segoe UI Variable Text, Segoe UI"/><Setter Property="FontSize" Value="12"/><Setter Property="VerticalAlignment" Value="Center"/><Setter Property="Margin" Value="7,0,0,0"/><Setter Property="Foreground" Value="{ThemeResource SystemControlForegroundBaseHighBrush}"/></Style>
  </ResourceDictionary></StackPanel.Resources>
  <StackPanel x:Name="Rete" Orientation="Horizontal" Height="24" Background="Transparent">
    <Canvas Width="22" Height="20" VerticalAlignment="Center">
      <Canvas x:Name="ReteOnde">
        <Canvas x:Name="Vuote">
          <Path Data="M7.6,12.6 A4.8,4.8 0 0 1 14.4,12.6 M4.8,9.6 A8.8,8.8 0 0 1 17.2,9.6 M2,6.6 A12.8,12.8 0 0 1 20,6.6" StrokeThickness="1.1" StrokeStartLineCap="Round" StrokeEndLineCap="Round" StrokeLineJoin="Round" Fill="Transparent" Stroke="{ThemeResource SystemControlForegroundBaseHighBrush}"/>
          <Ellipse Canvas.Left="9.8" Canvas.Top="14.6" Width="2.4" Height="2.4" Fill="{ThemeResource SystemControlForegroundBaseHighBrush}"/></Canvas>
        <Path x:Name="ReteCroce" Data="M15.8,12.8 L19.8,16.8 M19.8,12.8 L15.8,16.8" StrokeThickness="1.1" StrokeStartLineCap="Round" StrokeEndLineCap="Round" StrokeLineJoin="Round" Fill="Transparent" Stroke="{ThemeResource SystemControlForegroundBaseHighBrush}"/>
        <Canvas x:Name="Tacca">
          <Ellipse x:Name="Tacca1" Canvas.Left="9.8" Canvas.Top="14.6" Width="2.4" Height="2.4" Fill="{ThemeResource Vivo}"/>
          <Path x:Name="Tacca2" Data="M7.6,12.6 A4.8,4.8 0 0 1 14.4,12.6" StrokeThickness="1.1" StrokeStartLineCap="Round" StrokeEndLineCap="Round" StrokeLineJoin="Round" Fill="Transparent" Stroke="{ThemeResource Vivo}"/>
          <Path x:Name="Tacca3" Data="M4.8,9.6 A8.8,8.8 0 0 1 17.2,9.6" StrokeThickness="1.1" StrokeStartLineCap="Round" StrokeEndLineCap="Round" StrokeLineJoin="Round" Fill="Transparent" Stroke="{ThemeResource Vivo}"/>
          <Path x:Name="Tacca4" Data="M2,6.6 A12.8,12.8 0 0 1 20,6.6" StrokeThickness="1.1" StrokeStartLineCap="Round" StrokeEndLineCap="Round" StrokeLineJoin="Round" Fill="Transparent" Stroke="{ThemeResource Vivo}"/></Canvas>
        <Canvas x:Name="Fiacca">
          <Ellipse x:Name="Fiacca1" Canvas.Left="9.8" Canvas.Top="14.6" Width="2.4" Height="2.4" Fill="{ThemeResource Allarme}"/>
          <Path x:Name="Fiacca2" Data="M7.6,12.6 A4.8,4.8 0 0 1 14.4,12.6" StrokeThickness="1.1" StrokeStartLineCap="Round" StrokeEndLineCap="Round" StrokeLineJoin="Round" Fill="Transparent" Stroke="{ThemeResource Allarme}"/>
          <Path x:Name="Fiacca3" Data="M4.8,9.6 A8.8,8.8 0 0 1 17.2,9.6" StrokeThickness="1.1" StrokeStartLineCap="Round" StrokeEndLineCap="Round" StrokeLineJoin="Round" Fill="Transparent" Stroke="{ThemeResource Allarme}"/>
          <Path x:Name="Fiacca4" Data="M2,6.6 A12.8,12.8 0 0 1 20,6.6" StrokeThickness="1.1" StrokeStartLineCap="Round" StrokeEndLineCap="Round" StrokeLineJoin="Round" Fill="Transparent" Stroke="{ThemeResource Allarme}"/></Canvas>
      </Canvas>
      <Path x:Name="ReteAereo" Data="M11,1.6 C11.9,1.6 12.3,2.8 12.3,4 L12.3,7.4 L18.8,11.4 L18.8,13.2 L12.3,11.4 L12.3,15 L14.3,16.6 L14.3,18 L11,17.1 L7.7,18 L7.7,16.6 L9.7,15 L9.7,11.4 L3.2,13.2 L3.2,11.4 L9.7,7.4 L9.7,4 C9.7,2.8 10.1,1.6 11,1.6 Z" StrokeThickness="1.1" StrokeStartLineCap="Round" StrokeEndLineCap="Round" StrokeLineJoin="Round" Fill="Transparent" Stroke="{ThemeResource Vivo}"><Path.RenderTransform><RotateTransform Angle="45" CenterX="11" CenterY="10"/></Path.RenderTransform></Path>
      <Canvas x:Name="ReteCavo">
        <Path Data="M4.5,4 L17.5,4 L17.5,13 L14.5,13 L14.5,16 L7.5,16 L7.5,13 L4.5,13 Z M8,4 L8,7 M11,4 L11,7 M14,4 L14,7" x:Name="CavoSpento" Opacity="0.25" StrokeThickness="1.1" StrokeStartLineCap="Round" StrokeEndLineCap="Round" StrokeLineJoin="Round" Fill="Transparent" Stroke="{ThemeResource SystemControlForegroundBaseHighBrush}"/>
        <Path Data="M4.5,4 L17.5,4 L17.5,13 L14.5,13 L14.5,16 L7.5,16 L7.5,13 L4.5,13 Z M8,4 L8,7 M11,4 L11,7 M14,4 L14,7" x:Name="CavoVivo" StrokeThickness="1.1" StrokeStartLineCap="Round" StrokeEndLineCap="Round" StrokeLineJoin="Round" Fill="Transparent" Stroke="{ThemeResource Vivo}"/>
        <Path Data="M4.5,4 L17.5,4 L17.5,13 L14.5,13 L14.5,16 L7.5,16 L7.5,13 L4.5,13 Z M8,4 L8,7 M11,4 L11,7 M14,4 L14,7" x:Name="CavoFiacco" StrokeThickness="1.1" StrokeStartLineCap="Round" StrokeEndLineCap="Round" StrokeLineJoin="Round" Fill="Transparent" Stroke="{ThemeResource Allarme}"/></Canvas>
      <Path x:Name="ReteNo" Data="M4,2.5 L18,17.5" StrokeThickness="1.4" StrokeStartLineCap="Round" StrokeEndLineCap="Round" Stroke="{ThemeResource Allarme}"/></Canvas>
    <TextBlock x:Name="ReteTesto"/>
    <TextBlock x:Name="ReteNoTesto" Foreground="{ThemeResource Allarme}" Visibility="Collapsed"/>
  </StackPanel>
  <Canvas x:Name="Volume" Width="24" Height="20" Margin="16,0,0,0" VerticalAlignment="Center" Background="Transparent">
    <Path Data="M2,7.2 L5.2,7.2 L10,3 L10,17 L5.2,12.8 L2,12.8 Z" StrokeThickness="1.1" StrokeStartLineCap="Round" StrokeEndLineCap="Round" StrokeLineJoin="Round" Fill="Transparent" Stroke="{ThemeResource SystemControlForegroundBaseHighBrush}"/>
    <Path Data="M13.4,7.4 A3.8,3.8 0 0 1 13.4,12.6 M16.4,4.8 A7.6,7.6 0 0 1 16.4,15.2 M19.4,2.2 A11.4,11.4 0 0 1 19.4,17.8" Opacity="0.2" x:Name="OndeSpente" StrokeThickness="1.1" StrokeStartLineCap="Round" StrokeEndLineCap="Round" StrokeLineJoin="Round" Fill="Transparent" Stroke="{ThemeResource SystemControlForegroundBaseHighBrush}"/>
    <Path x:Name="Onda1" Data="M13.4,7.4 A3.8,3.8 0 0 1 13.4,12.6" StrokeThickness="1.1" StrokeStartLineCap="Round" StrokeEndLineCap="Round" StrokeLineJoin="Round" Fill="Transparent" Stroke="{ThemeResource Vivo}"/>
    <Path x:Name="Onda2" Data="M16.4,4.8 A7.6,7.6 0 0 1 16.4,15.2" StrokeThickness="1.1" StrokeStartLineCap="Round" StrokeEndLineCap="Round" StrokeLineJoin="Round" Fill="Transparent" Stroke="{ThemeResource Vivo}"/>
    <Path x:Name="Onda3" Data="M19.4,2.2 A11.4,11.4 0 0 1 19.4,17.8" StrokeThickness="1.1" StrokeStartLineCap="Round" StrokeEndLineCap="Round" StrokeLineJoin="Round" Fill="Transparent" Stroke="{ThemeResource Vivo}"/>
    <Path x:Name="Croce" Data="M14.5,7.2 L20,12.8 M20,7.2 L14.5,12.8" Opacity="0" StrokeThickness="1.1" StrokeStartLineCap="Round" StrokeEndLineCap="Round" StrokeLineJoin="Round" Fill="Transparent" Stroke="{ThemeResource SystemControlForegroundBaseHighBrush}"/></Canvas>
  <StackPanel x:Name="Batteria" Orientation="Horizontal" Height="24" Margin="16,0,0,0" Background="Transparent">
    <Canvas Width="29" Height="20" VerticalAlignment="Center">
      <Canvas x:Name="Guscio">
        <Border Canvas.Left="0.8" Canvas.Top="3" Width="25" Height="14" CornerRadius="4.2" BorderThickness="1.1" BorderBrush="{ThemeResource SystemControlForegroundBaseHighBrush}"/>
        <Path Data="M27.8,8 L27.8,12" StrokeThickness="1.1" StrokeStartLineCap="Round" StrokeEndLineCap="Round" StrokeLineJoin="Round" Fill="Transparent" Stroke="{ThemeResource SystemControlForegroundBaseHighBrush}"/></Canvas>
      <Canvas x:Name="GuscioRisparmio">
        <Border Canvas.Left="0.8" Canvas.Top="3" Width="25" Height="14" CornerRadius="4.2" BorderThickness="1.1" BorderBrush="{ThemeResource Risparmio}"/>
        <Path Data="M27.8,8 L27.8,12" StrokeThickness="1.1" StrokeStartLineCap="Round" StrokeEndLineCap="Round" StrokeLineJoin="Round" Fill="Transparent" Stroke="{ThemeResource Risparmio}"/></Canvas>
      <Path x:Name="Fulmine" Data="M14.2,5.9 L9.6,10.7 L12.8,10.7 L12.2,14.1 L16.8,9.3 L13.6,9.3 Z" Fill="{ThemeResource SystemControlForegroundBaseHighBrush}"/>
      <Path x:Name="Foglia" Data="M13.3,5.9 C16.6,7.6 16.6,11 13.3,12.3 C10,11 10,7.6 13.3,5.9 Z M13.3,9.2 L13.3,14.2" StrokeThickness="1.1" StrokeStartLineCap="Round" StrokeEndLineCap="Round" StrokeLineJoin="Round" Fill="Transparent" Stroke="{ThemeResource Risparmio}"/>
      <Border x:Name="PienaScarica" Canvas.Left="3.4" Canvas.Top="5.6" Height="8.8" CornerRadius="2" Background="{ThemeResource SystemControlForegroundBaseHighBrush}"/>
      <Border x:Name="PienaPoca" Canvas.Left="3.4" Canvas.Top="5.6" Height="8.8" CornerRadius="2" Background="{ThemeResource Allarme}"/>
      <Border x:Name="PienaCarica" Canvas.Left="3.4" Canvas.Top="5.6" Height="8.8" CornerRadius="2" Background="{ThemeResource Vivo}"/>
      <Border x:Name="PienaRisparmio" Canvas.Left="3.4" Canvas.Top="5.6" Height="8.8" CornerRadius="2" Background="{ThemeResource Giallo}"/>
      <Canvas x:Name="Sopra" Width="29" Height="20">
        <Path x:Name="FulmineSopra" Data="M14.2,5.9 L9.6,10.7 L12.8,10.7 L12.2,14.1 L16.8,9.3 L13.6,9.3 Z" Fill="{ThemeResource SuVivo}"/>
        <Path x:Name="FogliaSopra" Data="M13.3,5.9 C16.6,7.6 16.6,11 13.3,12.3 C10,11 10,7.6 13.3,5.9 Z M13.3,9.2 L13.3,14.2" StrokeThickness="1.1" StrokeStartLineCap="Round" StrokeEndLineCap="Round" StrokeLineJoin="Round" Fill="Transparent" Stroke="#0F1B2A"/></Canvas>
    </Canvas>
    <TextBlock x:Name="BatteriaTesto"/></StackPanel>
</StackPanel>)").as<FrameworkElement>();
        // La rotellina sul volume, come sull'icona di Windows: due punti a scatto.
        Pezzo<UIElement>(L"Volume").PointerWheelChanged([](winrt::Windows::Foundation::IInspectable const&, Input::PointerRoutedEventArgs const& e) {
            BYTE tasto = e.GetCurrentPoint(nullptr).Properties().MouseWheelDelta() > 0 ? VK_VOLUME_UP : VK_VOLUME_DOWN;
            keybd_event(tasto, 0, 0, 0);
            keybd_event(tasto, 0, KEYEVENTF_KEYUP, 0);
            e.Handled(true);
        });
        g_statoCasa = winrt::make_weak(casa);
        g_statoAcceso = false;
        casa.Children().Append(g_stato);
        g_statoTimer = winrt::Windows::UI::Xaml::DispatcherTimer();
        g_statoTimer.Interval(std::chrono::milliseconds(500));
        g_statoTimer.Tick([](auto&&, auto&&) {
            try {
                AggiornaStato();
            } catch (winrt::hresult_error const& ex) {
                Wh_Log(L"Error %08X", ex.code());
            }
        });
        g_statoTimer.Start();
        AggiornaStato();
    } catch (winrt::hresult_error const& ex) {
        Wh_Log(L"Error %08X", ex.code());       // restano le icone di Windows
    }
}

void TogliStato() {
    TogliOrologio();
    g_avvisiCasa = nullptr;
    if (g_statoTimer) {
        g_statoTimer.Stop();
        g_statoTimer = nullptr;
    }
    if (auto casa = g_statoCasa.get(); casa && g_stato) {
        uint32_t dove;
        if (casa.Children().IndexOf(g_stato, dove)) {
            casa.Children().RemoveAt(dove);
        }
        for (auto const& figlio : casa.Children()) {
            figlio.Opacity(1);
            figlio.IsHitTestVisible(true);
        }
    }
    g_stato = nullptr;
    g_statoCasa = nullptr;
    if (g_statoMemoria) {
        UnmapViewOfFile(g_statoMemoria);
        CloseHandle(g_statoManiglia);
        g_statoMemoria = nullptr;
    }
}

void FermaPiena() {
    TogliStato();
    for (auto& [debole, gettone] : g_pulsantiTrova) {
        if (auto elemento = debole.get()) {
            elemento.PointerPressed(gettone);
        }
    }
    g_pulsantiTrova.clear();
    if (g_pienaTimer) {
        g_pienaTimer.Stop();
        g_pienaTimer = nullptr;
    }
    g_pienaElementi.clear();
}

void SetUpCapturesForElement(StyleVariableState* state,
''')
s = uno(s, '''    auto elementDo = element.as<DependencyObject>();

    std::weak_ptr<StyleVariableState> weakState = state->weak_from_this();
''', '''    for (const auto& capture : captures) {
        if (capture.varName == L"Piena") {
            g_pienaValore = g_piena ? 1 : 0;
            element.Tag(winrt::box_value(g_pienaValore));
            g_pienaElementi.push_back(winrt::make_weak(element));
        }
        if (capture.varName == L"ApreTrova") {
            CollegaTrova(element, L"TrovaMostra");
        }
        if (capture.varName == L"ApreSinistra") {
            CollegaTrova(element, nullptr);
            DisegnaStato(element);
        }
        if (capture.varName == L"ApreOggi") {
            CollegaTrova(element, L"TrovaOggi");
            g_avvisiCasa = winrt::make_weak(element);
        }
    }

    auto elementDo = element.as<DependencyObject>();

    std::weak_ptr<StyleVariableState> weakState = state->weak_from_this();
''')
s = uno(s, '''void UninitializeForCurrentThread() {
''', '''void UninitializeForCurrentThread() {
    FermaPiena();

''')

s = uno(s, 'BOOL Wh_ModInit() {\n', r'''// ---------- Riconoscere le finestre che arrivano fino alla barra ----------
HANDLE g_finestreFilo;
UINT_PTR g_finestreAttesa;

bool ArrivaAllaBarra(HWND hWnd, HMONITOR monitor, const RECT& area) {
    LONG stile = GetWindowLong(hWnd, GWL_STYLE);
    LONG extra = GetWindowLong(hWnd, GWL_EXSTYLE);
    // solo finestre vere: ridimensionabili o massimizzabili, non pannelli trasparenti né il desktop
    if (!(stile & WS_VISIBLE) || (stile & WS_MINIMIZE) ||
        !(stile & (WS_THICKFRAME | WS_MAXIMIZEBOX)) ||
        (extra & (WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW | WS_EX_TRANSPARENT)) ||
        MonitorFromWindow(hWnd, MONITOR_DEFAULTTONEAREST) != monitor) {
        return false;
    }
    DWORD nascosta = 0;
    if (SUCCEEDED(DwmGetWindowAttribute(hWnd, DWMWA_CLOAKED, &nascosta,
                                        sizeof(nascosta))) &&
        nascosta) {
        return false;
    }
    if (stile & WS_MAXIMIZE) {
        return true;
    }
    RECT r;
    return SUCCEEDED(DwmGetWindowAttribute(hWnd, DWMWA_EXTENDED_FRAME_BOUNDS,
                                           &r, sizeof(r))) &&
           r.bottom >= area.bottom - 2 &&
           r.bottom - r.top >= (area.bottom - area.top) / 2;
}

void ControllaFinestre() {
    HWND barra = FindCurrentProcessTaskbarWnd();
    if (!barra) {
        return;
    }
    struct Dati {
        HMONITOR monitor;
        MONITORINFO info;
        bool piena;
    } dati{MonitorFromWindow(barra, MONITOR_DEFAULTTOPRIMARY),
           {.cbSize = sizeof(MONITORINFO)},
           false};
    if (!GetMonitorInfo(dati.monitor, &dati.info)) {
        return;
    }
    EnumWindows(
        [](HWND hWnd, LPARAM l) -> BOOL {
            auto& d = *reinterpret_cast<Dati*>(l);
            d.piena = ArrivaAllaBarra(hWnd, d.monitor, d.info.rcWork);
            return !d.piena;
        },
        reinterpret_cast<LPARAM>(&dati));

    if (g_piena.exchange(dati.piena) == dati.piena) {
        return;
    }
    if (HWND hTaskbarUiWnd = GetTaskbarUiWnd()) {
        RunFromWindowThread(
            hTaskbarUiWnd,
            [](PVOID) {
                try {
                    AnimaPiena();
                } catch (winrt::hresult_error const& ex) {
                    Wh_Log(L"Error %08X", ex.code());
                }
            },
            nullptr);
    }
}

// Gli eventi arrivano a raffica mentre si trascina una finestra: un solo controllo ogni 80 ms.
void CALLBACK FinestraCambiata(HWINEVENTHOOK, DWORD, HWND hWnd, LONG oggetto,
                               LONG, DWORD, DWORD) {
    if (oggetto != OBJID_WINDOW || g_finestreAttesa || !hWnd ||
        (GetWindowLong(hWnd, GWL_STYLE) & WS_CHILD)) {
        return;
    }
    g_finestreAttesa =
        SetTimer(nullptr, 0, 80, [](HWND, UINT, UINT_PTR id, DWORD) {
            KillTimer(nullptr, id);
            g_finestreAttesa = 0;
            ControllaFinestre();
        });
}

DWORD WINAPI FiloFinestre(LPVOID) {
    constexpr DWORD kEventi[][2] = {
        {EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND},
        {EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND},
        {EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE},
        {EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_LOCATIONCHANGE},
        {0x8017 /* EVENT_OBJECT_CLOAKED */, 0x8018 /* UNCLOAKED */},
    };
    HWINEVENTHOOK ganci[ARRAYSIZE(kEventi)];
    for (size_t i = 0; i < ARRAYSIZE(kEventi); i++) {
        ganci[i] = SetWinEventHook(kEventi[i][0], kEventi[i][1], nullptr,
                                   FinestraCambiata, 0, 0,
                                   WINEVENT_OUTOFCONTEXT);
    }
    ControllaFinestre();

    MSG msg;
    while (GetMessage(&msg, nullptr, 0, 0) > 0) {
        DispatchMessage(&msg);
    }
    for (auto gancio : ganci) {
        if (gancio) {
            UnhookWinEvent(gancio);
        }
    }
    return 0;
}

BOOL Wh_ModInit() {
''')
s = uno(s, '''    // Hook immediately if DLL is already loaded.
    HookInitializeXamlDiagnosticsExIfNeeded();
''', '''    // Hook immediately if DLL is already loaded.
    HookInitializeXamlDiagnosticsExIfNeeded();
    AgganciaClic();
''')
s = uno(s, '''    HMODULE module = LoadLibraryExW_Original(lpLibFileName, hFile, dwFlags);

    if (module && !InitializeXaml''', '''    HMODULE module = LoadLibraryExW_Original(lpLibFileName, hFile, dwFlags);

    if (module && AgganciaClic()) {
        Wh_ApplyHookOperations();
    }

    if (module && !InitializeXaml''')
s = uno(s, '''void Wh_ModAfterInit() {
    Wh_Log(L">");
''', '''void Wh_ModAfterInit() {
    Wh_Log(L">");

    // Prima degli stili, così partono già con il valore giusto. Le altre finestre di explorer.exe non hanno la barra.
    ControllaFinestre();
    g_finestreFilo = CreateThread(nullptr, 0, FiloFinestre, nullptr, 0, nullptr);
''')
s = uno(s, '''void Wh_ModUninit() {
    Wh_Log(L">");
''', '''void Wh_ModUninit() {
    Wh_Log(L">");

    if (g_finestreFilo) {
        // Ripetuto: subito dopo la partenza il filo può non avere ancora la sua coda.
        while (WaitForSingleObject(g_finestreFilo, 50) == WAIT_TIMEOUT) {
            PostThreadMessage(GetThreadId(g_finestreFilo), WM_QUIT, 0, 0);
        }
        CloseHandle(g_finestreFilo);
        g_finestreFilo = nullptr;
    }
''')
open(sys.argv[2], 'w', encoding='utf-8', newline='\n').write(s)
print('creata', s.count('\n'), 'righe')
