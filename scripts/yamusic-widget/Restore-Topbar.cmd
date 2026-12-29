@echo off
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0Replace-Topbar.ps1" -Restore
pause
