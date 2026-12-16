//! Interactive Visual Keyboard Layout Viewer & Bangla On-Screen Keyboard (OSK).
//!
//! Renders an interactive color-coded 4-row + space keyboard supporting Phonetic reference,
//! Classic Unicode (Bijoy Style), UniJoy, National (Jatiya), Probhat, custom JSON layouts,
//! and SutonnyMJ ANSI.

use super::api::*;
use super::theme::WinTheme;
use bornomala_engine::{
    filter_juktobornos, filter_symbols, format_key_sequence_for_layout, load_default_ansi_layout,
    JuktobornoEntry, LayoutDefinition, LayoutRegistry, SymbolCategory, SymbolEntry,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

static mut VIEWER_HWND: HWND = 0;
static TARGET_APP_HWND: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static ACTIVE_TAB: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static SHIFT_ACTIVE: AtomicBool = AtomicBool::new(false);
static LAYOUT_CHOICE_IDX: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);
static JUK_FILTERED: Mutex<Vec<&'static JuktobornoEntry>> = Mutex::new(Vec::new());
static JUK_SELECTED_IDX: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static SYM_FILTERED: Mutex<Vec<&'static SymbolEntry>> = Mutex::new(Vec::new());

const IDC_TAB_KB: usize = 7110;
const IDC_TAB_JUK: usize = 7111;
const IDC_TAB_SYM: usize = 7112;

const IDC_CB_LAYOUT: usize = 7101;
const IDC_BTN_SHIFT: usize = 7102;
const IDC_BTN_COPY_CHAR: usize = 7103;
const IDC_LBL_STATUS: usize = 7104;

const IDC_JUK_SEARCH: usize = 7120;
const IDC_JUK_LIST: usize = 7121;
const IDC_BTN_INSERT_JUK: usize = 7122;

const IDC_SYM_CAT_CB: usize = 7130;
const IDC_SYM_SEARCH: usize = 7131;

const BOARD_LEFT: i32 = 16;
const BOARD_TOP: i32 = 122;
const KEY_GAP: i32 = 4;
const KEY_H: i32 = 48;

struct KeyCap {
    vk: u32,
    eng: &'static str,
    phonetic_hint: &'static str,
    phonetic_shift_hint: &'static str,
    width_units: f32,
}

