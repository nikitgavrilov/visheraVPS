!include MUI2.nsh
!include x64.nsh
!include LogicLib.nsh

!define APP_NAME "Vishera"
!define COMPANY_NAME "Nikita"

Name "${APP_NAME}"
InstallDir "$PROGRAMFILES64\${APP_NAME}"
RequestExecutionLevel admin

; === ВАЖНОЕ ИЗМЕНЕНИЕ 1: УДАЛЕН OutFile ===
; Мы удалили строку OutFile "${APP_NAME}-setup.exe"
; Теперь Tauri сам задаст имя файла и положит его туда, где сможет его ПОДПИСАТЬ.

Var TempDependenciesDir

!insertmacro MUI_PAGE_WELCOME
; Лицензию можно вернуть, если настроить путь, пока уберем чтобы не крашило
; !insertmacro MUI_PAGE_LICENSE "..\..\LICENSE" 
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "Russian"

Function .onInit
    ${IfNot} ${RunningX64}
        MessageBox MB_OK|MB_ICONSTOP "❌ Requires 64-bit Windows."
        Abort
    ${EndIf}
    
    GetVersion::WindowsVersion
    Pop $R0
    StrCpy $R1 $R0 2
    ${If} $R1 < 10
        MessageBox MB_OK|MB_ICONSTOP "❌ Windows 10 or newer required."
        Abort
    ${EndIf}
    
    UserInfo::GetAccountType
    Pop $0
    ${If} $0 != "admin"
        MessageBox MB_OK|MB_ICONSTOP "❌ Administrator rights required."
        Abort
    ${EndIf}
    
    InitPluginsDir
    GetTempFileName $TempDependenciesDir
    Delete $TempDependenciesDir
    CreateDirectory $TempDependenciesDir
FunctionEnd

Section "Main Application" SEC01
    SetOutPath "$INSTDIR"
    
    CreateDirectory "$INSTDIR\resources"
    CreateDirectory "$INSTDIR\resources\scripts"
    CreateDirectory "$INSTDIR\logs"
    CreateDirectory "$INSTDIR\config"
    CreateDirectory "$INSTDIR\configs"
    
    ; === ВАЖНОЕ ИЗМЕНЕНИЕ 2: ПУТЬ К ГЛАВНОМУ EXE ===
    ; Сборка идет в src-tauri/target/release/bundle/nsis
    ; Сам exe лежит в src-tauri/target/release
    ; Путь наверх: bundle -> release -> exe
    DetailPrint "📦 Installing Application..."
    File "..\..\vishera.exe"
    
    ; === ВАЖНОЕ ИЗМЕНЕНИЕ 3: ПУТИ К РЕСУРСАМ ===
    ; Путь наверх до src-tauri: bundle -> release -> target -> src-tauri
    ; Итого 4 уровня вверх
    
    DetailPrint "📄 Copying configs..."
    SetOutPath "$INSTDIR\configs"
    File "..\..\..\..\configs\custom_routing_ru.json"
    File "..\..\..\..\configs\process_routing.json"
    
    DetailPrint "🔧 Copying network components..."
    SetOutPath "$INSTDIR\resources"
    File "..\..\..\..\resources\sing-box.exe"
    File "..\..\..\..\resources\wintun.dll"
    
    DetailPrint "📜 Copying scripts..."
    SetOutPath "$INSTDIR\resources\scripts"
    File "..\..\..\..\resources\scripts\post_install.bat"
    File "..\..\..\..\resources\scripts\diagnostics.bat"
    File "..\..\..\..\resources\scripts\repair.bat"
    File "..\..\..\..\resources\scripts\uninstall_helper.bat"
    
    SetOutPath "$INSTDIR"

    ; Shortcuts
    CreateDirectory "$SMPROGRAMS\${APP_NAME}"
    CreateShortCut "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk" "$INSTDIR\vishera.exe"
    CreateShortCut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\vishera.exe"
    CreateShortCut "$SMPROGRAMS\${APP_NAME}\Uninstall.lnk" "$INSTDIR\uninstall.exe"
    
    ; Dependencies
    Call InstallDependencies
    
    ; Post Install
    DetailPrint "⚡ Setup..."
    ExecWait '"$INSTDIR\resources\scripts\post_install.bat"'
    
    ; Registry
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${APP_NAME}" "$INSTDIR\vishera.exe --minimized"
    
    ; Uninstaller Registry
    WriteRegStr HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "DisplayName" "${APP_NAME}"
    WriteRegStr HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "UninstallString" '"$INSTDIR\uninstall.exe"'
    WriteRegStr HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "DisplayIcon" "$INSTDIR\vishera.exe,0"
    WriteRegStr HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}" "Publisher" "${COMPANY_NAME}"
    
    WriteUninstaller "$INSTDIR\uninstall.exe"
