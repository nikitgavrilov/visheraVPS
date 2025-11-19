@echo off
title Vishera Diagnostic Tool
echo Vishera Diagnostic Tool
echo =======================
echo.

echo [1] System Information:
echo -----------------------
systeminfo | findstr /B /C:"OS Name" /C:"OS Version" /C:"System Type"

echo.
echo [2] Dependencies Check:
echo ----------------------
where vcruntime140.dll >nul 2>&1 && echo VC++ Runtime: OK || echo VC++ Runtime: Missing
reg query "HKLM\SOFTWARE\Microsoft\NET Framework Setup\NDP\v4\Full" /v Release >nul 2>&1 && echo .NET Framework: OK || echo .NET Framework: Missing

:: sing-box находится в папке resources относительно корня программы (.. -> scripts, ..\.. -> resources)
if exist "%~dp0..\sing-box.exe" (echo Sing-box (in resources): OK) else (echo Sing-box: MISSING)

echo.
echo [3] Network Interfaces:
echo ----------------------
echo TUN/WireGuard interfaces:
powershell -Command "Get-NetAdapter | Where-Object {$_.Name -like '*TUN*' -or $_.Name -like '*WireGuard*' -or $_.Name -like '*Vishera*'} | Format-Table Name, Status, InterfaceDescription -AutoSize"

echo.
echo [4] Firewall Rules:
echo -------------------
netsh advfirewall firewall show rule name="Vishera" | findstr /I "enabled"
netsh advfirewall firewall show rule name="SingBox" | findstr /I "enabled"

echo.
echo [5] Running Processes:
echo ---------------------
tasklist | findstr /I "Vishera sing-box"

echo.
echo [6] Application Directory Check:
echo ------------------------------
echo Root Dir: "%~dp0..\..\.."
if exist "%~dp0..\..\configs" (echo Configs Dir: OK) else (echo Configs Dir: MISSING)

echo.
echo [7] Configuration Files Check (Program Dir):
echo ------------------------------------------
:: Скрипт лежит в resources\scripts, нам нужно попасть в configs (на два уровня вверх и в configs)
set "CONFIG_DIR=%~dp0..\..\configs"

if exist "%CONFIG_DIR%\process_routing.json" (echo process_routing.json: OK) else (echo process_routing.json: MISSING)
if exist "%CONFIG_DIR%\custom_routing_ru.json" (echo custom_routing_ru.json: OK) else (echo custom_routing_ru.json: MISSING)

echo.
echo Diagnostic complete. Press any key to exit...
pause >nul