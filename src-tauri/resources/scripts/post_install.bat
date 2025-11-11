@echo off
echo [Vishera] Post-installation setup...
echo ====================================

:: Проверяем наличие критических JSON файлов
echo Checking configuration files...
if not exist "%~dp0..\..\rule_set_russia.json" (
    echo ERROR: rule_set_russia.json not found! Routing will not work properly.
)
if not exist "%~dp0..\..\process_rules.json" (
    echo ERROR: process_rules.json not found! Process rules will not work.
)
if not exist "%~dp0..\..\custom_rule_set.json" (
    echo WARNING: custom_rule_set.json not found. Custom rules will not be available.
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