const KEY_ROWS: &[&[KeyCap]] = &[
    &[
        KeyCap { vk: 0xC0, eng: "`", phonetic_hint: "`", phonetic_shift_hint: "~", width_units: 1.0 },
        KeyCap { vk: 0x31, eng: "1", phonetic_hint: "১", phonetic_shift_hint: "!", width_units: 1.0 },
        KeyCap { vk: 0x32, eng: "2", phonetic_hint: "২", phonetic_shift_hint: "@", width_units: 1.0 },
        KeyCap { vk: 0x33, eng: "3", phonetic_hint: "৩", phonetic_shift_hint: "#", width_units: 1.0 },
        KeyCap { vk: 0x34, eng: "4", phonetic_hint: "৪", phonetic_shift_hint: "৳", width_units: 1.0 },
        KeyCap { vk: 0x35, eng: "5", phonetic_hint: "৫", phonetic_shift_hint: "%", width_units: 1.0 },
        KeyCap { vk: 0x36, eng: "6", phonetic_hint: "৬", phonetic_shift_hint: "^", width_units: 1.0 },
        KeyCap { vk: 0x37, eng: "7", phonetic_hint: "৭", phonetic_shift_hint: "&", width_units: 1.0 },
        KeyCap { vk: 0x38, eng: "8", phonetic_hint: "৮", phonetic_shift_hint: "*", width_units: 1.0 },
        KeyCap { vk: 0x39, eng: "9", phonetic_hint: "৯", phonetic_shift_hint: "(", width_units: 1.0 },
        KeyCap { vk: 0x30, eng: "0", phonetic_hint: "০", phonetic_shift_hint: ")", width_units: 1.0 },
        KeyCap { vk: 0xBD, eng: "-", phonetic_hint: "-", phonetic_shift_hint: "_", width_units: 1.0 },
        KeyCap { vk: 0xBB, eng: "=", phonetic_hint: "=", phonetic_shift_hint: "+", width_units: 1.0 },
    ],
    &[
        KeyCap { vk: 81, eng: "Q", phonetic_hint: "ক", phonetic_shift_hint: "ক", width_units: 1.0 },
        KeyCap { vk: 87, eng: "W", phonetic_hint: "ও/্ব", phonetic_shift_hint: "ও", width_units: 1.0 },
        KeyCap { vk: 69, eng: "E", phonetic_hint: "এ/ে", phonetic_shift_hint: "এ", width_units: 1.0 },
        KeyCap { vk: 82, eng: "R", phonetic_hint: "র/ৃ", phonetic_shift_hint: "ড়", width_units: 1.0 },
        KeyCap { vk: 84, eng: "T", phonetic_hint: "ত/ট", phonetic_shift_hint: "ট", width_units: 1.0 },
        KeyCap { vk: 89, eng: "Y", phonetic_hint: "য়/্য", phonetic_shift_hint: "য", width_units: 1.0 },
        KeyCap { vk: 85, eng: "U", phonetic_hint: "উ/ু", phonetic_shift_hint: "ঊ", width_units: 1.0 },
        KeyCap { vk: 73, eng: "I", phonetic_hint: "ই/ি", phonetic_shift_hint: "ঈ", width_units: 1.0 },
        KeyCap { vk: 79, eng: "O", phonetic_hint: "অ/ো", phonetic_shift_hint: "ও", width_units: 1.0 },
        KeyCap { vk: 80, eng: "P", phonetic_hint: "প", phonetic_shift_hint: "ফ", width_units: 1.0 },
        KeyCap { vk: 0xDB, eng: "[", phonetic_hint: "[", phonetic_shift_hint: "{", width_units: 1.0 },
        KeyCap { vk: 0xDD, eng: "]", phonetic_hint: "]", phonetic_shift_hint: "}", width_units: 1.0 },
        KeyCap { vk: 0xDC, eng: "\\", phonetic_hint: "\\", phonetic_shift_hint: "|", width_units: 1.0 },
    ],
    &[
        KeyCap { vk: 65, eng: "A", phonetic_hint: "আ/া", phonetic_shift_hint: "আ", width_units: 1.0 },
        KeyCap { vk: 83, eng: "S", phonetic_hint: "স", phonetic_shift_hint: "শ", width_units: 1.0 },
        KeyCap { vk: 68, eng: "D", phonetic_hint: "দ/ড", phonetic_shift_hint: "ড", width_units: 1.0 },
        KeyCap { vk: 70, eng: "F", phonetic_hint: "ফ", phonetic_shift_hint: "ফ", width_units: 1.0 },
        KeyCap { vk: 71, eng: "G", phonetic_hint: "গ", phonetic_shift_hint: "ঘ", width_units: 1.0 },
        KeyCap { vk: 72, eng: "H", phonetic_hint: "হ", phonetic_shift_hint: "ঃ", width_units: 1.0 },
        KeyCap { vk: 74, eng: "J", phonetic_hint: "জ", phonetic_shift_hint: "ঝ", width_units: 1.0 },
        KeyCap { vk: 75, eng: "K", phonetic_hint: "ক", phonetic_shift_hint: "খ", width_units: 1.0 },
        KeyCap { vk: 76, eng: "L", phonetic_hint: "ল", phonetic_shift_hint: "ল", width_units: 1.0 },
        KeyCap { vk: 0xBA, eng: ";", phonetic_hint: ";", phonetic_shift_hint: ":", width_units: 1.0 },
        KeyCap { vk: 0xDE, eng: "'", phonetic_hint: "'", phonetic_shift_hint: "\"", width_units: 1.0 },
    ],
    &[
        KeyCap { vk: 90, eng: "Z", phonetic_hint: "য", phonetic_shift_hint: "জ", width_units: 1.0 },
        KeyCap { vk: 88, eng: "X", phonetic_hint: "ক্স", phonetic_shift_hint: "ক্স", width_units: 1.0 },
        KeyCap { vk: 67, eng: "C", phonetic_hint: "চ", phonetic_shift_hint: "ছ", width_units: 1.0 },
        KeyCap { vk: 86, eng: "V", phonetic_hint: "ভ", phonetic_shift_hint: "ভ", width_units: 1.0 },
        KeyCap { vk: 66, eng: "B", phonetic_hint: "ব", phonetic_shift_hint: "ভ", width_units: 1.0 },
        KeyCap { vk: 78, eng: "N", phonetic_hint: "ন", phonetic_shift_hint: "ণ", width_units: 1.0 },
        KeyCap { vk: 77, eng: "M", phonetic_hint: "ম", phonetic_shift_hint: "ম", width_units: 1.0 },
        KeyCap { vk: 0xBC, eng: ",", phonetic_hint: "্", phonetic_shift_hint: "<", width_units: 1.0 },
        KeyCap { vk: 0xBE, eng: ".", phonetic_hint: "।", phonetic_shift_hint: ">", width_units: 1.0 },
        KeyCap { vk: 0xBF, eng: "/", phonetic_hint: "/", phonetic_shift_hint: "?", width_units: 1.0 },
    ],
];

struct ViewerChoice {
    label: String,
    is_phonetic: bool,
    layout: Option<LayoutDefinition>,
}

static VIEWER_CHOICES: Mutex<Vec<ViewerChoice>> = Mutex::new(Vec::new());

fn rebuild_choices() {
    let mut choices = vec![ViewerChoice {
        label: "ফোনেটিক রেফারেন্স (Avro Phonetic)".to_string(),
        is_phonetic: true,
        layout: None,
    }];
    let cfg = bornomala_engine::AppConfig::load();
    let mut default_idx = 1usize;
    for (i, layout) in LayoutRegistry::available_unicode_layouts()
        .into_iter()
        .enumerate()
    {
        if layout
            .metadata
            .id
            .eq_ignore_ascii_case(&cfg.active_unicode_layout)
        {
            default_idx = i + 1;
        }
        choices.push(ViewerChoice {
            label: format!("{} [Unicode]", layout.metadata.name),
            is_phonetic: false,
            layout: Some(layout),
        });
    }
    let ansi = load_default_ansi_layout();
    choices.push(ViewerChoice {
        label: format!("{} [Bijoy ANSI / SutonnyMJ]", ansi.metadata.name),
        is_phonetic: false,
        layout: Some(ansi),
    });

    if cfg.default_mode == "phonetic" {
        default_idx = 0;
    }
    LAYOUT_CHOICE_IDX.store(default_idx, Ordering::SeqCst);
    if let Ok(mut guard) = VIEWER_CHOICES.lock() {
        *guard = choices;
    }
}

