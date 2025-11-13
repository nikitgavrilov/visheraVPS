@echo off
echo [Vishera] Post-installation setup...
echo ====================================

:: ⚡ ИЗМЕНЕНО: Проверяем новые имена JSON файлов
echo Checking configuration files...
if not exist "%~dp0..\..\custom_routing_ru.json" (
    echo ERROR: custom_routing_ru.json not found! Routing will not work properly.
)
if not exist "%~dp0..\..\process_routing.json" (
    echo ERROR: process_routing.json not found! Process rules will not work.
)
if not exist "%~dp0..\..\custom_routing.json" (
    echo WARNING: custom_routing.json not found. Custom rules will not be available.
)

:: Устанавливаем переменные окружения
echo Setting environment variables...
setx VISHERA_HOME "%~dp0..\.." /M >nul 2>&1

:: Добавляем в PATH (только если нет)
echo %PATH% | find /i "Vishera" >nul
if errorlevel 1 (
    setx PATH "%PATH%;%~dp0..\.." /M >nul 2>&1
)

:: Создаем исключение в Windows Defender
echo Configuring Windows Defender...
powershell -Command "Add-MpPreference -ExclusionPath '%~dp0..\..'" 2>nul

:: Проверяем TUN интерфейс
echo Checking TUN interface...
powershell -Command "Get-NetAdapter | Where-Object {$_.Name -like '*TUN*' -or $_.Name -like '*WireGuard*' -or $_.Name -like '*Vishera*'}"

echo.
echo [SUCCESS] Post-installation setup completed!
echo Application ready to use.
timeout /t 3 >nul