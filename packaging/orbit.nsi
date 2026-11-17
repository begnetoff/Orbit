Unicode true
!include "MUI2.nsh"
!include "x64.nsh"
; Root every build-time path at the source tree, not makensis's working directory.
; __FILEDIR__ can be relative too, so require callers to supply the absolute root.
!ifndef SOURCE_ROOT
  !error "Pass an absolute SOURCE_ROOT or invoke scripts/package-windows.ps1"
!endif
!ifndef EXE
  !define EXE "${SOURCE_ROOT}/target/release/orbit.exe"
!endif
!ifndef OUTPUT
  !define OUTPUT "${SOURCE_ROOT}/dist/Orbit-Setup-x64.exe"
!endif
Name "Orbit (alpha)"
OutFile "${OUTPUT}"
InstallDir "$LOCALAPPDATA\Programs\Orbit"
RequestExecutionLevel user
SetCompressor /SOLID lzma
!define MUI_ABORTWARNING
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "${SOURCE_ROOT}/LICENSE"
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
Section "Orbit application (required)" SecCore
  SectionIn RO
  SetOutPath "$INSTDIR"
  File "${EXE}"
  File "${SOURCE_ROOT}/LICENSE"
  File "${SOURCE_ROOT}/README.md"
  CreateDirectory "$SMPROGRAMS\Orbit"
  CreateShortCut "$SMPROGRAMS\Orbit\Orbit.lnk" "$INSTDIR\orbit.exe"
  CreateShortCut "$SMPROGRAMS\Orbit\Orbit Settings.lnk" "$INSTDIR\orbit.exe" "--settings"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Orbit" "DisplayName" "Orbit (alpha)"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Orbit" "DisplayVersion" "0.1.0-alpha.1"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Orbit" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Orbit" "InstallLocation" "$INSTDIR"
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Orbit" "NoModify" 1
  WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Orbit" "NoRepair" 1
SectionEnd
Section /o "Explorer context menu (classic)" SecExplorer
  WriteRegStr HKCU "Software\Classes\*\shell\Orbit" "" "Open with Orbit"
  WriteRegStr HKCU "Software\Classes\*\shell\Orbit" "Icon" "$INSTDIR\orbit.exe"
  WriteRegStr HKCU "Software\Classes\*\shell\Orbit" "MultiSelectModel" "Document"
  WriteRegStr HKCU "Software\Classes\*\shell\Orbit\command" "" '"$INSTDIR\orbit.exe" "%1"'
  WriteRegStr HKCU "Software\Classes\Directory\shell\Orbit" "" "Open with Orbit"
  WriteRegStr HKCU "Software\Classes\Directory\shell\Orbit\command" "" '"$INSTDIR\orbit.exe" "%1"'
  WriteRegStr HKCU "Software\Classes\Directory\Background\shell\Orbit" "" "Open Orbit here"
  WriteRegStr HKCU "Software\Classes\Directory\Background\shell\Orbit\command" "" '"$INSTDIR\orbit.exe" "%V"'
SectionEnd
Section /o "Shortcut hotkey Ctrl+Alt+O (Windows managed)" SecShortcut
  CreateShortCut "$SMPROGRAMS\Orbit\Orbit.lnk" "$INSTDIR\orbit.exe" "" "" 0 SW_SHOWNORMAL "CONTROL|ALT|O"
SectionEnd
Section "Uninstall"
  DeleteRegKey HKCU "Software\Classes\*\shell\Orbit"
  DeleteRegKey HKCU "Software\Classes\Directory\shell\Orbit"
  DeleteRegKey HKCU "Software\Classes\Directory\Background\shell\Orbit"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Orbit"
  Delete "$SMPROGRAMS\Orbit\Orbit.lnk"
  Delete "$SMPROGRAMS\Orbit\Orbit Settings.lnk"
  RMDir "$SMPROGRAMS\Orbit"
  Delete "$INSTDIR\orbit.exe"
  Delete "$INSTDIR\LICENSE"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  ; Settings under APPDATA\Orbit are deliberately preserved, including backups.
SectionEnd

Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP "Orbit requires 64-bit Windows."
    Abort
  ${EndIf}
FunctionEnd
