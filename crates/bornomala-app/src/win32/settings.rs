//! Bornomala 4-Tab Settings, Font Previewer/Repair, Layout Importer & Theme Configuration Window.

use super::api::*;
use super::theme::WinTheme;
use bornomala_engine::{
    AppConfig, AppProfileManager, CustomRule, LayoutRegistry, PRELOADED_FONTS,
};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

static mut SETTINGS_HWND: HWND = 0;
static CURRENT_TAB: AtomicUsize = AtomicUsize::new(0);
static SELECTED_FONT_IDX: AtomicUsize = AtomicUsize::new(0);
static LOADED_PRIVATE_FONTS: Mutex<Vec<String>> = Mutex::new(Vec::new());
static LAYOUT_IDS_CACHE: Mutex<Vec<String>> = Mutex::new(Vec::new());

// Tab buttons
const ID_TAB_GENERAL: usize = 4000;
const ID_TAB_SHORTCUTS: usize = 4090;
const ID_TAB_FONTS_THEME: usize = 4091;
const ID_TAB_UPDATES_TSF: usize = 4092;

// Tab 0: General & Modes
const ID_CHK_START_TRAY: usize = 4001;
const ID_CHK_AUTO_START: usize = 4002;
const ID_CHK_SHOW_SPLASH: usize = 4003;
const ID_RADIO_MODE_EN: usize = 4004;
const ID_RADIO_MODE_UNI: usize = 4005;
const ID_RADIO_MODE_ANSI: usize = 4006;
const ID_RADIO_MODE_PHO: usize = 4007;
const ID_CHK_PER_APP: usize = 4008;
const ID_EDIT_PER_APP_RULES: usize = 4009;
const ID_CHK_BANGLA_DIGITS: usize = 4010;
const ID_CHK_ATOMIC_BS: usize = 4016;
const ID_CB_LAYOUT: usize = 4017;
const ID_BTN_IMPORT_LAYOUT: usize = 4018;
const ID_CHK_MODE_OSD: usize = 4019;

// Tab 1: Phonetic, Hotkeys & Snippets
const ID_EDIT_HK_PHONETIC: usize = 4011;
const ID_EDIT_HK_UNICODE: usize = 4012;
const ID_EDIT_HK_ANSI: usize = 4013;
const ID_EDIT_HK_ENGLISH: usize = 4014;
const ID_EDIT_HK_CONVERTER: usize = 4015;
const ID_EDIT_HK_INLINE_CONV: usize = 4050;
const ID_EDIT_HK_KOTHAY: usize = 4051;
const ID_EDIT_HK_SNIPPET: usize = 4052;
const ID_EDIT_HK_BANGLISH: usize = 4054;
const ID_EDIT_HK_DIGITS: usize = 4055;
const ID_EDIT_CALC_TRIG: usize = 4056;
const ID_EDIT_HK_SPELLCHECK: usize = 4057;
const ID_CHK_AUTO_DARI: usize = 4021;
const ID_CHK_SMART_JUKTO: usize = 4022;
const ID_CHK_SUGGESTIONS: usize = 4023;
const ID_CHK_ALIASES: usize = 4025;
const ID_CHK_SMART_LEARNING: usize = 4027;
const ID_CHK_INLINE_CALC: usize = 4028;
const ID_BTN_RESET_MEMORY: usize = 4029;
const ID_EDIT_CUSTOM_RULES: usize = 4024;
const ID_EDIT_CUSTOM_SNIPPETS: usize = 4026;

// Tab 2: Theme & Fonts
const ID_RADIO_THEME_LIGHT: usize = 4060;
const ID_RADIO_THEME_DARK: usize = 4061;
const ID_RADIO_THEME_HC: usize = 4062;
const ID_LB_FONTS: usize = 4063;
const ID_BTN_REPAIR_FONTS: usize = 4064;
const ID_LBL_FONT_INFO: usize = 4065;

// Tab 3: Updates & TSF
const ID_CHK_AUTO_UPDATE: usize = 4031;
const ID_BTN_CHECK_UPDATE_NOW: usize = 4032;
const ID_BTN_OPEN_CHANGELOG: usize = 4033;
const ID_LBL_TSF_STATUS: usize = 4034;
const ID_BTN_REG_TSF: usize = 4035;

// Footer Buttons
const ID_BTN_SAVE: usize = 4041;
const ID_BTN_CANCEL: usize = 4042;
const ID_BTN_RESET_DEFAULTS: usize = 4043;

pub struct SettingsWindow;

impl SettingsWindow {
    pub fn open() {
        unsafe {
            if SETTINGS_HWND != 0 && IsWindowVisible(SETTINGS_HWND) != 0 {
                ShowWindow(SETTINGS_HWND, SW_RESTORE);
                SetForegroundWindow(SETTINGS_HWND);
                return;
            }

            let hinst = GetModuleHandleW(std::ptr::null());
            let class_name = to_wide("BornomalaSettingsClass");
            let th = WinTheme::current();

            let mut wc: WNDCLASSEXW = std::mem::zeroed();
            wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
            wc.lpfnWndProc = Some(settings_wnd_proc);
            wc.hInstance = hinst;
            wc.hIcon = WinTheme::app_icon_large();
            wc.hIconSm = WinTheme::app_icon_small();
            wc.hCursor = LoadCursorW(0, 32512 as *const u16);
            wc.hbrBackground = CreateSolidBrush(th.bg);
            wc.lpszClassName = class_name.as_ptr();
            RegisterClassExW(&wc);

            let screen_w = GetSystemMetrics(SM_CXSCREEN);
            let screen_h = GetSystemMetrics(SM_CYSCREEN);
            let width = 730;
            let height = 568;
            let x = (screen_w - width) / 2;
            let y = (screen_h - height) / 2;

            let title = to_wide("বর্ণমালা — কনফিগারেশন ও সেটিংস (Bornomala Settings)");
            let hwnd = CreateWindowExW(
                0,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_POPUP | WS_MINIMIZEBOX | WS_SYSMENU | WS_CLIPCHILDREN | WS_VISIBLE,
                x,
                y,
                width,
                height,
                0,
                0,
                hinst,
                std::ptr::null_mut(),
            );

            SETTINGS_HWND = hwnd;
            WinTheme::apply_custom_chrome(hwnd);
            ShowWindow(hwnd, SW_SHOW);
            SetForegroundWindow(hwnd);
        }
    }

    pub fn reload_theme() {
        unsafe {
            if SETTINGS_HWND != 0 {
                WinTheme::apply_dwm_titlebar(SETTINGS_HWND);
                InvalidateRect(SETTINGS_HWND, std::ptr::null(), TRUE);
            }
        }
    }
}

fn find_fonts_source_dir() -> Option<PathBuf> {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let p1 = dir.join("fonts");
            if p1.exists() {
                return Some(p1);
            }
            let p2 = dir.join("..").join("..").join("fonts");
            if p2.exists() {
                return Some(p2);
            }
        }
    }
    let fallback = PathBuf::from(r"C:\Program Files\Bornomala\fonts");
    if fallback.exists() {
        Some(fallback)
    } else {
        None
    }
}

fn is_font_installed(filename: &str) -> bool {
    if let Ok(windir) = std::env::var("WINDIR") {
        if Path::new(&windir).join("Fonts").join(filename).exists() {
            return true;
        }
    }
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        if Path::new(&local)
            .join("Microsoft")
            .join("Windows")
            .join("Fonts")
            .join(filename)
            .exists()
        {
            return true;
        }
    }
    false
}