fn glyph_for_key(choice_idx: usize, cap: &KeyCap, shift: bool) -> String {
    if let Ok(guard) = VIEWER_CHOICES.lock() {
        if let Some(choice) = guard.get(choice_idx) {
            if choice.is_phonetic {
                return if shift {
                    cap.phonetic_shift_hint.to_string()
                } else {
                    cap.phonetic_hint.to_string()
                };
            }
            if let Some(ref lay) = choice.layout {
                if let Some(g) = lay.lookup(cap.vk, shift, false) {
                    return g;
                }
            }
        }
    }
    String::new()
}

fn compute_key_rects() -> Vec<(RECT, &'static KeyCap)> {
    let mut rects = Vec::with_capacity(50);
    let unit_w = 52;
    let row_offsets = [0, 20, 32, 52];

    for (r_idx, row) in KEY_ROWS.iter().enumerate() {
        let mut x = BOARD_LEFT + row_offsets[r_idx];
        let y = BOARD_TOP + (r_idx as i32) * (KEY_H + KEY_GAP);
        for cap in *row {
            let w = (unit_w as f32 * cap.width_units) as i32;
            rects.push((
                RECT {
                    left: x,
                    top: y,
                    right: x + w,
                    bottom: y + KEY_H,
                },
                cap,
            ));
            x += w + KEY_GAP;
        }
    }
    rects
}

pub struct LayoutViewerWindow;

impl LayoutViewerWindow {
    pub fn open() {
        Self::open_tab(0);
    }

    pub fn open_tab(tab_idx: usize) {
        let clamped_tab = tab_idx.min(2);
        ACTIVE_TAB.store(clamped_tab, Ordering::SeqCst);
        unsafe {
            let fg = GetForegroundWindow();
            if fg != 0 && fg != VIEWER_HWND {
                TARGET_APP_HWND.store(fg as usize, Ordering::SeqCst);
            }
            rebuild_choices();

            if VIEWER_HWND != 0 && IsWindowVisible(VIEWER_HWND) != 0 {
                sync_viewer_tab_ui(VIEWER_HWND);
                ShowWindow(VIEWER_HWND, SW_RESTORE);
                SetForegroundWindow(VIEWER_HWND);
                InvalidateRect(VIEWER_HWND, std::ptr::null(), TRUE);
                return;
            }

            let hinst = GetModuleHandleW(std::ptr::null());
            let class_name = to_wide("BornomalaLayoutViewerClass");
            let theme = WinTheme::current();

            let mut wc: WNDCLASSEXW = std::mem::zeroed();
            wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
            wc.lpfnWndProc = Some(layout_viewer_proc);
            wc.hInstance = hinst;
            wc.hIcon = WinTheme::app_icon_large();
            wc.hIconSm = WinTheme::app_icon_small();
            wc.hCursor = LoadCursorW(0, 32512 as *const u16);
            wc.hbrBackground = CreateSolidBrush(theme.bg);
            wc.lpszClassName = class_name.as_ptr();
            RegisterClassExW(&wc);

            let width = 768;
            let height = 436;
            let sw = GetSystemMetrics(SM_CXSCREEN);
            let sh = GetSystemMetrics(SM_CYSCREEN);
            let x = (sw - width) / 2;
            let y = (sh - height) / 2;

            let title = to_wide("বর্ণমালা — কীবোর্ড ভিউয়ার, যুক্তবর্ণ ও প্রতীক (Layout & Conjuncts)");
            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_NOACTIVATE,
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
            VIEWER_HWND = hwnd;
            WinTheme::apply_custom_chrome(hwnd);
            sync_viewer_tab_ui(hwnd);
            ShowWindow(hwnd, SW_SHOWNOACTIVATE());
        }
    }

    pub fn reload_theme() {
        unsafe {
            if VIEWER_HWND != 0 {
                WinTheme::apply_dwm_titlebar(VIEWER_HWND);
                InvalidateRect(VIEWER_HWND, std::ptr::null(), TRUE);
            }
        }
    }
}

unsafe fn get_child_text(hwnd: HWND, id: usize) -> String {
    let h = GetDlgItem(hwnd, id as i32);
    if h == 0 {
        return String::new();
    }
    let len = GetWindowTextLengthW(h);
    if len <= 0 {
        return String::new();
    }
    let mut buf = vec![0u16; (len as usize) + 1];
    GetWindowTextW(h, buf.as_mut_ptr(), buf.len() as i32);
    String::from_utf16_lossy(&buf[..len as usize])
}

unsafe fn refresh_juk_list(hwnd: HWND) {
    let query = get_child_text(hwnd, IDC_JUK_SEARCH);
    let filtered = filter_juktobornos(&query);
    if let Ok(mut guard) = JUK_FILTERED.lock() {
        *guard = filtered.clone();
    }
    let lb = GetDlgItem(hwnd, IDC_JUK_LIST as i32);
    if lb == 0 {
        return;
    }
    SendMessageW(lb, LB_RESETCONTENT, 0, 0);
    for entry in &filtered {
        let line = format!("{}   —   {}   ({})", entry.conjunct, entry.components, entry.example);
        let w = to_wide(&line);
        SendMessageW(lb, LB_ADDSTRING, 0, w.as_ptr() as LPARAM);
    }
    if !filtered.is_empty() {
        SendMessageW(lb, LB_SETCURSEL, 0, 0);
        JUK_SELECTED_IDX.store(0, Ordering::SeqCst);
    } else {
        JUK_SELECTED_IDX.store(usize::MAX, Ordering::SeqCst);
    }
    InvalidateRect(hwnd, std::ptr::null(), FALSE);
}

