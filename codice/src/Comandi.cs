// I comandi rapidi di Windows che si usano ogni tanto, dietro la freccia della luce.
using System;
using System.Collections.Generic;
using System.Linq;
using System.Runtime.InteropServices;
using System.Threading.Tasks;
using Microsoft.Win32;
using Windows.Devices.Radios;
using Windows.Networking.Connectivity;
using Windows.Networking.NetworkOperators;

static class Comandi
{
    // --- aereo: tutte le radio spente; tornando si riaccendono solo quelle che erano accese
    static List<string> erano = new List<string>();

    public static async Task<bool> Aereo()
    {
        var tutte = await Radio.GetRadiosAsync().Fine();
        return tutte.Count > 0 && tutte.All(r => r.State != RadioState.On);
    }

    public static async Task<bool> MettiAereo(bool si)
    {
        if (await Radio.RequestAccessAsync().Fine() != RadioAccessStatus.Allowed) return false;
        var tutte = await Radio.GetRadiosAsync().Fine();
        if (si) erano = tutte.Where(r => r.State == RadioState.On).Select(r => r.Name).ToList();
        var bene = true;
        foreach (var r in tutte.Where(r => si ? r.State == RadioState.On : erano.Count == 0 || erano.Contains(r.Name)))
            bene &= await r.SetStateAsync(si ? RadioState.Off : RadioState.On).Fine() == RadioAccessStatus.Allowed;
        return bene;
    }

    // --- rotazione. SetAutoRotation non ha un nome nella libreria di Windows, solo il numero 2507
    [DllImport("user32.dll")] static extern bool GetAutoRotationState(out int stato);
    [DllImport("user32.dll", EntryPoint = "#2507")] static extern bool SetAutoRotation(bool libera);

    public static bool Bloccata() { int s; return GetAutoRotationState(out s) && (s & 1) != 0; }
    public static bool Blocca(bool si) { SetAutoRotation(!si); return Bloccata() == si; }

    // --- luce calda: Windows la tiene in un valore del registro, senza un comando ufficiale
    const string calda = @"HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\CloudStore\Store\DefaultAccount\Current\default$windows.data.bluelightreduction.bluelightreductionstate\windows.data.bluelightreduction.bluelightreductionstate";

    public static bool Calda() { var d = Registry.GetValue(calda, "Data", null) as byte[]; return d != null && d.Length > 18 && d[18] == 0x15; }

    public static bool MettiCalda(bool si)
    {
        var nuovo = Tinta(Registry.GetValue(calda, "Data", null) as byte[], si, DateTime.UtcNow);
        if (nuovo == null) return false;
        Registry.SetValue(calda, "Data", nuovo, RegistryValueKind.Binary);
        return true;
    }

    // Accesa: 0x15 al posto 18 e due byte in più al 23; dal 10 al 14 c'è l'ora, e Windows ascolta solo se è più recente. null = formato che non conosciamo: non si tocca.
    public static byte[] Tinta(byte[] d, bool si, DateTime ora)
    {
        if (d == null || d.Length < 25 || d[0] != 0x43 || d[1] != 0x42 || d[18] != 0x13 && d[18] != 0x15) return null;
        var n = d.ToList();
        if (si != (d[18] == 0x15))
        {
            n[18] = (byte)(si ? 0x15 : 0x13);
            if (si) n.InsertRange(23, new byte[] { 0x10, 0 });
            else if (d[23] == 0x10 && d[24] == 0) n.RemoveRange(23, 2);
            else return null;
        }
        var t = (long)(ora - new DateTime(1970, 1, 1)).TotalSeconds;
        for (var i = 0; i < 5; i++) n[10 + i] = (byte)(t >> 7 * i & 0x7F | (i < 4 ? 0x80L : 0L));
        return n.ToArray();
    }

    // --- hotspot: divide la connessione di adesso
    static NetworkOperatorTetheringManager Ponte()
    {
        var rete = NetworkInformation.GetInternetConnectionProfile();
        return rete == null ? null : NetworkOperatorTetheringManager.CreateFromConnectionProfile(rete);
    }

    public static bool Hotspot() { var p = Ponte(); return p != null && p.TetheringOperationalState == TetheringOperationalState.On; }

    public static async Task<bool> MettiHotspot(bool si)
    {
        var p = Ponte();
        if (p == null) return false;
        return (await (si ? p.StartTetheringAsync() : p.StopTetheringAsync()).Fine()).Status == TetheringOperationStatus.Success;
    }
}