unsafe fn preload_private_fonts_for_preview() {
    let Some(dir) = find_fonts_source_dir() else {
        return;
    };
    if let Ok(mut guard) = LOADED_PRIVATE_FONTS.lock() {
        for f in PRELOADED_FONTS {
            if guard.iter().any(|x| x == f.filename) {
                continue;
            }
            let path = dir.join(f.filename);
            if path.exists() {
                let wide = to_wide(&path.to_string_lossy());
                if AddFontResourceExW(wide.as_ptr(), FR_PRIVATE, std::ptr::null_mut()) > 0 {
                    guard.push(f.filename.to_string());
                }
            }
        }
    }
}

unsafe fn populate_fonts_listbox(hwnd: HWND) {
    let lb = GetDlgItem(hwnd, ID_LB_FONTS as i32);
    if lb == 0 {
        return;
    }
    SendMessageW(lb, LB_RESETCONTENT, 0, 0);
    for f in PRELOADED_FONTS {
        let status = if is_font_installed(f.filename) {
            "✓"
        } else {
            "!"
        };
        let row = format!("[{}] {} ({})", status, f.font_name, f.filename);
        SendMessageW(lb, LB_ADDSTRING, 0, to_wide(&row).as_ptr() as LPARAM);
    }
    let idx = SELECTED_FONT_IDX.load(Ordering::SeqCst).min(PRELOADED_FONTS.len() - 1);
    SendMessageW(lb, LB_SETCURSEL, idx, 0);
    update_selected_font_info(hwnd);
}

unsafe fn update_selected_font_info(hwnd: HWND) {
    let idx = SELECTED_FONT_IDX.load(Ordering::SeqCst).min(PRELOADED_FONTS.len() - 1);
    let pf = &PRELOADED_FONTS[idx];
    let st = if is_font_installed(pf.filename) {
        "উইন্ডোজে ইনস্টল করা আছে"
    } else {
        "সিস্টেমে পাওয়া যায়নি — নিচের বাটনে ইনস্টল করুন"
    };
    let info = format!("{} — {} | অবস্থা: {}", pf.font_name, pf.description_bn, st);
    SetWindowTextW(GetDlgItem(hwnd, ID_LBL_FONT_INFO as i32), to_wide(&info).as_ptr());
    InvalidateRect(hwnd, std::ptr::null(), TRUE);
}

unsafe fn repair_or_install_missing_fonts(hwnd: HWND) {
    let Some(src_dir) = find_fonts_source_dir() else {
        MessageBoxW(
            hwnd,
            to_wide("বান্ডেলকৃত fonts ফোল্ডার খুঁজে পাওয়া যায়নি।").as_ptr(),
            to_wide("ফন্ট ত্রুটি").as_ptr(),
            0x00000010,
        );
        return;
    };
    let dest_dir = if let Ok(local) = std::env::var("LOCALAPPDATA") {
        PathBuf::from(local).join("Microsoft").join("Windows").join("Fonts")
    } else {
        MessageBoxW(
            hwnd,
            to_wide("LOCALAPPDATA পাথ নির্ধারণ করা যায়নি।").as_ptr(),
            to_wide("ফন্ট ত্রুটি").as_ptr(),
            0x00000010,
        );
        return;
    };
    let _ = std::fs::create_dir_all(&dest_dir);

    let mut copied = 0usize;
    for f in PRELOADED_FONTS {
        let src = src_dir.join(f.filename);
        if !src.exists() {
            continue;
        }
        let dest = dest_dir.join(f.filename);
        if !is_font_installed(f.filename) || !dest.exists() {
            if std::fs::copy(&src, &dest).is_ok() {
                let dest_str = dest.to_string_lossy().to_string();
                let _ = std::process::Command::new("reg")
                    .args([
                        "add",
                        r"HKCU\Software\Microsoft\Windows NT\CurrentVersion\Fonts",
                        "/v",
                        f.registry_name,
                        "/t",
                        "REG_SZ",
                        "/d",
                        &dest_str,
                        "/f",
                    ])
                    .status();
                let _ = AddFontResourceW(to_wide(&dest_str).as_ptr());
                copied += 1;
            }
        }
    }
    SendMessageW(HWND_BROADCAST, WM_FONTCHANGE, 0, 0);
    populate_fonts_listbox(hwnd);
    let msg = if copied > 0 {
        format!("সফলভাবে {} টি বাংলা ফন্ট ইনস্টল ও মেরামত করা হয়েছে!", copied)
    } else {
        "সকল ১০টি প্রিলোডেড বাংলা ফন্ট ইতিমধ্যেই সঠিকভাবে ইনস্টল আছে।".to_string()
    };
    MessageBoxW(hwnd, to_wide(&msg).as_ptr(), to_wide("ফন্ট মেরামত সম্পন্ন").as_ptr(), 0x00000040);
}

