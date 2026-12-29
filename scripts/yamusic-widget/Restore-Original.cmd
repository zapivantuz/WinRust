@echo off
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0Replace-Widget.ps1" -Restore
pause
