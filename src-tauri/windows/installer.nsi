[file name]: installer.nsi
[file content begin]
!include MUI2.nsh
!include x64.nsh
!include LogicLib.nsh

; ⚡ ИЗМЕНЕНО: Новое название приложения
!define APP_NAME "Vishera"
!define COMPANY_NAME "Nikita" 
!define VERSION "0.1.0"

Name "${APP_NAME}"
OutFile "${APP_NAME}-setup.exe"
InstallDir "$PROGRAMFILES64\${APP_NAME}"
RequestExecutionLevel admin

; ⚡ ДОБАВЛЕНО: Переменные для временных файлов
Var TempDependenciesDir

Function .onInit
    ; Проверка системных требований
    ${IfNot} ${RunningX64}
        MessageBox MB_OK|MB_ICONSTOP "Это приложение требует 64-битной версии Windows."
        Abort
    ${EndIf}
    
    GetVersion::WindowsVersion
    Pop $R0
    StrCpy $R1 $R0 2
    ${If} $R1 < 10
        MessageBox MB_OK|MB_ICONEXCLAMATION "Для работы приложения требуется Windows 10 или новее."
        Abort
    ${EndIf}
    
    UserInfo::GetAccountType
    Pop $0
    ${If} $0 != "admin"
        MessageBox MB_OK|MB_ICONSTOP "Для установки требуются права администратора."
        Abort
    ${EndIf}
    
    ; ⚡ ДОБАВЛЕНО: Создаем уникальную временную папку для зависимостей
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
    
    ; Создаем структуру папок
    CreateDirectory "$INSTDIR\resources"
    CreateDirectory "$INSTDIR\resources\scripts"
    CreateDirectory "$INSTDIR\logs"
    CreateDirectory "$INSTDIR\config"
    
    ; Копируем основные файлы приложения
    File /r "..\target\release\*.exe"
    File /r "..\target\release\*.dll"
    
    ; ⚡ ИЗМЕНЕНО: Новые имена конфигурационных файлов
    File "..\..\process_routing.json"
    File "..\..\custom_routing_ru.json" 
    File "..\..\custom_routing.json"
    
    ; Копируем sing-box (только исполняемый файл)
    File "resources\sing-box.exe"
    
    ; Копируем служебные скрипты
    SetOutPath "$INSTDIR\resources\scripts"
    File "resources\scripts\post_install.bat"
    File "resources\scripts\diagnostics.bat" 
    File "resources\scripts\repair.bat"
    File "resources\scripts\uninstall_helper.bat"
    
    ; ⚡ ДОБАВЛЕНО: Явно запрещаем копирование папки dependencies
    ; НИКАКИХ файлов из resources\dependencies не должно копироваться в установку!
    
    ; Создаем ярлыки
    CreateDirectory "$SMPROGRAMS\${APP_NAME}"
    CreateShortCut "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk" "$INSTDIR\${APP_NAME}.exe"
    CreateShortCut "$SMPROGRAMS\${APP_NAME}\Диагностика.lnk" "$INSTDIR\resources\scripts\diagnostics.bat" "" "$INSTDIR\resources\scripts\diagnostics.bat" 0 SW_SHOWNORMAL
    CreateShortCut "$SMPROGRAMS\${APP_NAME}\Восстановление.lnk" "$INSTDIR\resources\scripts\repair.bat" "" "$INSTDIR\resources\scripts\repair.bat" 0 SW_SHOWNORMAL
    CreateShortCut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\${APP_NAME}.exe"
    CreateShortCut "$SMPROGRAMS\${APP_NAME}\Удаление.lnk" "$INSTDIR\uninstall.exe"
    
    ; Установка зависимостей
    Call InstallDependencies
    
    ; Запускаем пост-установочный скрипт
    DetailPrint "Запуск пост-установочной настройки..."
    ExecWait '"$INSTDIR\resources\scripts\post_install.bat"'
    
    ; Настройка автозапуска
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${APP_NAME}" "$INSTDIR\${APP_NAME}.exe --minimized"
    
    ; Создаем запись в "Установка и удаление программ"
    WriteRegStr HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "DisplayName" "${APP_NAME}"
    WriteRegStr HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "UninstallString" '"$INSTDIR\uninstall.exe"'
    WriteRegStr HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "DisplayVersion" "${VERSION}"
    WriteRegStr HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "Publisher" "${COMPANY_NAME}"
    WriteRegStr HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "HelpLink" "https://support.vishera.com"
    WriteRegStr HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "DisplayIcon" "$INSTDIR\${APP_NAME}.exe,0"
    
    ; Добавляем опцию восстановления
    WriteRegStr HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "RepairString" '"$INSTDIR\resources\scripts\repair.bat"'
    
    ; Создаем файл деинсталляции
    WriteUninstaller "$INSTDIR\uninstall.exe"
    
    ; ⚡ ИЗМЕНЕНО: Проверяем новые имена файлов правил
    DetailPrint "Проверка конфигурационных файлов..."
    IfFileExists "$INSTDIR\custom_routing_ru.json" +3 0
    MessageBox MB_OK|MB_ICONEXCLAMATION "Внимание: custom_routing_ru.json не найден! Маршрутизация может работать некорректно."
    
    IfFileExists "$INSTDIR\process_routing.json" +3 0
    MessageBox MB_OK|MB_ICONEXCLAMATION "Внимание: process_routing.json не найден! Правила для процессов могут работать некорректно."
    
