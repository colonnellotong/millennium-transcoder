Unicode true
!include "MUI2.nsh"
!include "x64.nsh"
!include "WinVer.nsh"
Name "千禧转码器"
OutFile "${OUTPUT_FILE}"
InstallDir "$LOCALAPPDATA\Programs\MillenniumTranscoder"
RequestExecutionLevel user
SetCompressor /SOLID lzma
!define MUI_ICON "../../assets/app.ico"
!define MUI_UNICON "../../assets/app.ico"
!define MUI_ABORTWARNING
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "SimpChinese"
!insertmacro MUI_LANGUAGE "English"
Function .onInit
  ${IfNot} ${AtLeastWin10}
    MessageBox MB_OK "此程序需要 Windows 10 或更高版本。"
    Abort
  ${EndIf}
  ${IfNot} ${RunningX64}
    MessageBox MB_OK "此程序需要 64 位 Windows。"
    Abort
  ${EndIf}
FunctionEnd
Section "千禧转码器"
  SetOutPath "$INSTDIR"
  File /oname=MillenniumTranscoder.exe "${APP_EXE}"
  File "../../assets/TK-LICENSE.txt"
  File "../../assets/fonts/UNIFONT-LICENSE.txt"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$DESKTOP\千禧转码器.lnk" "$INSTDIR\MillenniumTranscoder.exe"
  CreateShortcut "$SMPROGRAMS\千禧转码器.lnk" "$INSTDIR\MillenniumTranscoder.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\MillenniumTranscoder" "DisplayName" "千禧转码器"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\MillenniumTranscoder" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\MillenniumTranscoder" "DisplayIcon" "$INSTDIR\MillenniumTranscoder.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\MillenniumTranscoder" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\MillenniumTranscoder" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\MillenniumTranscoder" "NoRepair" 1
SectionEnd
Section "Uninstall"
  Delete "$INSTDIR\MillenniumTranscoder.exe"
  Delete "$INSTDIR\TK-LICENSE.txt"
  Delete "$INSTDIR\UNIFONT-LICENSE.txt"
  Delete "$INSTDIR\Uninstall.exe"
  Delete "$DESKTOP\千禧转码器.lnk"
  Delete "$SMPROGRAMS\千禧转码器.lnk"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\MillenniumTranscoder"
  RMDir "$INSTDIR"
SectionEnd
