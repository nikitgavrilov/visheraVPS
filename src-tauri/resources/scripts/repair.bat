@echo off
echo [Vishera] Repair Tool
echo =====================

echo Stopping processes...
taskkill /F /IM "Vishera.exe" >nul 2>&1
taskkill /F /IM "sing-box.exe" >nul 2>&1

echo Recreating firewall rules...
netsh advfirewall firewall delete rule name="Vishera" >nul 2>&1
netsh advfirewall firewall delete rule name="SingBox" >nul 2>&1

set "APP_ROOT=%~dp0..\.."

:: Правило для GUI
netsh advfirewall firewall add rule name="Vishera" dir=in action=allow program="%APP_ROOT%\Vishera.exe" enable=yes >nul
netsh advfirewall firewall add rule name="Vishera" dir=out action=allow program="%APP_ROOT%\Vishera.exe" enable=yes >nul

:: Правило для Sing-box (в папке resources)
netsh advfirewall firewall add rule name="SingBox" dir=in action=allow program="%APP_ROOT%\resources\sing-box.exe" enable=yes >nul
netsh advfirewall firewall add rule name="SingBox" dir=out action=allow program="%APP_ROOT%\resources\sing-box.exe" enable=yes >nul

echo Verifying static assets...
if not exist "%APP_ROOT%\configs\process_routing.json" echo WARNING: Source process_routing.json is missing! Reinstall required.
if not exist "%APP_ROOT%\configs\custom_routing_ru.json" echo WARNING: Source custom_routing_ru.json is missing!

echo Repair completed. Restarting is recommended.
timeout /t 5 >nul