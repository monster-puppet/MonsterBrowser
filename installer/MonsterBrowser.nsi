; MonsterBrowser NSIS Installer Script
; Build with: makensis installer\MonsterBrowser.nsi
; Requires NSIS 3.x: https://nsis.sourceforge.io/

!define PRODUCT_NAME        "MonsterBrowser"
!define PRODUCT_VERSION     "0.1.0"
!define PRODUCT_PUBLISHER   "Monster Puppet"
!define PRODUCT_URL         "https://monster-puppet.com"
!define PRODUCT_EXE         "MonsterBrowser.exe"
!define PRODUCT_REGKEY      "Software\Microsoft\Windows\CurrentVersion\Uninstall\MonsterBrowser"
!define PRODUCT_UNINST_EXE  "Uninstall.exe"

; Use modern UI
!include "MUI2.nsh"
!include "x64.nsh"

; General settings
Name "${PRODUCT_NAME} ${PRODUCT_VERSION}"
OutFile "..\dist\MonsterBrowserSetup.exe"
InstallDir "$PROGRAMFILES64\${PRODUCT_NAME}"
InstallDirRegKey HKLM "${PRODUCT_REGKEY}" "InstallDir"
RequestExecutionLevel admin
SetCompressor /SOLID lzma
SetCompressorDictSize 32

; Version info embedded in the installer .exe
VIProductVersion "0.1.0.0"
VIAddVersionKey "ProductName"      "${PRODUCT_NAME}"
VIAddVersionKey "ProductVersion"   "${PRODUCT_VERSION}"
VIAddVersionKey "CompanyName"      "${PRODUCT_PUBLISHER}"
VIAddVersionKey "LegalCopyright"   "Copyright 2025 ${PRODUCT_PUBLISHER}"
VIAddVersionKey "FileDescription"  "${PRODUCT_NAME} Installer"
VIAddVersionKey "FileVersion"      "${PRODUCT_VERSION}"

; MUI pages
!define MUI_ABORTWARNING
!define MUI_ICON "..\assets\icon.ico"
!define MUI_UNICON "..\assets\icon.ico"
!define MUI_WELCOMEPAGE_TITLE "Welcome to ${PRODUCT_NAME} Setup"
!define MUI_WELCOMEPAGE_TEXT "This will install ${PRODUCT_NAME} ${PRODUCT_VERSION} on your computer.$\r$\n$\r$\nClick Next to continue."
!define MUI_FINISHPAGE_RUN "$INSTDIR\${PRODUCT_EXE}"
!define MUI_FINISHPAGE_RUN_TEXT "Launch ${PRODUCT_NAME}"
!define MUI_FINISHPAGE_LINK "Visit ${PRODUCT_URL}"
!define MUI_FINISHPAGE_LINK_LOCATION "${PRODUCT_URL}"

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_LICENSE "..\NOTICES.txt"
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