unsafe fn refresh_symbol_list(hwnd: HWND) {
    let cat_cb = GetDlgItem(hwnd, IDC_SYM_CAT_CB as i32);
    let cat_idx = if cat_cb != 0 {
        SendMessageW(cat_cb, CB_GETCURSEL, 0, 0)
    } else {
        0
    };
    let cat = match cat_idx {
        1 => Some(SymbolCategory::BanglaCurrency),
        2 => Some(SymbolCategory::Typography),
        3 => Some(SymbolCategory::Math),
        _ => None,
    };
    let query = get_child_text(hwnd, IDC_SYM_SEARCH);
    let filtered = filter_symbols(cat, &query);
    if let Ok(mut guard) = SYM_FILTERED.lock() {
        *guard = filtered;
    }
    InvalidateRect(hwnd, std::ptr::null(), TRUE);
}

fn compute_symbol_tiles(count: usize) -> Vec<(RECT, usize)> {
    let shown = count.min(40);
    let cols = 10;
    let tile_w = 68;
    let tile_h = 58;
    let gap = 6;
    let start_x = 16;
    let start_y = 122;
    let mut out = Vec::with_capacity(shown);
    for i in 0..shown {
        let row = (i / cols) as i32;
        let col = (i % cols) as i32;
        let x = start_x + col * (tile_w + gap);
        let y = start_y + row * (tile_h + gap);
        out.push((
            RECT {
                left: x,
                top: y,
                right: x + tile_w,
                bottom: y + tile_h,
            },
            i,
        ));
    }
    out
}

unsafe fn emit_and_copy(hwnd: HWND, text: &str, label: &str) {
    let _ = write_clipboard_text(hwnd, text);
    let target = TARGET_APP_HWND.load(Ordering::SeqCst);
    if target != 0 && target != hwnd {
        super::hook::KeyboardHook::insert_into_window(target, text);
    }
    let msg = format!(
        "নির্বাচিত {}: \"{}\" — সক্রিয় অ্যাপে প্রেরিত ও ক্লিপবোর্ডে কপি সম্পন্ন।",
        label, text
    );
    SetWindowTextW(GetDlgItem(hwnd, IDC_LBL_STATUS as i32), to_wide(&msg).as_ptr());
}

unsafe fn sync_viewer_tab_ui(hwnd: HWND) {
    let tab = ACTIVE_TAB.load(Ordering::SeqCst);
    let show_kb = if tab == 0 { SW_SHOW } else { SW_HIDE };
    let show_cb = if tab == 0 || tab == 1 { SW_SHOW } else { SW_HIDE };
    let show_juk = if tab == 1 { SW_SHOW } else { SW_HIDE };
    let show_sym = if tab == 2 { SW_SHOW } else { SW_HIDE };

    ShowWindow(GetDlgItem(hwnd, IDC_CB_LAYOUT as i32), show_cb);
    ShowWindow(GetDlgItem(hwnd, IDC_BTN_SHIFT as i32), show_kb);

    ShowWindow(GetDlgItem(hwnd, IDC_JUK_SEARCH as i32), show_juk);
    ShowWindow(GetDlgItem(hwnd, IDC_JUK_LIST as i32), show_juk);
    ShowWindow(GetDlgItem(hwnd, IDC_BTN_INSERT_JUK as i32), show_juk);

    ShowWindow(GetDlgItem(hwnd, IDC_SYM_CAT_CB as i32), show_sym);
    ShowWindow(GetDlgItem(hwnd, IDC_SYM_SEARCH as i32), show_sym);

    let status_txt = match tab {
        1 => "যুক্তবর্ণ খুঁজতে লিখুন এবং তালিকায় ডাবল-ক্লিক বা বাটনে ক্লিক করে টাইপ/কপি করুন।",
        2 => "যেকোনো প্রতীক বা বিরামচিহ্নে ক্লিক করলে তা সক্রিয় অ্যাপে টাইপ ও ক্লিপবোর্ডে কপি হবে।",
        _ => "যেকোনো বর্ণে ক্লিক করলে তা সক্রিয় অ্যাপে টাইপ বা কপি হবে।",
    };
    SetWindowTextW(GetDlgItem(hwnd, IDC_LBL_STATUS as i32), to_wide(status_txt).as_ptr());

    if tab == 1 {
        refresh_juk_list(hwnd);
    } else if tab == 2 {
        refresh_symbol_list(hwnd);
    }
}

#[allow(non_snake_case)]
fn SW_SHOWNOACTIVATE() -> i32 {
    4
}

