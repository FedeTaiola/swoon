# Prove e poi dist\Trova.exe. Serve solo Windows (compilatore di .NET Framework) ed Everything per le prove.
# -Zona: solo la zona di prova delle animazioni, bin\Zona.exe (la apre tools\zona.ps1).
# -SenzaProve: solo il programma (lo usa installa.ps1: le prove aprono una finestra e vogliono Everything già pronto).
param([switch]$SenzaProve, [switch]$Zona)
$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
$net = "$env:WINDIR\Microsoft.NET\Framework64\v4.0.30319"
$csc = "$net\csc.exe"
$refs = @(
    "/r:$net\WPF\PresentationFramework.dll", "/r:$net\WPF\PresentationCore.dll", "/r:$net\WPF\WindowsBase.dll", "/r:$net\WPF\UIAutomationClient.dll", "/r:$net\WPF\UIAutomationTypes.dll",
    '/r:System.Xaml.dll', '/r:Microsoft.CSharp.dll', '/r:System.Core.dll', '/r:System.Drawing.dll', '/r:System.Windows.Forms.dll', '/r:System.Management.dll', '/r:System.Security.dll', '/r:System.Xml.dll',
    "/r:$net\System.Runtime.dll", "/r:$net\System.Runtime.InteropServices.WindowsRuntime.dll"
) + ('Foundation', 'Media', 'Devices', 'Networking', 'Storage', 'UI', 'ApplicationModel', 'Data', 'Globalization' | ForEach-Object { "/r:$env:WINDIR\System32\WinMetadata\Windows.$_.winmd" })
New-Item -ItemType Directory -Force bin, dist | Out-Null

$sorgenti = Get-ChildItem src\*.cs | ForEach-Object { "src\$($_.Name)" }
if ($Zona) {
    & $csc /nologo /nowarn:0618 /platform:x64 /optimize+ /target:winexe /main:Zona /out:bin\Zona.exe "/resource:src\Pannelli.xaml,Pannelli.xaml" $refs $sorgenti tests\Zona.cs
    if ($LASTEXITCODE -ne 0) { throw 'compilazione della zona di prova fallita' }
    return
}

if (-not $SenzaProve) {
& $csc /nologo /platform:x64 /out:bin\Prova.exe $refs src\Regole.cs src\Personale.cs src\Cercatore.cs src\Everything.cs src\Dialogo.cs src\Sistema.cs src\Sfondo.cs src\Vassoio.cs src\Abitudini.cs src\Vetro.cs src\Meteo.cs src\Moderno.cs src\Agenda.cs src\Spotify.cs src\Consumi.cs src\Barra.cs src\Comandi.cs tests\Prova.cs
if ($LASTEXITCODE -ne 0) { throw 'compilazione delle prove fallita' }
& .\bin\Prova.exe
if ($LASTEXITCODE -ne 0) { throw 'prove fallite' }
}

& $csc /nologo /nowarn:0618 /platform:x64 /optimize+ /target:winexe /out:dist\Trova.exe "/resource:src\Pannelli.xaml,Pannelli.xaml" $refs $sorgenti
if ($LASTEXITCODE -ne 0) { throw 'compilazione fallita' }
"Fatto: dist\Trova.exe, $((Get-Item dist\Trova.exe).Length) byte"
