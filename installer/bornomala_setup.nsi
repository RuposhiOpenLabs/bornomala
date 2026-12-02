; ============================================================================
; Bornomala (বর্ণমালা) — Professional Windows Setup Script (NSIS)
; "Your mother tongue doesn't need a license key."
; Publisher: Ruposhi Open Labs (https://github.com/RuposhiOpenLabs)
; Lead Developer: Ryan Shelby (https://github.com/MdSagorMunshi/)
; Support: ryn@disr.it
; ============================================================================

Unicode true

!define PRODUCT_NAME "Bornomala (বর্ণমালা)"
!define PRODUCT_VERSION "1.1.1"
!define PRODUCT_PUBLISHER "Ruposhi Open Labs"
!define PRODUCT_DEVELOPER "Ryan Shelby"
!define PRODUCT_WEB_SITE "https://github.com/RuposhiOpenLabs/bornomala"
!define PRODUCT_DIR_REGKEY "Software\Bornomala"
!define PRODUCT_UNINST_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Bornomala"
!define PRODUCT_UNINST_ROOT_KEY "HKLM"
!define PRODUCT_AUTORUN_KEY "Software\Microsoft\Windows\CurrentVersion\Run"

; ----------------------------------------------------------------------------
; Setup Metadata, Execution Level & Compression
; ----------------------------------------------------------------------------
Name "${PRODUCT_NAME} v${PRODUCT_VERSION}"
OutFile "../target/installer/Bornomala-Setup-v${PRODUCT_VERSION}.exe"
InstallDir "$PROGRAMFILES\Bornomala"
RequestExecutionLevel admin
SetCompressor /SOLID lzma
ShowInstDetails show
ShowUnInstDetails show

; Global Variables
Var FontConflictPolicy ; 0 = Ask, 1 = Install All (Replace All), 2 = Skip All

; ----------------------------------------------------------------------------
; Modern UI 2 Configuration & Branding
; ----------------------------------------------------------------------------
!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "WinMessages.nsh"
!include "FileFunc.nsh"
!include "x64.nsh"

!define MUI_ICON "bornomala.ico"
!define MUI_UNICON "bornomala.ico"
!define MUI_HEADERIMAGE
!define MUI_HEADERIMAGE_BITMAP "header.bmp"
!define MUI_WELCOMEFINISHPAGE_BITMAP "welcome.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "welcome.bmp"
!define MUI_ABORTWARNING

; Welcome Page
!define MUI_WELCOMEPAGE_TITLE "স্বাগতম — বর্ণমালা (Bornomala) সেটআপ উইজার্ড"
!define MUI_WELCOMEPAGE_TEXT "বর্ণমালা হলো ১০০% মুক্ত, ওপেন সোর্স, অফলাইন ও আধুনিক বাংলা টাইপিং স্যুট।$\r$\n$\r$\nসুবিধাসমূহ:$\r$\n• ক্লাসিক ইউনিকোড ও ফোনেটিক রোমানাইজড টাইপিং (Avro ও Bijoy স্টাইল)$\r$\n• সুতোন্নী (SutonnyMJ) এএনএসআই লেআউট ও হাই-স্পিড রূপান্তরকারী$\r$\n• সরকারি প্রমিত ও নান্দনিক ১০টি প্রিলোডেড ফন্ট (নিকশ, সুতোন্নীএমজে, আদর্শলিপি, সুমিব্রাশ ইত্যাদি)$\r$\n• কোনো ক্র্যাক নেই, কোনো ভাইরাস নেই, কোনো লাইসেন্স কি-র প্রয়োজন নেই।$\r$\n$\r$\nইনস্টলেশন শুরু করতে [পরবর্তী] বাটনে ক্লিক করুন।"
!insertmacro MUI_PAGE_WELCOME

; License Page (Terms & Conditions — RTF with explicit Nirmala UI Unicode font for RichEdit20W)
!define MUI_LICENSEPAGE_CHECKBOX
!define MUI_LICENSEPAGE_TEXT_TOP "বর্ণমালা ব্যবহারের পূর্বে অনুগ্রহ করে শর্তাবলী ও অফলাইন নীতিমালা পাঠ করুন:"
!define MUI_LICENSEPAGE_CHECKBOX_TEXT "আমি শর্তাবলী ও গোপনীয়তার নীতিমালা পড়েছি এবং সম্মত আছি (I Agree)"
!insertmacro MUI_PAGE_LICENSE "terms.rtf"

; Components Selection Page
!define MUI_COMPONENTSPAGE_TEXT_TOP "যেসব উপাদান ইনস্টল করতে চান তা নির্বাচন করুন:"
!insertmacro MUI_PAGE_COMPONENTS

; Directory Selection Page
!insertmacro MUI_DIRECTORYPAGE_INTERFACE
Function DirectoryPre
  ${If} ${RunningX64}
    SetRegView 64
  ${EndIf}
  ${If} $INSTDIR == ""
    ReadRegStr $0 HKLM "${PRODUCT_DIR_REGKEY}" "InstallDir"
    ${If} $0 == ""
      SetRegView 32
      ReadRegStr $0 HKLM "${PRODUCT_DIR_REGKEY}" "InstallDir"
      ${If} ${RunningX64}
        SetRegView 64
      ${EndIf}
    ${EndIf}
    ${If} $0 != ""
      StrCpy $INSTDIR $0
    ${Else}
      ${If} ${RunningX64}
        StrCpy $INSTDIR "$PROGRAMFILES64\Bornomala"
      ${Else}
        StrCpy $INSTDIR "$PROGRAMFILES\Bornomala"
      ${EndIf}
    ${EndIf}
  ${EndIf}
FunctionEnd

Function DirectoryShow
  ; Ensure the destination edit box text is drawn immediately without needing user focus/click
  FindWindow $0 "#32770" "" $HWNDPARENT
  GetDlgItem $1 $0 1019
  ${If} $1 != 0
    CreateFont $2 "Segoe UI" 9 400
    SendMessage $1 ${WM_SETFONT} $2 1
    SendMessage $1 ${WM_SETTEXT} 0 "STR:$INSTDIR"
    SendMessage $1 0x00B1 0 0 ; EM_SETSEL (0, 0)
    System::Call "user32::InvalidateRect(p $1, p 0, i 1)"
    System::Call "user32::UpdateWindow(p $1)"
    System::Call "user32::RedrawWindow(p $1, p 0, p 0, i 0x0105)" ; RDW_INVALIDATE | RDW_UPDATENOW | RDW_ERASE
  ${EndIf}
FunctionEnd

!define MUI_PAGE_CUSTOMFUNCTION_PRE DirectoryPre
!define MUI_PAGE_CUSTOMFUNCTION_SHOW DirectoryShow
!insertmacro MUI_PAGE_DIRECTORY

; Installation Progress Page
!insertmacro MUI_PAGE_INSTFILES

; Finish Page
!define MUI_FINISHPAGE_TITLE "অভিনন্দন! বর্ণমালা v${PRODUCT_VERSION} ইনস্টলেশন সম্পন্ন হয়েছে"
!define MUI_FINISHPAGE_TEXT "বর্ণমালা আপনার কম্পিউটারে সফলভাবে ইনস্টল ও কনফিগার হয়েছে।$\r$\n$\r$\nশর্টকাটসমূহ:$\r$\n• F12 / Ctrl + Space: ফোনেটিক বাংলা চালু/বন্ধ$\r$\n• Ctrl + Alt + V / Ctrl + Alt + B / Ctrl + Alt + E: ইউনিকোড / এএনএসআই / ইংরেজি$\r$\n• Ctrl + Alt + R: নির্বাচিত লেখা রূপান্তর (Unicode ↔ Bijoy)$\r$\n• Ctrl + Alt + W: সংখ্যা কথায় রূপান্তর (Number to Words)$\r$\n• Ctrl + ;: স্নিপেট পিকার ও বাংলা তারিখ"
!define MUI_FINISHPAGE_RUN "$INSTDIR\bornomala.exe"
!define MUI_FINISHPAGE_RUN_TEXT "এখনই বর্ণমালা চালু করুন (Launch Bornomala)"
!define MUI_FINISHPAGE_LINK "বর্ণমালা গিটহাব সংগ্রহশালা (GitHub Repository)"
!define MUI_FINISHPAGE_LINK_LOCATION "https://github.com/RuposhiOpenLabs/bornomala"
!insertmacro MUI_PAGE_FINISH

; Uninstaller Pages
!insertmacro MUI_UNCONFIRMPAGE_INTERFACE
Function un.ConfirmPre
  ${If} $INSTDIR == ""
    ReadRegStr $0 HKLM "${PRODUCT_DIR_REGKEY}" "InstallDir"
    ${If} $0 != ""
      StrCpy $INSTDIR $0
    ${Else}
      ${GetParent} "$EXEPATH" $INSTDIR
      ${If} $INSTDIR == ""
        ${If} ${RunningX64}
          StrCpy $INSTDIR "$PROGRAMFILES64\Bornomala"
        ${Else}
          StrCpy $INSTDIR "$PROGRAMFILES\Bornomala"
        ${EndIf}
      ${EndIf}
    ${EndIf}
  ${EndIf}
FunctionEnd

Function un.ConfirmShow
  ; Ensure uninstaller path edit box is drawn immediately with proper font and visibility
  FindWindow $0 "#32770" "" $HWNDPARENT
  GetDlgItem $1 $0 1000
  ${If} $1 != 0
    CreateFont $2 "Segoe UI" 9 400
    SendMessage $1 ${WM_SETFONT} $2 1
    SendMessage $1 ${WM_SETTEXT} 0 "STR:$INSTDIR"
    SendMessage $1 0x00B1 0 0
    System::Call "user32::InvalidateRect(p $1, p 0, i 1)"
    System::Call "user32::UpdateWindow(p $1)"
    System::Call "user32::RedrawWindow(p $1, p 0, p 0, i 0x0105)"
  ${EndIf}
  GetDlgItem $3 $0 1019
  ${If} $3 != 0
    CreateFont $2 "Segoe UI" 9 400
    SendMessage $3 ${WM_SETFONT} $2 1
    SendMessage $3 ${WM_SETTEXT} 0 "STR:$INSTDIR"
    SendMessage $3 0x00B1 0 0
    System::Call "user32::InvalidateRect(p $3, p 0, i 1)"
    System::Call "user32::UpdateWindow(p $3)"
    System::Call "user32::RedrawWindow(p $3, p 0, p 0, i 0x0105)"
  ${EndIf}
FunctionEnd

!define MUI_PAGE_CUSTOMFUNCTION_PRE un.ConfirmPre
!define MUI_PAGE_CUSTOMFUNCTION_SHOW un.ConfirmShow
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

!insertmacro MUI_LANGUAGE "English"

; Interface font configuration: Segoe UI (standard Windows font; links to Nirmala UI for Bengali glyphs)
LangString ^Font ${LANG_ENGLISH} "Segoe UI"
LangString ^FontSize ${LANG_ENGLISH} "9"

; ----------------------------------------------------------------------------
; Helper Function: Safely Close Running Bornomala Instances Without taskkill.exe
; (Direct Win32 API calls prevent external taskkill.exe and framedynos.dll errors)
; ----------------------------------------------------------------------------
; Helper Function: Gracefully close (or force terminate) up to 5 windows of a given class
Function CloseWindowClassSafely
  Exch $R0 ; Class name
  Push $R1 ; HWND
  Push $R2 ; PID
  Push $R3 ; Loop counter
  Push $R4 ; Process handle
  Push $R5 ; Own PID

  System::Call 'kernel32::GetCurrentProcessId() i.s'
  Pop $R5
  StrCpy $R3 0

_cwc_loop:
  IntOp $R3 $R3 + 1
  IntCmp $R3 6 _cwc_done _cwc_find _cwc_done

_cwc_find:
  FindWindow $R1 "$R0" ""
  StrCmp $R1 0 _cwc_done
  System::Call 'user32::GetWindowThreadProcessId(p $R1, *i .s)'
  Pop $R2
  StrCmp $R2 $R5 _cwc_done

  ; Open process handle before WM_CLOSE so we can wait for clean exit
  StrCpy $R4 0
  StrCmp $R2 0 +3
    System::Call 'kernel32::OpenProcess(i 0x00100001, i 0, i $R2) p.s'
    Pop $R4

  SendMessage $R1 16 0 0 ; WM_CLOSE
  StrCmp $R4 0 _cwc_wait_sleep
    System::Call 'kernel32::WaitForSingleObject(p $R4, i 1200) i.s'
    Pop $0
    IntCmp $0 0 _cwc_closed
      ; Timed out after WM_CLOSE -> force terminate and wait for lock release
      System::Call 'kernel32::TerminateProcess(p $R4, i 0)'
      System::Call 'kernel32::WaitForSingleObject(p $R4, i 1000)'
  _cwc_closed:
    System::Call 'kernel32::CloseHandle(p $R4)'
    Goto _cwc_loop

_cwc_wait_sleep:
  Sleep 250
  Goto _cwc_loop

_cwc_done:
  Pop $R5
  Pop $R4
  Pop $R3
  Pop $R2
  Pop $R1
  Pop $R0
FunctionEnd

Function CloseRunningInstances
  Push $0

  ; 1. Main Core Event Window (actual Bornomala main window class)
  Push "BornomalaCoreMsgClass"
  Call CloseWindowClassSafely

  ; 2. Floating Toolbar & legacy class
  Push "BornomalaToolbarClass"
  Call CloseWindowClassSafely
  Push "BornomalaAppClass"
  Call CloseWindowClassSafely

  ; 3. Auxiliary GUI Windows (Converter, Settings, About, Viewer, Snippet, Changelog)
  ; Intentionally excludes BornomalaUpdateWizardClass so elevated self-updater stays alive
  ; to finish waiting on /S and relaunch the newly updated binary.
  Push "BornomalaConverterClass"
  Call CloseWindowClassSafely
  Push "BornomalaSettingsClass"
  Call CloseWindowClassSafely
  Push "BornomalaAboutClass"
  Call CloseWindowClassSafely
  Push "BornomalaLayoutViewerClass"
  Call CloseWindowClassSafely
  Push "BornomalaSnippetClass"
  Call CloseWindowClassSafely
  Push "BornomalaChangelogClass"
  Call CloseWindowClassSafely

  Pop $0
FunctionEnd

; ----------------------------------------------------------------------------
; Uninstaller Callback: Verify That Bornomala Is NOT Running
; If running, show an error message and require the user to completely close it.
; ----------------------------------------------------------------------------
Function un.EnsureNotRunning
  Push $0

  un_check_loop:
    ; 1. Check Single-Instance Named Mutex
    System::Call 'kernel32::OpenMutex(i 0x00100000, i 0, t "Bornomala_SingleInstance_Mutex") p .r0'
    IntCmp $0 0 un_check_windows
      ; Mutex exists - application is active!
      System::Call 'kernel32::CloseHandle(p r0)'
      Goto un_is_running

  un_check_windows:
    ; 2. Check Application Window Classes
    FindWindow $0 "BornomalaCoreMsgClass" ""
    IntCmp $0 0 +2
      Goto un_is_running

    FindWindow $0 "BornomalaAppClass" ""
    IntCmp $0 0 +2
      Goto un_is_running

    FindWindow $0 "BornomalaToolbarClass" ""
    IntCmp $0 0 +2
      Goto un_is_running

    FindWindow $0 "BornomalaConverterClass" ""
    IntCmp $0 0 +2
      Goto un_is_running

    FindWindow $0 "BornomalaSettingsClass" ""
    IntCmp $0 0 +2
      Goto un_is_running

    FindWindow $0 "BornomalaAboutClass" ""
    IntCmp $0 0 un_not_running
      Goto un_is_running

  un_is_running:
    MessageBox MB_RETRYCANCEL|MB_ICONSTOP \
      "বর্ণমালা (Bornomala) বর্তমানে চালু রয়েছে!$\r$\n$\r$\nঅ্যাপ্লিকেশনটি পুরোপুরি বন্ধ না করলে ফাইল আনইনস্টল করা সম্ভব নয়।$\r$\nঅনুগ্রহ করে টাস্কবার/টুলবার থেকে বর্ণমালা বন্ধ (Exit) করুন এবং 'Retry' চাপুন।$\r$\n$\r$\nBornomala is currently running!$\r$\nPlease completely close/exit Bornomala from taskbar/tray and click Retry.$\r$\nClick Cancel to abort uninstallation." \
      IDRETRY un_check_loop IDCANCEL un_do_abort

  un_do_abort:
    Pop $0
    Abort

  un_not_running:
    Pop $0
FunctionEnd

; ----------------------------------------------------------------------------
; Initialization Callback: Enable 64-bit Registry & File System Redirection
; ----------------------------------------------------------------------------
Function .onInit
  ${If} ${RunningX64}
    SetRegView 64
  ${EndIf}
  ; Close any running instances gracefully without taskkill.exe
  Call CloseRunningInstances

  ; Initialize Font Conflict Policy: 0 = Ask, 1 = Install All (Replace All), 2 = Skip All
  StrCpy $FontConflictPolicy 0

  ; Respect explicit /D= command-line override; otherwise resolve previous install directory
  ${If} $INSTDIR == ""
  ${OrIf} $INSTDIR == "$PROGRAMFILES\Bornomala"
    ReadRegStr $0 HKLM "${PRODUCT_DIR_REGKEY}" "InstallDir"
    ${If} $0 == ""
    ${AndIf} ${RunningX64}
      SetRegView 32
      ReadRegStr $0 HKLM "${PRODUCT_DIR_REGKEY}" "InstallDir"
      SetRegView 64
    ${EndIf}
    ; Self-heal if an older silent update accidentally wrote into x86 Program Files on 64-bit Windows
    ; while the original installation exists under 64-bit Program Files.
    ${If} ${RunningX64}
    ${AndIf} $0 == "$PROGRAMFILES\Bornomala"
    ${AndIf} ${FileExists} "$PROGRAMFILES64\Bornomala\bornomala.exe"
      StrCpy $0 "$PROGRAMFILES64\Bornomala"
    ${EndIf}
    ${If} $0 != ""
      StrCpy $INSTDIR $0
    ${Else}
      ${If} ${RunningX64}
        StrCpy $INSTDIR "$PROGRAMFILES64\Bornomala"
      ${Else}
        StrCpy $INSTDIR "$PROGRAMFILES\Bornomala"
      ${EndIf}
    ${EndIf}
  ${EndIf}
FunctionEnd

Function un.onInit
  SetRegView 64
  ; Enforce that Bornomala must be closed before uninstallation begins
  Call un.EnsureNotRunning

  ; Ensure $INSTDIR is set correctly in uninstaller
  ReadRegStr $0 HKLM "${PRODUCT_DIR_REGKEY}" "InstallDir"
  ${If} $0 != ""
    StrCpy $INSTDIR $0
  ${Else}
    ${GetParent} "$EXEPATH" $INSTDIR
    ${If} $INSTDIR == ""
      ${If} ${RunningX64}
        StrCpy $INSTDIR "$PROGRAMFILES64\Bornomala"
      ${Else}
        StrCpy $INSTDIR "$PROGRAMFILES\Bornomala"
      ${EndIf}
    ${EndIf}
  ${EndIf}
FunctionEnd

; ----------------------------------------------------------------------------
; Font Conflict Resolution Function
; ----------------------------------------------------------------------------
; Installs preloaded Bangla fonts directly into system C:\Windows\Fonts
; Supports:
; - "Install all (it will replace all)"
; - "Skip all installed font"
; - Individual per-font prompts
Function InstallFontWithConflictCheck
  Exch $R0 ; FontRegName
  Exch
  Exch $R1 ; FontFileName
  Push $R2
  Push $R3

  ; System font directory (C:\Windows\Fonts)
  StrCpy $R2 "$FONTS"
  StrCpy $R3 "$R2\$R1"

  IfFileExists "$R3" font_conflict_found do_copy_font

font_conflict_found:
  ; In silent /S mode (auto-updates), keep existing system fonts without stalling on prompts
  IfSilent keep_existing_font
  ; Check existing global policy: 1 = Install All, 2 = Skip All
  IntCmp $FontConflictPolicy 1 do_copy_font
  IntCmp $FontConflictPolicy 2 keep_existing_font

  ; Policy is 0 (Unset). Offer Install All, Skip All, or Skip This Font:
  MessageBox MB_YESNOCANCEL|MB_ICONQUESTION|MB_DEFBUTTON2 \
    "Preloaded Font Conflict / ফন্ট সংঘাত:$\r$\n$\r$\nফন্ট ফাইল '$R1' ইতিমধ্যে উইন্ডোজ সিস্টেম ফন্ট ফোল্ডারে ইনস্টল করা আছে।$\r$\nFont file '$R1' is already installed in Windows Fonts.$\r$\n$\r$\nঅনুগ্রহ করে আপনার পছন্দ নির্বাচন করুন (Select an option):$\r$\n• [Yes / হ্যাঁ]: Install All (সকল ফন্ট প্রতিস্থাপন / Replace All)$\r$\n• [No / না]: Skip All (বিদ্যমান সকল ফন্ট স্কিপ / Skip All Installed Fonts)$\r$\n• [Cancel / বাতিল]: শুধুমাত্র এই ফন্ট স্কিপ করুন (Skip '$R1' Only)" \
    IDYES set_policy_install_all IDNO set_policy_skip_all
  ; User selected Cancel: skip this font only without setting global policy
  DetailPrint "শুধুমাত্র এই ফন্টটি স্কিপ করা হয়েছে: $R1"
  Goto keep_existing_font

set_policy_install_all:
  StrCpy $FontConflictPolicy 1
  DetailPrint "ফন্ট নীতি সেট করা হয়েছে: Install All (বিদ্যমান সকল ফন্ট প্রতিস্থাপন করা হবে)"
  Goto do_copy_font

set_policy_skip_all:
  StrCpy $FontConflictPolicy 2
  DetailPrint "ফন্ট নীতি সেট করা হয়েছে: Skip All (বিদ্যমান সকল ফন্ট বজায় রাখা হবে)"
  Goto keep_existing_font


do_copy_font:
  DetailPrint "ইনস্টল হচ্ছে প্রিলোডেড ফন্ট: $R1"
  CopyFiles /SILENT "$INSTDIR\fonts\$R1" "$R3"
  WriteRegStr HKLM "Software\Microsoft\Windows NT\CurrentVersion\Fonts" "$R0" "$R1"
  ; Register font resource in active Windows session
  System::Call "gdi32::AddFontResource(t '$R3') i .r0"
  Goto font_finished

keep_existing_font:
  DetailPrint "পূর্বের বিদ্যমান ফন্টটি অপরিবর্তিত রাখা হয়েছে: $R1"

font_finished:
  Pop $R3
  Pop $R2
  Pop $R1
  Pop $R0
FunctionEnd

; ----------------------------------------------------------------------------
; Installation Sections
; ----------------------------------------------------------------------------

; Safely install or replace a binary even if currently locked by a running
; process (e.g., older v1.0.1 updater wizard or Explorer/TSF hosts).
; NTFS permits renaming in-use .exe/.dll files within the same directory.
!macro InstallBinarySafe SRC_PATH FILE_NAME
  !define _IBS_UID "${__COUNTER__}"
  Push $R0
  Push $R1
  Delete "$INSTDIR\${FILE_NAME}.old"
  Delete "$INSTDIR\${FILE_NAME}.new"
  ClearErrors
  IfFileExists "$INSTDIR\${FILE_NAME}" 0 _ibs_extract_${_IBS_UID}
    Delete "$INSTDIR\${FILE_NAME}"
    IfFileExists "$INSTDIR\${FILE_NAME}" 0 _ibs_extract_${_IBS_UID}
      System::Call 'kernel32::GetCurrentProcessId() i.s'
      Pop $R0
      StrCpy $R1 "$INSTDIR\${FILE_NAME}.old.$R0"
      Delete "$R1"
      ClearErrors
      Rename "$INSTDIR\${FILE_NAME}" "$R1"
      ; Schedule deferred deletion on next reboot without triggering reboot prompts
      System::Call 'kernel32::MoveFileExW(w "$R1", p 0, i 4)'
  _ibs_extract_${_IBS_UID}:
  ClearErrors
  File "/oname=$INSTDIR\${FILE_NAME}" "${SRC_PATH}"
  IfErrors 0 _ibs_done_${_IBS_UID}
    ; Fallback if an external lock blocked Rename: stage .new and swap on reboot
    File "/oname=$INSTDIR\${FILE_NAME}.new" "${SRC_PATH}"
    System::Call 'kernel32::MoveFileExW(w "$INSTDIR\${FILE_NAME}.new", w "$INSTDIR\${FILE_NAME}", i 5)'
    SetRebootFlag true
  _ibs_done_${_IBS_UID}:
  Pop $R1
  Pop $R0
  !undef _IBS_UID
!macroend

Section "Bornomala Core Engine & TSF (প্রয়োজনীয়)" SecCore
  SectionIn RO
  SetShellVarContext all
  ${If} ${RunningX64}
    SetRegView 64
  ${EndIf}
  SetOutPath "$INSTDIR"

  ; Check previous installed version (checking both native 64-bit and WOW6432Node views)
  ReadRegStr $1 HKLM "${PRODUCT_DIR_REGKEY}" "Version"
  ${If} $1 == ""
    SetRegView 32
    ReadRegStr $1 HKLM "${PRODUCT_DIR_REGKEY}" "Version"
    ${If} ${RunningX64}
      SetRegView 64
    ${EndIf}
  ${EndIf}

  ; Ensure any previous running instances are terminated so files are not locked
  DetailPrint "পূর্বের চালু থাকা ইনস্ট্যান্স বন্ধ করা হচ্ছে..."
  Call CloseRunningInstances
  Sleep 250

  ; Clean up any previously deferred unlocked artifacts
  Delete "$INSTDIR\*.old"
  Delete "$INSTDIR\*.old.*"
  Delete "$INSTDIR\*.new"

  ; Write Native Windows GUI Application & Libraries (safe against in-use locks)
  !insertmacro InstallBinarySafe "../target/x86_64-pc-windows-gnu/release/bornomala.exe" "bornomala.exe"
  !insertmacro InstallBinarySafe "../target/x86_64-pc-windows-gnu/release/bornomala_tsf.dll" "bornomala_tsf.dll"
  !insertmacro InstallBinarySafe "../target/i686-pc-windows-gnu/release/bornomala_tsf.dll" "bornomala_tsf_x86.dll"
  !insertmacro InstallBinarySafe "../target/x86_64-pc-windows-gnu/release/bornomala-cli.exe" "bornomala-cli.exe"
  File "/oname=TERMS.txt" "terms.txt"
  File "bornomala.ico"

  ; Stage layout definitions
  CreateDirectory "$INSTDIR\data\layouts"
  SetOutPath "$INSTDIR\data\layouts"
  File "../data/layouts/classic_unicode.json"
  File "../data/layouts/classic_ansi.json"
  File "../data/layouts/unijoy.json"
  File "../data/layouts/national_jatiya.json"
  File "../data/layouts/probhat.json"
  File "../data/layouts/phonetic_rules.json"

  ; Out branding assets
  CreateDirectory "$INSTDIR\assets\branding"
  SetOutPath "$INSTDIR\assets\branding"
  File "/oname=startup_screen_bn.bmp" "../assets/branding/startup_screen_bn.bmp"
  File "/oname=startup_screen_bn.png" "../assets/branding/startup_screen_bn.png"
  File "/oname=startup_screen_en.png" "../assets/branding/startup_screen_en.png"
  File "/oname=logo.png" "../assets/branding/logo.png"
  File "/oname=bornomala_logo_mark.png" "../assets/branding/bornomala_logo_mark.png"
  File "/oname=bornomala_icon_512.png" "../assets/branding/bornomala_icon_512.png"
  SetOutPath "$INSTDIR"

  ; Register TSF InprocServer32 COM server system-wide (64-bit regsvr32 + direct WOW6432Node COM registration)
  DetailPrint "রেজিস্ট্রি করা হচ্ছে TSF COM টেক্সট সার্ভিস..."
  ${If} ${RunningX64}
    ${If} ${FileExists} "$WINDIR\Sysnative\regsvr32.exe"
      ExecWait '"$WINDIR\Sysnative\regsvr32.exe" /s "$INSTDIR\bornomala_tsf.dll"'
    ${Else}
      ${DisableX64FSRedirection}
      ExecWait '"$SYSDIR\regsvr32.exe" /s "$INSTDIR\bornomala_tsf.dll"'
      ${EnableX64FSRedirection}
    ${EndIf}
    ; Register 32-bit WOW64 COM server directly in registry without invoking SysWOW64\regsvr32.exe
    SetRegView 32
    WriteRegStr HKLM "Software\Classes\CLSID\{7B8961D0-2A41-4E6A-91D0-006A4E202611}" "" "Bornomala Bangla Text Service"
    WriteRegStr HKLM "Software\Classes\CLSID\{7B8961D0-2A41-4E6A-91D0-006A4E202611}\InprocServer32" "" "$INSTDIR\bornomala_tsf_x86.dll"
    WriteRegStr HKLM "Software\Classes\CLSID\{7B8961D0-2A41-4E6A-91D0-006A4E202611}\InprocServer32" "ThreadingModel" "Apartment"
    SetRegView 64
  ${Else}
    RegDLL "$INSTDIR\bornomala_tsf_x86.dll"
  ${EndIf}

  ; Mark one-time Changelog screen if upgrading from a previous version
  ${If} $1 != ""
    ${If} $1 != "${PRODUCT_VERSION}"
      WriteRegStr HKLM "${PRODUCT_DIR_REGKEY}" "PendingChangelog" "${PRODUCT_VERSION}"
    ${EndIf}
  ${EndIf}

  ; Write Application Registry Keys in HKLM
  WriteRegStr HKLM "${PRODUCT_DIR_REGKEY}" "InstallDir" "$INSTDIR"
  WriteRegStr HKLM "${PRODUCT_DIR_REGKEY}" "Version" "${PRODUCT_VERSION}"
  WriteRegStr HKLM "${PRODUCT_DIR_REGKEY}" "Publisher" "${PRODUCT_PUBLISHER}"

  ; Add/Remove Programs Registry Entries in HKLM
  WriteRegStr HKLM "${PRODUCT_UNINST_KEY}" "DisplayName" "${PRODUCT_NAME}"
  WriteRegStr HKLM "${PRODUCT_UNINST_KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKLM "${PRODUCT_UNINST_KEY}" "DisplayIcon" "$INSTDIR\bornomala.ico"
  WriteRegStr HKLM "${PRODUCT_UNINST_KEY}" "DisplayVersion" "${PRODUCT_VERSION}"
  WriteRegStr HKLM "${PRODUCT_UNINST_KEY}" "Publisher" "${PRODUCT_PUBLISHER}"
  WriteRegStr HKLM "${PRODUCT_UNINST_KEY}" "URLInfoAbout" "${PRODUCT_WEB_SITE}"
  WriteRegStr HKLM "${PRODUCT_UNINST_KEY}" "HelpLink" "mailto:ryn@disr.it"

  ; Write Uninstaller
  WriteUninstaller "$INSTDIR\Uninstall.exe"
SectionEnd

Section "Preloaded Bangla Fonts (প্রিলোডেড বাংলা ফন্ট)" SecFonts
  DetailPrint "প্রিলোডেড বাংলা ফন্ট ইনস্টলেশন শুরু হচ্ছে..."
  
  ; Stage font files into application fonts directory
  CreateDirectory "$INSTDIR\fonts"
  SetOutPath "$INSTDIR\fonts"
  File "../fonts/Nikosh.ttf"
  File "../fonts/NikoshBAN.ttf"
  File "../fonts/NikoshGrameen.ttf"
  File "../fonts/NikoshLight.ttf"
  File "../fonts/NikoshLightBan.ttf"
  File "../fonts/SutonnyMJ Regular.ttf"
  File "../fonts/AdorshoLipi_20-07-2007.ttf"
  File "../fonts/Bangla.ttf"
  File "../fonts/SumiBrush-Regular.ttf"
  File "../fonts/SumiBrush-Bold.ttf"

  ; Install each font with conflict detection & interactive user prompt
  Push "Nikosh.ttf"
  Push "Nikosh (TrueType)"
  Call InstallFontWithConflictCheck

  Push "NikoshBAN.ttf"
  Push "NikoshBAN (TrueType)"
  Call InstallFontWithConflictCheck

  Push "NikoshGrameen.ttf"
  Push "NikoshGrameen (TrueType)"
  Call InstallFontWithConflictCheck

  Push "NikoshLight.ttf"
  Push "NikoshLight (TrueType)"
  Call InstallFontWithConflictCheck

  Push "NikoshLightBan.ttf"
  Push "NikoshLightBan (TrueType)"
  Call InstallFontWithConflictCheck

  Push "SutonnyMJ Regular.ttf"
  Push "SutonnyMJ (TrueType)"
  Call InstallFontWithConflictCheck

  Push "AdorshoLipi_20-07-2007.ttf"
  Push "AdorshoLipi (TrueType)"
  Call InstallFontWithConflictCheck

  Push "Bangla.ttf"
  Push "Bangla (TrueType)"
  Call InstallFontWithConflictCheck

  Push "SumiBrush-Regular.ttf"
  Push "Sumi Brush Regular (TrueType)"
  Call InstallFontWithConflictCheck

  Push "SumiBrush-Bold.ttf"
  Push "Sumi Brush Bold (TrueType)"
  Call InstallFontWithConflictCheck

  ; Broadcast WM_FONTCHANGE so Word, Photoshop, Excel immediately pick up the fonts
  DetailPrint "উইন্ডোজ অ্যাপ্লিকেশনে ফন্ট আপডেট বার্তা সম্প্রচার করা হচ্ছে (WM_FONTCHANGE)..."
  SendMessage ${HWND_BROADCAST} ${WM_FONTCHANGE} 0 0
SectionEnd

Section "Windows Auto-Startup (স্বয়ংক্রিয় স্টার্টআপ)" SecAutostart
  DetailPrint "উইন্ডোজ স্টার্টআপে বর্ণমালা যুক্ত করা হচ্ছে..."
  WriteRegStr HKLM "${PRODUCT_AUTORUN_KEY}" "Bornomala" '"$INSTDIR\bornomala.exe" --startup'
SectionEnd

Section "Start Menu & Desktop Shortcuts (শর্টকাটসমূহ)" SecShortcuts
  SetShellVarContext all
  DetailPrint "ডেস্কটপ ও স্টার্ট মেনু শর্টকাট তৈরি হচ্ছে..."
  CreateDirectory "$SMPROGRAMS\Bornomala"
  CreateShortcut "$SMPROGRAMS\Bornomala\Bornomala (বর্ণমালা).lnk" "$INSTDIR\bornomala.exe" "" "$INSTDIR\bornomala.ico" 0
  CreateShortcut "$SMPROGRAMS\Bornomala\Bornomala Converter.lnk" "$INSTDIR\bornomala.exe" "--converter" "$INSTDIR\bornomala.ico" 0
  CreateShortcut "$SMPROGRAMS\Bornomala\Uninstall Bornomala.lnk" "$INSTDIR\Uninstall.exe" "" "$INSTDIR\Uninstall.exe" 0
  CreateShortcut "$DESKTOP\Bornomala (বর্ণমালা).lnk" "$INSTDIR\bornomala.exe" "" "$INSTDIR\bornomala.ico" 0
SectionEnd

; ----------------------------------------------------------------------------
; Component Descriptions
; ----------------------------------------------------------------------------
!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${SecCore} "মূল টাইপিং ইঞ্জিন ও TSF টেক্সট সার্ভিস ডায়নামিক লাইব্রেরি (অবশ্যই প্রয়োজন)।"
  !insertmacro MUI_DESCRIPTION_TEXT ${SecFonts} "সরকারি প্রমিত ও নান্দনিক ১০টি বাংলা ফন্ট (নিকশ, সুতোন্নীএমজে, আদর্শলিপি, সুমিব্রাশ ইত্যাদি)। ইতিমধ্যে থাকলে প্রতিস্থাপনের অপশন দেখানো হবে।"
  !insertmacro MUI_DESCRIPTION_TEXT ${SecAutostart} "কম্পিউটার চালু হওয়ার সাথে সাথে স্বয়ংক্রিয়ভাবে ব্যাকগ্রাউন্ডে বর্ণমালা চালু করবে।"
  !insertmacro MUI_DESCRIPTION_TEXT ${SecShortcuts} "স্টার্ট মেনু এবং ডেস্কটপে সহজে চালুর জন্য শর্টকাট তৈরি করবে।"
!insertmacro MUI_FUNCTION_DESCRIPTION_END

; ----------------------------------------------------------------------------
; Uninstaller Section
; ----------------------------------------------------------------------------
Section "Uninstall"
  SetShellVarContext all
  SetRegView 64

  ; Guard: Enforce Bornomala must be closed before files are removed
  Call un.EnsureNotRunning

  DetailPrint "TSF টেক্সট সার্ভিস আনরেজিস্টার করা হচ্ছে..."
  ${If} ${RunningX64}
    ${If} ${FileExists} "$WINDIR\Sysnative\regsvr32.exe"
      ExecWait '"$WINDIR\Sysnative\regsvr32.exe" /s /u "$INSTDIR\bornomala_tsf.dll"'
    ${Else}
      ${DisableX64FSRedirection}
      ExecWait '"$SYSDIR\regsvr32.exe" /s /u "$INSTDIR\bornomala_tsf.dll"'
      ${EnableX64FSRedirection}
    ${EndIf}
    DeleteRegKey HKLM "Software\Classes\CLSID\{7B8961D0-2A41-4E6A-91D0-006A4E202611}"
    SetRegView 32
    DeleteRegKey HKLM "Software\Classes\CLSID\{7B8961D0-2A41-4E6A-91D0-006A4E202611}"
    SetRegView 64
  ${Else}
    UnRegDLL "$INSTDIR\bornomala_tsf_x86.dll"
    DeleteRegKey HKLM "Software\Classes\CLSID\{7B8961D0-2A41-4E6A-91D0-006A4E202611}"
  ${EndIf}

  ; Remove Auto-Startup registry
  DeleteRegValue HKLM "${PRODUCT_AUTORUN_KEY}" "Bornomala"
  DeleteRegValue HKCU "${PRODUCT_AUTORUN_KEY}" "Bornomala"

  ; Remove Application & Uninstall Registry Keys
  DeleteRegKey HKLM "${PRODUCT_UNINST_KEY}"
  DeleteRegKey HKLM "${PRODUCT_DIR_REGKEY}"
  SetRegView 32
  DeleteRegKey HKLM "${PRODUCT_UNINST_KEY}"
  DeleteRegKey HKLM "${PRODUCT_DIR_REGKEY}"
  ${If} ${RunningX64}
    SetRegView 64
  ${EndIf}

  ; Remove Shortcuts
  Delete "$DESKTOP\Bornomala (বর্ণমালা).lnk"
  Delete "$SMPROGRAMS\Bornomala\Bornomala (বর্ণমালা).lnk"
  Delete "$SMPROGRAMS\Bornomala\Bornomala Converter.lnk"
  Delete "$SMPROGRAMS\Bornomala\Uninstall Bornomala.lnk"
  RMDir "$SMPROGRAMS\Bornomala"

  ; Remove Installed Files
  Delete "$INSTDIR\bornomala.exe"
  Delete "$INSTDIR\bornomala_tsf.dll"
  Delete "$INSTDIR\bornomala_tsf_x86.dll"
  Delete "$INSTDIR\bornomala-cli.exe"
  Delete "$INSTDIR\bornomala.ico"
  Delete "$INSTDIR\TERMS.txt"
  Delete "$INSTDIR\Uninstall.exe"

  ; Remove layouts
  Delete "$INSTDIR\data\layouts\*.json"
  RMDir "$INSTDIR\data\layouts"
  RMDir "$INSTDIR\data"

  ; Remove fonts in app folder
  Delete "$INSTDIR\fonts\*.ttf"
  RMDir "$INSTDIR\fonts"

  ; Remove assets
  Delete "$INSTDIR\assets\branding\*.bmp"
  Delete "$INSTDIR\assets\branding\*.png"
  RMDir "$INSTDIR\assets\branding"
  RMDir "$INSTDIR\assets"

  RMDir "$INSTDIR"
  
  DetailPrint "বর্ণমালা সফলভাবে আনইনস্টল হয়েছে।"
SectionEnd
