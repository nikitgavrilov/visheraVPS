; src-tauri/nsis-template.nsi

!include x64.nsh
!include LogicLib.nsh

; Переменная для временной распаковки зависимостей
Var TempDependenciesDir

; === ПРОВЕРКИ ПЕРЕД УСТАНОВКОЙ ===
!macro customInit
    ; Проверка разрядности
    ${IfNot} ${RunningX64}
        MessageBox MB_OK|MB_ICONSTOP "❌ Это приложение требует 64-битной версии Windows."
        Abort
    ${EndIf}
    
    ; Проверка версии Windows (10+)
    GetVersion::WindowsVersion
    Pop $R0
    StrCpy $R1 $R0 2
    ${If} $R1 < 10
        MessageBox MB_OK|MB_ICONSTOP "❌ Требуется Windows 10 или новее."
        Abort
    ${EndIf}
    
    ; Проверка прав администратора
    UserInfo::GetAccountType
    Pop $0
    ${If} $0 != "admin"
        MessageBox MB_OK|MB_ICONSTOP "❌ Для установки требуются права администратора."
        Abort
    ${EndIf}
    
    ; Инициализация временной папки
    InitPluginsDir
    GetTempFileName $TempDependenciesDir
    Delete $TempDependenciesDir
    CreateDirectory $TempDependenciesDir
!macroend

; === ОСНОВНАЯ ЛОГИКА УСТАНОВКИ ===
!macro customInstall
    SetOutPath "$INSTDIR"
    
    ; 1. Создаем структуру папок
    CreateDirectory "$INSTDIR\resources"
    CreateDirectory "$INSTDIR\resources\scripts"
    CreateDirectory "$INSTDIR\logs"
    CreateDirectory "$INSTDIR\config"
    CreateDirectory "$INSTDIR\configs"
    
    ; 2. КОПИРУЕМ ФАЙЛЫ ИЗ src-tauri/configs
    DetailPrint "📄 Копирование конфигураций..."
    SetOutPath "$INSTDIR\configs"
    ; Путь: build_dir -> src-tauri -> configs
    File "..\..\..\..\configs\custom_routing_ru.json"
    File "..\..\..\..\configs\process_routing.json"
    
    ; 3. КОПИРУЕМ БИНАРНИКИ ИЗ src-tauri/resources
    DetailPrint "🔧 Копирование сетевых компонентов..."
    SetOutPath "$INSTDIR\resources"
    File "..\..\..\..\resources\sing-box.exe"
    File "..\..\..\..\resources\wintun.dll"
    
    ; 4. КОПИРУЕМ СКРИПТЫ ИЗ src-tauri/resources/scripts
    DetailPrint "📜 Копирование скриптов..."
    SetOutPath "$INSTDIR\resources\scripts"
    File "..\..\..\..\resources\scripts\post_install.bat"
    File "..\..\..\..\resources\scripts\diagnostics.bat"
    File "..\..\..\..\resources\scripts\repair.bat"
    File "..\..\..\..\resources\scripts\uninstall_helper.bat"
    
    SetOutPath "$INSTDIR"

    ; 5. СОЗДАЕМ ДОПОЛНИТЕЛЬНЫЕ ЯРЛЫКИ
    ; (Главный ярлык Vishera создаст сам Tauri, мы делаем только для утилит)
    CreateDirectory "$SMPROGRAMS\${PRODUCT_NAME}"
    CreateShortCut "$SMPROGRAMS\${PRODUCT_NAME}\Диагностика.lnk" "$INSTDIR\resources\scripts\diagnostics.bat" "" "$INSTDIR\resources\scripts\diagnostics.bat" 0 SW_SHOWNORMAL
    CreateShortCut "$SMPROGRAMS\${PRODUCT_NAME}\Восстановление.lnk" "$INSTDIR\resources\scripts\repair.bat" "" "$INSTDIR\resources\scripts\repair.bat" 0 SW_SHOWNORMAL
    
    ; 6. ЗАПУСК УСТАНОВКИ ЗАВИСИМОСТЕЙ (Функция ниже)
    Call InstallDependenciesHook
    
    ; 7. ПОСТ-УСТАНОВОЧНЫЙ СКРИПТ
    DetailPrint "⚡ Финальная настройка..."
    ExecWait '"$INSTDIR\resources\scripts\post_install.bat"'
    
    ; 8. БРАНДМАУЭР (FIREWALL)
    nsExec::Exec 'netsh advfirewall firewall add rule name="${PRODUCT_NAME}" dir=in action=allow program="$INSTDIR\${PRODUCT_NAME}.exe" enable=yes profile=any'
    nsExec::Exec 'netsh advfirewall firewall add rule name="${PRODUCT_NAME}" dir=out action=allow program="$INSTDIR\${PRODUCT_NAME}.exe" enable=yes profile=any'
    nsExec::Exec 'netsh advfirewall firewall add rule name="SingBox" dir=in action=allow program="$INSTDIR\resources\sing-box.exe" enable=yes profile=any'
    nsExec::Exec 'netsh advfirewall firewall add rule name="SingBox" dir=out action=allow program="$INSTDIR\resources\sing-box.exe" enable=yes profile=any'
