Unicode true
!include MUI2.nsh
!include LogicLib.nsh
Name "Samay"
OutFile "..\Instalar Samay.exe"
InstallDir "$LOCALAPPDATA\Programs\Samay"
RequestExecutionLevel user
SetCompressor /SOLID lzma
!define UN "Software\Microsoft\Windows\CurrentVersion\Uninstall\Samay"
!define WV "Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}"
!define MUI_ICON "../app/icons/icon.ico"
!define MUI_UNICON "../app/icons/icon.ico"
!define MUI_FINISHPAGE_RUN "$INSTDIR\samay.exe"
!define MUI_FINISHPAGE_RUN_TEXT "Abrir Samay"
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "Spanish"

Section
  nsExec::Exec 'taskkill /F /IM samay.exe'
  Pop $0
  Sleep 500
  ; La primera demo se llamaba Pausa: se reemplaza y se conserva su registro.
  nsExec::Exec 'taskkill /F /IM pausa.exe'
  Pop $0
  Sleep 300
  Delete "$LOCALAPPDATA\Programs\Pausa\pausa.exe"
  Delete "$LOCALAPPDATA\Programs\Pausa\WebView2Loader.dll"
  Delete "$LOCALAPPDATA\Programs\Pausa\Desinstalar.exe"
  RMDir "$LOCALAPPDATA\Programs\Pausa"
  Delete "$SMPROGRAMS\Pausa.lnk"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Pausa"
  ReadRegStr $1 HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Pausa"
  ${If} $1 != ""
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Pausa"
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Samay" "$INSTDIR\samay.exe --segundo-plano"
  ${EndIf}
  SetOutPath $INSTDIR
  File "../target/x86_64-pc-windows-gnu/release/samay.exe"
  File "../target/x86_64-pc-windows-gnu/release/WebView2Loader.dll"
  WriteUninstaller "$INSTDIR\Desinstalar.exe"
  CreateShortcut "$SMPROGRAMS\Samay.lnk" "$INSTDIR\samay.exe"
  WriteRegStr HKCU "${UN}" "DisplayName" "Samay"
  WriteRegStr HKCU "${UN}" "DisplayVersion" "0.2.0"
  WriteRegStr HKCU "${UN}" "DisplayIcon" "$INSTDIR\samay.exe"
  WriteRegStr HKCU "${UN}" "UninstallString" '"$INSTDIR\Desinstalar.exe"'
  WriteRegDWORD HKCU "${UN}" "NoModify" 1
  WriteRegDWORD HKCU "${UN}" "NoRepair" 1
  SetRegView 64
  ReadRegStr $0 HKLM "SOFTWARE\WOW6432Node\${WV}" "pv"
  ${If} $0 == ""
    ReadRegStr $0 HKCU "Software\${WV}" "pv"
  ${EndIf}
  ${If} $0 == ""
    MessageBox MB_OK|MB_ICONINFORMATION "Samay necesita Microsoft Edge WebView2, que suele venir con Windows y no aparece en esta computadora. Buscalo en el sitio de Microsoft e instalalo antes de abrir Samay." /SD IDOK
  ${EndIf}
SectionEnd

Section Uninstall
  nsExec::Exec 'taskkill /F /IM samay.exe'
  Pop $0
  Sleep 500
  Delete "$INSTDIR\samay.exe"
  Delete "$INSTDIR\WebView2Loader.dll"
  Delete "$INSTDIR\Desinstalar.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Samay.lnk"
  DeleteRegKey HKCU "${UN}"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "Samay"
  MessageBox MB_YESNO|MB_ICONQUESTION "¿Borrar también tu registro y tus ajustes? No se pueden recuperar." /SD IDNO IDNO fin
  RMDir /r "$LOCALAPPDATA\ar.samay.app"
  fin:
SectionEnd
