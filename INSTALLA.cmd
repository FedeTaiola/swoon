@echo off
chcp 65001 >nul
if not exist "%~dp0codice\installa.ps1" (echo Prima estrai tutto lo ZIP: tasto destro, Estrai tutto. & pause & exit /b 1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0codice\installa.ps1"
pause