unsafe extern "system" fn layout_viewer_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if let Some(res) = WinTheme::handle_chrome_message(hwnd, msg, wparam, lparam, 44, true) {
        return res;
    }

    match msg {
        WM_CREATE => {
            let hinst = GetModuleHandleW(std::ptr::null());
            let font_ui = WinTheme::create_nirmala_font(-13, FW_BOLD);
            let font_list = WinTheme::create_nirmala_font(-14, FW_NORMAL);

            // 3 Mode Tab Buttons
            let tab_kb = CreateWindowExW(
                0,
                to_wide("BUTTON").as_ptr(),
                to_wide("⌨ কীবোর্ড লেআউট").as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON,
                16,
                50,
                185,
                26,
                hwnd,
                IDC_TAB_KB,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(tab_kb, WM_SETFONT, font_ui, 1);

            let tab_juk = CreateWindowExW(
                0,
                to_wide("BUTTON").as_ptr(),
                to_wide("🧩 যুক্তবর্ণ খুঁজুন (Juktoborno)").as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON,
                208,
                50,
                232,
                26,
                hwnd,
                IDC_TAB_JUK,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(tab_juk, WM_SETFONT, font_ui, 1);

            let tab_sym = CreateWindowExW(
                0,
                to_wide("BUTTON").as_ptr(),
                to_wide("🔣 প্রতীক ও চিহ্ন (Symbols)").as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON,
                448,
                50,
                215,
                26,
                hwnd,
                IDC_TAB_SYM,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(tab_sym, WM_SETFONT, font_ui, 1);

            // Shared Layout Selector (Tab 0 & Tab 1)
            let cb = CreateWindowExW(
                0,
                to_wide("COMBOBOX").as_ptr(),
                std::ptr::null(),
                WS_CHILD | WS_VISIBLE | CBS_DROPDOWNLIST | WS_VSCROLL,
                16,
                84,
                340,
                220,
                hwnd,
                IDC_CB_LAYOUT,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(cb, WM_SETFONT, font_ui, 1);
            if let Ok(guard) = VIEWER_CHOICES.lock() {
                for ch in guard.iter() {
                    let w = to_wide(&ch.label);
                    SendMessageW(cb, CB_ADDSTRING, 0, w.as_ptr() as LPARAM);
                }
            }
            let sel = LAYOUT_CHOICE_IDX.load(Ordering::SeqCst);
            SendMessageW(cb, CB_SETCURSEL, sel, 0);

            // Tab 0 Shift Toggle
            let btn_shift = CreateWindowExW(
                0,
                to_wide("BUTTON").as_ptr(),
                to_wide("⇧ Shift লেয়ার চালু/বন্ধ").as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON,
                368,
                83,
                210,
                28,
                hwnd,
                IDC_BTN_SHIFT,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(btn_shift, WM_SETFONT, font_ui, 1);

            // Tab 1 Juktoborno Search, List, and Insert Button
            let juk_search = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                to_wide("EDIT").as_ptr(),
                to_wide("").as_ptr(),
                WS_CHILD | ES_AUTOHSCROLL,
                368,
                84,
                280,
                26,
                hwnd,
                IDC_JUK_SEARCH,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(juk_search, WM_SETFONT, font_list, 1);

            let juk_list = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                to_wide("LISTBOX").as_ptr(),
                std::ptr::null(),
                WS_CHILD | WS_VSCROLL | LBS_NOTIFY | LBS_NOINTEGRALHEIGHT,
                16,
                120,
                326,
                264,
                hwnd,
                IDC_JUK_LIST,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(juk_list, WM_SETFONT, font_list, 1);

            let btn_ins_juk = CreateWindowExW(
                0,
                to_wide("BUTTON").as_ptr(),
                to_wide("✓ টাইপ ও ক্লিপবোর্ডে কপি করুন").as_ptr(),
                WS_CHILD | BS_PUSHBUTTON,
                356,
                350,
                245,
                32,
                hwnd,
                IDC_BTN_INSERT_JUK,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(btn_ins_juk, WM_SETFONT, font_ui, 1);

            // Tab 2 Symbol Category & Search
            let sym_cat = CreateWindowExW(
                0,
                to_wide("COMBOBOX").as_ptr(),
                std::ptr::null(),
                WS_CHILD | CBS_DROPDOWNLIST | WS_VSCROLL,
                16,
                84,
                220,
                180,
                hwnd,
                IDC_SYM_CAT_CB,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(sym_cat, WM_SETFONT, font_ui, 1);
            for label in [
                "সব প্রতীক (All)",
                "বাংলা ও মুদ্রা (৳, ।)",
                "বিরামচিহ্ন ও প্রতীক",
                "গণিত (×, ÷, ±, √)",
            ] {
                let w = to_wide(label);
                SendMessageW(sym_cat, CB_ADDSTRING, 0, w.as_ptr() as LPARAM);
            }
            SendMessageW(sym_cat, CB_SETCURSEL, 0, 0);

            let sym_search = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                to_wide("EDIT").as_ptr(),
                to_wide("").as_ptr(),
                WS_CHILD | ES_AUTOHSCROLL,
                248,
                84,
                250,
                26,
                hwnd,
                IDC_SYM_SEARCH,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(sym_search, WM_SETFONT, font_list, 1);

            let lbl_status = CreateWindowExW(
                0,
                to_wide("STATIC").as_ptr(),
                to_wide("যেকোনো বর্ণে ক্লিক করলে তা সক্রিয় অ্যাপে টাইপ বা কপি হবে।").as_ptr(),
                WS_CHILD | WS_VISIBLE,
                16,
                396,
                736,
                24,
                hwnd,
                IDC_LBL_STATUS,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(lbl_status, WM_SETFONT, font_ui, 1);
            0
        }

        WM_MOUSEACTIVATE => {
            if ACTIVE_TAB.load(Ordering::SeqCst) == 0 {
                MA_NOACTIVATE
            } else {
                1 // MA_ACTIVATE: allow typing in Juktoborno / Symbol search boxes
            }
        }

        WM_COMMAND => {
            let id = wparam & 0xFFFF;
            let code = (wparam >> 16) & 0xFFFF;
            match id {
                IDC_TAB_KB => {
                    ACTIVE_TAB.store(0, Ordering::SeqCst);
                    sync_viewer_tab_ui(hwnd);
                    InvalidateRect(hwnd, std::ptr::null(), TRUE);
                }
                IDC_TAB_JUK => {
                    ACTIVE_TAB.store(1, Ordering::SeqCst);
                    sync_viewer_tab_ui(hwnd);
                    InvalidateRect(hwnd, std::ptr::null(), TRUE);
                }
                IDC_TAB_SYM => {
                    ACTIVE_TAB.store(2, Ordering::SeqCst);
                    sync_viewer_tab_ui(hwnd);
                    InvalidateRect(hwnd, std::ptr::null(), TRUE);
                }
                IDC_CB_LAYOUT if code == CBN_SELCHANGE => {
                    let cb = GetDlgItem(hwnd, IDC_CB_LAYOUT as i32);
                    let sel = SendMessageW(cb, CB_GETCURSEL, 0, 0);
                    if sel >= 0 {
                        LAYOUT_CHOICE_IDX.store(sel as usize, Ordering::SeqCst);
                        InvalidateRect(hwnd, std::ptr::null(), TRUE);
                    }
                }
                IDC_BTN_SHIFT => {
                    let cur = SHIFT_ACTIVE.load(Ordering::SeqCst);
                    SHIFT_ACTIVE.store(!cur, Ordering::SeqCst);
                    InvalidateRect(hwnd, std::ptr::null(), TRUE);
                }
                IDC_BTN_COPY_CHAR => {
                    InvalidateRect(hwnd, std::ptr::null(), TRUE);
                }
                IDC_JUK_SEARCH if code == EN_CHANGE => {
                    refresh_juk_list(hwnd);
                }
                IDC_JUK_LIST if code == LBN_SELCHANGE => {
                    let lb = GetDlgItem(hwnd, IDC_JUK_LIST as i32);
                    let sel = SendMessageW(lb, LB_GETCURSEL, 0, 0);
                    JUK_SELECTED_IDX.store(if sel >= 0 { sel as usize } else { usize::MAX }, Ordering::SeqCst);
                    InvalidateRect(hwnd, std::ptr::null(), FALSE);
                }
                IDC_JUK_LIST if code == LBN_DBLCLK => {
                    let idx = JUK_SELECTED_IDX.load(Ordering::SeqCst);
                    if let Ok(guard) = JUK_FILTERED.lock() {
                        if let Some(entry) = guard.get(idx) {
                            emit_and_copy(hwnd, entry.conjunct, "যুক্তবর্ণ");
                        }
                    }
                }
                IDC_BTN_INSERT_JUK => {
                    let idx = JUK_SELECTED_IDX.load(Ordering::SeqCst);
                    if let Ok(guard) = JUK_FILTERED.lock() {
                        if let Some(entry) = guard.get(idx) {
                            emit_and_copy(hwnd, entry.conjunct, "যুক্তবর্ণ");
                        }
                    }
                }
                IDC_SYM_CAT_CB if code == CBN_SELCHANGE => {
                    refresh_symbol_list(hwnd);
                }
                IDC_SYM_SEARCH if code == EN_CHANGE => {
                    refresh_symbol_list(hwnd);
                }
                _ => {}
            }
            0
        }

        WM_LBUTTONDOWN => {
            let x = (lparam & 0xFFFF) as i16 as i32;
            let y = ((lparam >> 16) as i16) as i32;
            let pt = POINT { x, y };
            let tab = ACTIVE_TAB.load(Ordering::SeqCst);
            if tab == 0 {
                let choice_idx = LAYOUT_CHOICE_IDX.load(Ordering::SeqCst);
                let shift = SHIFT_ACTIVE.load(Ordering::SeqCst);
                for (rc, cap) in compute_key_rects() {
                    if PtInRect(&rc, pt) != 0 {
                        let glyph = glyph_for_key(choice_idx, cap, shift);
                        let to_emit = if glyph.is_empty() {
                            cap.eng.to_string()
                        } else {
                            glyph
                        };
                        let label = format!("কী [{}]", cap.eng);
                        emit_and_copy(hwnd, &to_emit, &label);
                        break;
                    }
                }
            } else if tab == 2 {
                let sym_snap = SYM_FILTERED.lock().map(|g| g.clone()).unwrap_or_default();
                for (rc, idx) in compute_symbol_tiles(sym_snap.len()) {
                    if PtInRect(&rc, pt) != 0 {
                        if let Some(sym) = sym_snap.get(idx) {
                            emit_and_copy(hwnd, sym.glyph, sym.label);
                        }
                        break;
                    }
                }
            }
            0
        }

        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            let th = WinTheme::current();
            let tab = ACTIVE_TAB.load(Ordering::SeqCst);

            let mut crc: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut crc);
            let mem_dc = CreateCompatibleDC(hdc);
            let mem_bm = CreateCompatibleBitmap(hdc, crc.right, crc.bottom);
            let old_bm = SelectObject(mem_dc, mem_bm);

            let bg_brush = CreateSolidBrush(th.bg);
            FillRect(mem_dc, &crc, bg_brush);
            DeleteObject(bg_brush);

            // Custom titlebar with Bornomala icon + Minimize/Close chrome
            let shift = SHIFT_ACTIVE.load(Ordering::SeqCst);
            let hdr_title = match tab {
                1 => "বর্ণমালা — যুক্তবর্ণ খুঁজুন ও কী-স্ট্রোক গাইড (Juktoborno Finder)",
                2 => "বর্ণমালা — বাংলা ও গাণিতিক প্রতীক প্যালেট (Symbol Palette)",
                _ if shift => "বর্ণমালা — ইন্টারঅ্যাক্টিভ কীবোর্ড লেআউট ভিউয়ার [Shift সক্রিয়]",
                _ => "বর্ণমালা — ইন্টারঅ্যাক্টিভ কীবোর্ড লেআউট ভিউয়ার [Normal]",
            };
            WinTheme::draw_custom_titlebar(mem_dc, hwnd, crc.right, 44, hdr_title, true, true, &th);

            // Active-tab crimson underline indicator
            let (ul_left, ul_right) = match tab {
                1 => (208, 440),
                2 => (448, 663),
                _ => (16, 201),
            };
            let ul_brush = CreateSolidBrush(th.accent_red);
            let ul_rc = RECT {
                left: ul_left,
                top: 76,
                right: ul_right,
                bottom: 79,
            };
            FillRect(mem_dc, &ul_rc, ul_brush);
            DeleteObject(ul_brush);

            SetBkMode(mem_dc, TRANSPARENT);
            let f_eng = WinTheme::create_nirmala_font(-10, FW_NORMAL);
            let f_bn = WinTheme::create_nirmala_font(-16, FW_BOLD);
            let f_hint = WinTheme::create_nirmala_font(-11, FW_NORMAL);
            let old_font = SelectObject(mem_dc, f_eng);

            let key_bg = CreateSolidBrush(th.surface);
            let vowel_bg = CreateSolidBrush(th.surface_hover);
            let border_pen = CreatePen(PS_SOLID, 1, th.border);
            let old_pen = SelectObject(mem_dc, border_pen);
            let old_brush = SelectObject(mem_dc, key_bg);

            if tab == 0 {
                // Draw keycaps
                let choice_idx = LAYOUT_CHOICE_IDX.load(Ordering::SeqCst);
                for (rc, cap) in compute_key_rects() {
                    let primary = glyph_for_key(choice_idx, cap, shift);
                    let is_kar_or_vowel = primary == "র্"
                        || primary.chars().any(|c| {
                            matches!(c, 'অ'..='ঔ' | 'া'..='ৌ' | '্' | 'ঁ' | 'ং' | 'ঃ')
                        });
                    SelectObject(mem_dc, if is_kar_or_vowel { vowel_bg } else { key_bg });
                    RoundRect(mem_dc, rc.left, rc.top, rc.right, rc.bottom, 6, 6);

                    SelectObject(mem_dc, f_eng);
                    SetTextColor(mem_dc, th.muted);
                    let mut e_rc = RECT {
                        left: rc.left + 4,
                        top: rc.top + 2,
                        right: rc.right - 3,
                        bottom: rc.top + 16,
                    };
                    DrawTextW(
                        mem_dc,
                        to_wide(cap.eng).as_ptr(),
                        -1,
                        &mut e_rc,
                        DT_LEFT | DT_SINGLELINE | DT_NOPREFIX,
                    );

                    SelectObject(mem_dc, f_bn);
                    SetTextColor(mem_dc, if is_kar_or_vowel { th.accent_red } else { th.text });
                    let mut b_rc = RECT {
                        left: rc.left + 2,
                        top: rc.top + 15,
                        right: rc.right - 2,
                        bottom: rc.bottom - 4,
                    };
                    DrawTextW(
                        mem_dc,
                        to_wide(&primary).as_ptr(),
                        -1,
                        &mut b_rc,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                    );
                }

                SelectObject(mem_dc, f_hint);
                SetTextColor(mem_dc, th.muted);
                let mut leg_rc = RECT {
                    left: 16,
                    top: 344,
                    right: crc.right - 16,
                    bottom: 388,
                };
                DrawTextW(
                    mem_dc,
                    to_wide(
                        "টিপস — ফোনেটিক যুক্তবর্ণ: k+Sh=ক্ষ • j+G=জ্ঞ • N+G=ঙ্গ • t+t=ত্ত • কীবোর্ড মোড পরিবর্তন: F12 (ফোনেটিক), Ctrl+Alt+V (ইউনিকোড), Ctrl+Alt+B (বিজয় ANSI)",
                    )
                    .as_ptr(),
                    -1,
                    &mut leg_rc,
                    DT_LEFT | DT_WORDBREAK,
                );
            } else if tab == 1 {
                // Draw Juktoborno Search Label + Right Detail Card
                SelectObject(mem_dc, f_hint);
                SetTextColor(mem_dc, th.muted);
                let mut search_lbl = RECT {
                    left: 656,
                    top: 88,
                    right: 752,
                    bottom: 112,
                };
                DrawTextW(
                    mem_dc,
                    to_wide("খুঁজুন (বর্ণ/শব্দ)").as_ptr(),
                    -1,
                    &mut search_lbl,
                    DT_LEFT | DT_SINGLELINE,
                );

                SelectObject(mem_dc, key_bg);
                RoundRect(mem_dc, 356, 120, crc.right - 16, 340, 8, 8);

                let sel_idx = JUK_SELECTED_IDX.load(Ordering::SeqCst);
                let selected = JUK_FILTERED
                    .lock()
                    .ok()
                    .and_then(|g| g.get(sel_idx).copied());
                if let Some(entry) = selected {
                    let f_big = WinTheme::create_nirmala_font(-46, FW_BOLD);
                    SelectObject(mem_dc, f_big);
                    SetTextColor(mem_dc, th.accent_red);
                    let mut big_rc = RECT {
                        left: 366,
                        top: 128,
                        right: crc.right - 26,
                        bottom: 196,
                    };
                    DrawTextW(
                        mem_dc,
                        to_wide(entry.conjunct).as_ptr(),
                        -1,
                        &mut big_rc,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                    );
                    DeleteObject(f_big);

                    let choice_idx = LAYOUT_CHOICE_IDX.load(Ordering::SeqCst);
                    let (layout_label, key_guide) = if let Ok(guard) = VIEWER_CHOICES.lock() {
                        if let Some(ch) = guard.get(choice_idx) {
                            if ch.is_phonetic {
                                (ch.label.clone(), format!("ফোনেটিক: {}", entry.phonetic_hint))
                            } else if let Some(ref lay) = ch.layout {
                                (
                                    ch.label.clone(),
                                    format!(
                                        "{}: {}",
                                        lay.metadata.name,
                                        format_key_sequence_for_layout(lay, entry.conjunct)
                                    ),
                                )
                            } else {
                                (
                                    ch.label.clone(),
                                    format!("ফোনেটিক: {}", entry.phonetic_hint),
                                )
                            }
                        } else {
                            ("Phonetic".to_string(), entry.phonetic_hint.to_string())
                        }
                    } else {
                        ("Phonetic".to_string(), entry.phonetic_hint.to_string())
                    };

                    let info = format!(
                        "বর্ণ বিশ্লেষণ:  {}\nউদাহরণ:  {}\nফোনেটিক কী:  {}\nসক্রিয় লেআউট ({}):\n  {}",
                        entry.components,
                        entry.example,
                        entry.phonetic_hint,
                        layout_label,
                        key_guide
                    );
                    SelectObject(mem_dc, f_hint);
                    SetTextColor(mem_dc, th.text);
                    let mut info_rc = RECT {
                        left: 374,
                        top: 204,
                        right: crc.right - 28,
                        bottom: 332,
                    };
                    DrawTextW(
                        mem_dc,
                        to_wide(&info).as_ptr(),
                        -1,
                        &mut info_rc,
                        DT_LEFT | DT_WORDBREAK | DT_NOPREFIX,
                    );
                } else {
                    SelectObject(mem_dc, f_hint);
                    SetTextColor(mem_dc, th.muted);
                    let mut empty_rc = RECT {
                        left: 374,
                        top: 190,
                        right: crc.right - 28,
                        bottom: 260,
                    };
                    DrawTextW(
                        mem_dc,
                        to_wide("কোনো যুক্তবর্ণ পাওয়া যায়নি। অন্য কীওয়ার্ড লিখে খুঁজুন।").as_ptr(),
                        -1,
                        &mut empty_rc,
                        DT_CENTER | DT_WORDBREAK,
                    );
                }
            } else {
                // Tab 2: Symbol Palette Grid
                SelectObject(mem_dc, f_hint);
                SetTextColor(mem_dc, th.muted);
                let mut sym_hint_rc = RECT {
                    left: 508,
                    top: 88,
                    right: crc.right - 16,
                    bottom: 112,
                };
                DrawTextW(
                    mem_dc,
                    to_wide("খুঁজুন (টাকা, গুণ, dart...)").as_ptr(),
                    -1,
                    &mut sym_hint_rc,
                    DT_LEFT | DT_SINGLELINE,
                );

                let sym_snap = SYM_FILTERED.lock().map(|g| g.clone()).unwrap_or_default();
                let f_sym_glyph = WinTheme::create_nirmala_font(-22, FW_BOLD);
                for (rc, idx) in compute_symbol_tiles(sym_snap.len()) {
                    if let Some(sym) = sym_snap.get(idx) {
                        SelectObject(mem_dc, key_bg);
                        RoundRect(mem_dc, rc.left, rc.top, rc.right, rc.bottom, 6, 6);

                        SelectObject(mem_dc, f_sym_glyph);
                        SetTextColor(mem_dc, th.text);
                        let mut g_rc = RECT {
                            left: rc.left + 2,
                            top: rc.top + 4,
                            right: rc.right - 2,
                            bottom: rc.bottom - 18,
                        };
                        DrawTextW(
                            mem_dc,
                            to_wide(sym.glyph).as_ptr(),
                            -1,
                            &mut g_rc,
                            DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                        );

                        SelectObject(mem_dc, f_eng);
                        SetTextColor(mem_dc, th.muted);
                        let short_lbl = sym.label.split('(').next().unwrap_or(sym.label).trim();
                        let mut l_rc = RECT {
                            left: rc.left + 2,
                            top: rc.bottom - 17,
                            right: rc.right - 2,
                            bottom: rc.bottom - 2,
                        };
                        DrawTextW(
                            mem_dc,
                            to_wide(short_lbl).as_ptr(),
                            -1,
                            &mut l_rc,
                            DT_CENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
                        );
                    }
                }
                DeleteObject(f_sym_glyph);
            }

            SelectObject(mem_dc, old_brush);
            SelectObject(mem_dc, old_pen);
            SelectObject(mem_dc, old_font);
            DeleteObject(key_bg);
            DeleteObject(vowel_bg);
            DeleteObject(border_pen);
            DeleteObject(f_eng);
            DeleteObject(f_bn);
            DeleteObject(f_hint);

            WinTheme::draw_window_border(mem_dc, crc.right, crc.bottom, &th);
            BitBlt(hdc, 0, 0, crc.right, crc.bottom, mem_dc, 0, 0, SRCCOPY);
            SelectObject(mem_dc, old_bm);
            DeleteObject(mem_bm);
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

        WM_CLOSE => {
            DestroyWindow(hwnd);
            VIEWER_HWND = 0;
            0
        }

        WM_DESTROY => {
            VIEWER_HWND = 0;
            0
        }

        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
