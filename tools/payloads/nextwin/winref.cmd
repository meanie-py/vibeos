@echo off
rem Windows 11: vibeos-cli winref run on a folder with this file as run.cmd and nextwin-amd64.exe
cd /d %~dp0
taskkill /f /im OneDrive.exe
nextwin-amd64.exe
exit /b 0