fn check_tsf_registered() -> bool {
    std::process::Command::new("reg")
        .args(["query", r"HKCR\CLSID\{7B8961D0-2A41-4E6A-91D0-006A4E202611}"])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

unsafe fn refresh_layout_combo(hwnd: HWND, active_id: &str) {
    let cb = GetDlgItem(hwnd, ID_CB_LAYOUT as i32);
    if cb == 0 {
        return;
    }
    SendMessageW(cb, CB_RESETCONTENT, 0, 0);
    let layouts = LayoutRegistry::available_unicode_layouts();
    let mut ids = Vec::with_capacity(layouts.len());
    let mut sel_idx = 0usize;
    for (i, lay) in layouts.iter().enumerate() {
        if lay.metadata.id.eq_ignore_ascii_case(active_id) {
            sel_idx = i;
        }
        let label = format!("{} ({})", lay.metadata.name, lay.metadata.id);
        SendMessageW(cb, CB_ADDSTRING, 0, to_wide(&label).as_ptr() as LPARAM);
        ids.push(lay.metadata.id.clone());
    }
    if let Ok(mut guard) = LAYOUT_IDS_CACHE.lock() {
        *guard = ids;
    }
    SendMessageW(cb, CB_SETCURSEL, sel_idx, 0);
}

const TAB0_IDS: &[usize] = &[
    ID_CHK_START_TRAY,
    ID_CHK_AUTO_START,
    ID_CHK_SHOW_SPLASH,
    ID_RADIO_MODE_EN,
    ID_RADIO_MODE_UNI,
    ID_RADIO_MODE_ANSI,
    ID_RADIO_MODE_PHO,
    ID_CHK_PER_APP,
    ID_EDIT_PER_APP_RULES,
    ID_CHK_BANGLA_DIGITS,
    ID_CHK_ATOMIC_BS,
    ID_CB_LAYOUT,
    ID_BTN_IMPORT_LAYOUT,
    ID_CHK_MODE_OSD,
];

const TAB1_IDS: &[usize] = &[
    ID_EDIT_HK_PHONETIC,
    ID_EDIT_HK_UNICODE,
    ID_EDIT_HK_ANSI,
    ID_EDIT_HK_ENGLISH,
    ID_EDIT_HK_CONVERTER,
    ID_EDIT_HK_INLINE_CONV,
    ID_EDIT_HK_KOTHAY,
    ID_EDIT_HK_SNIPPET,
    ID_EDIT_HK_BANGLISH,
    ID_EDIT_HK_DIGITS,
    ID_EDIT_CALC_TRIG,
    ID_EDIT_HK_SPELLCHECK,
    ID_CHK_AUTO_DARI,
    ID_CHK_SMART_JUKTO,
    ID_CHK_SUGGESTIONS,
    ID_CHK_ALIASES,
    ID_CHK_SMART_LEARNING,
    ID_CHK_INLINE_CALC,
    ID_BTN_RESET_MEMORY,
    ID_EDIT_CUSTOM_RULES,
    ID_EDIT_CUSTOM_SNIPPETS,
];

const TAB2_IDS: &[usize] = &[
    ID_RADIO_THEME_LIGHT,
    ID_RADIO_THEME_DARK,
    ID_RADIO_THEME_HC,
    ID_LB_FONTS,
    ID_BTN_REPAIR_FONTS,
    ID_LBL_FONT_INFO,
];

const TAB3_IDS: &[usize] = &[
    ID_CHK_AUTO_UPDATE,
    ID_BTN_CHECK_UPDATE_NOW,
    ID_BTN_OPEN_CHANGELOG,
    ID_LBL_TSF_STATUS,
    ID_BTN_REG_TSF,
];

// Static helper label control ID ranges per tab: 4500..4599 for tab labels
const TAB_LBL_START: &[usize; 4] = &[4500, 4520, 4540, 4560];
static mut TAB_LBL_COUNTS: [usize; 4] = [0; 4];

unsafe fn switch_settings_tab(hwnd: HWND, tab: usize) {
    CURRENT_TAB.store(tab, Ordering::SeqCst);
    let groups = [TAB0_IDS, TAB1_IDS, TAB2_IDS, TAB3_IDS];
    for (t_idx, ids) in groups.iter().enumerate() {
        let cmd = if t_idx == tab { SW_SHOW } else { SW_HIDE };
        for &cid in *ids {
            let h = GetDlgItem(hwnd, cid as i32);
            if h != 0 {
                ShowWindow(h, cmd);
            }
        }
        for k in 0..TAB_LBL_COUNTS[t_idx] {
            let h = GetDlgItem(hwnd, (TAB_LBL_START[t_idx] + k) as i32);
            if h != 0 {
                ShowWindow(h, cmd);
            }
        }
    }
    InvalidateRect(hwnd, std::ptr::null(), TRUE);
}

unsafe fn set_check(hwnd: HWND, id: usize, val: bool) {
    let h = GetDlgItem(hwnd, id as i32);
    if h != 0 {
        SendMessageW(
            h,
            BM_SETCHECK,
            if val { BST_CHECKED } else { BST_UNCHECKED } as WPARAM,
            0,
        );
    }
}

unsafe fn get_check(hwnd: HWND, id: usize) -> bool {
    let h = GetDlgItem(hwnd, id as i32);
    h != 0 && SendMessageW(h, BM_GETCHECK, 0, 0) == BST_CHECKED
}

unsafe fn get_edit_str(hwnd: HWND, id: usize) -> String {
    let h = GetDlgItem(hwnd, id as i32);
    if h == 0 {
        return String::new();
    }
    let len = SendMessageW(h, WM_GETTEXTLENGTH, 0, 0) as usize;
    let mut buf = vec![0u16; len + 1];
    SendMessageW(h, WM_GETTEXT, (len + 1) as WPARAM, buf.as_mut_ptr() as LPARAM);
    String::from_utf16_lossy(&buf[..len]).trim().to_string()
}

unsafe fn set_edit_str(hwnd: HWND, id: usize, txt: &str) {
    let h = GetDlgItem(hwnd, id as i32);
    if h != 0 {
        SendMessageW(h, WM_SETTEXT, 0, to_wide(txt).as_ptr() as LPARAM);
    }
}

unsafe fn prompt_import_layout_json(owner: HWND) -> Option<PathBuf> {
    let mut file_buf = vec![0u16; 1024];
    let filter: Vec<u16> = "Layout JSON (*.json)\0*.json\0All Files (*.*)\0*.*\0\0"
        .encode_utf16()
        .collect();
    let title = to_wide("কাস্টম কীবোর্ড লেআউট (.json) নির্বাচন করুন");
    let mut ofn: OPENFILENAMEW = std::mem::zeroed();
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
    ofn.hwndOwner = owner;
    ofn.lpstrFilter = filter.as_ptr();
    ofn.lpstrFile = file_buf.as_mut_ptr();
    ofn.nMaxFile = file_buf.len() as u32;
    ofn.lpstrTitle = title.as_ptr();
    ofn.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;
    if GetOpenFileNameW(&mut ofn) != 0 {
        let len = file_buf.iter().position(|&c| c == 0).unwrap_or(file_buf.len());
        Some(PathBuf::from(String::from_utf16_lossy(&file_buf[..len])))
    } else {
        None
    }
}

unsafe extern "system" fn settings_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if let Some(res) = WinTheme::handle_chrome_message(hwnd, msg, wparam, lparam, 54, true) {
        return res;
    }

    match msg {
        WM_CREATE => {
            let hinst = GetModuleHandleW(std::ptr::null());
            let config = AppConfig::load();
            TAB_LBL_COUNTS = [0; 4];

            let f_bold = WinTheme::create_nirmala_font(-13, FW_BOLD);
            let f_norm = WinTheme::create_nirmala_font(-12, FW_NORMAL);

            let mk_tab = |x: i32, w: i32, text: &str, id: usize| {
                let b = CreateWindowExW(
                    0,
                    to_wide("BUTTON").as_ptr(),
                    to_wide(text).as_ptr(),
                    WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON,
                    x,
                    66,
                    w,
                    30,
                    hwnd,
                    id,
                    hinst,
                    std::ptr::null_mut(),
                );
                SendMessageW(b, WM_SETFONT, f_bold, 1);
            };
            mk_tab(18, 160, "⚙ সাধারণ ও মোড", ID_TAB_GENERAL);
            mk_tab(184, 180, "⌨ শর্টকাট ও স্নিপেট", ID_TAB_SHORTCUTS);
            mk_tab(370, 166, "🎨 থিম ও ফন্ট", ID_TAB_FONTS_THEME);
            mk_tab(542, 170, "🔄 আপডেট ও TSF", ID_TAB_UPDATES_TSF);

            let mk_lbl = |tab: usize, x: i32, y: i32, w: i32, h: i32, txt: &str, bold: bool| {
                let id = TAB_LBL_START[tab] + TAB_LBL_COUNTS[tab];
                TAB_LBL_COUNTS[tab] += 1;
                let s = CreateWindowExW(
                    0,
                    to_wide("STATIC").as_ptr(),
                    to_wide(txt).as_ptr(),
                    WS_CHILD,
                    x,
                    y,
                    w,
                    h,
                    hwnd,
                    id,
                    hinst,
                    std::ptr::null_mut(),
                );
                SendMessageW(s, WM_SETFONT, if bold { f_bold } else { f_norm }, 1);
            };

            let mk_chk = |x: i32, y: i32, w: i32, txt: &str, id: usize, checked: bool| {
                let c = CreateWindowExW(
                    0,
                    to_wide("BUTTON").as_ptr(),
                    to_wide(txt).as_ptr(),
                    WS_CHILD | BS_AUTOCHECKBOX,
                    x,
                    y,
                    w,
                    22,
                    hwnd,
                    id,
                    hinst,
                    std::ptr::null_mut(),
                );
                SendMessageW(c, WM_SETFONT, f_norm, 1);
                if checked {
                    SendMessageW(c, BM_SETCHECK, BST_CHECKED as WPARAM, 0);
                }
            };

            let mk_radio = |x: i32, y: i32, w: i32, txt: &str, id: usize, group: bool| {
                let st = WS_CHILD | BS_AUTORADIOBUTTON | if group { 0x0002_0000 } else { 0 };
                let r = CreateWindowExW(
                    0,
                    to_wide("BUTTON").as_ptr(),
                    to_wide(txt).as_ptr(),
                    st,
                    x,
                    y,
                    w,
                    22,
                    hwnd,
                    id,
                    hinst,
                    std::ptr::null_mut(),
                );
                SendMessageW(r, WM_SETFONT, f_norm, 1);
                r
            };

            let mk_edit = |x: i32, y: i32, w: i32, h: i32, id: usize, txt: &str, multi: bool| {
                let st = WS_CHILD
                    | WS_BORDER
                    | ES_AUTOHSCROLL
                    | if multi {
                        WS_VSCROLL | ES_MULTILINE | ES_AUTOVSCROLL | ES_WANTRETURN
                    } else {
                        0
                    };
                let e = CreateWindowExW(
                    0,
                    to_wide("EDIT").as_ptr(),
                    to_wide(txt).as_ptr(),
                    st,
                    x,
                    y,
                    w,
                    h,
                    hwnd,
                    id,
                    hinst,
                    std::ptr::null_mut(),
                );
                SendMessageW(e, WM_SETFONT, f_norm, 1);
            };

            // ==============================================================
            // TAB 0: General, Numerals, Backspace, Layouts, Per-App (Default OFF)
            // ==============================================================
            let mut startup_checked = config.launch_on_startup;
            let mut startup_label = "কম্পিউটার চালুর সাথে স্বয়ংক্রিয়ভাবে চালু করুন (Launch on startup)".to_string();
            if is_msix_packaged() {
                match msix_startup_get_state(MSIX_STARTUP_TASK_ID) {
                    MsixStartupState::Enabled | MsixStartupState::EnabledByPolicy => {
                        startup_checked = true;
                    }
                    MsixStartupState::DisabledByUser => {
                        startup_checked = false;
                        startup_label = "কম্পিউটার চালুর সাথে চালু করুন (Windows Startup-এ বন্ধ করা আছে)".to_string();
                    }
                    MsixStartupState::Disabled | MsixStartupState::DisabledByPolicy => {
                        startup_checked = false;
                    }
                    MsixStartupState::Unavailable => {}
                }
            }
            mk_lbl(0, 24, 108, 400, 20, "১. স্টার্টআপ ও প্রারম্ভিক টাইপিং মোড:", true);
            mk_chk(28, 132, 410, "ট্রে-তে মিনিমাইজ হয়ে শুরু করুন (Start minimized in tray)", ID_CHK_START_TRAY, config.toolbar_minimized);
            mk_chk(455, 132, 210, "মোড পরিবর্তনে OSD টোস্ট", ID_CHK_MODE_OSD, config.show_mode_switch_osd);
            mk_chk(28, 156, 480, &startup_label, ID_CHK_AUTO_START, startup_checked);
            mk_chk(28, 180, 420, "স্টার্টআপ স্প্ল্যাশ স্ক্রিন দেখান (Show splash artwork)", ID_CHK_SHOW_SPLASH, config.show_splash_screen);

            mk_lbl(0, 28, 210, 150, 20, "ডিফল্ট মোড:", true);
            let r_en = mk_radio(180, 208, 100, "English", ID_RADIO_MODE_EN, true);
            let r_uni = mk_radio(285, 208, 105, "ইউনিকোড", ID_RADIO_MODE_UNI, false);
            let r_ansi = mk_radio(395, 208, 120, "বিজয় ANSI", ID_RADIO_MODE_ANSI, false);
            let r_pho = mk_radio(520, 208, 110, "ফোনেটিক", ID_RADIO_MODE_PHO, false);
            match config.default_mode.as_str() {
                "unicode" => SendMessageW(r_uni, BM_SETCHECK, BST_CHECKED as WPARAM, 0),
                "ansi" => SendMessageW(r_ansi, BM_SETCHECK, BST_CHECKED as WPARAM, 0),
                "phonetic" => SendMessageW(r_pho, BM_SETCHECK, BST_CHECKED as WPARAM, 0),
                _ => SendMessageW(r_en, BM_SETCHECK, BST_CHECKED as WPARAM, 0),
            };

            mk_lbl(0, 24, 242, 400, 20, "২. সংখ্যা, ব্যাকস্পেস ও ইউনিকোড কীবোর্ড লেআউট:", true);
            mk_chk(28, 266, 310, "বাংলা সংখ্যা ব্যবহার করুন (০–৯; বন্ধ করলে 0–9)", ID_CHK_BANGLA_DIGITS, config.bangla_digits);
            mk_chk(350, 266, 305, "অ্যাটমিক ব্যাকস্পেস (পুরো যুক্তবর্ণ মুছুন)", ID_CHK_ATOMIC_BS, config.atomic_backspace);

            mk_lbl(0, 28, 298, 175, 22, "ইউনিকোড কীবোর্ড লেআউট:", false);
            let cb_lay = CreateWindowExW(
                0,
                to_wide("COMBOBOX").as_ptr(),
                std::ptr::null(),
                WS_CHILD | CBS_DROPDOWNLIST | WS_VSCROLL,
                205,
                294,
                320,
                200,
                hwnd,
                ID_CB_LAYOUT,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(cb_lay, WM_SETFONT, f_norm, 1);
            refresh_layout_combo(hwnd, &config.active_unicode_layout);

            let btn_imp = CreateWindowExW(
                0,
                to_wide("BUTTON").as_ptr(),
                to_wide("+ কাস্টম (.json)").as_ptr(),
                WS_CHILD | BS_PUSHBUTTON,
                535,
                293,
                167,
                26,
                hwnd,
                ID_BTN_IMPORT_LAYOUT,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(btn_imp, WM_SETFONT, f_norm, 1);

            mk_lbl(0, 24, 336, 560, 20, "৩. অ্যাপ অনুযায়ী অটো-মোড সুইচিং (Per-App Automatic Mode Switching):", true);
            mk_chk(
                28,
                360,
                620,
                "অ্যাপ পরিবর্তনের সাথে স্বয়ংক্রিয়ভাবে মোড পরিবর্তন চালু করুন (ডিফল্ট: বন্ধ / OFF)",
                ID_CHK_PER_APP,
                config.per_app_mode_switching,
            );
            mk_lbl(
                0,
                28,
                386,
                620,
                18,
                "কাস্টম অ্যাপ নিয়ম (প্রতি লাইনে app.exe = ansi | unicode | phonetic | english):",
                false,
            );
            let mut app_text = String::new();
            let mut keys: Vec<_> = config.app_profile_overrides.keys().collect();
            keys.sort();
            for k in keys {
                if let Some(v) = config.app_profile_overrides.get(k) {
                    app_text.push_str(&format!("{} = {}\r\n", k, v));
                }
            }
            if app_text.is_empty() {
                app_text = "winword.exe = ansi\r\nphotoshop.exe = ansi\r\nnotepad.exe = phonetic\r\n".to_string();
            }
            mk_edit(28, 408, 674, 76, ID_EDIT_PER_APP_RULES, &app_text, true);

            // ==============================================================
            // TAB 1: Phonetic, Aliases, Hotkeys, Kothay Trigger, Custom Snippets
            // ==============================================================
            mk_lbl(1, 24, 106, 460, 18, "১. ফোনেটিক, স্মার্ট লার্নিং ও ক্যালকুলেটর অপশন:", true);
            mk_chk(28, 130, 200, "স্বয়ংক্রিয় দাঁড়ি ('.' = '।')", ID_CHK_AUTO_DARI, config.auto_dari);
            mk_chk(235, 130, 210, "স্মার্ট যুক্তবর্ণ সংযোগ", ID_CHK_SMART_JUKTO, config.smart_juktoborno);
            mk_chk(455, 130, 200, "শব্দের পূর্বাভাস বক্স", ID_CHK_SUGGESTIONS, config.enable_suggestions);
            mk_chk(28, 154, 320, "স্মার্ট বানান ও অ্যালিয়াস ('gyan' ➔ 'জ্ঞান')", ID_CHK_ALIASES, config.enable_aliases);
            mk_chk(355, 154, 305, "স্মার্ট ওয়ার্ড লার্নিং (প্রসঙ্গভিত্তিক মেমোরি)", ID_CHK_SMART_LEARNING, config.enable_smart_learning);
            mk_chk(28, 178, 395, "ইনলাইন কুইক ক্যালকুলেটর (যেমন: 125*8= + Enter)", ID_CHK_INLINE_CALC, config.enable_inline_calculator);

            let (mem_words, mem_ctx) = super::hook::KeyboardHook::learned_memory_stats();
            let reset_mem_label = format!("🧠 স্মৃতি মুছুন ({} শব্দ, {} প্রসঙ্গ)", mem_words, mem_ctx);
            let btn_reset_mem = CreateWindowExW(
                0,
                to_wide("BUTTON").as_ptr(),
                to_wide(&reset_mem_label).as_ptr(),
                WS_CHILD | BS_PUSHBUTTON,
                438,
                176,
                264,
                24,
                hwnd,
                ID_BTN_RESET_MEMORY,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(btn_reset_mem, WM_SETFONT, f_norm, 1);

            mk_lbl(1, 24, 204, 480, 18, "২. গ্লোবাল হটকি ও ইনলাইন শর্টকাটসমূহ:", true);
            mk_lbl(1, 28, 229, 95, 20, "ফোনেটিক:", false);
            mk_edit(125, 226, 90, 24, ID_EDIT_HK_PHONETIC, &config.hotkey_phonetic, false);
            mk_lbl(1, 230, 229, 95, 20, "ইউনিকোড:", false);
            mk_edit(328, 226, 105, 24, ID_EDIT_HK_UNICODE, &config.hotkey_unicode, false);
            mk_lbl(1, 450, 229, 90, 20, "বিজয় ANSI:", false);
            mk_edit(545, 226, 105, 24, ID_EDIT_HK_ANSI, &config.hotkey_ansi, false);

            mk_lbl(1, 28, 257, 95, 20, "ইংরেজি:", false);
            mk_edit(125, 254, 90, 24, ID_EDIT_HK_ENGLISH, &config.hotkey_english, false);
            mk_lbl(1, 230, 257, 95, 20, "কনভার্টার:", false);
            mk_edit(328, 254, 105, 24, ID_EDIT_HK_CONVERTER, &config.hotkey_converter, false);
            mk_lbl(1, 450, 257, 95, 20, "ইনলাইন কনভার্ট:", false);
            mk_edit(545, 254, 105, 24, ID_EDIT_HK_INLINE_CONV, &config.hotkey_inline_convert, false);

            mk_lbl(1, 28, 285, 95, 20, "কথায় হটকি:", false);
            mk_edit(125, 282, 90, 24, ID_EDIT_HK_KOTHAY, &config.hotkey_kothay_inline, false);
            mk_lbl(1, 230, 285, 95, 20, "স্নিপেট পিকার:", false);
            mk_edit(328, 282, 105, 24, ID_EDIT_HK_SNIPPET, &config.hotkey_snippet_picker, false);
            mk_lbl(1, 450, 285, 95, 20, "গণনা ট্রিগার:", false);
            mk_edit(545, 282, 105, 24, ID_EDIT_CALC_TRIG, &config.calculator_inline_trigger, false);

            mk_lbl(1, 28, 313, 95, 20, "বাংলিশ হটকি:", false);
            mk_edit(125, 310, 90, 24, ID_EDIT_HK_BANGLISH, &config.hotkey_banglish_convert, false);
            mk_lbl(1, 230, 313, 95, 20, "সংখ্যা টগল:", false);
            mk_edit(328, 310, 105, 24, ID_EDIT_HK_DIGITS, &config.hotkey_digit_convert, false);
            mk_lbl(1, 450, 313, 95, 20, "বানান পরীক্ষা:", false);
            mk_edit(545, 310, 105, 24, ID_EDIT_HK_SPELLCHECK, &config.hotkey_spellcheck, false);

            mk_lbl(1, 24, 340, 620, 18, "৩. কাস্টম ফোনেটিক শব্দ (যেমন: bng = বাংলাদেশ):", true);
            let mut rules_txt = String::new();
            for r in &config.custom_rules {
                rules_txt.push_str(&format!("{} = {}\r\n", r.trigger, r.replacement));
            }
            mk_edit(24, 360, 678, 48, ID_EDIT_CUSTOM_RULES, &rules_txt, true);

            mk_lbl(1, 24, 414, 620, 18, "৪. কাস্টম অফিস ও তারিখ স্নিপেট (যেমন: ;off = প্রধান কার্যালয়, ঢাকা):", true);
            let mut snip_txt = String::new();
            let mut skeys: Vec<_> = config.custom_snippets.keys().collect();
            skeys.sort();
            for sk in skeys {
                if let Some(sv) = config.custom_snippets.get(sk) {
                    snip_txt.push_str(&format!("{} = {}\r\n", sk, sv));
                }
            }
            mk_edit(24, 434, 678, 56, ID_EDIT_CUSTOM_SNIPPETS, &snip_txt, true);

            // ==============================================================
            // TAB 2: Theme Switcher & Built-in Bangla Font Previewer / Repair
            // ==============================================================
            mk_lbl(2, 24, 108, 400, 20, "১. অ্যাপের রঙ ও থিম (Theme Mode):", true);
            let rt_l = mk_radio(28, 134, 195, "আলো (Desi Light)", ID_RADIO_THEME_LIGHT, true);
            let rt_d = mk_radio(235, 134, 195, "অন্ধকার (Dark Emerald)", ID_RADIO_THEME_DARK, false);
            let rt_h = mk_radio(440, 134, 210, "হাই-কনট্রাস্ট (High Contrast)", ID_RADIO_THEME_HC, false);
            match config.theme_mode.as_str() {
                "dark" => SendMessageW(rt_d, BM_SETCHECK, BST_CHECKED as WPARAM, 0),
                "high_contrast" => SendMessageW(rt_h, BM_SETCHECK, BST_CHECKED as WPARAM, 0),
                _ => SendMessageW(rt_l, BM_SETCHECK, BST_CHECKED as WPARAM, 0),
            };

            mk_lbl(2, 24, 170, 560, 20, "২. বিল্ট-ইন বাংলা ফন্ট প্রিভিউয়ার ও মেরামত (১০টি প্রিলোডেড ফন্ট):", true);
            let lb_fonts = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                to_wide("LISTBOX").as_ptr(),
                std::ptr::null(),
                WS_CHILD | WS_VSCROLL | LBS_NOTIFY | LBS_NOINTEGRALHEIGHT,
                28,
                196,
                674,
                122,
                hwnd,
                ID_LB_FONTS,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(lb_fonts, WM_SETFONT, f_norm, 1);

            let lbl_finfo = CreateWindowExW(
                0,
                to_wide("STATIC").as_ptr(),
                std::ptr::null(),
                WS_CHILD,
                28,
                326,
                674,
                20,
                hwnd,
                ID_LBL_FONT_INFO,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(lbl_finfo, WM_SETFONT, f_bold, 1);

            let btn_repair = CreateWindowExW(
                0,
                to_wide("BUTTON").as_ptr(),
                to_wide("🔧 অনুপস্থিত ফন্ট ইনস্টল ও মেরামত করুন (Install/Repair Fonts)").as_ptr(),
                WS_CHILD | BS_PUSHBUTTON,
                28,
                448,
                674,
                34,
                hwnd,
                ID_BTN_REPAIR_FONTS,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(btn_repair, WM_SETFONT, f_bold, 1);

            preload_private_fonts_for_preview();
            populate_fonts_listbox(hwnd);

            // ==============================================================
            // TAB 3: Updates, Changelog & Native Windows TSF COM Registration
            // ==============================================================
            mk_lbl(3, 24, 108, 450, 20, "১. স্বয়ংক্রিয় আপডেট ও পরিবর্তনসমূহ:", true);
            mk_chk(28, 136, 420, "চালু করার সময় স্বয়ংক্রিয়ভাবে নতুন ভার্সন পরীক্ষা করুন", ID_CHK_AUTO_UPDATE, config.auto_check_updates);
            if is_msix_packaged() {
                EnableWindow(GetDlgItem(hwnd, ID_CHK_AUTO_UPDATE as i32), FALSE);
            }

            let btn_up = CreateWindowExW(
                0,
                to_wide("BUTTON").as_ptr(),
                to_wide("🔄 এখনই আপডেট পরীক্ষা করুন (Check Now)").as_ptr(),
                WS_CHILD | BS_PUSHBUTTON,
                28,
                170,
                330,
                36,
                hwnd,
                ID_BTN_CHECK_UPDATE_NOW,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(btn_up, WM_SETFONT, f_bold, 1);

            let btn_cl = CreateWindowExW(
                0,
                to_wide("BUTTON").as_ptr(),
                to_wide("✨ নতুন পরিবর্তনসমূহ দেখুন (Changelog)").as_ptr(),
                WS_CHILD | BS_PUSHBUTTON,
                372,
                170,
                330,
                36,
                hwnd,
                ID_BTN_OPEN_CHANGELOG,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(btn_cl, WM_SETFONT, f_bold, 1);

            mk_lbl(3, 24, 224, 520, 20, "২. নেটিভ Windows TSF COM টেক্সট সার্ভিস (Modern Windows IME):", true);
            let tsf_ok = check_tsf_registered();
            let tsf_txt = if tsf_ok {
                "অবস্থা: ✓ bornomala_tsf.dll উইন্ডোজ TSF-এ সঠিকভাবে নিবন্ধিত রয়েছে।"
            } else {
                "অবস্থা: ⚠ TSF COM নিবন্ধন পাওয়া যায়নি (ফলে গ্লোবাল হুক ব্যাকআপ মোডে চলছে)।"
            };
            let lbl_tsf = CreateWindowExW(
                0,
                to_wide("STATIC").as_ptr(),
                to_wide(tsf_txt).as_ptr(),
                WS_CHILD,
                28,
                252,
                660,
                24,
                hwnd,
                ID_LBL_TSF_STATUS,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(lbl_tsf, WM_SETFONT, f_norm, 1);

            let btn_tsf = CreateWindowExW(
                0,
                to_wide("BUTTON").as_ptr(),
                to_wide("⚙ TSF COM সার্ভিস রেজিস্টার / মেরামত করুন (regsvr32)").as_ptr(),
                WS_CHILD | BS_PUSHBUTTON,
                28,
                286,
                540,
                36,
                hwnd,
                ID_BTN_REG_TSF,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(btn_tsf, WM_SETFONT, f_bold, 1);

            // ==============================================================
            // FOOTER BUTTONS
            // ==============================================================
            let btn_reset = CreateWindowExW(
                0,
                to_wide("BUTTON").as_ptr(),
                to_wide("ডিফল্ট রিসেট (Reset)").as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON,
                24,
                506,
                185,
                38,
                hwnd,
                ID_BTN_RESET_DEFAULTS,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(btn_reset, WM_SETFONT, f_norm, 1);

            let btn_save = CreateWindowExW(
                0,
                to_wide("BUTTON").as_ptr(),
                to_wide("✔ সংরক্ষণ ও প্রয়োগ করুন (Save)").as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_DEFPUSHBUTTON,
                344,
                506,
                240,
                38,
                hwnd,
                ID_BTN_SAVE,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(btn_save, WM_SETFONT, f_bold, 1);

            let btn_cancel = CreateWindowExW(
                0,
                to_wide("BUTTON").as_ptr(),
                to_wide("বাতিল (Cancel)").as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON,
                596,
                506,
                110,
                38,
                hwnd,
                ID_BTN_CANCEL,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(btn_cancel, WM_SETFONT, f_norm, 1);

            switch_settings_tab(hwnd, 0);
            0
        }

        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            let th = WinTheme::current();

            let mut rc: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut rc);
            let w = rc.right - rc.left;
            let h = rc.bottom - rc.top;

            let mem_dc = CreateCompatibleDC(hdc);
            let mem_bmp = CreateCompatibleBitmap(hdc, w, h);
            let old_bmp = SelectObject(mem_dc, mem_bmp);

            let bg_brush = CreateSolidBrush(th.bg);
            FillRect(mem_dc, &rc, bg_brush);
            DeleteObject(bg_brush);

            // Custom header bar with Bornomala icon + Minimize/Close chrome
            WinTheme::draw_custom_titlebar(
                mem_dc,
                hwnd,
                w,
                54,
                "বর্ণমালা কনফিগারেশন ও সেটিংস (Bornomala Settings)",
                true,
                true,
                &th,
            );
            SetBkMode(mem_dc, TRANSPARENT);

            // Content card border
            let border_pen = CreatePen(PS_SOLID, 1, th.border);
            let old_p = SelectObject(mem_dc, border_pen);
            let null_b = GetStockObject(5);
            let old_b = SelectObject(mem_dc, null_b);
            RoundRect(mem_dc, 16, 102, w - 16, 494, 8, 8);
            SelectObject(mem_dc, old_b);
            SelectObject(mem_dc, old_p);
            DeleteObject(border_pen);

            // Font Specimen Preview Canvas on Tab 2 (Fonts & Theme)
            if CURRENT_TAB.load(Ordering::SeqCst) == 2 {
                let spec_rc = RECT {
                    left: 28,
                    top: 352,
                    right: w - 28,
                    bottom: 438,
                };
                let surf_b = CreateSolidBrush(th.surface);
                FillRect(mem_dc, &spec_rc, surf_b);
                DeleteObject(surf_b);
                let sp_pen = CreatePen(PS_SOLID, 1, th.border);
                let sp_old = SelectObject(mem_dc, sp_pen);
                FrameRect(mem_dc, &spec_rc, CreateSolidBrush(th.border));
                SelectObject(mem_dc, sp_old);
                DeleteObject(sp_pen);

                let f_idx = SELECTED_FONT_IDX.load(Ordering::SeqCst).min(PRELOADED_FONTS.len() - 1);
                let pf = &PRELOADED_FONTS[f_idx];
                let preview_font = CreateFontW(
                    -22,
                    0,
                    0,
                    0,
                    FW_NORMAL,
                    0,
                    0,
                    0,
                    DEFAULT_CHARSET,
                    0,
                    0,
                    CLEARTYPE_QUALITY,
                    0,
                    to_wide(pf.font_name).as_ptr(),
                );
                SelectObject(mem_dc, preview_font);
                SetTextColor(mem_dc, th.text);
                let sample = if pf.is_ansi && !pf.is_unicode {
                    // Authentic Bijoy/SutonnyMJ sample glyph sequence + English fallback caption
                    "Avgvi †mvbvi evsjv, Avwg †Zvgvq fv‡jvevwm — 0123456789"
                } else {
                    "আমার সোনার বাংলা, আমি তোমায় ভালোবাসি — ০১২৩৪৫৬৭৮৯"
                };
                let mut draw_rc = RECT {
                    left: spec_rc.left + 12,
                    top: spec_rc.top + 8,
                    right: spec_rc.right - 12,
                    bottom: spec_rc.bottom - 8,
                };
                DrawTextW(
                    mem_dc,
                    to_wide(sample).as_ptr(),
                    -1,
                    &mut draw_rc,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                );
                DeleteObject(preview_font);
            }

            WinTheme::draw_window_border(mem_dc, w, h, &th);
            BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);
            SelectObject(mem_dc, old_bmp);
            DeleteObject(mem_bmp);
            DeleteDC(mem_dc);
            EndPaint(hwnd, &ps);
            0
        }

        WM_CTLCOLORSTATIC | WM_CTLCOLORBTN => {
            let th = WinTheme::current();
            let hdc_ctrl = wparam as HDC;
            SetBkMode(hdc_ctrl, TRANSPARENT);
            SetTextColor(hdc_ctrl, th.text);
            CreateSolidBrush(th.bg) as LRESULT
        }

        WM_CTLCOLOREDIT | WM_CTLCOLORLISTBOX => {
            let th = WinTheme::current();
            let hdc_ctrl = wparam as HDC;
            SetBkColor(hdc_ctrl, th.surface);
            SetTextColor(hdc_ctrl, th.text);
            CreateSolidBrush(th.surface) as LRESULT
        }

        WM_COMMAND => {
            let id = wparam & 0xFFFF;
            let code = (wparam >> 16) & 0xFFFF;
            match id {
                ID_TAB_GENERAL => switch_settings_tab(hwnd, 0),
                ID_TAB_SHORTCUTS => switch_settings_tab(hwnd, 1),
                ID_TAB_FONTS_THEME => switch_settings_tab(hwnd, 2),
                ID_TAB_UPDATES_TSF => switch_settings_tab(hwnd, 3),

                ID_LB_FONTS if code == LBN_SELCHANGE => {
                    let sel = SendMessageW(GetDlgItem(hwnd, ID_LB_FONTS as i32), LB_GETCURSEL, 0, 0);
                    if sel >= 0 {
                        SELECTED_FONT_IDX.store(sel as usize, Ordering::SeqCst);
                        update_selected_font_info(hwnd);
                    }
                }

                ID_BTN_REPAIR_FONTS => repair_or_install_missing_fonts(hwnd),

                ID_BTN_IMPORT_LAYOUT => {
                    if let Some(p) = prompt_import_layout_json(hwnd) {
                        match LayoutRegistry::import_custom_layout(&p) {
                            Ok(def) => {
                                refresh_layout_combo(hwnd, &def.metadata.id);
                                let msg = format!("কাস্টম লেআউট যুক্ত হয়েছে: {}", def.metadata.name);
                                MessageBoxW(hwnd, to_wide(&msg).as_ptr(), to_wide("লেআউট যুক্ত").as_ptr(), 0x00000040);
                            }
                            Err(e) => {
                                MessageBoxW(hwnd, to_wide(&e).as_ptr(), to_wide("লেআউট ত্রুটি").as_ptr(), 0x00000010);
                            }
                        }
                    }
                }

                ID_BTN_CHECK_UPDATE_NOW => {
                    super::updater::trigger_manual_update_check(env!("CARGO_PKG_VERSION"));
                }

                ID_BTN_OPEN_CHANGELOG => {
                    super::changelog::ChangelogWindow::open(false);
                }

                ID_BTN_REG_TSF => {
                    let exe_dir = std::env::current_exe()
                        .ok()
                        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
                        .unwrap_or_else(|| PathBuf::from(r"C:\Program Files\Bornomala"));
                    let dll_path = exe_dir.join("bornomala_tsf.dll");
                    let args = format!("/s \"{}\"", dll_path.display());
                    let _ = ShellExecuteW(
                        hwnd,
                        to_wide("runas").as_ptr(),
                        to_wide("regsvr32.exe").as_ptr(),
                        to_wide(&args).as_ptr(),
                        std::ptr::null(),
                        SW_SHOWNORMAL,
                    );
                    let status_msg = if check_tsf_registered() {
                        "অবস্থা: ✓ bornomala_tsf.dll উইন্ডোজ TSF-এ নিবন্ধিত রয়েছে।"
                    } else {
                        "অবস্থা: অনুগ্রহ করে UAC প্রম্পট অনুমোদন করে সম্পন্ন করুন।"
                    };
                    SetWindowTextW(
                        GetDlgItem(hwnd, ID_LBL_TSF_STATUS as i32),
                        to_wide(status_msg).as_ptr(),
                    );
                }

                ID_BTN_RESET_MEMORY => {
                    super::hook::KeyboardHook::clear_learned_memory();
                    let btn_h = GetDlgItem(hwnd, ID_BTN_RESET_MEMORY as i32);
                    if btn_h != 0 {
                        SetWindowTextW(
                            btn_h,
                            to_wide("🧠 স্মৃতি মুছুন (০ শব্দ, ০ প্রসঙ্গ)").as_ptr(),
                        );
                    }
                    MessageBoxW(
                        hwnd,
                        to_wide("স্মার্ট ফোনেটিক শব্দ ও প্রসঙ্গ স্মৃতি সফলভাবে মুছে ফেলা হয়েছে।").as_ptr(),
                        to_wide("স্মৃতি রিসেট").as_ptr(),
                        0x00000040,
                    );
                }

                ID_BTN_SAVE => {
                    let mut config = AppConfig::load();
                    config.toolbar_minimized = get_check(hwnd, ID_CHK_START_TRAY);
                    config.launch_on_startup = get_check(hwnd, ID_CHK_AUTO_START);
                    config.show_splash_screen = get_check(hwnd, ID_CHK_SHOW_SPLASH);
                    config.show_mode_switch_osd = get_check(hwnd, ID_CHK_MODE_OSD);
                    config.per_app_mode_switching = get_check(hwnd, ID_CHK_PER_APP);
                    config.bangla_digits = get_check(hwnd, ID_CHK_BANGLA_DIGITS);
                    config.atomic_backspace = get_check(hwnd, ID_CHK_ATOMIC_BS);

                    config.default_mode = if get_check(hwnd, ID_RADIO_MODE_UNI) {
                        "unicode".into()
                    } else if get_check(hwnd, ID_RADIO_MODE_ANSI) {
                        "ansi".into()
                    } else if get_check(hwnd, ID_RADIO_MODE_PHO) {
                        "phonetic".into()
                    } else {
                        "english".into()
                    };

                    let cb = GetDlgItem(hwnd, ID_CB_LAYOUT as i32);
                    let l_idx = SendMessageW(cb, CB_GETCURSEL, 0, 0);
                    if l_idx >= 0 {
                        if let Ok(guard) = LAYOUT_IDS_CACHE.lock() {
                            if let Some(lid) = guard.get(l_idx as usize) {
                                config.active_unicode_layout = lid.clone();
                            }
                        }
                    }

                    // Per-App overrides
                    let mut overrides = HashMap::new();
                    for line in get_edit_str(hwnd, ID_EDIT_PER_APP_RULES).lines() {
                        if let Some((app, mode)) = line.split_once('=') {
                            let a = app.trim().to_ascii_lowercase();
                            if !a.is_empty() && AppProfileManager::parse_scheme(mode).is_some() {
                                overrides.insert(a, mode.trim().to_ascii_lowercase());
                            }
                        }
                    }
                    config.app_profile_overrides = overrides;

                    // Hotkeys & rules
                    config.hotkey_phonetic = get_edit_str(hwnd, ID_EDIT_HK_PHONETIC);
                    config.hotkey_unicode = get_edit_str(hwnd, ID_EDIT_HK_UNICODE);
                    config.hotkey_ansi = get_edit_str(hwnd, ID_EDIT_HK_ANSI);
                    config.hotkey_english = get_edit_str(hwnd, ID_EDIT_HK_ENGLISH);
                    config.hotkey_converter = get_edit_str(hwnd, ID_EDIT_HK_CONVERTER);
                    config.hotkey_inline_convert = get_edit_str(hwnd, ID_EDIT_HK_INLINE_CONV);
                    config.hotkey_kothay_inline = get_edit_str(hwnd, ID_EDIT_HK_KOTHAY);
                    config.hotkey_snippet_picker = get_edit_str(hwnd, ID_EDIT_HK_SNIPPET);
                    config.hotkey_banglish_convert = get_edit_str(hwnd, ID_EDIT_HK_BANGLISH);
                    config.hotkey_digit_convert = get_edit_str(hwnd, ID_EDIT_HK_DIGITS);
                    config.hotkey_spellcheck = get_edit_str(hwnd, ID_EDIT_HK_SPELLCHECK);
                    let ctrig = get_edit_str(hwnd, ID_EDIT_CALC_TRIG);
                    if !ctrig.is_empty() {
                        config.calculator_inline_trigger = ctrig;
                    }

                    config.auto_dari = get_check(hwnd, ID_CHK_AUTO_DARI);
                    config.smart_juktoborno = get_check(hwnd, ID_CHK_SMART_JUKTO);
                    config.enable_suggestions = get_check(hwnd, ID_CHK_SUGGESTIONS);
                    config.enable_aliases = get_check(hwnd, ID_CHK_ALIASES);
                    config.enable_smart_learning = get_check(hwnd, ID_CHK_SMART_LEARNING);
                    config.enable_inline_calculator = get_check(hwnd, ID_CHK_INLINE_CALC);

                    let mut parsed_rules = Vec::new();
                    for line in get_edit_str(hwnd, ID_EDIT_CUSTOM_RULES).lines() {
                        if let Some((t, r)) = line.split_once('=') {
                            let (t, r) = (t.trim(), r.trim());
                            if !t.is_empty() && !r.is_empty() {
                                parsed_rules.push(CustomRule {
                                    trigger: t.to_string(),
                                    replacement: r.to_string(),
                                    enabled: true,
                                });
                            }
                        }
                    }
                    config.custom_rules = parsed_rules;

                    let mut parsed_snips = HashMap::new();
                    for line in get_edit_str(hwnd, ID_EDIT_CUSTOM_SNIPPETS).lines() {
                        if let Some((t, r)) = line.split_once('=') {
                            let (t, r) = (t.trim(), r.trim());
                            if !t.is_empty() && !r.is_empty() {
                                parsed_snips.insert(t.to_string(), r.to_string());
                            }
                        }
                    }
                    config.custom_snippets = parsed_snips;

                    config.theme_mode = if get_check(hwnd, ID_RADIO_THEME_DARK) {
                        "dark".into()
                    } else if get_check(hwnd, ID_RADIO_THEME_HC) {
                        "high_contrast".into()
                    } else {
                        "light".into()
                    };

                    config.auto_check_updates = get_check(hwnd, ID_CHK_AUTO_UPDATE);

                    let _ = config.save();
                    if is_msix_packaged() {
                        let new_state =
                            msix_startup_set_enabled(MSIX_STARTUP_TASK_ID, config.launch_on_startup);
                        if config.launch_on_startup && new_state == MsixStartupState::DisabledByUser {
                            let res = MessageBoxW(
                                hwnd,
                                to_wide("Windows Settings বা Task Manager থেকে এই অ্যাপটির স্টার্টআপ বন্ধ করা আছে।\n\nএখনই Windows Startup Settings খুলবেন?").as_ptr(),
                                to_wide("Microsoft Store স্টার্টআপ অনুমতি").as_ptr(),
                                0x0000_0024, // MB_YESNO | MB_ICONQUESTION
                            );
                            if res == 6 {
                                open_windows_startup_settings();
                            }
                        }
                    } else {
                        config.apply_autostart_registry();
                    }
                    WinTheme::init_from_config(&config);
                    super::broadcast_theme_reload();
                    super::hook::KeyboardHook::reload_config(super::get_main_hwnd());
                    super::toolbar::FloatingToolbar::refresh_display();

                    if config.toolbar_minimized {
                        super::minimize_toolbar_to_tray();
                    } else {
                        super::toolbar::FloatingToolbar::show();
                    }

                    MessageBoxW(
                        hwnd,
                        to_wide("বর্ণমালা সেটিংস সফলভাবে সংরক্ষিত ও প্রয়োগ করা হয়েছে।").as_ptr(),
                        to_wide("সেটিংস সংরক্ষিত").as_ptr(),
                        0x00000040,
                    );
                    DestroyWindow(hwnd);
                    SETTINGS_HWND = 0;
                }

                ID_BTN_CANCEL => {
                    DestroyWindow(hwnd);
                    SETTINGS_HWND = 0;
                }

                ID_BTN_RESET_DEFAULTS => {
                    let d = AppConfig::default();
                    set_check(hwnd, ID_CHK_START_TRAY, d.toolbar_minimized);
                    set_check(hwnd, ID_CHK_AUTO_START, d.launch_on_startup);
                    set_check(hwnd, ID_CHK_SHOW_SPLASH, d.show_splash_screen);
                    set_check(hwnd, ID_CHK_MODE_OSD, d.show_mode_switch_osd);
                    set_check(hwnd, ID_CHK_PER_APP, d.per_app_mode_switching); // false / OFF
                    set_check(hwnd, ID_CHK_BANGLA_DIGITS, d.bangla_digits);
                    set_check(hwnd, ID_CHK_ATOMIC_BS, d.atomic_backspace);
                    set_check(hwnd, ID_RADIO_MODE_EN, true);
                    set_check(hwnd, ID_RADIO_MODE_UNI, false);
                    set_check(hwnd, ID_RADIO_MODE_ANSI, false);
                    set_check(hwnd, ID_RADIO_MODE_PHO, false);
                    refresh_layout_combo(hwnd, &d.active_unicode_layout);

                    set_check(hwnd, ID_CHK_AUTO_DARI, d.auto_dari);
                    set_check(hwnd, ID_CHK_SMART_JUKTO, d.smart_juktoborno);
                    set_check(hwnd, ID_CHK_SUGGESTIONS, d.enable_suggestions);
                    set_check(hwnd, ID_CHK_ALIASES, d.enable_aliases);
                    set_check(hwnd, ID_CHK_SMART_LEARNING, d.enable_smart_learning);
                    set_check(hwnd, ID_CHK_INLINE_CALC, d.enable_inline_calculator);
                    set_edit_str(hwnd, ID_EDIT_HK_PHONETIC, &d.hotkey_phonetic);
                    set_edit_str(hwnd, ID_EDIT_HK_UNICODE, &d.hotkey_unicode);
                    set_edit_str(hwnd, ID_EDIT_HK_ANSI, &d.hotkey_ansi);
                    set_edit_str(hwnd, ID_EDIT_HK_ENGLISH, &d.hotkey_english);
                    set_edit_str(hwnd, ID_EDIT_HK_CONVERTER, &d.hotkey_converter);
                    set_edit_str(hwnd, ID_EDIT_HK_INLINE_CONV, &d.hotkey_inline_convert);
                    set_edit_str(hwnd, ID_EDIT_HK_KOTHAY, &d.hotkey_kothay_inline);
                    set_edit_str(hwnd, ID_EDIT_HK_SNIPPET, &d.hotkey_snippet_picker);
                    set_edit_str(hwnd, ID_EDIT_HK_BANGLISH, &d.hotkey_banglish_convert);
                    set_edit_str(hwnd, ID_EDIT_HK_DIGITS, &d.hotkey_digit_convert);
                    set_edit_str(hwnd, ID_EDIT_HK_SPELLCHECK, &d.hotkey_spellcheck);
                    set_edit_str(hwnd, ID_EDIT_CALC_TRIG, &d.calculator_inline_trigger);

                    set_check(hwnd, ID_RADIO_THEME_LIGHT, true);
                    set_check(hwnd, ID_RADIO_THEME_DARK, false);
                    set_check(hwnd, ID_RADIO_THEME_HC, false);
                    set_check(hwnd, ID_CHK_AUTO_UPDATE, d.auto_check_updates);
                }

                _ => {}
            }
            0
        }

        WM_CLOSE => {
            DestroyWindow(hwnd);
            SETTINGS_HWND = 0;
            0
        }

        WM_DESTROY => {
            SETTINGS_HWND = 0;
            0
        }

        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
