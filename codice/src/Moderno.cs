// Le due cose che Windows offre solo come WinRT: radio (Wi-Fi, Bluetooth) e musica in riproduzione.
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Threading.Tasks;
using System.Windows.Media.Imaging;
using Windows.Devices.Bluetooth;
using Windows.Devices.Enumeration;
using Windows.Devices.Radios;
using Windows.Foundation;
using Windows.Media.Control;
using Windows.Networking.Connectivity;
using Windows.Storage.Streams;
using Windows.UI.Notifications;
using Windows.UI.Notifications.Management;

static class Attesa
{
    // «await» sulle operazioni di Windows vuole un file dell'SDK che sul PC può non esserci: bastano queste righe.
    public static Task<T> Fine<T>(this IAsyncOperation<T> cosa)
    {
        var t = new TaskCompletionSource<T>();
        cosa.Completed = (o, stato) =>
        {
            if (stato == AsyncStatus.Completed) t.TrySetResult(o.GetResults());
            else t.TrySetException(o.ErrorCode ?? new OperationCanceledException());
        };
        return t.Task;
    }
}

class Brano
{
    public string Titolo, Artista;
    public bool Suona, DaSpotify;
    public BitmapSource Copertina;
    public TimeSpan Passato, Durata;        // Durata zero = l'app non la dice
    public DateTime Letto;
    public TimeSpan Adesso { get { var p = Passato + (Suona ? DateTime.Now - Letto : TimeSpan.Zero); return p > Durata ? Durata : p; } }
}

static class RadioPc
{
    // true/false accesa o spenta, null se non c'è
    public static async Task<bool?> Accesa(bool bluetooth)
    {
        var r = await Una(bluetooth);
        return r == null ? (bool?)null : r.State == RadioState.On;
    }

    public static async Task<bool> Metti(bool bluetooth, bool accesa)
    {
        var r = await Una(bluetooth);
        return r != null && await Radio.RequestAccessAsync().Fine() == RadioAccessStatus.Allowed
            && await r.SetStateAsync(accesa ? RadioState.On : RadioState.Off).Fine() == RadioAccessStatus.Allowed;
    }

    static async Task<Radio> Una(bool bluetooth)
    {
        return (await Radio.GetRadiosAsync().Fine()).FirstOrDefault(r => r.Kind == (bluetooth ? RadioKind.Bluetooth : RadioKind.WiFi));
    }
}

class Vicino { public string Nome; public bool Connesso; }

static class Vicini
{
    // I dispositivi Bluetooth abbinati, vecchio tipo (cuffie, casse) e nuovo (mouse, penne).
    public static async Task<List<Vicino>> Tutti()
    {
        var tutti = new List<Vicino>();
        foreach (var filtri in new[] {
            new[] { BluetoothDevice.GetDeviceSelectorFromPairingState(true), BluetoothDevice.GetDeviceSelectorFromConnectionStatus(BluetoothConnectionStatus.Connected) },
            new[] { BluetoothLEDevice.GetDeviceSelectorFromPairingState(true), BluetoothLEDevice.GetDeviceSelectorFromConnectionStatus(BluetoothConnectionStatus.Connected) } })
        {
            var qui = (await DeviceInformation.FindAllAsync(filtri[1]).Fine()).Select(d => d.Id).ToList();
            tutti.AddRange((await DeviceInformation.FindAllAsync(filtri[0]).Fine()).Select(d => new Vicino { Nome = d.Name, Connesso = qui.Contains(d.Id) }));
        }
        return tutti.Where(v => v.Nome.Length > 0).GroupBy(v => v.Nome).Select(g => new Vicino { Nome = g.Key, Connesso = g.Any(v => v.Connesso) }).ToList();
    }
}

static class RetePc
{
    // La rete in uso, senza il permesso Posizione che serve invece per l'elenco.
    public static Rete Mia()
    {
        var p = NetworkInformation.GetInternetConnectionProfile();
        if (p == null || !p.IsWlanConnectionProfile) return null;
        var tacche = p.GetSignalBars();
        return new Rete { Nome = p.WlanConnectionProfileDetails.GetConnectedSsid(), Segnale = tacche == null ? 0 : tacche.Value * 20, Connessa = true, Profilo = "" };
    }
}

static class Musica
{
    static GlobalSystemMediaTransportControlsSessionManager capo;

    static async Task<GlobalSystemMediaTransportControlsSession> Ora()
    {
        if (capo == null) capo = await GlobalSystemMediaTransportControlsSessionManager.RequestAsync().Fine();
        return capo.GetCurrentSession();
    }