; -----------------------------------------------------------------------
; Install section
; -----------------------------------------------------------------------
Section "MainSection" SEC01
    SetOutPath "$INSTDIR"
    SetOverwrite on

    ; Core files
    File "..\target\release\${PRODUCT_EXE}"
    File "..\NOTICES.txt"

    ; Start Menu shortcut
    CreateDirectory "$SMPROGRAMS\${PRODUCT_NAME}"
    CreateShortcut  "$SMPROGRAMS\${PRODUCT_NAME}\${PRODUCT_NAME}.lnk" \
                    "$INSTDIR\${PRODUCT_EXE}" "" "$INSTDIR\${PRODUCT_EXE}" 0

    ; Desktop shortcut
    CreateShortcut  "$DESKTOP\${PRODUCT_NAME}.lnk" \
                    "$INSTDIR\${PRODUCT_EXE}" "" "$INSTDIR\${PRODUCT_EXE}" 0

    ; Write uninstaller
    WriteUninstaller "$INSTDIR\${PRODUCT_UNINST_EXE}"

    ; Register in Programs & Features
    WriteRegStr   HKLM "${PRODUCT_REGKEY}" "DisplayName"          "${PRODUCT_NAME}"
    WriteRegStr   HKLM "${PRODUCT_REGKEY}" "DisplayVersion"        "${PRODUCT_VERSION}"
    WriteRegStr   HKLM "${PRODUCT_REGKEY}" "Publisher"             "${PRODUCT_PUBLISHER}"
    WriteRegStr   HKLM "${PRODUCT_REGKEY}" "URLInfoAbout"          "${PRODUCT_URL}"
    WriteRegStr   HKLM "${PRODUCT_REGKEY}" "InstallDir"            "$INSTDIR"
    WriteRegStr   HKLM "${PRODUCT_REGKEY}" "UninstallString"       "$INSTDIR\${PRODUCT_UNINST_EXE}"
    WriteRegStr   HKLM "${PRODUCT_REGKEY}" "QuietUninstallString"  "$INSTDIR\${PRODUCT_UNINST_EXE} /S"
    WriteRegDWORD HKLM "${PRODUCT_REGKEY}" "NoModify"              1
    WriteRegDWORD HKLM "${PRODUCT_REGKEY}" "NoRepair"              1

    ; Estimate install size (in KB) for Programs & Features
    ${GetSize} "$INSTDIR" "/S=0K" $0 $1 $2
    IntFmt $0 "0x%08X" $0
    WriteRegDWORD HKLM "${PRODUCT_REGKEY}" "EstimatedSize" "$0"

    ; Register as a browser capable of handling http/https
    ; (allows Windows to show it in "Choose a browser" dialogs)
    WriteRegStr HKLM "Software\Clients\StartMenuInternet\${PRODUCT_NAME}" "" "${PRODUCT_NAME}"
    WriteRegStr HKLM "Software\Clients\StartMenuInternet\${PRODUCT_NAME}\DefaultIcon" "" "$INSTDIR\${PRODUCT_EXE},0"
    WriteRegStr HKLM "Software\Clients\StartMenuInternet\${PRODUCT_NAME}\shell\open\command" "" '"$INSTDIR\${PRODUCT_EXE}"'
    WriteRegStr HKLM "Software\Clients\StartMenuInternet\${PRODUCT_NAME}\Capabilities" "ApplicationName" "${PRODUCT_NAME}"
    WriteRegStr HKLM "Software\Clients\StartMenuInternet\${PRODUCT_NAME}\Capabilities" "ApplicationDescription" "A fast, native Windows browser"
    WriteRegStr HKLM "Software\Clients\StartMenuInternet\${PRODUCT_NAME}\Capabilities\URLAssociations" "http" "MonsterBrowserURL"
    WriteRegStr HKLM "Software\Clients\StartMenuInternet\${PRODUCT_NAME}\Capabilities\URLAssociations" "https" "MonsterBrowserURL"
    WriteRegStr HKLM "Software\RegisteredApplications" "${PRODUCT_NAME}" "Software\Clients\StartMenuInternet\${PRODUCT_NAME}\Capabilities"

    ; ProgID for URL associations
    WriteRegStr HKLM "Software\Classes\MonsterBrowserURL"                    "" "MonsterBrowser URL"
    WriteRegStr HKLM "Software\Classes\MonsterBrowserURL"                    "URL Protocol" ""
    WriteRegStr HKLM "Software\Classes\MonsterBrowserURL\DefaultIcon"        "" "$INSTDIR\${PRODUCT_EXE},0"
    WriteRegStr HKLM "Software\Classes\MonsterBrowserURL\shell\open\command" "" '"$INSTDIR\${PRODUCT_EXE}" "%1"'
SectionEnd

; -----------------------------------------------------------------------
; Uninstall section
; -----------------------------------------------------------------------
Section "Uninstall"
    ; Kill any running instances
    ExecWait 'taskkill /F /IM "${PRODUCT_EXE}"' $0

    ; Remove files
    Delete "$INSTDIR\${PRODUCT_EXE}"
    Delete "$INSTDIR\NOTICES.txt"
    Delete "$INSTDIR\${PRODUCT_UNINST_EXE}"
    RMDir  "$INSTDIR"

    ; Remove shortcuts
    Delete "$SMPROGRAMS\${PRODUCT_NAME}\${PRODUCT_NAME}.lnk"
    RMDir  "$SMPROGRAMS\${PRODUCT_NAME}"
    Delete "$DESKTOP\${PRODUCT_NAME}.lnk"

    ; Remove registry entries
    DeleteRegKey HKLM "${PRODUCT_REGKEY}"
    DeleteRegKey HKLM "Software\Clients\StartMenuInternet\${PRODUCT_NAME}"
    DeleteRegValue HKLM "Software\RegisteredApplications" "${PRODUCT_NAME}"
    DeleteRegKey HKLM "Software\Classes\MonsterBrowserURL"
SectionEnd
