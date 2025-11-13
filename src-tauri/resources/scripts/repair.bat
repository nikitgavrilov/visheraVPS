@echo off
echo [Vishera] Repair Tool
echo =====================

echo Stopping Vishera processes...
taskkill /F /IM "Vishera.exe" >nul 2>&1
taskkill /F /IM "sing-box.exe" >nul 2>&1

echo Recreating firewall rules...
netsh advfirewall firewall delete rule name="Vishera" >nul 2>&1
netsh advfirewall firewall delete rule name="SingBox" >nul 2>&1

netsh advfirewall firewall add rule name="Vishera" dir=in action=allow program="%~dp0..\..\Vishera.exe" enable=yes >nul
netsh advfirewall firewall add rule name="Vishera" dir=out action=allow program="%~dp0..\..\Vishera.exe" enable=yes >nul
netsh advfirewall firewall add rule name="SingBox" dir=in action=allow program="%~dp0..\..\sing-box.exe" enable=yes >nul
netsh advfirewall firewall add rule name="SingBox" dir=out action=allow program="%~dp0..\..\sing-box.exe" enable=yes >nul

:: ⚡ ИЗМЕНЕНО: Проверяем новые конфигурационные файлы
echo Checking configuration files...
if not exist "%~dp0..\..\process_routing.json" echo WARNING: process_routing.json is missing
if not exist "%~dp0..\..\custom_routing_ru.json" echo WARNING: custom_routing_ru.json is missing
if not exist "%~dp0..\..\custom_routing.json" echo WARNING: custom_routing.json is missing

echo Repair completed!
echo Please restart the application.
timeout /t 5 >nul