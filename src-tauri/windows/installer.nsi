!include MUI2.nsh

!define APP_NAME "visheravps"
!define COMPANY_NAME "Nikita"
!define VERSION "0.1.0"

Name "${APP_NAME}"
OutFile "${APP_NAME}-setup.exe"
InstallDir "$PROGRAMFILES64\${APP_NAME}"
RequestExecutionLevel admin

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Russian"

Section "Main Application" SEC01
    SetOutPath "$INSTDIR"
    
    ; Копируем основные файлы приложения
    File /r "..\target\release\*.exe"
    File /r "..\target\release\*.dll"
    
    ; Копируем конфигурационные файлы маршрутизации
    File "..\..\process_rules.json"
    File "..\..\rule_set_russia.json"
    File "..\..\custom_rule_set.json"
    
    ; Копируем sing-box
    File "resources\sing-box.exe"
    
    ; Создаем ярлыки
    CreateDirectory "$SMPROGRAMS\${APP_NAME}"
    CreateShortCut "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk" "$INSTDIR\${APP_NAME}.exe"
    CreateShortCut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\${APP_NAME}.exe"
    
    ; Установка зависимостей
    Call InstallDependencies
    
    ; Добавляем в автозагрузку
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${APP_NAME}" "$INSTDIR\${APP_NAME}.exe"
    
    ; Создаем запись в "Установка и удаление программ"
    WriteRegStr HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "DisplayName" "${APP_NAME}"
    WriteRegStr HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "UninstallString" '"$INSTDIR\uninstall.exe"'
    WriteRegStr HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "DisplayVersion" "${VERSION}"
    WriteRegStr HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "Publisher" "${COMPANY_NAME}"
    
SectionEnd

Function InstallDependencies
    ; Установка Visual C++ Redistributable
    InitPluginsDir
    File "/oname=$PLUGINSDIR\vcredist.exe" "resources\dependencies\VC_redist.x64.exe"
    ExecWait '"$PLUGINSDIR\vcredist.exe" /install /quiet /norestart' $0
    
    ; Установка WireGuard для TUN драйвера
    File "/oname=$PLUGINSDIR\wireguard.exe" "resources\dependencies\wireguard-installer.exe"
    ExecWait '"$PLUGINSDIR\wireguard.exe" /quiet /norestart' $0
    
    ; Проверяем успешность установки
    ${If} $0 != 0
        MessageBox MB_OK "Внимание: некоторые зависимости не установились корректно. Приложение может работать нестабильно."
    ${EndIf}
FunctionEnd

Section "Uninstall"
    ; Удаляем файлы
    Delete "$INSTDIR\*.exe"
    Delete "$INSTDIR\*.dll"
    Delete "$INSTDIR\*.json"
    RMDir /r "$INSTDIR"
    
    ; Удаляем ярлыки
    Delete "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk"
    Delete "$DESKTOP\${APP_NAME}.lnk"
    RMDir "$SMPROGRAMS\${APP_NAME}"
    
    ; Удаляем из автозагрузки
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${APP_NAME}"
    
    ; Удаляем запись из "Установка и удаление программ"
    DeleteRegKey HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}"
    
SectionEnd