    // «prima» = l'ultimo letto: se il brano è lo stesso la copertina non si rilegge.
    public static async Task<Brano> Leggi(Brano prima)
    {
        var s = await Ora();
        if (s == null) return null;
        var p = await s.TryGetMediaPropertiesAsync().Fine();
        if (p == null || string.IsNullOrEmpty(p.Title)) return null;
        var b = new Brano { Titolo = p.Title, Artista = p.Artist, Suona = s.GetPlaybackInfo().PlaybackStatus == GlobalSystemMediaTransportControlsSessionPlaybackStatus.Playing };
        b.DaSpotify = s.SourceAppUserModelId.IndexOf("spotify", StringComparison.OrdinalIgnoreCase) >= 0;
        var t = s.GetTimelineProperties();
        b.Durata = t.EndTime - t.StartTime;
        b.Letto = DateTime.Now;
        b.Passato = t.Position - t.StartTime;
        if (b.Suona && t.LastUpdatedTime.Year > 2000) b.Passato += DateTimeOffset.Now - t.LastUpdatedTime;
        if (prima != null && prima.Copertina != null && prima.Titolo == b.Titolo && prima.Artista == b.Artista) b.Copertina = prima.Copertina;
        else if (p.Thumbnail != null)
            using (var flusso = await p.Thumbnail.OpenReadAsync().Fine())
            using (var lettore = new DataReader(flusso))
            {
                var dati = new byte[await lettore.LoadAsync((uint)Math.Min(flusso.Size, 4000000)).Fine()];
                lettore.ReadBytes(dati);
                var img = new BitmapImage();
                img.BeginInit();
                img.DecodePixelWidth = 288;
                img.CacheOption = BitmapCacheOption.OnLoad;
                img.StreamSource = new MemoryStream(dati);
                img.EndInit();
                img.Freeze();
                b.Copertina = img;
            }
        return b;
    }

    public static async Task Salta(TimeSpan dove)
    {
        var s = await Ora();
        if (s != null) await s.TryChangePlaybackPositionAsync((s.GetTimelineProperties().StartTime + dove).Ticks).Fine();
    }

    public static async Task Comanda(int cosa)      // -1 indietro, 0 play/pausa, 1 avanti
    {
        var s = await Ora();
        if (s == null) return;
        if (cosa == 0) await s.TryTogglePlayPauseAsync().Fine();
        else if (cosa > 0) await s.TrySkipNextAsync().Fine();
        else await s.TrySkipPreviousAsync().Fine();
    }
}

class Avviso { public uint Id; public string App, Titolo, Testo, AppId; public DateTime Quando; }

static class Notifiche
{
    static readonly System.Threading.SemaphoreSlim turno = new System.Threading.SemaphoreSlim(1);      // letture sovrapposte lasciano fili di Windows accesi per sempre
    public static volatile int Quante = -1;         // l'ultima volta che si sono lette, per la barra; -1 = non si sa

    // null = Windows non lo permette (Impostazioni, Privacy, Notifiche)
    public static async Task<List<Avviso>> Leggi()
    {
        await turno.WaitAsync();
        try { var l = await Chiedi(); Quante = l == null ? -1 : l.Count; return l; }
        finally { turno.Release(); }
    }

    static async Task<List<Avviso>> Chiedi()
    {
        if (await UserNotificationListener.Current.RequestAccessAsync().Fine() != UserNotificationListenerAccessStatus.Allowed) return null;
        var lista = new List<Avviso>();
        foreach (var n in await UserNotificationListener.Current.GetNotificationsAsync(NotificationKinds.Toast).Fine())
        {
            var b = n.Notification.Visual.GetBinding("ToastGeneric");
            if (b == null) continue;
            var testi = b.GetTextElements().Select(t => t.Text).Where(t => !string.IsNullOrWhiteSpace(t)).ToList();
            var a = new Avviso { Id = n.Id, Titolo = testi.FirstOrDefault() ?? "", Testo = string.Join(" ", testi.Skip(1)), Quando = n.CreationTime.LocalDateTime };
            try { a.App = n.AppInfo.DisplayInfo.DisplayName; a.AppId = n.AppInfo.AppUserModelId; }
            catch (Exception) { a.App = "Altro"; }      // app tolte: Windows non sa più dire il nome
            lista.Add(a);
        }
        return lista.OrderByDescending(a => a.Quando).ToList();
    }

    public static void Togli(uint id) { UserNotificationListener.Current.RemoveNotification(id); }
}
