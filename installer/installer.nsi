; ==============================================================================
; CelCraft — Production NSIS Current-User Installer
; SOTA Desktop Craft Standard: RequestExecutionLevel user (No Admin UAC required)
; Target install location: $LOCALAPPDATA\Programs\CelCraft
; ==============================================================================

!define PRODUCT_NAME "CelCraft"
!define PRODUCT_VERSION "1.4.0"
!define PRODUCT_PUBLISHER "CelCraft Project"
!define PRODUCT_WEB_SITE "https://github.com/storytold/celcraft"
!define PRODUCT_DIR_REGKEY "Software\Microsoft\Windows\CurrentVersion\App Paths\cel-ui.exe"
!define PRODUCT_UNINST_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${PRODUCT_NAME}"

RequestExecutionLevel user
SetCompressor /SOLID lzma

Name "${PRODUCT_NAME} ${PRODUCT_VERSION}"
OutFile "..\target\celcraft-v${PRODUCT_VERSION}-setup.exe"
InstallDir "$LOCALAPPDATA\Programs\CelCraft"
InstallDirRegKey HKCU "${PRODUCT_DIR_REGKEY}" ""
ShowInstDetails show
ShowUnInstDetails show

Section "MainSection" SEC01
  SetOutPath "$INSTDIR"
  SetOverwrite ifnewer

  ; Primary binaries
  File /nonfatal "..\target\release\cel-ui.exe"
  File /nonfatal "..\target\release\cel-mcp.exe"
  File /nonfatal "..\README.md"
  File /nonfatal "..\CHANGELOG.md"

  ; Start Menu Shortcuts
  CreateDirectory "$SMPROGRAMS\CelCraft"
  CreateShortCut "$SMPROGRAMS\CelCraft\CelCraft Workstation.lnk" "$INSTDIR\cel-ui.exe"
  CreateShortCut "$SMPROGRAMS\CelCraft\CelCraft MCP CLI.lnk" "$INSTDIR\cel-mcp.exe"
  CreateShortCut "$SMPROGRAMS\CelCraft\Uninstall CelCraft.lnk" "$INSTDIR\uninst.exe"

  ; Write Uninstaller
  WriteUninstaller "$INSTDIR\uninst.exe"

  ; Registry App Path & Uninstall Entry (HKCU - No elevation required)
  WriteRegStr HKCU "${PRODUCT_DIR_REGKEY}" "" "$INSTDIR\cel-ui.exe"
  WriteRegStr HKCU "${PRODUCT_UNINST_KEY}" "DisplayName" "$(^Name)"
  WriteRegStr HKCU "${PRODUCT_UNINST_KEY}" "UninstallString" "$INSTDIR\uninst.exe"
  WriteRegStr HKCU "${PRODUCT_UNINST_KEY}" "DisplayIcon" "$INSTDIR\cel-ui.exe"
  WriteRegStr HKCU "${PRODUCT_UNINST_KEY}" "DisplayVersion" "${PRODUCT_VERSION}"
  WriteRegStr HKCU "${PRODUCT_UNINST_KEY}" "URLInfoAbout" "${PRODUCT_WEB_SITE}"
  WriteRegStr HKCU "${PRODUCT_UNINST_KEY}" "Publisher" "${PRODUCT_PUBLISHER}"
  WriteRegDWORD HKCU "${PRODUCT_UNINST_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${PRODUCT_UNINST_KEY}" "NoRepair" 1
SectionEnd

Section Uninstall
  ; Remove shortcuts
  Delete "$SMPROGRAMS\CelCraft\CelCraft Workstation.lnk"
  Delete "$SMPROGRAMS\CelCraft\CelCraft MCP CLI.lnk"
  Delete "$SMPROGRAMS\CelCraft\Uninstall CelCraft.lnk"
  RMDir "$SMPROGRAMS\CelCraft"

  ; Remove binaries & files
  Delete "$INSTDIR\cel-ui.exe"
  Delete "$INSTDIR\cel-mcp.exe"
  Delete "$INSTDIR\README.md"
  Delete "$INSTDIR\CHANGELOG.md"
  Delete "$INSTDIR\uninst.exe"
  RMDir "$INSTDIR"

  ; Remove registry keys
  DeleteRegKey HKCU "${PRODUCT_UNINST_KEY}"
  DeleteRegKey HKCU "${PRODUCT_DIR_REGKEY}"
  SetAutoClose true
SectionEnd