SectionEnd

Function InstallDependencies
    ; ⚡ ИЗМЕНЕНО: Используем отдельную временную папку для зависимостей
    SetOutPath "$TempDependenciesDir"
    
    ; 1. Установка Visual C++ Redistributable
    DetailPrint "Установка Visual C++ Redistributable..."
    ; ⚡ ИЗМЕНЕНО: Копируем установщик напрямую из исходного расположения во временную папку
    File "/oname=$TempDependenciesDir\vcredist.exe" "resources\dependencies\VC_redist.x64.exe"
    ExecWait '"$TempDependenciesDir\vcredist.exe" /install /quiet /norestart' $0
    ${If} $0 != 0
        MessageBox MB_OK|MB_ICONEXCLAMATION "Внимание: Visual C++ Redistributable установился с ошибками. Приложение может работать нестабильно."
    ${Else}
        DetailPrint "Visual C++ Redistributable успешно установлен"
    ${EndIf}
    
    ; ⚡ ДОБАВЛЕНО: Удаляем установщик сразу после установки
    Delete "$TempDependenciesDir\vcredist.exe"
    
    ; 2. Установка .NET Framework 4.8 (если не установлен)
    ReadRegDWORD $0 HKLM "SOFTWARE\Microsoft\NET Framework Setup\NDP\v4\Full" "Release"
    ${If} $0 < 528040
        DetailPrint "Установка .NET Framework 4.8..."
        File "/oname=$TempDependenciesDir\ndp48.exe" "resources\dependencies\ndp48-web.exe"
        ExecWait '"$TempDependenciesDir\ndp48.exe" /q /norestart' $0
        ${If} $0 != 0
            MessageBox MB_OK|MB_ICONEXCLAMATION "Внимание: .NET Framework установился с ошибками. Некоторые функции могут быть недоступны."
        ${Else}
            DetailPrint ".NET Framework успешно установлен"
        ${EndIf}
        ; ⚡ ДОБАВЛЕНО: Удаляем установщик сразу после установки
        Delete "$TempDependenciesDir\ndp48.exe"
    ${Else}
        DetailPrint ".NET Framework уже установлен"
    ${EndIf}
    
    ; 3. Установка WireGuard для TUN драйвера
    DetailPrint "Установка TUN/TAP драйвера WireGuard..."
    File "/oname=$TempDependenciesDir\wireguard.exe" "resources\dependencies\wireguard-installer.exe"
    
    ; Проверяем, установлен ли уже WireGuard
    ReadRegStr $0 HKLM "SOFTWARE\WireGuard" "Version"
    ${If} $0 == ""
        ; WireGuard не установлен, устанавливаем
        ExecWait '"$TempDependenciesDir\wireguard.exe" /quiet /norestart' $0
        ${If} $0 != 0
            MessageBox MB_OK|MB_ICONEXCLAMATION "Внимание: TUN/TAP драйвер установился с ошибками. VPN функции будут недоступны."
        ${Else}
            DetailPrint "TUN/TAP драйвер успешно установлен"
        ${EndIf}
    ${Else}
        DetailPrint "TUN/TAP драйвер уже установлен (версия: $0)"
    ${EndIf}
    ; ⚡ ДОБАВЛЕНО: Удаляем установщик WireGuard
    Delete "$TempDependenciesDir\wireguard.exe"
    
    ; 4. Установка Microsoft Edge WebView2 Runtime
    DetailPrint "Проверка Microsoft Edge WebView2 Runtime..."
    ReadRegStr $0 HKLM "SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
    ${If} $0 == ""
        DetailPrint "Установка Microsoft Edge WebView2 Runtime..."
        File "/oname=$TempDependenciesDir\webview2.exe" "resources\dependencies\MicrosoftEdgeWebView2RuntimeInstaller.exe"
        ExecWait '"$TempDependenciesDir\webview2.exe" /silent /install' $0
        ${If} $0 == 0
            DetailPrint "Microsoft Edge WebView2 Runtime успешно установлен"
        ${ElseIf} $0 == 1641
            DetailPrint "Microsoft Edge WebView2 Runtime установлен, требуется перезагрузка"
        ${ElseIf} $0 == 3010
            DetailPrint "Microsoft Edge WebView2 Runtime установлен, требуется перезагрузка"
        ${Else}
            DetailPrint "Microsoft Edge WebView2 Runtime установлен с кодом выхода: $0"
        ${EndIf}
        ; ⚡ ДОБАВЛЕНО: Удаляем установщик WebView2
        Delete "$TempDependenciesDir\webview2.exe"
    ${Else}
        DetailPrint "Microsoft Edge WebView2 Runtime уже установлен (версия: $0)"
    ${EndIf}
    
    ; 5. Настройка исключений в брандмауэре Windows
    DetailPrint "Настройка брандмауэра Windows..."
    nsExec::Exec 'netsh advfirewall firewall add rule name="${APP_NAME}" dir=in action=allow program="$INSTDIR\${APP_NAME}.exe" enable=yes'
    nsExec::Exec 'netsh advfirewall firewall add rule name="${APP_NAME}" dir=out action=allow program="$INSTDIR\${APP_NAME}.exe" enable=yes'
    nsExec::Exec 'netsh advfirewall firewall add rule name="SingBox" dir=in action=allow program="$INSTDIR\sing-box.exe" enable=yes'
    nsExec::Exec 'netsh advfirewall firewall add rule name="SingBox" dir=out action=allow program="$INSTDIR\sing-box.exe" enable=yes'
    
    ; ⚡ ИЗМЕНЕНО: Очистка временной папки зависимостей
    DetailPrint "Очистка временных файлов установки..."
    RMDir /r "$TempDependenciesDir"
