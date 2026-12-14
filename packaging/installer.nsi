Unicode true
RequestExecutionLevel user
!include "MUI2.nsh"
!include "FileFunc.nsh"
!include "x64.nsh"
Name "Klipra"
OutFile "${OUTPUT}\Klipra-Setup.exe"
InstallDir "$LOCALAPPDATA\Programs\Klipra"
SetCompressor /SOLID lzma
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "Klipra"
VIAddVersionKey "FileDescription" "Klipra Setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "Copyright (c) 2026 Klipra contributors"
!define APPKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Klipra"
!define MUI_WELCOMEPAGE_TEXT "Setup will install Klipra for your Windows account and add a Start menu shortcut.$\r$\n$\r$\nThe first launch needs an internet connection to download about 165 MB of media tools (FFmpeg, FFprobe, and libmpv)."
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_RUN "$INSTDIR\Klipra.exe"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP "Klipra requires 64-bit Windows."
    Abort
  ${EndIf}
FunctionEnd

Section "Klipra"
  SetShellVarContext current
  SetOutPath "$INSTDIR"
  File "${PAYLOAD}\Klipra.exe"
  File "${PAYLOAD}\LICENSE"
  File "${PAYLOAD}\THIRD_PARTY.md"
  File "${PAYLOAD}\Rust-Notices.txt"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  IfErrors failed
  ${GetParameters} $0
  ${GetOptions} $0 "/ISOLATED" $1
  IfErrors register done
register:
  ClearErrors
  CreateShortcut "$SMPROGRAMS\Klipra.lnk" "$INSTDIR\Klipra.exe"
  WriteRegStr HKCU "${APPKEY}" "DisplayName" "Klipra"
  WriteRegStr HKCU "${APPKEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${APPKEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${APPKEY}" "DisplayIcon" "$INSTDIR\Klipra.exe"
  WriteRegStr HKCU "${APPKEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKCU "${APPKEY}" "NoModify" 1
  WriteRegDWORD HKCU "${APPKEY}" "NoRepair" 1
  IfErrors failed done
failed:
  SetErrorLevel 1
  Abort "Installation failed."
done:
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  ClearErrors
  Delete "$INSTDIR\Klipra.exe"
  Delete "$INSTDIR\libmpv-2.dll"
  Delete "$INSTDIR\tools\ffmpeg.exe"
  Delete "$INSTDIR\tools\ffprobe.exe"
  IfErrors busy
  Delete "$INSTDIR\tools\FFmpeg-LICENSE.txt"
  Delete "$INSTDIR\libmpv-LICENSE.LGPL.txt"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\THIRD_PARTY.md"
  Delete "$INSTDIR\Rust-Notices.txt"
  RMDir "$INSTDIR\tools"
  ${GetParameters} $0
  ${GetOptions} $0 "/ISOLATED" $1
  IfErrors unregister done
unregister:
  ClearErrors
  ReadRegStr $0 HKCU "${APPKEY}" "InstallLocation"
  StrCmp $0 "$INSTDIR" 0 done
  Delete "$SMPROGRAMS\Klipra.lnk"
  DeleteRegKey HKCU "${APPKEY}"
done:
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  Goto finish
busy:
  SetErrorLevel 1
  Abort "Close Klipra and try again."
finish:
SectionEnd
