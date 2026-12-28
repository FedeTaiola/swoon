# Installazione guidata: si lancia con doppio clic su INSTALLA.cmd. Si può rifare quando si vuole: non tocca i tuoi dati.
$ErrorActionPreference = 'Stop'
function Titolo($t) { ''; Write-Host $t -ForegroundColor Cyan }
function Si($domanda) { (Read-Host "$domanda (s/n)").Trim() -match '^s' }
function Serve($nome, $id, $exe) {
    if (Test-Path $exe) { "   $nome c'è già"; return }
    if (-not (Get-Command winget -ErrorAction SilentlyContinue)) { throw "Manca $nome e su questo PC non c'è winget: scaricalo dal sito ufficiale (link nel README), poi rilancia INSTALLA" }
    if (-not (Si "   Manca $nome. Lo scarico con winget, il programma di Microsoft?")) { throw "Senza $nome non si va avanti. Non ho cambiato niente." }
    winget install --id $id --exact --source winget | Out-Host
    if (-not (Test-Path $exe)) { throw "$nome non risulta installato: provaci a mano (link nel README), poi rilancia INSTALLA" }
}

try {
    Titolo '1. Controllo il PC'
    if ([Environment]::OSVersion.Version.Build -lt 22000) { throw 'Serve Windows 11.' }
    if ($env:PROCESSOR_ARCHITECTURE -ne 'AMD64') { throw 'Serve un PC con processore Intel o AMD (x64).' }
    '   Windows 11: va bene'
    Serve 'Everything (trova i file)' 'voidtools.Everything' "$env:ProgramFiles\Everything\Everything.exe"

    Titolo '2. I tuoi dati (restano su questo PC)'
    $casa = "$env:APPDATA\Trova"
    if (Test-Path "$casa\personale.json") { "   Ci sono già: $casa\personale.json" }
    else {
        $tuo = [IO.File]::ReadAllText("$PSScriptRoot\personale.esempio.json") | ConvertFrom-Json
        $tuo.nome = (Read-Host '   Come ti chiami? (Invio = il nome utente di Windows)').Trim()
        $foto = (Read-Host '   Una tua foto? Trascina qui il file, meglio un PNG senza sfondo (Invio = niente foto)').Trim(' "''&')
        New-Item -ItemType Directory -Force $casa | Out-Null
        [IO.File]::WriteAllText("$casa\personale.json", ($tuo | ConvertTo-Json -Depth 5))      # UTF-8, per gli accenti
        if ($foto) { if (Test-Path -LiteralPath $foto -PathType Leaf) { Copy-Item -LiteralPath $foto "$casa\foto.png" } else { "   Non trovo $foto. Puoi metterla dopo: $casa\foto.png" } }
    }

    Titolo '3. Creo e accendo Trova'
    & "$PSScriptRoot\build.ps1" -SenzaProve
    (Start-Process "$PSScriptRoot\dist\Trova.exe" --install -PassThru).WaitForExit()     # non -Wait: aspetterebbe anche la Trova che resta accesa
    '   Fatto: premi il tasto Windows.'

    Titolo '4. La barra delle applicazioni (facoltativa)'
    '   Cambia l''aspetto della barra con Windhawk, che modifica Windows mentre è acceso. Si torna indietro con il file EMERGENZA.'
    if (Si '   La vuoi?') {
        Serve 'Windhawk (modifica la barra)' 'RamenSoftware.Windhawk' "$env:ProgramFiles\Windhawk\windhawk.exe"
        '   Windows chiederà un «Sì»; la prima volta ci vogliono fino a cinque minuti.'
        & "$PSScriptRoot\windhawk\installa-mod.ps1" tutte
    }

    Titolo 'Tutto pronto.'
    'Non spostare questa cartella: serve a EMERGENZA per tornare a Windows normale.'
}
catch { ''; Write-Host "Mi sono fermato: $($_.Exception.Message)" -ForegroundColor Yellow; exit 1 }
