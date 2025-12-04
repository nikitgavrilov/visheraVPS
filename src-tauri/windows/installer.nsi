!include MUI2.nsh
!include x64.nsh
!include LogicLib.nsh

!define APP_NAME "Vishera"
!define COMPANY_NAME "VisheraLTD" 
!define VERSION "0.1.6"

Name "${APP_NAME}"
OutFile "${APP_NAME}-setup.exe"
InstallDir "$PROGRAMFILES64\${APP_NAME}"
RequestExecutionLevel admin

Var TempDependenciesDir

Function .onInit
    ; === СИСТЕМНЫЕ ПРОВЕРКИ ===
    ${IfNot} ${RunningX64}
        MessageBox MB_OK|MB_ICONSTOP "❌ Это приложение требует 64-битной версии Windows."
        Abort
    ${EndIf}
    
    GetVersion::WindowsVersion
    Pop $R0
    StrCpy $R1 $R0 2
    ${If} $R1 < 10
        MessageBox MB_OK|MB_ICONSTOP "❌ Требуется Windows 10 или новее."
        Abort
    ${EndIf}
    
    UserInfo::GetAccountType
    Pop $0
    ${If} $0 != "admin"
        MessageBox MB_OK|MB_ICONSTOP "❌ Требуются права администратора."
        Abort
    ${EndIf}
    
    InitPluginsDir
    GetTempFileName $TempDependenciesDir
    Delete $TempDependenciesDir
    CreateDirectory $TempDependenciesDir
FunctionEnd

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "..\..\LICENSE" 
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Russian"

Section "Main Application" SEC01
    SetOutPath "$INSTDIR"
    
    ; === СОЗДАНИЕ СТРУКТУРЫ ПАПОК ===
    CreateDirectory "$INSTDIR\resources"
    CreateDirectory "$INSTDIR\resources\scripts"
    CreateDirectory "$INSTDIR\logs"
    CreateDirectory "$INSTDIR\config"
    CreateDirectory "$INSTDIR\configs"  ; Важная папка для process_routing.json
    
    ; === КОПИРОВАНИЕ ОСНОВНЫХ ФАЙЛОВ (Exe Tauri) ===
    DetailPrint "📦 Копирование приложения..."
    File /r "..\target\release\*.exe"
    
    ; === КОПИРОВАНИЕ КОНФИГУРАЦИЙ ===
    ; Бекенд ищет их в папке 'configs' рядом с exe
    DetailPrint "📄 Копирование правил маршрутизации..."
    SetOutPath "$INSTDIR\configs"
    File "..\..\configs\custom_routing_ru.json"
    File "..\..\configs\process_routing.json"
    
    ; === КОПИРОВАНИЕ БИНАРНИКОВ (SING-BOX & WINTUN) ===
    ; Бекенд ищет sing-box.exe в 'resources'
    DetailPrint "🔧 Копирование компонентов сети..."
    SetOutPath "$INSTDIR\resources"
    File "..\..\resources\sing-box.exe"
    File "..\..\resources\wintun.dll"
    
    ; === КОПИРОВАНИЕ СКРИПТОВ ===
    DetailPrint "📜 Копирование сервисных скриптов..."
    SetOutPath "$INSTDIR\resources\scripts"
    File "..\..\resources\scripts\post_install.bat"
    File "..\..\resources\scripts\diagnostics.bat"
    File "..\..\resources\scripts\repair.bat"
    File "..\..\resources\scripts\uninstall_helper.bat"
    
    ; === СБРОС ПУТИ В КОРЕНЬ ===
    SetOutPath "$INSTDIR"

    ; === ЯРЛЫКИ ===
    CreateDirectory "$SMPROGRAMS\${APP_NAME}"
    CreateShortCut "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk" "$INSTDIR\${APP_NAME}.exe"
    CreateShortCut "$SMPROGRAMS\${APP_NAME}\Диагностика.lnk" "$INSTDIR\resources\scripts\diagnostics.bat" "" "$INSTDIR\resources\scripts\diagnostics.bat" 0 SW_SHOWNORMAL
    CreateShortCut "$SMPROGRAMS\${APP_NAME}\Восстановление.lnk" "$INSTDIR\resources\scripts\repair.bat" "" "$INSTDIR\resources\scripts\repair.bat" 0 SW_SHOWNORMAL
    CreateShortCut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\${APP_NAME}.exe"
    CreateShortCut "$SMPROGRAMS\${APP_NAME}\Удаление.lnk" "$INSTDIR\uninstall.exe"
    
    ; === УСТАНОВКА ЗАВИСИМОСТЕЙ ===
    Call InstallDependencies
    
    ; === ПОСТ-УСТАНОВОЧНЫЙ СКРИПТ ===
    DetailPrint "⚡ Запуск пост-установочной настройки..."
    ExecWait '"$INSTDIR\resources\scripts\post_install.bat"'
    
    ; === РЕЕСТР ===
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${APP_NAME}" "$INSTDIR\${APP_NAME}.exe --minimized"
    WriteRegStr HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "DisplayName" "${APP_NAME}"
    WriteRegStr HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "UninstallString" '"$INSTDIR\uninstall.exe"'
    WriteRegStr HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "DisplayVersion" "${VERSION}"
    WriteRegStr HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "Publisher" "${COMPANY_NAME}"
    WriteRegStr HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "HelpLink" "https://support.vishera.com"
    WriteRegStr HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "DisplayIcon" "$INSTDIR\${APP_NAME}.exe,0"
    WriteRegStr HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "RepairString" '"$INSTDIR\resources\scripts\repair.bat"'
    
    WriteUninstaller "$INSTDIR\uninstall.exe"
