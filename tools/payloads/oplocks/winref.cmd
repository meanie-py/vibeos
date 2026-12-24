@echo off
rem Prints the lines of expected.h on Windows, on NTFS and then on a small FAT disk:
rem put this file as run.cmd, fat.txt and oplocks-amd64.exe in a folder, then
rem ./vibeos-cli winref run <folder> --accel whpx
cd /d %~dp0
mkdir C:\opl
echo NTFS
oplocks-amd64.exe run C:\opl\ 500
diskpart /s fat.txt
echo FAT
fsutil fsinfo volumeinfo X:
oplocks-amd64.exe run X:\ 500
exit /b 0