FunctionEnd

; ⚡ ДОБАВЛЕНО: Функция для очистки при ошибке установки
Function .onInstFailed
    ; Очищаем временные файлы даже при ошибке
    ${If} ${FileExists} "$TempDependenciesDir\*.*"
        DetailPrint "Очистка временных файлов после неудачной установки..."
        RMDir /r "$TempDependenciesDir"
    ${EndIf}
    
    ; Показываем сообщение об ошибке
    MessageBox MB_OK|MB_ICONSTOP "Установка не удалась.$\n$\nПожалуйста, проверьте:$\n- Достаточно ли свободного места на диске$\n- Закрыты ли другие приложения$\n- Наличие подключения к интернету для загрузки зависимостей$\n$\nПопробуйте запустить установку снова."
FunctionEnd

Section "Uninstall"
    ; Запускаем скрипт помощи при удалении
    ExecWait '"$INSTDIR\resources\scripts\uninstall_helper.bat"'
    
    ; Останавливаем процессы приложения
    DetailPrint "Остановка процессов ${APP_NAME}..."
    nsExec::Exec 'taskkill /F /IM "${APP_NAME}.exe"'
    nsExec::Exec 'taskkill /F /IM "sing-box.exe"'
    Sleep 2000
    
    ; Удаляем файлы
    Delete "$INSTDIR\*.exe"
    Delete "$INSTDIR\*.dll"
    Delete "$INSTDIR\*.json"
    Delete "$INSTDIR\resources\scripts\*.bat"
    RMDir "$INSTDIR\resources\scripts"
    
    ; ⚡ ИЗМЕНЕНО: Удаляем папку dependencies если она существует
    RMDir /r "$INSTDIR\resources\dependencies"
    
    ; Удаляем остальные ресурсы
    Delete "$INSTDIR\resources\*.*"
    RMDir "$INSTDIR\resources"
    
    ; Не удаляем логи сразу - оставляем для диагностики
    MessageBox MB_YESNO|MB_ICONQUESTION "Удалить логи и настройки приложения?$\n$\nЕсли у вас были проблемы с работой приложения, рекомендуется сохранить логи для диагностики." IDNO skipLogsDelete
    RMDir /r "$INSTDIR\logs"
    RMDir /r "$INSTDIR\config"
    skipLogsDelete:
    
    RMDir "$INSTDIR"
    
    ; Удаляем ярлыки
    Delete "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk"
    Delete "$SMPROGRAMS\${APP_NAME}\Диагностика.lnk"
    Delete "$SMPROGRAMS\${APP_NAME}\Восстановление.lnk"
    Delete "$SMPROGRAMS\${APP_NAME}\Удаление.lnk"
    Delete "$DESKTOP\${APP_NAME}.lnk"
    RMDir "$SMPROGRAMS\${APP_NAME}"
    
    ; Удаляем из автозагрузки
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${APP_NAME}"
    
    ; Удаляем исключения из брандмауэра
    nsExec::Exec 'netsh advfirewall firewall delete rule name="${APP_NAME}" program="$INSTDIR\${APP_NAME}.exe"'
    nsExec::Exec 'netsh advfirewall firewall delete rule name="SingBox" program="$INSTDIR\sing-box.exe"'
    
    ; Удаляем запись из "Установка и удаление программ"
    DeleteRegKey HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}"
    DeleteRegKey HKCU "Software\${COMPANY_NAME}\${APP_NAME}"
SectionEnd

Function .onInstSuccess
    ; ⚡ ДОБАВЛЕНО: Финальная очистка временных файлов
    ${If} ${FileExists} "$TempDependenciesDir"
        RMDir /r "$TempDependenciesDir"
    ${EndIf}
    
    ; Показываем сообщение об успешной установке
    MessageBox MB_OK|MB_ICONINFORMATION "Установка завершена успешно!$\n$\nПриложение ${APP_NAME} готово к использованию.$\n$\nДля начала работы запустите приложение из меню 'Пуск' или с рабочего стола."
FunctionEnd
[file content end]