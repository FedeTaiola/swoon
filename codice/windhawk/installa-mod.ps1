# Installa in Windhawk una mod con i nostri ritocchi, senza passare dalle sue finestre. Chiede l'amministratore una volta.
#   .\installa-mod.ps1 barra-docklike         tema della barra
#   .\installa-mod.ps1 pannelli-a-sinistra    impostazioni rapide sopra gli strumenti, a sinistra
#   .\installa-mod.ps1 tutte                  tutte con un solo permesso
#   .\installa-mod.ps1 barra-docklike -Spegni  torna subito come prima
# Installa anche il guardiano (guardiano.ps1), che le spegne se fanno cadere Windows.
param([Parameter(Mandatory)][ValidateSet('barra-docklike', 'pannelli-a-sinistra', 'tutte')][string]$Mod, [switch]$Spegni, [switch]$DaAmministratore)
$ErrorActionPreference = 'Stop'
$wh = "$env:ProgramFiles\Windhawk"
$quali = if ($Mod -eq 'tutte') { 'barra-docklike', 'pannelli-a-sinistra' } else { , $Mod }
function Get-Mod($nome) { [IO.File]::ReadAllText("$PSScriptRoot\$nome.json") | ConvertFrom-Json }
function Get-Chiave($c) { "HKLM:\SOFTWARE\Windhawk\Engine\Mods\$($c.id)" }

