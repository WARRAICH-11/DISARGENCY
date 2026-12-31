Target amd64-unicode
Unicode true
!include "MUI2.nsh"
Name "DISARGENCY"
OutFile "${OUT}"
InstallDir "$LOCALAPPDATA\Programs\DISARGENCY"
RequestExecutionLevel user
SetCompressor zlib
VIProductVersion "0.3.0.0"
VIAddVersionKey "ProductName" "DISARGENCY"
VIAddVersionKey "FileDescription" "DISARGENCY field notebook setup"
VIAddVersionKey "FileVersion" "0.3.0"
VIAddVersionKey "LegalCopyright" "DISARGENCY contributors · Apache 2.0"
!define MUI_ABORTWARNING
!define MUI_WELCOMEPAGE_TITLE "Install DISARGENCY"
!define MUI_WELCOMEPAGE_TEXT "An offline field notebook for this Windows account.$\r$\n$\r$\nEvaluation build for fictional records. Verify every transcript with the speaker. No clinical decisions or emergency dispatch.$\r$\n$\r$\nSetup preserves existing notebooks."
!define MUI_FINISHPAGE_RUN "$INSTDIR\DISARGENCY.exe"
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "..\LICENSE"
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!define MUI_UNCONFIRMPAGE_TEXT_TOP "Remove the application and bundled speech models? Saved notebooks and user exports will remain on this computer."
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
!define UNKEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\DISARGENCY"

Section "Application"
  SetShellVarContext current
  SetRegView 64
  SetOutPath "$INSTDIR"
  File "/oname=DISARGENCY.exe" "..\target\x86_64-pc-windows-gnu\release\field.exe"
  File "..\LICENSE"
  File "..\GUIDE.md"
  File "..\assets\OFL.txt"
  File "/oname=tinyasr-LICENSE" "..\vendor\tinyasr\LICENSE"
  SetOutPath "$INSTDIR\models"
  File "..\models\tinylid.bin"
  File "..\models\silero_vad.onnx"
  File "..\models\en-es-it-pt.tzf"
  File "..\models\hi-mr-ur.tzf"
!ifndef CORE
  File "..\models\ar.tzf"
  File "..\models\fr-de.tzf"
!endif
  SetOutPath "$INSTDIR"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  CreateShortcut "$SMPROGRAMS\DISARGENCY.lnk" "$INSTDIR\DISARGENCY.exe"
  CreateShortcut "$DESKTOP\DISARGENCY.lnk" "$INSTDIR\DISARGENCY.exe"
  WriteRegStr HKCU "${UNKEY}" "DisplayName" "DISARGENCY"
  WriteRegStr HKCU "${UNKEY}" "DisplayVersion" "0.3.0"
  WriteRegStr HKCU "${UNKEY}" "DisplayIcon" "$INSTDIR\DISARGENCY.exe"
  WriteRegStr HKCU "${UNKEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegDWORD HKCU "${UNKEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNKEY}" "NoRepair" 1
SectionEnd

Section "Uninstall"
  SetShellVarContext current
  SetRegView 64
  Delete "$INSTDIR\DISARGENCY.exe"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\tinyasr-LICENSE"
  Delete "$INSTDIR\OFL.txt"
  Delete "$INSTDIR\GUIDE.md"
  Delete "$INSTDIR\models\tinylid.bin"
  Delete "$INSTDIR\models\silero_vad.onnx"
  Delete "$INSTDIR\models\en-es-it-pt.tzf"
  Delete "$INSTDIR\models\hi-mr-ur.tzf"
  Delete "$INSTDIR\models\ar.tzf"
  Delete "$INSTDIR\models\fr-de.tzf"
  RMDir "$INSTDIR\models"
  Delete "$DESKTOP\DISARGENCY.lnk"
  Delete "$SMPROGRAMS\DISARGENCY.lnk"
  DeleteRegKey HKCU "${UNKEY}"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
SectionEnd
