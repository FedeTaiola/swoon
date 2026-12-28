# Riporta tutto a Windows normale: barra e tasto Windows. Non cancella niente.
# Si lancia con doppio clic su "EMERGENZA - torna a Windows normale.cmd".
# Se la barra non c'e': Ctrl+Maiusc+Esc, Esegui nuova attivita', Sfoglia.
# Per rimettere tutto: accendi.ps1
$ErrorActionPreference = 'Continue'     # ogni passo va avanti anche se quello prima non riesce
Get-Process Trova -ErrorAction SilentlyContinue | Stop-Process -Force
Remove-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' Trova -ErrorAction SilentlyContinue
'1. Tasto Windows: di nuovo quello di Windows'
& "$PSScriptRoot\windhawk\installa-mod.ps1" tutte -Spegni
'2. Barra: di nuovo quella originale'