SectionEnd

Function InstallDependencies
    SetOutPath "$TempDependenciesDir"
    
    ; === VC++ ===
    ReadRegDWORD $0 HKLM "SOFTWARE\Microsoft\VisualStudio\14.0\VC\Runtimes\x64" "Major"
    ${If} $0 < 14
        DetailPrint "📥 Installing VC++..."
        File "/oname=$TempDependenciesDir\vcredist.exe" "..\..\..\..\resources\dependencies\VC_redist.x64.exe"
        ExecWait '"$TempDependenciesDir\vcredist.exe" /install /quiet /norestart'
        Delete "$TempDependenciesDir\vcredist.exe"
    ${EndIf}
    
    ; === WebView2 ===
    ReadRegStr $0 HKLM "SOFTWARE\WOW6432Node\Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}" "pv"
    ${If} $0 == ""
        DetailPrint "📥 Installing WebView2..."
        File "/oname=$TempDependenciesDir\webview2.exe" "..\..\..\..\resources\dependencies\MicrosoftEdgeWebview2Setup.exe"
        ExecWait '"$TempDependenciesDir\webview2.exe" /silent /install'
        Delete "$TempDependenciesDir\webview2.exe"
    ${EndIf}
    
    ; === WireGuard ===
    ReadRegStr $0 HKLM "SOFTWARE\WireGuard" "Version"
    ${If} $0 == ""
        DetailPrint "📥 Installing TUN Driver..."
        File "/oname=$TempDependenciesDir\wireguard.exe" "..\..\..\..\resources\dependencies\wireguard-installer.exe"
        ExecWait '"$TempDependenciesDir\wireguard.exe" /quiet /norestart'
        Delete "$TempDependenciesDir\wireguard.exe"
    ${EndIf}
    
    ; Firewall
    DetailPrint "🔧 Firewall setup..."
    nsExec::Exec 'netsh advfirewall firewall add rule name="${APP_NAME}" dir=in action=allow program="$INSTDIR\vishera.exe" enable=yes profile=any'
    nsExec::Exec 'netsh advfirewall firewall add rule name="${APP_NAME}" dir=out action=allow program="$INSTDIR\vishera.exe" enable=yes profile=any'
    nsExec::Exec 'netsh advfirewall firewall add rule name="SingBox" dir=in action=allow program="$INSTDIR\resources\sing-box.exe" enable=yes profile=any'
    nsExec::Exec 'netsh advfirewall firewall add rule name="SingBox" dir=out action=allow program="$INSTDIR\resources\sing-box.exe" enable=yes profile=any'
    
    RMDir /r "$TempDependenciesDir"
FunctionEnd

Section "Uninstall"
    ExecWait '"$INSTDIR\resources\scripts\uninstall_helper.bat"'
    
    nsExec::Exec 'taskkill /F /IM "vishera.exe"'
    nsExec::Exec 'taskkill /F /IM "sing-box.exe"'
    Sleep 1500
    
    Delete "$INSTDIR\*.exe"
    Delete "$INSTDIR\*.dll"
    Delete "$INSTDIR\*.json"
    
    RMDir /r "$INSTDIR\resources"
    RMDir /r "$INSTDIR\configs"
    RMDir /r "$INSTDIR\logs"
    RMDir /r "$INSTDIR\config"
    RMDir "$INSTDIR"
    
    Delete "$SMPROGRAMS\${APP_NAME}\*.lnk"
    RMDir "$SMPROGRAMS\${APP_NAME}"
    Delete "$DESKTOP\${APP_NAME}.lnk"
    
    nsExec::Exec 'netsh advfirewall firewall delete rule name="${APP_NAME}"'
    nsExec::Exec 'netsh advfirewall firewall delete rule name="SingBox"'
    
    DeleteRegKey HKLM "SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}"
    DeleteRegKey HKCU "Software\${COMPANY_NAME}\${APP_NAME}"
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "${APP_NAME}"
SectionEnd