SectionEnd

Function InstallDependencies
    SetOutPath "$TempDependenciesDir"
    
    ; === 1. Visual C++ Redistributable ===
    DetailPrint "🔍 Проверка VC++ Redistributable..."
    ReadRegDWORD $0 HKLM "SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\x64" "Major"
    ${If} $0 >= 14
        DetailPrint "✅ VC++ Redistributable уже установлен."
    ${Else}
        DetailPrint "📥 Установка VC++ Redistributable..."
        ${If} ${FileExists} "..\..\resources\dependencies\VC_redist.x64.exe"}
            File "/oname=$TempDependenciesDir\vcredist.exe" "..\..\resources\dependencies\VC_redist.x64.exe"
            ExecWait '"$TempDependenciesDir\vcredist.exe" /install /quiet /norestart' $0
            ${If} $0 != 0
                MessageBox MB_OK|MB_ICONEXCLAMATION "⚠️ VC++ установился с ошибкой (код: $0)."
            ${Else}
                DetailPrint "✅ VC++ успешно установлен."
            ${EndIf}
            Delete "$TempDependenciesDir\vcredist.exe"
        ${Else}
            MessageBox MB_OK|MB_ICONSTOP "❌ VC_redist.x64.exe не найден! Установка невозможна."
            Abort
        ${EndIf}
    ${EndIf}
    
    ; === 2. WebView2 Runtime ===
    DetailPrint "🔍 Проверка WebView2 Runtime..."
    ReadRegStr $0 HKLM "SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
    ${If} $0 != ""
        DetailPrint "✅ WebView2 уже установлен."
    ${Else}
        DetailPrint "📥 Установка WebView2 Runtime..."
        ${If} ${FileExists} "..\..\resources\dependencies\MicrosoftEdgeWebview2Setup.exe"}
            File "/oname=$TempDependenciesDir\webview2.exe" "..\..\resources\dependencies\MicrosoftEdgeWebview2Setup.exe"
            ExecWait '"$TempDependenciesDir\webview2.exe" /silent /install' $0
            ${If} $0 == 0
                DetailPrint "✅ WebView2 успешно установлен."
            ${ElseIf} $0 == 1641
                DetailPrint "⚠️ WebView2 установлен, требуется перезагрузка."
            ${Else}
                MessageBox MB_OK|MB_ICONEXCLAMATION "⚠️ WebView2 установился с ошибкой (код: $0)."
            ${EndIf}
            Delete "$TempDependenciesDir\webview2.exe"
        ${Else}
            MessageBox MB_OK|MB_ICONSTOP "❌ MicrosoftEdgeWebview2Setup.exe не найден! Установка невозможна."
            Abort
        ${EndIf}
    ${EndIf}
    
    ; === 3. WireGuard TUN driver ===
    DetailPrint "🔍 Проверка TUN драйвера..."
    ReadRegStr $0 HKLM "SOFTWARE\WireGuard" "Version"
    ${If} $0 != ""
        DetailPrint "✅ WireGuard драйвер уже установлен."
    ${Else}
        DetailPrint "📥 Установка TUN драйвера..."
        ${If} ${FileExists} "..\..\resources\dependencies\wireguard-installer.exe"}
            File "/oname=$TempDependenciesDir\wireguard.exe" "..\..\resources\dependencies\wireguard-installer.exe"
            ExecWait '"$TempDependenciesDir\wireguard.exe" /quiet /norestart' $0
            ${If} $0 != 0
                MessageBox MB_OK|MB_ICONEXCLAMATION "⚠️ TUN драйвер установился с ошибкой (код: $0). VPN может не работать."
            ${Else}
                DetailPrint "✅ TUN драйвер успешно установлен."
            ${EndIf}
            Delete "$TempDependenciesDir\wireguard.exe"
        ${Else}
            DetailPrint "⚠️ wireguard-installer.exe не найден. Использование Wintun.dll fallback."
        ${EndIf}
    ${EndIf}
    
    ; === 4. Брандмауэр ===
    DetailPrint "🔧 Настройка брандмауэра..."
    nsExec::Exec 'netsh advfirewall firewall add rule name="${APP_NAME}" dir=in action=allow program="$INSTDIR\${APP_NAME}.exe" enable=yes profile=any'
    nsExec::Exec 'netsh advfirewall firewall add rule name="${APP_NAME}" dir=out action=allow program="$INSTDIR\${APP_NAME}.exe" enable=yes profile=any'
    ; Путь к sing-box изменен на папку resources
    nsExec::Exec 'netsh advfirewall firewall add rule name="SingBox" dir=in action=allow program="$INSTDIR\resources\sing-box.exe" enable=yes profile=any'
    nsExec::Exec 'netsh advfirewall firewall add rule name="SingBox" dir=out action=allow program="$INSTDIR\resources\sing-box.exe" enable=yes profile=any'
    DetailPrint "✅ Правила брандмауэра добавлены."
    
    ; Очистка
    DetailPrint "🧹 Очистка временных файлов..."
    RMDir /r "$TempDependenciesDir"
