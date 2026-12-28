# Accende tutto (il contrario di emergenza.ps1): Trova sul tasto Windows, mod della barra col guardiano.
$ErrorActionPreference = 'Stop'
(Start-Process "$PSScriptRoot\dist\Trova.exe" --install -PassThru).WaitForExit()     # non -Wait: aspetterebbe anche la Trova che resta accesa
& "$PSScriptRoot\windhawk\installa-mod.ps1" tutte
