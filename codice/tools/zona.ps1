# Zona di prova delle animazioni (tests\Zona.cs): compila in pochi secondi e apre, senza toccare la Trova installata.
$ErrorActionPreference = 'Stop'
Get-Process Zona -ErrorAction SilentlyContinue | ForEach-Object { [void]$_.CloseMainWindow(); [void]$_.WaitForExit(5000) }      # aperta, terrebbe occupato il file
& "$PSScriptRoot\..\build.ps1" -Zona
Start-Process "$PSScriptRoot\..\bin\Zona.exe"