FunctionEnd

Function .onInstFailed
    ${If} ${FileExists} "$TempDependenciesDir\*.*"}
        DetailPrint "Очистка временных файлов после ошибки..."
        RMDir /r "$TempDependenciesDir"
    ${EndIf}
    MessageBox MB_OK|MB_ICONSTOP "❌ Установка не удалась.$\n$\nПроверьте наличие всех файлов в папке resources/dependencies."
FunctionEnd

Section "Uninstall"
    ExecWait '"$INSTDIR\resources\scripts\uninstall_helper.bat"'
    
    DetailPrint "Остановка процессов..."
    nsExec::Exec 'taskkill /F /IM "${APP_NAME}.exe"'
    nsExec::Exec 'taskkill /F /IM "sing-box.exe"'
    Sleep 2000
    
    ; Принудительное завершение через PowerShell
    nsExec::Exec 'powershell -Command "Get-Process | Where-Object {$_.ProcessName -like ''*sing-box*'' -or $_.ProcessName -like ''*Vishera*''} | Stop-Process -Force"'
    
    ; Удаление файлов приложения
    Delete "$INSTDIR\*.exe"
    Delete "$INSTDIR\*.dll"
    Delete "$INSTDIR\*.json"
    
    ; Удаление ресурсов и конфигов
    RMDir /r "$INSTDIR\resources"
    RMDir /r "$INSTDIR\configs"
    
    MessageBox MB_YESNO|MB_ICONQUESTION "Удалить логи и локальные настройки (AppData)?" IDNO skipLogsDelete
    RMDir /r "$INSTDIR\logs"
    RMDir /r "$INSTDIR\config"
    ; Удаление данных в Roaming/Vishera (опционально, требует скрипта, так как переменная окружения APPDATA пользователя может отличаться от admin контекста uninstaller'а)
    skipLogsDelete:
    
    RMDir "$INSTDIR"
    
    ; Удаление ярлыков
    Delete "$SMPROGRAMS\${APP_NAME}\*.lnk"
    RMDir "$SMPROGRAMS\${APP_NAME}"
    Delete "$DESKTOP\${APP_NAME}.lnk"
    
    ; Удаление правил брандмауэра
    nsExec::Exec 'netsh advfirewall firewall delete rule name="${APP_NAME}"'
    nsExec::Exec 'netsh advfirewall firewall delete rule name="SingBox"'
    
    ; Удаление из реестра
    DeleteRegKey HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}"
    DeleteRegKey HKCU "Software\${COMPANY_NAME}\${APP_NAME}"
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${APP_NAME}"
SectionEnd

Function .onInstSuccess
    ${If} ${FileExists} "$TempDependenciesDir"}
        RMDir /r "$TempDependenciesDir"
    ${EndIf}
    MessageBox MB_OK|MB_ICONINFORMATION "✅ Установка ${APP_NAME} завершена!$\n$\nВсе компоненты настроены. Приложение готово к работе."
FunctionEnd