@echo off
echo [Vishera] Uninstall Helper
echo ==========================

echo Cleaning up processes and services...
taskkill /F /IM "Vishera.exe" >nul 2>&1
taskkill /F /IM "sing-box.exe" >nul 2>&1

echo Uninstall helper completed.
timeout /t 2 >nul