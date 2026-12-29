Unicode true
!include "MUI2.nsh"
!include "x64.nsh"
!include "LogicLib.nsh"
!ifndef APP_VERSION
 !error "APP_VERSION required"
!endif
!ifndef SOURCE_DIR
 !error "SOURCE_DIR required"
!endif
!ifndef OUTPUT_FILE
 !error "OUTPUT_FILE required"
!endif
Name "UuEyeOmega"
OutFile "${OUTPUT_FILE}"
InstallDir "$LOCALAPPDATA\Programs\UuEyeOmega"
InstallDirRegKey HKCU "Software\UuEyeOmega" "InstallDir"
RequestExecutionLevel user
AllowSkipFiles off
Icon "${SOURCE_DIR}\app.ico"
UninstallIcon "${SOURCE_DIR}\app.ico"
!define MUI_ABORTWARNING
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"
Function .onInit
 ${IfNot} ${RunningX64}
  MessageBox MB_ICONSTOP "UuEyeOmega requires 64-bit Windows."
  Abort
 ${EndIf}
FunctionEnd

Section "Install"
 SetShellVarContext current
 ClearErrors
 SetOutPath "$INSTDIR"
 IfErrors install_failed
 File "${SOURCE_DIR}\UuEyeOmega.exe"
 IfErrors install_failed
 File "${SOURCE_DIR}\LICENSE.txt"
 IfErrors install_failed
 WriteUninstaller "$INSTDIR\Uninstall.exe"
 IfErrors install_failed
 CreateDirectory "$SMPROGRAMS\UuEyeOmega"
 CreateShortcut "$SMPROGRAMS\UuEyeOmega\UuEyeOmega.lnk" "$INSTDIR\UuEyeOmega.exe"
 WriteRegStr HKCU "Software\UuEyeOmega" "InstallDir" "$INSTDIR"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\UuEyeOmega" "DisplayName" "UuEyeOmega"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\UuEyeOmega" "DisplayVersion" "${APP_VERSION}"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\UuEyeOmega" "DisplayIcon" "$INSTDIR\UuEyeOmega.exe"
 WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\UuEyeOmega" "UninstallString" '$\"$INSTDIR\Uninstall.exe$\"'
 WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\UuEyeOmega" "NoModify" 1
 WriteRegDWORD HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\UuEyeOmega" "NoRepair" 1
 Goto install_done
install_failed:
 SetErrorLevel 2
 Abort "Unable to install application files. Quit UuEyeOmega from its tray menu and retry."
install_done:
SectionEnd
Section "Uninstall"
 SetShellVarContext current
uninstall_retry:
 ClearErrors
 Delete "$INSTDIR\UuEyeOmega.exe"
 IfErrors uninstall_locked uninstall_files_removed
uninstall_locked:
 IfSilent uninstall_abort
 MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "UuEyeOmega could not be removed. Quit it from the tray menu, then choose Retry." IDRETRY uninstall_retry
uninstall_abort:
 SetErrorLevel 2
 Abort
uninstall_files_removed:
 Delete "$INSTDIR\LICENSE.txt"
 Delete "$SMPROGRAMS\UuEyeOmega\UuEyeOmega.lnk"
 RMDir "$SMPROGRAMS\UuEyeOmega"
 Delete "$INSTDIR\Uninstall.exe"
 RMDir "$INSTDIR"
 DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\UuEyeOmega"
 DeleteRegKey HKCU "Software\UuEyeOmega"
 ; User metadata/preferences live outside INSTDIR and are deliberately preserved.
SectionEnd
