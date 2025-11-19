@echo off
echo [Vishera] Uninstall Cleanup Helper
echo ==================================

echo Terminating services...
taskkill /F /IM "Vishera.exe" >nul 2>&1
taskkill /F /IM "sing-box.exe" >nul 2>&1

echo Cleanup complete.
timeout /t 2 >nul