if (-not $DaAmministratore) {
    foreach ($nome in $quali) {
        $c = Get-Mod $nome
        $dll = "$PSScriptRoot\$nome.dll"
        $sorgente = "$PSScriptRoot\$nome.wh.cpp"
        if (-not $Spegni -and -not $c.compila -and -not (Test-Path $dll)) {
            # la mod ufficiale già compilata, dallo stesso indirizzo che usa Windhawk (2 MB)
            $sito = "https://mods.windhawk.net/mods/$($c.id)/$($c.versione)"
            Invoke-WebRequest "$sito.wh.cpp" -OutFile $sorgente -UseBasicParsing
            Invoke-WebRequest "$($sito)_64.dll" -OutFile $dll -UseBasicParsing
        }
        if (-not $Spegni -and $c.compila -and (-not (Test-Path $dll) -or (Get-Item $dll).LastWriteTime -lt (Get-Item $sorgente).LastWriteTime)) {
            'Compilo (fino a cinque minuti)...'
            $motore = Get-ChildItem "$wh\Engine" -Directory | Sort-Object { [version]$_.Name } | Select-Object -Last 1     # cambia a ogni versione di Windhawk
            & "$wh\Compiler\bin\clang++.exe" -std=c++23 -O2 -shared -DUNICODE -D_UNICODE -DWINVER=0x0A00 -D_WIN32_WINNT=0x0A00 -D_WIN32_IE=0x0A00 `
                -DNTDDI_VERSION=0x0A000008 -D__USE_MINGW_ANSI_STDIO=0 -DWH_MOD "-DWH_MOD_ID=L\`"$($c.id)\`"" "-DWH_MOD_VERSION=L\`"$($c.versione)\`"" `
                "$($motore.FullName)\64\windhawk.lib" $sorgente -include windhawk_api.h -target x86_64-w64-mingw32 '-Wl,--export-all-symbols' -o $dll `
                -lcomctl32 -ld2d1 -ldwmapi -lgdi32 -lmsimg32 -lole32 -loleaut32 -lruntimeobject -lshlwapi -luxtheme
            if ($LASTEXITCODE) { throw 'La compilazione non e'' riuscita' }
        }
    }
    $arg = "-NoProfile -ExecutionPolicy Bypass -File `"$PSCommandPath`" $Mod -DaAmministratore" + $(if ($Spegni) { ' -Spegni' })
    $p = Start-Process powershell -Verb RunAs -WindowStyle Hidden -Wait -PassThru -ArgumentList $arg
    if ($p.ExitCode) { throw "Non riuscito (codice $($p.ExitCode))" }
    "$Mod " + $(if ($Spegni) { 'spenta' } else { 'accesa' })
    return
}

if ($Spegni) {
    foreach ($nome in $quali) { $k = Get-Chiave (Get-Mod $nome); if (Test-Path -LiteralPath $k) { Set-ItemProperty -LiteralPath $k Disabled 1 -Type DWord } }
    if ($Mod -eq 'tutte') { Unregister-ScheduledTask 'Trova avvio' -Confirm:$false -ErrorAction SilentlyContinue }
    return
}

$casa = "$env:ProgramFiles\Trova"
New-Item -ItemType Directory -Force $casa | Out-Null
Copy-Item "$PSScriptRoot\guardiano.ps1" $casa -Force
Register-ScheduledTask -TaskName 'Trova guardiano' -Xml ([IO.File]::ReadAllText("$PSScriptRoot\guardiano.xml")) -Force | Out-Null
# Trova parte appena si entra in Windows: dalla chiave Run arrivava per ultima, quasi 3 minuti dopo (23/12/2026)
$io = [Security.Principal.WindowsIdentity]::GetCurrent().Name
Register-ScheduledTask 'Trova avvio' -Force -Action (New-ScheduledTaskAction "$env:LOCALAPPDATA\Programs\Trova\Trova.exe" '--avvio') `
    -Trigger (New-ScheduledTaskTrigger -AtLogOn -User $io) -Principal (New-ScheduledTaskPrincipal $io -LogonType Interactive) `
    -Settings (New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -ExecutionTimeLimit 0 -Priority 5) | Out-Null

$mods = "$env:ProgramData\Windhawk\Engine\Mods\64"
$fonti = "$env:ProgramData\Windhawk\ModsSource"
New-Item -ItemType Directory -Force $mods, $fonti | Out-Null
foreach ($l in @('libc++.dll', 'libc++.whl'), @('libunwind.dll', 'libunwind.whl'), @('windhawk-mod-shim.dll', 'windhawk-mod-shim.dll')) {
    if (-not (Test-Path "$mods\$($l[1])")) { Copy-Item "$wh\Compiler\x86_64-w64-mingw32\bin\$($l[0])" "$mods\$($l[1])" }
}
function Set-Valore($n, $v) {
    New-ItemProperty -LiteralPath "$chiave\Settings" -Name $n -Value $v -PropertyType $(if ($v -is [string]) { 'String' } else { 'DWord' }) -Force | Out-Null
}
# le mod ufficiali che la nostra copia sostituisce: mai accese insieme
if ('barra-docklike' -in $quali) {
    foreach ($id in 'windows-11-taskbar-styler', 'taskbar-background-helper') {
        $k = "HKLM:\SOFTWARE\Windhawk\Engine\Mods\$id"
        if (Test-Path -LiteralPath $k) { Set-ItemProperty -LiteralPath $k Disabled 1 -Type DWord }
    }
    Start-Sleep 3       # il tempo di lasciare la barra pulita
}
foreach ($nome in $quali) {
    $c = Get-Mod $nome
    $chiave = Get-Chiave $c
    $dll = "$PSScriptRoot\$nome.dll"
    # nome legato al contenuto: una versione nuova non deve sovrascrivere una libreria in uso
    $file = "$($c.id)_$($c.versione)_$((Get-FileHash $dll).Hash.Substring(0, 6)).dll"
    if (-not (Test-Path "$mods\$file")) { Copy-Item $dll "$mods\$file" }
    Copy-Item "$PSScriptRoot\$nome.wh.cpp" "$fonti\$($c.id).wh.cpp" -Force

    New-Item "$chiave\Settings" -Force | Out-Null      # -Force svuota le impostazioni di prima
    foreach ($p in $c.impostazioni.PSObject.Properties) { Set-Valore $p.Name $p.Value }
    for ($i = 0; $i -lt $c.costanti.Count; $i++) { Set-Valore "styleConstants[$i]" $c.costanti[$i] }
    for ($i = 0; $i -lt $c.stili.Count; $i++) {
        Set-Valore "controlStyles[$i].target" $c.stili[$i][0]
        for ($j = 1; $j -lt $c.stili[$i].Count; $j++) { Set-Valore "controlStyles[$i].styles[$($j - 1)]" $c.stili[$i][$j] }
    }
    $campi = @{ LibraryFileName = $file; Include = $c.include; Exclude = ''; Architecture = 'x86-64'; Version = $c.versione }
    foreach ($n in $campi.Keys) { Set-ItemProperty -LiteralPath $chiave $n $campi[$n] }
    Set-ItemProperty -LiteralPath $chiave SettingsChangeTime ([int][DateTimeOffset]::Now.ToUnixTimeSeconds()) -Type DWord
    Set-ItemProperty -LiteralPath $chiave Disabled 0 -Type DWord
}