!macroend

; === ФУНКЦИЯ УСТАНОВКИ VC++, WEBVIEW2, WIREGUARD ===
Function InstallDependenciesHook
    SetOutPath "$TempDependenciesDir"
    
    ; --- Visual C++ ---
    ReadRegDWORD $0 HKLM "SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\x64" "Major"
    ${If} $0 < 14
        DetailPrint "📥 Установка VC++ Redistributable..."
        ; Ищем файл в src-tauri/resources/dependencies/
        File "/oname=$TempDependenciesDir\vcredist.exe" "..\..\..\..\resources\dependencies\VC_redist.x64.exe"
        ExecWait '"$TempDependenciesDir\vcredist.exe" /install /quiet /norestart'
        Delete "$TempDependenciesDir\vcredist.exe"
    ${EndIf}
    
    ; --- WebView2 ---
    ReadRegStr $0 HKLM "SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
    ${If} $0 == ""
        DetailPrint "📥 Установка WebView2..."
        File "/oname=$TempDependenciesDir\webview2.exe" "..\..\..\..\resources\dependencies\MicrosoftEdgeWebview2Setup.exe"
        ExecWait '"$TempDependenciesDir\webview2.exe" /silent /install'
        Delete "$TempDependenciesDir\webview2.exe"
    ${EndIf}
    
    ; --- WireGuard TUN Driver ---
    ReadRegStr $0 HKLM "SOFTWARE\WireGuard" "Version"
    ${If} $0 == ""
        DetailPrint "📥 Установка TUN драйвера..."
        File "/oname=$TempDependenciesDir\wireguard.exe" "..\..\..\..\resources\dependencies\wireguard-installer.exe"
        ExecWait '"$TempDependenciesDir\wireguard.exe" /quiet /norestart'
        Delete "$TempDependenciesDir\wireguard.exe"
    ${EndIf}
    
    RMDir /r "$TempDependenciesDir"
    SetOutPath "$INSTDIR"
FunctionEnd

; === УДАЛЕНИЕ (Очистка хвостов) ===
!macro customUnInstall
    ; Запуск скрипта удаления перед стиранием файлов
    ExecWait '"$INSTDIR\resources\scripts\uninstall_helper.bat"'
    
    DetailPrint "Остановка процессов..."
    nsExec::Exec 'taskkill /F /IM "${PRODUCT_NAME}.exe"'
    nsExec::Exec 'taskkill /F /IM "sing-box.exe"'
    Sleep 1000
    
    ; Удаление правил фаервола
    nsExec::Exec 'netsh advfirewall firewall delete rule name="${PRODUCT_NAME}"'
    nsExec::Exec 'netsh advfirewall firewall delete rule name="SingBox"'
    
    ; Ручное удаление созданных папок
    RMDir /r "$INSTDIR\resources"
    RMDir /r "$INSTDIR\configs"
    RMDir /r "$INSTDIR\logs"
    RMDir /r "$INSTDIR\config"
!macroend