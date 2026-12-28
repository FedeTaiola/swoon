# Lo avvia Windows (Utilita' di pianificazione, attivita' "Trova guardiano") solo quando registra un crash di
# explorer.exe o Trova.exe: da fermo non occupa niente. Scrive il crash nel diario; al secondo crash
# in 10 minuti dalla nostra ultima modifica spegne la mod che lavora dentro quel programma.
# Vive in C:\Program Files\Trova perche' gira da amministratore: li' gli altri programmi non possono modificarlo.
param([switch]$Prova, [datetime]$Da = (Get-Date).AddMinutes(-10))
$ErrorActionPreference = 'Stop'
$diario = "$PSScriptRoot\diario.log"
$mod = [ordered]@{ 'explorer.exe' = 'local@barra-docklike', 'shell-flyout-positions'; 'Trova.exe' = @() }

$tutti = @(Get-WinEvent -FilterHashtable @{ LogName = 'Application'; ProviderName = 'Application Error'; Id = 1000; StartTime = $Da } -ErrorAction SilentlyContinue)
$vecchio = if (Test-Path $diario) { @(Get-Content $diario -Encoding UTF8) } else { @() }
$nuovo = @()
foreach ($app in $mod.Keys) {
    $crash = @($tutti | Where-Object { $_.Properties[0].Value -eq $app })
    foreach ($c in ($crash | Sort-Object TimeCreated)) {
        if (-not ($vecchio -match "#$($c.RecordId)\b")) {
            $nuovo += '{0:yyyy-MM-dd HH:mm:ss}  {1} e'' caduto: modulo {2}, codice {3}, punto {4}  #{5}' -f $c.TimeCreated, $app, $c.Properties[3].Value, $c.Properties[6].Value, $c.Properties[7].Value, $c.RecordId
        }
    }
    foreach ($id in $mod[$app]) {
        $chiave = "HKLM:\SOFTWARE\Windhawk\Engine\Mods\$id"
        if (-not (Test-Path -LiteralPath $chiave)) { continue }
        $stato = Get-ItemProperty -LiteralPath $chiave
        $acceso = [DateTimeOffset]::FromUnixTimeSeconds($stato.SettingsChangeTime).LocalDateTime
        $contano = @($crash | Where-Object { $Prova -or $_.TimeCreated -gt $acceso })
        if (($Prova -or -not $stato.Disabled) -and $contano.Count -ge 2) {
            $nuovo += '{0:yyyy-MM-dd HH:mm:ss}  SPENTA la mod {1}: due crash di {2} in 10 minuti' -f (Get-Date), $id, $app
            if (-not $Prova) { Set-ItemProperty -LiteralPath $chiave Disabled 1 -Type DWord }
        }
    }
}
if ($Prova) { $nuovo; return }
if ($nuovo) { @($vecchio + $nuovo) | Select-Object -Last 500 | Set-Content $diario -Encoding UTF8 }
