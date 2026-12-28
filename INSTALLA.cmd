@echo off
chcp 65001 >nul
rem Installa Swoon: prende il programma pronto dalla pagina GitHub, lo copia fra i tuoi programmi e lo accende.
set "S=%~dp0swoon.exe"
if exist "%S%" goto installa
set "S=%TEMP%\swoon-installa.exe"
echo Scarico Swoon...
curl.exe -fL --retry 2 -o "%S%" https://github.com/FedeTaiola/swoon/releases/latest/download/swoon.exe
if errorlevel 1 (echo Non riesco a scaricarla: controlla internet e riprova. & pause & exit /b 1)
:installa
start "" /wait "%S%" --install
if errorlevel 1 (echo Qualcosa è andato storto: Swoon non è installata. & pause & exit /b 1)
echo Fatto. Swoon è accesa e parte da sola con Windows. Per aprire Start premi il tasto Windows.
pause
