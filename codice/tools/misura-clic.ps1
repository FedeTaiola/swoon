# Quanto passa dal comando ai primi pixel cambiati, e a quando tutto è fermo. Guarda lo schermo, quindi vale per qualunque pannello.
# Apre e chiude i pannelli davvero: non mentre qualcuno usa il PC. Precisione: un fotogramma (circa 16 ms).
param([int]$volte = 4, [string]$solo = '')
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type -ReferencedAssemblies System.Drawing @'
using System;using System.Drawing;using System.Drawing.Imaging;using System.Diagnostics;using System.Runtime.InteropServices;
public static class Clic{
 [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
 static byte[] Foto(int x,int y){using(var b=new Bitmap(240,160)){using(var g=Graphics.FromImage(b))g.CopyFromScreen(x,y,0,0,b.Size);var d=b.LockBits(new Rectangle(0,0,240,160),ImageLockMode.ReadOnly,PixelFormat.Format32bppRgb);var o=new byte[d.Stride*160];Marshal.Copy(d.Scan0,o,0,o.Length);b.UnlockBits(d);return o;}}
 static bool Diversi(byte[] a,byte[] b){int n=0;for(int i=0;i<a.Length;i+=4)if(Math.Abs(a[i]-b[i])+Math.Abs(a[i+1]-b[i+1])+Math.Abs(a[i+2]-b[i+2])>12)n++;return n>200;}
 public static string Misura(int x,int y,Action comando){var prima=Foto(x,y);var t=Stopwatch.StartNew();comando();double via=t.Elapsed.TotalMilliseconds,primo=-1,ultimo=-1;var p=prima;while(t.ElapsedMilliseconds<2200){var ora=Foto(x,y);double ms=t.Elapsed.TotalMilliseconds;if(primo<0&&Diversi(prima,ora))primo=ms;if(primo>=0&&Diversi(p,ora))ultimo=ms;p=ora;if(primo>=0&&ms-ultimo>500)break;}return string.Format("{0:N0}-{1:N0}",primo,ultimo);}
}
'@
[void][Clic]::SetProcessDPIAware()
$E = [Windows.Automation.AutomationElement]
$premi = [Windows.Automation.InvokePattern]::Pattern
$barra = $E::RootElement.FindFirst('Children', (New-Object Windows.Automation.PropertyCondition($E::ClassNameProperty, 'Shell_TrayWnd')))
function Get-Pulsante($classe, $testo) {
    $p = $barra.FindAll('Descendants', (New-Object Windows.Automation.PropertyCondition($E::ClassNameProperty, $classe))) | Where-Object { $_.Current.Name -like $testo } | Select-Object -First 1
    if ($p) { $p.GetCurrentPattern($premi) }
}
function Measure-Apertura($nome, $x, $y, [scriptblock]$comando) {
    if ($solo -and $nome -notlike "$solo*") { return }
    $tempi = foreach ($i in 1..$volte) { [Clic]::Misura($x, $y, [Action]$comando); Start-Sleep -m 300; & $comando; Start-Sleep -m 900 }
    '{0,-20} primi pixel-fermo, ms: {1}' -f $nome, ($tempi -join '   ')
}
$rete = Get-Pulsante 'SystemTray.AccentButton' 'Rete*'
$campana = Get-Pulsante 'SystemTray.OmniButtonRight' '*'
$trova = [Threading.EventWaitHandle]::OpenExisting('TrovaMostra')
Measure-Apertura 'Trova' 840 500 { [void]$trova.Set() }
Measure-Apertura 'Impostazioni rapide' 120 740 { $rete.Invoke() }
Measure-Apertura 'Notifiche' 1560 740 { $campana.Invoke() }
foreach ($p in 'Rete', 'Audio', 'Energia', 'Oggi') {
    $e = [Threading.EventWaitHandle]::OpenExisting("Trova$p")
    Measure-Apertura "Nostro $p" $(if ($p -eq 'Oggi') { 1560 } else { 120 }) 740 { [void]$e.Set() }.GetNewClosure()
}
