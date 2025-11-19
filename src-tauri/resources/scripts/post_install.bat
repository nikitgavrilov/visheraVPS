@echo off
echo [Vishera] Post-installation setup...
echo ====================================

:: Путь к папке configs от locations скрипта: resources\scripts -> resources -> Root -> configs
set "APP_ROOT=%~dp0..\.."
set "CONFIG_DIR=%APP_ROOT%\configs"

echo Checking configuration structure...
if not exist "%CONFIG_DIR%\custom_routing_ru.json" (
    echo ERROR: custom_routing_ru.json missing in install dir! Backend might fail to init default configs.
)
if not exist "%CONFIG_DIR%\process_routing.json" (
    echo ERROR: process_routing.json missing in install dir! Process rules wont work.
)

:: Устанавливаем переменную окружения HOME (для справки)
setx VISHERA_HOME "%APP_ROOT%" /M >nul 2>&1

:: Настраиваем исключение в Защитнике
echo Configuring Windows Defender exclusion...
powershell -Command "Add-MpPreference -ExclusionPath '%APP_ROOT%'" 2>nul

echo Checking network components...
powershell -Command "Get-NetAdapter | Where-Object {$_.Name -like '*TUN*' -or $_.Name -like '*WireGuard*' -or $_.Name -like '*Vishera*'}"

echo.
echo [SUCCESS] Setup completed.
timeout /t 3 >nul