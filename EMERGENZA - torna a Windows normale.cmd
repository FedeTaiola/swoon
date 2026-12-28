@echo off
chcp 65001 >nul
rem Rimette la barra e il tasto Windows normali. Non cancella niente.
set "S=%LOCALAPPDATA%\Programs\Swoon\swoon.exe"
if exist "%S%" (
  start "" /wait "%S%" --quit
  start "" /wait "%S%" --restore
  echo Swoon è spenta. Al prossimo accesso riparte: per toglierla, Impostazioni, App installate, Swoon.
)
if exist "%LOCALAPPDATA%\Programs\Trova\Trova.exe" powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0codice\emergenza.ps1"
pause
