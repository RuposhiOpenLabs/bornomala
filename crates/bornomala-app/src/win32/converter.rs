//! Dedicated Native Windows GUI for Bornomala Converter.
//!
//! Authentic Desi Bengali Theme: Forest Green (#066a4a), Crimson Red (#e02f2d),
//! and warm Heritage Parchment (#fbf3dc), matching Bornomala's signature aesthetic.
//!
//! Provides:
//! 1. High-speed bidirectional text converter (Unicode <-> SutonnyMJ ANSI).
//! 2. Universal document converter for DOCX, PDF, and TXT preserving 100% layout and styles.

use super::api::*;
use super::theme::WinTheme;
use bornomala_engine::converter::BanglaConverter;
use bornomala_engine::doc_converter::{
    convert_batch, convert_file, default_output_path, discover_convertible_files,
    ConversionDirection, DocumentFormat,
};
use bornomala_engine::{
    amount_to_bangla_words, amount_to_english_words, compute_text_stats, convert_digits_smart,
    number_to_bangla_words, number_to_english_words, parse_numeric_amount, AppConfig,
    BanglaSpellchecker, BornomalaEngine, InputScheme, TextEncodingSource,
};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

pub const CONV_WIDTH: i32 = 824;
pub const CONV_HEIGHT: i32 = 686;

const WM_BATCH_PROGRESS: u32 = WM_USER + 450;
const WM_BATCH_DONE: u32 = WM_USER + 451;

static IS_STANDALONE: AtomicBool = AtomicBool::new(false);
static BATCH_QUEUE: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());
static BATCH_STATUS_MSG: Mutex<String> = Mutex::new(String::new());
static BATCH_RUNNING: AtomicBool = AtomicBool::new(false);

// Child control IDs
const IDC_TAB_TEXT: usize = 110;
const IDC_TAB_DOC: usize = 111;
const IDC_TAB_KOTHAY: usize = 112;

// Text conversion IDs
const IDC_EDIT_UNICODE: usize = 101;
const IDC_EDIT_ANSI: usize = 102;
const IDC_BTN_U2A: usize = 201;
const IDC_BTN_A2U: usize = 202;
const IDC_BTN_COPY_U: usize = 203;
const IDC_BTN_COPY_A: usize = 204;
const IDC_BTN_CLEAR: usize = 205;
const IDC_LBL_U: usize = 206;
const IDC_LBL_A: usize = 207;
const IDC_BTN_BANGLISH: usize = 208;
const IDC_BTN_DIGITS: usize = 209;
const IDC_LBL_U_STATS: usize = 210;
const IDC_LBL_A_STATS: usize = 211;
const IDC_BTN_AUTO_REPAIR: usize = 212;
const IDC_BTN_SPELLCHECK: usize = 213;

// Document & Batch conversion IDs
const IDC_DOC_SRC_LBL: usize = 401;
const IDC_DOC_SRC_EDIT: usize = 402;
const IDC_DOC_SRC_BTN: usize = 403;
const IDC_DOC_DIR_LBL: usize = 404;
const IDC_DOC_RADIO_A2U: usize = 405;
const IDC_DOC_RADIO_U2A: usize = 406;
const IDC_DOC_OUT_LBL: usize = 407;
const IDC_DOC_OUT_EDIT: usize = 408;
const IDC_DOC_OUT_BTN: usize = 409;
const IDC_DOC_CONVERT_BTN: usize = 410;
const IDC_DOC_RESULT_LBL: usize = 411;
const IDC_DOC_OPEN_FOLDER: usize = 412;
const IDC_DOC_OPEN_FILE: usize = 413;
const IDC_DOC_FORMAT_BADGE: usize = 414;
const IDC_DOC_BATCH_FILES_BTN: usize = 415;
const IDC_DOC_BATCH_FOLDER_BTN: usize = 416;

// Number to Words ("কথায় রূপান্তর") IDs
const IDC_KOTHAY_IN_LBL: usize = 501;
const IDC_KOTHAY_INPUT: usize = 502;
const IDC_KOTHAY_BTN_CONV: usize = 503;
const IDC_KOTHAY_PRESET_1: usize = 504;
const IDC_KOTHAY_PRESET_2: usize = 505;
const IDC_KOTHAY_PRESET_3: usize = 506;
const IDC_KOTHAY_PRESET_4: usize = 507;
const IDC_KOTHAY_BN_LBL: usize = 508;
const IDC_KOTHAY_BN_OUT: usize = 509;
const IDC_KOTHAY_BN_COPY: usize = 510;
const IDC_KOTHAY_EN_LBL: usize = 511;
const IDC_KOTHAY_EN_OUT: usize = 512;
const IDC_KOTHAY_EN_COPY: usize = 513;
const IDC_KOTHAY_HINT_LBL: usize = 514;
const IDC_KOTHAY_CHK_CURRENCY: usize = 515;

// Status Bar
const IDC_LABEL_STATUS: usize = 301;

// Global Handles
static mut CONVERTER_HWND: HWND = 0;
static mut CURRENT_TAB: usize = 0; // 0 = Text, 1 = Document/Batch, 2 = Kothay

// Fonts & Brushes
static mut FONT_TITLE: HFONT = 0;
static mut FONT_SUBTITLE: HFONT = 0;
static mut FONT_LABEL_BOLD: HFONT = 0;
static mut FONT_REGULAR: HFONT = 0;
static mut FONT_BTN: HFONT = 0;
static mut FONT_TEXT_BOX: HFONT = 0;
static mut BRUSH_BG: HBRUSH = 0;
static mut BRUSH_WHITE: HBRUSH = 0;

// Text HWNDs
static mut EDIT_U_HWND: HWND = 0;
static mut EDIT_A_HWND: HWND = 0;
static mut BTN_U2A_HWND: HWND = 0;
static mut BTN_A2U_HWND: HWND = 0;
static mut BTN_COPY_U_HWND: HWND = 0;
static mut BTN_COPY_A_HWND: HWND = 0;
static mut BTN_CLEAR_HWND: HWND = 0;
static mut BTN_BANGLISH_HWND: HWND = 0;
static mut BTN_DIGITS_HWND: HWND = 0;
static mut BTN_REPAIR_HWND: HWND = 0;
static mut BTN_SPELL_HWND: HWND = 0;
static mut LBL_U_HWND: HWND = 0;
static mut LBL_A_HWND: HWND = 0;
static mut LBL_U_STATS_HWND: HWND = 0;
static mut LBL_A_STATS_HWND: HWND = 0;

// Doc HWNDs
static mut DOC_SRC_LBL_HWND: HWND = 0;
static mut DOC_SRC_EDIT_HWND: HWND = 0;
static mut DOC_SRC_BTN_HWND: HWND = 0;
static mut DOC_BATCH_FILES_BTN_HWND: HWND = 0;
static mut DOC_BATCH_FOLDER_BTN_HWND: HWND = 0;
static mut DOC_DIR_LBL_HWND: HWND = 0;
static mut DOC_RADIO_A2U_HWND: HWND = 0;
static mut DOC_RADIO_U2A_HWND: HWND = 0;
static mut DOC_OUT_LBL_HWND: HWND = 0;
static mut DOC_OUT_EDIT_HWND: HWND = 0;
static mut DOC_OUT_BTN_HWND: HWND = 0;
static mut DOC_CONVERT_BTN_HWND: HWND = 0;
static mut DOC_RESULT_LBL_HWND: HWND = 0;
static mut DOC_OPEN_FOLDER_HWND: HWND = 0;
static mut DOC_OPEN_FILE_HWND: HWND = 0;
static mut DOC_FORMAT_BADGE_HWND: HWND = 0;

// Kothay HWNDs
static mut KOTHAY_IN_LBL_HWND: HWND = 0;
static mut KOTHAY_INPUT_HWND: HWND = 0;
static mut KOTHAY_BTN_CONV_HWND: HWND = 0;
static mut KOTHAY_PRESET1_HWND: HWND = 0;
static mut KOTHAY_PRESET2_HWND: HWND = 0;
static mut KOTHAY_PRESET3_HWND: HWND = 0;
static mut KOTHAY_PRESET4_HWND: HWND = 0;
static mut KOTHAY_BN_LBL_HWND: HWND = 0;
static mut KOTHAY_BN_OUT_HWND: HWND = 0;
static mut KOTHAY_BN_COPY_HWND: HWND = 0;
static mut KOTHAY_EN_LBL_HWND: HWND = 0;
static mut KOTHAY_EN_OUT_HWND: HWND = 0;
static mut KOTHAY_EN_COPY_HWND: HWND = 0;
static mut KOTHAY_HINT_LBL_HWND: HWND = 0;
static mut KOTHAY_CHK_CURRENCY_HWND: HWND = 0;

// Status HWND
static mut STATUS_HWND: HWND = 0;
static LAST_CONVERTED_OUTPUT: Mutex<Option<PathBuf>> = Mutex::new(None);

pub struct ConverterWindow;

impl ConverterWindow {
    pub fn open_standalone() {
        IS_STANDALONE.store(true, Ordering::SeqCst);
        Self::open();
    }

    pub fn open_kothay_tab() {
        Self::open();
        unsafe {
            if CONVERTER_HWND != 0 {
                switch_tab(2);
                InvalidateRect(CONVERTER_HWND, std::ptr::null(), 1);
            }
        }
    }

    pub fn reload_theme() {
        unsafe {
            if CONVERTER_HWND != 0 {
                let th = WinTheme::current();
                if BRUSH_BG != 0 {
                    DeleteObject(BRUSH_BG);
                }
                if BRUSH_WHITE != 0 {
                    DeleteObject(BRUSH_WHITE);
                }
                BRUSH_BG = CreateSolidBrush(th.bg);
                BRUSH_WHITE = CreateSolidBrush(th.surface);
                WinTheme::apply_dwm_titlebar(CONVERTER_HWND);
                InvalidateRect(CONVERTER_HWND, std::ptr::null(), TRUE);
            }
        }
    }

    pub fn open() {
        unsafe {
            if CONVERTER_HWND != 0 {
                ShowWindow(CONVERTER_HWND, SW_RESTORE);
                SetForegroundWindow(CONVERTER_HWND);
                return;
            }

            let hinst = GetModuleHandleW(std::ptr::null());
            let class_name = to_wide("BornomalaConverterClass");
            let th = WinTheme::current();
            let mut wc: WNDCLASSEXW = std::mem::zeroed();
            wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
            wc.lpfnWndProc = Some(converter_wnd_proc);
            wc.hInstance = hinst;
            wc.hIcon = WinTheme::app_icon_large();
            wc.hIconSm = WinTheme::app_icon_small();
            wc.hCursor = LoadCursorW(0, 32512 as *const u16);
            BRUSH_BG = CreateSolidBrush(th.bg);
            BRUSH_WHITE = CreateSolidBrush(th.surface);
            wc.hbrBackground = BRUSH_BG;
            wc.lpszClassName = class_name.as_ptr();

            RegisterClassExW(&wc);

            let font_name = to_wide("Nirmala UI");
            FONT_TITLE = CreateFontW(
                -17,
                0,
                0,
                0,
                FW_BOLD,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                0,
                0,
                CLEARTYPE_QUALITY,
                0,
                font_name.as_ptr(),
            );
            FONT_SUBTITLE = CreateFontW(
                -12,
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
                font_name.as_ptr(),
            );
            FONT_LABEL_BOLD = CreateFontW(
                -13,
                0,
                0,
                0,
                FW_BOLD,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                0,
                0,
                CLEARTYPE_QUALITY,
                0,
                font_name.as_ptr(),
            );
            FONT_REGULAR = CreateFontW(
                -13,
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
                font_name.as_ptr(),
            );
            FONT_BTN = CreateFontW(
                -12,
                0,
                0,
                0,
                FW_BOLD,
                0,
                0,
                0,
                DEFAULT_CHARSET,
                0,
                0,
                CLEARTYPE_QUALITY,
                0,
                font_name.as_ptr(),
            );
            FONT_TEXT_BOX = CreateFontW(
                -15,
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
                font_name.as_ptr(),
            );

            let screen_w = GetSystemMetrics(SM_CXSCREEN);
            let screen_h = GetSystemMetrics(SM_CYSCREEN);
            let x = (screen_w - CONV_WIDTH) / 2;
            let y = (screen_h - CONV_HEIGHT) / 2;

            let title = to_wide("বর্ণমালা রূপান্তরকারী — Bornomala Universal Converter");
            let hwnd = CreateWindowExW(
                0,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_POPUP | WS_MINIMIZEBOX | WS_SYSMENU | WS_CLIPCHILDREN | WS_VISIBLE,
                x,
                y,
                CONV_WIDTH,
                CONV_HEIGHT,
                0,
                0,
                hinst,
                std::ptr::null_mut(),
            );

            CONVERTER_HWND = hwnd;
            WinTheme::apply_custom_chrome(hwnd);
            ShowWindow(hwnd, SW_SHOW);
            SetForegroundWindow(hwnd);
        }
    }
}

unsafe extern "system" fn converter_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if let Some(res) = WinTheme::handle_chrome_message(hwnd, msg, wparam, lparam, 68, true) {
        return res;
    }

    match msg {
        WM_CREATE => {
            let hinst = GetModuleHandleW(std::ptr::null());
            let static_cls = to_wide("STATIC");
            let edit_cls = to_wide("EDIT");
            let btn_cls = to_wide("BUTTON");

            // -------------------------------------------------------------
            // Tabs Bar: Live Text | Document & Batch | Number to Words
            // -------------------------------------------------------------
            let btn_tab_text = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide("📝 টেক্সট রূপান্তর (Live)").as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON,
                20,
                80,
                196,
                34,
                hwnd,
                IDC_TAB_TEXT,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(btn_tab_text, WM_SETFONT, FONT_BTN as WPARAM, 1);

            let btn_tab_doc = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide("📄 নথি ও ব্যাচ রূপান্তর (DOCX/PDF/Folder)").as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON,
                224,
                80,
                314,
                34,
                hwnd,
                IDC_TAB_DOC,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(btn_tab_doc, WM_SETFONT, FONT_BTN as WPARAM, 1);

            let btn_tab_kothay = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide("🔢 কথায় রূপান্তর (Number to Words)").as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON,
                546,
                80,
                258,
                34,
                hwnd,
                IDC_TAB_KOTHAY,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(btn_tab_kothay, WM_SETFONT, FONT_BTN as WPARAM, 1);

            // -------------------------------------------------------------
            // TAB 1: TEXT CONVERSION CONTROLS
            // -------------------------------------------------------------
            let lbl_u = CreateWindowExW(
                0,
                static_cls.as_ptr(),
                to_wide("ইউনিকোড বাংলা টেক্সট (ওয়েব, অফিস, সামাজিক মাধ্যম):").as_ptr(),
                WS_CHILD | WS_VISIBLE,
                20,
                124,
                340,
                20,
                hwnd,
                IDC_LBL_U,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(lbl_u, WM_SETFONT, FONT_LABEL_BOLD as WPARAM, 1);
            LBL_U_HWND = lbl_u;

            let btn_repair = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide("🩺 অটো-ডিটেক্ট ও মেরামত").as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON,
                366,
                120,
                164,
                26,
                hwnd,
                IDC_BTN_AUTO_REPAIR,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(btn_repair, WM_SETFONT, FONT_BTN as WPARAM, 1);
            BTN_REPAIR_HWND = btn_repair;

            let btn_spell = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide("✓ বানান পরীক্ষা").as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON,
                536,
                120,
                128,
                26,
                hwnd,
                IDC_BTN_SPELLCHECK,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(btn_spell, WM_SETFONT, FONT_BTN as WPARAM, 1);
            BTN_SPELL_HWND = btn_spell;

            let btn_copy_u = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide("📋 ইউনিকোড কপি").as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON,
                670,
                120,
                134,
                26,
                hwnd,
                IDC_BTN_COPY_U,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(btn_copy_u, WM_SETFONT, FONT_BTN as WPARAM, 1);
            BTN_COPY_U_HWND = btn_copy_u;

            let edit_u = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                edit_cls.as_ptr(),
                std::ptr::null(),
                WS_CHILD
                    | WS_VISIBLE
                    | WS_VSCROLL
                    | WS_BORDER
                    | ES_MULTILINE
                    | ES_AUTOVSCROLL
                    | ES_WANTRETURN,
                20,
                146,
                784,
                136,
                hwnd,
                IDC_EDIT_UNICODE,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(edit_u, WM_SETFONT, FONT_TEXT_BOX as WPARAM, 1);
            EDIT_U_HWND = edit_u;

            let lbl_u_stats = CreateWindowExW(
                0,
                static_cls.as_ptr(),
                to_wide("শব্দ: 0 • অক্ষর: 0 (ফাঁকা ছাড়া: 0) • বাক্য: 0").as_ptr(),
                WS_CHILD | WS_VISIBLE,
                20,
                285,
                784,
                18,
                hwnd,
                IDC_LBL_U_STATS,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(lbl_u_stats, WM_SETFONT, FONT_SUBTITLE as WPARAM, 1);
            LBL_U_STATS_HWND = lbl_u_stats;

            // Center Actions Row (5 compact tools across x=20..804)
            let btn_u2a = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide("⬇ ইউনিকোড ➔ ANSI").as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_DEFPUSHBUTTON,
                20,
                308,
                175,
                34,
                hwnd,
                IDC_BTN_U2A,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(btn_u2a, WM_SETFONT, FONT_BTN as WPARAM, 1);
            BTN_U2A_HWND = btn_u2a;

            let btn_a2u = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide("⬆ ANSI ➔ ইউনিকোড").as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_DEFPUSHBUTTON,
                202,
                308,
                175,
                34,
                hwnd,
                IDC_BTN_A2U,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(btn_a2u, WM_SETFONT, FONT_BTN as WPARAM, 1);
            BTN_A2U_HWND = btn_a2u;

            let btn_banglish = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide("✨ Banglish ➔ বাংলা").as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON,
                384,
                308,
                165,
                34,
                hwnd,
                IDC_BTN_BANGLISH,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(btn_banglish, WM_SETFONT, FONT_BTN as WPARAM, 1);
            BTN_BANGLISH_HWND = btn_banglish;

            let btn_digits = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide("১২ ⇄ 12 সংখ্যা").as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON,
                556,
                308,
                128,
                34,
                hwnd,
                IDC_BTN_DIGITS,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(btn_digits, WM_SETFONT, FONT_BTN as WPARAM, 1);
            BTN_DIGITS_HWND = btn_digits;

            let btn_clr = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide("🗑 সব মুছুন").as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON,
                691,
                308,
                113,
                34,
                hwnd,
                IDC_BTN_CLEAR,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(btn_clr, WM_SETFONT, FONT_BTN as WPARAM, 1);
            BTN_CLEAR_HWND = btn_clr;

            // Bottom ANSI Section
            let lbl_a = CreateWindowExW(
                0,
                static_cls.as_ptr(),
                to_wide("বিজয় এএনএসআই টেক্সট (SutonnyMJ ANSI — প্রেস, প্রিন্ট, ফটোশপ, ইলাস্ট্রেটর):")
                    .as_ptr(),
                WS_CHILD | WS_VISIBLE,
                20,
                354,
                600,
                20,
                hwnd,
                IDC_LBL_A,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(lbl_a, WM_SETFONT, FONT_LABEL_BOLD as WPARAM, 1);
            LBL_A_HWND = lbl_a;

            let btn_copy_a = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide("📋 ANSI কপি").as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON,
                670,
                350,
                134,
                26,
                hwnd,
                IDC_BTN_COPY_A,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(btn_copy_a, WM_SETFONT, FONT_BTN as WPARAM, 1);
            BTN_COPY_A_HWND = btn_copy_a;

            let edit_a = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                edit_cls.as_ptr(),
                std::ptr::null(),
                WS_CHILD
                    | WS_VISIBLE
                    | WS_VSCROLL
                    | WS_BORDER
                    | ES_MULTILINE
                    | ES_AUTOVSCROLL
                    | ES_WANTRETURN,
                20,
                378,
                784,
                136,
                hwnd,
                IDC_EDIT_ANSI,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(edit_a, WM_SETFONT, FONT_TEXT_BOX as WPARAM, 1);
            EDIT_A_HWND = edit_a;

            let lbl_a_stats = CreateWindowExW(
                0,
                static_cls.as_ptr(),
                to_wide("শব্দ: 0 • অক্ষর: 0 (ফাঁকা ছাড়া: 0) • বাক্য: 0").as_ptr(),
                WS_CHILD | WS_VISIBLE,
                20,
                517,
                784,
                18,
                hwnd,
                IDC_LBL_A_STATS,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(lbl_a_stats, WM_SETFONT, FONT_SUBTITLE as WPARAM, 1);
            LBL_A_STATS_HWND = lbl_a_stats;

            // -------------------------------------------------------------
            // TAB 2: DOCUMENT & FILE CONVERSION CONTROLS (Initially Hidden)
            // -------------------------------------------------------------
            // 1. Source Document
            let doc_src_lbl = CreateWindowExW(
                0,
                static_cls.as_ptr(),
                to_wide(
                    "ধাপ ১: যে ফাইলটি রূপান্তর করতে চান তা নির্বাচন করুন (Word .docx, .doc, PDF বা .txt):",
                )
                .as_ptr(),
                WS_CHILD,
                20,
                126,
                640,
                20,
                hwnd,
                IDC_DOC_SRC_LBL,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(doc_src_lbl, WM_SETFONT, FONT_LABEL_BOLD as WPARAM, 1);
            DOC_SRC_LBL_HWND = doc_src_lbl;

            let doc_src_edit = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                edit_cls.as_ptr(),
                std::ptr::null(),
                WS_CHILD | WS_BORDER | ES_AUTOHSCROLL,
                20,
                150,
                386,
                32,
                hwnd,
                IDC_DOC_SRC_EDIT,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(doc_src_edit, WM_SETFONT, FONT_REGULAR as WPARAM, 1);
            DOC_SRC_EDIT_HWND = doc_src_edit;

            let doc_src_btn = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide("📄 একক ফাইল").as_ptr(),
                WS_CHILD | BS_PUSHBUTTON,
                414,
                149,
                122,
                34,
                hwnd,
                IDC_DOC_SRC_BTN,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(doc_src_btn, WM_SETFONT, FONT_BTN as WPARAM, 1);
            DOC_SRC_BTN_HWND = doc_src_btn;

            let doc_batch_files_btn = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide("📑 একাধিক ফাইল").as_ptr(),
                WS_CHILD | BS_PUSHBUTTON,
                542,
                149,
                130,
                34,
                hwnd,
                IDC_DOC_BATCH_FILES_BTN,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(doc_batch_files_btn, WM_SETFONT, FONT_BTN as WPARAM, 1);
            DOC_BATCH_FILES_BTN_HWND = doc_batch_files_btn;

            let doc_batch_folder_btn = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide("📁 ফোল্ডার ব্যাচ").as_ptr(),
                WS_CHILD | BS_PUSHBUTTON,
                678,
                149,
                126,
                34,
                hwnd,
                IDC_DOC_BATCH_FOLDER_BTN,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(doc_batch_folder_btn, WM_SETFONT, FONT_BTN as WPARAM, 1);
            DOC_BATCH_FOLDER_BTN_HWND = doc_batch_folder_btn;

            let doc_badge = CreateWindowExW(
                0,
                static_cls.as_ptr(),
                to_wide("ফরম্যাট / ব্যাচ কিউ: নির্বাচন করুন").as_ptr(),
                WS_CHILD,
                20,
                186,
                600,
                18,
                hwnd,
                IDC_DOC_FORMAT_BADGE,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(doc_badge, WM_SETFONT, FONT_SUBTITLE as WPARAM, 1);
            DOC_FORMAT_BADGE_HWND = doc_badge;

            // 2. Conversion Direction
            let doc_dir_lbl = CreateWindowExW(
                0,
                static_cls.as_ptr(),
                to_wide("ধাপ ২: রূপান্তরের দিক নির্ধারণ করুন:").as_ptr(),
                WS_CHILD,
                20,
                216,
                640,
                20,
                hwnd,
                IDC_DOC_DIR_LBL,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(doc_dir_lbl, WM_SETFONT, FONT_LABEL_BOLD as WPARAM, 1);
            DOC_DIR_LBL_HWND = doc_dir_lbl;

            let doc_radio_a2u = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide(
                    "বিজয় এএনএসআই (SutonnyMJ) ➔ ইউনিকোড (Unicode) [প্রস্তাবিত — পুরাতন ডক আধুনিকীকরণ]",
                )
                .as_ptr(),
                WS_CHILD | BS_AUTORADIOBUTTON,
                24,
                240,
                750,
                24,
                hwnd,
                IDC_DOC_RADIO_A2U,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(doc_radio_a2u, WM_SETFONT, FONT_REGULAR as WPARAM, 1);
            SendMessageW(doc_radio_a2u, BM_SETCHECK, BST_CHECKED as WPARAM, 0);
            DOC_RADIO_A2U_HWND = doc_radio_a2u;

            let doc_radio_u2a = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide(
                    "ইউনিকোড (Unicode) ➔ বিজয় এএনএসআই (SutonnyMJ) [প্রেস ও প্রিন্টিং ডিজাইনের জন্য]",
                )
                .as_ptr(),
                WS_CHILD | BS_AUTORADIOBUTTON,
                24,
                268,
                750,
                24,
                hwnd,
                IDC_DOC_RADIO_U2A,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(doc_radio_u2a, WM_SETFONT, FONT_REGULAR as WPARAM, 1);
            DOC_RADIO_U2A_HWND = doc_radio_u2a;

            // 3. Destination Output File
            let doc_out_lbl = CreateWindowExW(
                0,
                static_cls.as_ptr(),
                to_wide("ধাপ ৩: রূপান্তরিত ফাইল সংরক্ষণের গন্তব্য (Output File):").as_ptr(),
                WS_CHILD,
                20,
                304,
                640,
                20,
                hwnd,
                IDC_DOC_OUT_LBL,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(doc_out_lbl, WM_SETFONT, FONT_LABEL_BOLD as WPARAM, 1);
            DOC_OUT_LBL_HWND = doc_out_lbl;

            let doc_out_edit = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                edit_cls.as_ptr(),
                std::ptr::null(),
                WS_CHILD | WS_BORDER | ES_AUTOHSCROLL,
                20,
                328,
                620,
                32,
                hwnd,
                IDC_DOC_OUT_EDIT,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(doc_out_edit, WM_SETFONT, FONT_REGULAR as WPARAM, 1);
            DOC_OUT_EDIT_HWND = doc_out_edit;

            let doc_out_btn = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide("📁 গন্তব্য ব্রাউজ").as_ptr(),
                WS_CHILD | BS_PUSHBUTTON,
                648,
                327,
                156,
                34,
                hwnd,
                IDC_DOC_OUT_BTN,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(doc_out_btn, WM_SETFONT, FONT_BTN as WPARAM, 1);
            DOC_OUT_BTN_HWND = doc_out_btn;

            // 4. Hero Convert Button
            let doc_convert_btn = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide("⚡ নথি রূপান্তর করুন (Convert Document Now)").as_ptr(),
                WS_CHILD | BS_DEFPUSHBUTTON,
                20,
                376,
                784,
                42,
                hwnd,
                IDC_DOC_CONVERT_BTN,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(doc_convert_btn, WM_SETFONT, FONT_TITLE as WPARAM, 1);
            DOC_CONVERT_BTN_HWND = doc_convert_btn;

            // 5. Result Card & Direct Action Buttons
            let doc_result_lbl = CreateWindowExW(
                0, static_cls.as_ptr(),
                to_wide("নথি নির্বাচন করে 'নথি রূপান্তর করুন' বাটনে চাপুন। মূল লেআউট, টেবিল ও ডিজাইন সম্পূর্ণ অপরিবর্তিত থাকবে।").as_ptr(),
                WS_CHILD, 20, 434, 784, 46, hwnd, IDC_DOC_RESULT_LBL, hinst, std::ptr::null_mut(),
            );
            SendMessageW(doc_result_lbl, WM_SETFONT, FONT_REGULAR as WPARAM, 1);
            DOC_RESULT_LBL_HWND = doc_result_lbl;

            let doc_open_folder = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide("📂 ফোল্ডার খুলুন (Open Folder)").as_ptr(),
                WS_CHILD | BS_PUSHBUTTON,
                20,
                486,
                220,
                34,
                hwnd,
                IDC_DOC_OPEN_FOLDER,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(doc_open_folder, WM_SETFONT, FONT_BTN as WPARAM, 1);
            EnableWindow(doc_open_folder, 0);
            DOC_OPEN_FOLDER_HWND = doc_open_folder;

            let doc_open_file = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide("📄 ফাইলটি খুলুন (Open File)").as_ptr(),
                WS_CHILD | BS_PUSHBUTTON,
                250,
                486,
                220,
                34,
                hwnd,
                IDC_DOC_OPEN_FILE,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(doc_open_file, WM_SETFONT, FONT_BTN as WPARAM, 1);
            EnableWindow(doc_open_file, 0);
            DOC_OPEN_FILE_HWND = doc_open_file;

            // -------------------------------------------------------------
            // TAB 3: NUMBER TO WORDS ("কথায় রূপান্তর") CONTROLS (Initially Hidden)
            // -------------------------------------------------------------
            let k_in_lbl = CreateWindowExW(
                0,
                static_cls.as_ptr(),
                to_wide("সংখ্যা লিখুন (বাংলা ১২৫০.৫০ অথবা ইংরেজি 1250.50 — কমা ও ৳ গ্রহণযোগ্য):").as_ptr(),
                WS_CHILD,
                20,
                130,
                780,
                22,
                hwnd,
                IDC_KOTHAY_IN_LBL,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(k_in_lbl, WM_SETFONT, FONT_LABEL_BOLD as WPARAM, 1);
            KOTHAY_IN_LBL_HWND = k_in_lbl;

            let k_input = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                edit_cls.as_ptr(),
                to_wide("420").as_ptr(),
                WS_CHILD | WS_BORDER | ES_AUTOHSCROLL,
                20,
                156,
                590,
                36,
                hwnd,
                IDC_KOTHAY_INPUT,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(k_input, WM_SETFONT, FONT_TEXT_BOX as WPARAM, 1);
            KOTHAY_INPUT_HWND = k_input;

            let k_btn_conv = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide("✨ কথায় রূপান্তর করুন").as_ptr(),
                WS_CHILD | BS_DEFPUSHBUTTON,
                620,
                155,
                184,
                38,
                hwnd,
                IDC_KOTHAY_BTN_CONV,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(k_btn_conv, WM_SETFONT, FONT_BTN as WPARAM, 1);
            KOTHAY_BTN_CONV_HWND = k_btn_conv;

            let mk_preset = |x: i32, text: &str, id: usize| -> HWND {
                let b = CreateWindowExW(
                    0,
                    btn_cls.as_ptr(),
                    to_wide(text).as_ptr(),
                    WS_CHILD | BS_PUSHBUTTON,
                    x,
                    202,
                    124,
                    28,
                    hwnd,
                    id,
                    hinst,
                    std::ptr::null_mut(),
                );
                SendMessageW(b, WM_SETFONT, FONT_BTN as WPARAM, 1);
                b
            };
            KOTHAY_PRESET1_HWND = mk_preset(20, "১,০০০", IDC_KOTHAY_PRESET_1);
            KOTHAY_PRESET2_HWND = mk_preset(150, "৫০,০০০", IDC_KOTHAY_PRESET_2);
            KOTHAY_PRESET3_HWND = mk_preset(280, "420", IDC_KOTHAY_PRESET_3);
            KOTHAY_PRESET4_HWND = mk_preset(410, "১২,৩৪,৫৬৭.৭৫", IDC_KOTHAY_PRESET_4);

            let k_chk_curr = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide("টাকা ও মাত্র যোগ করুন (Cheque)").as_ptr(),
                WS_CHILD | BS_AUTOCHECKBOX,
                548,
                202,
                256,
                28,
                hwnd,
                IDC_KOTHAY_CHK_CURRENCY,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(k_chk_curr, WM_SETFONT, FONT_BTN as WPARAM, 1);
            KOTHAY_CHK_CURRENCY_HWND = k_chk_curr;

            let k_bn_lbl = CreateWindowExW(
                0,
                static_cls.as_ptr(),
                to_wide("বাংলায় কথায় (Official Bangla Words — চেক ও সরকারি নথির উপযোগী):").as_ptr(),
                WS_CHILD,
                20,
                246,
                600,
                22,
                hwnd,
                IDC_KOTHAY_BN_LBL,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(k_bn_lbl, WM_SETFONT, FONT_LABEL_BOLD as WPARAM, 1);
            KOTHAY_BN_LBL_HWND = k_bn_lbl;

            let k_bn_copy = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide("📋 বাংলা কপি").as_ptr(),
                WS_CHILD | BS_PUSHBUTTON,
                670,
                242,
                134,
                28,
                hwnd,
                IDC_KOTHAY_BN_COPY,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(k_bn_copy, WM_SETFONT, FONT_BTN as WPARAM, 1);
            KOTHAY_BN_COPY_HWND = k_bn_copy;

            let k_bn_out = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                edit_cls.as_ptr(),
                std::ptr::null(),
                WS_CHILD | WS_VSCROLL | WS_BORDER | ES_MULTILINE | ES_AUTOVSCROLL | ES_READONLY,
                20,
                274,
                784,
                96,
                hwnd,
                IDC_KOTHAY_BN_OUT,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(k_bn_out, WM_SETFONT, FONT_TEXT_BOX as WPARAM, 1);
            KOTHAY_BN_OUT_HWND = k_bn_out;

            let k_en_lbl = CreateWindowExW(
                0,
                static_cls.as_ptr(),
                to_wide("ইংরেজিতে কথায় (Formal English Cheque / Legal Words):").as_ptr(),
                WS_CHILD,
                20,
                386,
                600,
                22,
                hwnd,
                IDC_KOTHAY_EN_LBL,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(k_en_lbl, WM_SETFONT, FONT_LABEL_BOLD as WPARAM, 1);
            KOTHAY_EN_LBL_HWND = k_en_lbl;

            let k_en_copy = CreateWindowExW(
                0,
                btn_cls.as_ptr(),
                to_wide("📋 English Copy").as_ptr(),
                WS_CHILD | BS_PUSHBUTTON,
                670,
                382,
                134,
                28,
                hwnd,
                IDC_KOTHAY_EN_COPY,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(k_en_copy, WM_SETFONT, FONT_BTN as WPARAM, 1);
            KOTHAY_EN_COPY_HWND = k_en_copy;

            let k_en_out = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                edit_cls.as_ptr(),
                std::ptr::null(),
                WS_CHILD | WS_VSCROLL | WS_BORDER | ES_MULTILINE | ES_AUTOVSCROLL | ES_READONLY,
                20,
                414,
                784,
                96,
                hwnd,
                IDC_KOTHAY_EN_OUT,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(k_en_out, WM_SETFONT, FONT_TEXT_BOX as WPARAM, 1);
            KOTHAY_EN_OUT_HWND = k_en_out;

            let cfg_snap = AppConfig::load();
            let k_hint_txt = format!(
                "💡 শর্টকাট টিপস: যেকোনো অ্যাপে সংখ্যা লিখে বা সিলেক্ট করে {} চাপলে ইংরেজি সংখ্যা ➔ ইংরেজি কথা ('Four Hundred Twenty') ও বাংলা সংখ্যা ➔ বাংলা কথা ('চারশত বিশ') হবে! | ক্যালকুলেটর: 125*8{} + Enter",
                cfg_snap.hotkey_kothay_inline,
                cfg_snap.calculator_inline_trigger
            );
            let k_hint = CreateWindowExW(
                0,
                static_cls.as_ptr(),
                to_wide(&k_hint_txt).as_ptr(),
                WS_CHILD,
                20,
                528,
                784,
                56,
                hwnd,
                IDC_KOTHAY_HINT_LBL,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(k_hint, WM_SETFONT, FONT_REGULAR as WPARAM, 1);
            KOTHAY_HINT_LBL_HWND = k_hint;
            update_kothay_preview();
            update_text_stats();

            // -------------------------------------------------------------
            // BOTTOM STATUS BAR
            // -------------------------------------------------------------
            let status_text = to_wide(
                "প্রস্তুত (Ready) | ১০০% অফলাইন ও নিরাপদ | Ruposhi Open Labs — Lead: Ryan Shelby",
            );
            let lbl_status = CreateWindowExW(
                0,
                static_cls.as_ptr(),
                status_text.as_ptr(),
                WS_CHILD | WS_VISIBLE,
                20,
                642,
                784,
                24,
                hwnd,
                IDC_LABEL_STATUS,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(lbl_status, WM_SETFONT, FONT_SUBTITLE as WPARAM, 1);
            STATUS_HWND = lbl_status;

            switch_tab(0);

            0
        }

        WM_BATCH_PROGRESS => {
            let msg = BATCH_STATUS_MSG
                .lock()
                .map(|g| g.clone())
                .unwrap_or_default();
            if !msg.is_empty() {
                SetWindowTextW(STATUS_HWND, to_wide(&msg).as_ptr());
                SetWindowTextW(DOC_RESULT_LBL_HWND, to_wide(&msg).as_ptr());
            }
            0
        }

        WM_BATCH_DONE => {
            let msg = BATCH_STATUS_MSG
                .lock()
                .map(|g| g.clone())
                .unwrap_or_default();
            SetWindowTextW(DOC_RESULT_LBL_HWND, to_wide(&msg).as_ptr());
            SetWindowTextW(
                STATUS_HWND,
                to_wide("ব্যাচ রূপান্তর সম্পন্ন হয়েছে!").as_ptr(),
            );
            EnableWindow(DOC_CONVERT_BTN_HWND, 1);
            if LAST_CONVERTED_OUTPUT
                .lock()
                .map(|g| g.is_some())
                .unwrap_or(false)
            {
                EnableWindow(DOC_OPEN_FOLDER_HWND, 1);
                EnableWindow(DOC_OPEN_FILE_HWND, 1);
            }
            0
        }

        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            let th = WinTheme::current();

            let color_green = th.header_bg;
            let color_red = th.accent_red;
            let color_parchment = th.bg;
            let color_gold = rgb(245, 197, 24);

            let mut client_rc: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut client_rc);
            let w = client_rc.right - client_rc.left;
            let h = client_rc.bottom - client_rc.top;

            let mem_dc = CreateCompatibleDC(hdc);
            let mem_bmp = CreateCompatibleBitmap(hdc, w, h);
            let old_bmp = SelectObject(mem_dc, mem_bmp);

            // 1. Heritage Parchment Background
            let bg_brush = CreateSolidBrush(color_parchment);
            FillRect(mem_dc, &client_rc, bg_brush);
            DeleteObject(bg_brush);

            // 2. Bangladesh Forest Green Header Banner
            let header_brush = CreateSolidBrush(color_green);
            let header_rc = RECT {
                left: 0,
                top: 0,
                right: w,
                bottom: 68,
            };
            FillRect(mem_dc, &header_rc, header_brush);
            DeleteObject(header_brush);

            // 3. Crimson Red Emblem Circle behind "ব"
            let red_brush = CreateSolidBrush(color_red);
            let red_pen = CreatePen(PS_SOLID, 1, color_red);
            let old_brush = SelectObject(mem_dc, red_brush);
            let old_pen = SelectObject(mem_dc, red_pen);
            Ellipse(mem_dc, 20, 10, 68, 58);
            SelectObject(mem_dc, old_brush);
            SelectObject(mem_dc, old_pen);
            DeleteObject(red_brush);
            DeleteObject(red_pen);

            // "ব" glyph inside circle
            SetBkMode(mem_dc, 1);
            SetTextColor(mem_dc, rgb(255, 255, 255));
            SelectObject(mem_dc, FONT_TITLE);
            let logo_txt = to_wide("ব");
            let mut logo_rc = RECT {
                left: 20,
                top: 12,
                right: 68,
                bottom: 56,
            };
            DrawTextW(
                mem_dc,
                logo_txt.as_ptr(),
                -1,
                &mut logo_rc,
                DT_CENTER | DT_VCENTER | DT_SINGLELINE,
            );

            // Title & Subtitle text in header
            SetTextColor(mem_dc, rgb(255, 255, 255));
            let title_txt = to_wide("বর্ণমালা রূপান্তরকারী — Bornomala Universal Converter");
            let mut title_rc = RECT {
                left: 80,
                top: 12,
                right: w - 96,
                bottom: 36,
            };
            DrawTextW(
                mem_dc,
                title_txt.as_ptr(),
                -1,
                &mut title_rc,
                DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS,
            );

            SetTextColor(mem_dc, color_gold);
            SelectObject(mem_dc, FONT_SUBTITLE);
            let sub_txt = to_wide("ইউনিকোড ⇄ বিজয় ANSI • ব্যাচ ডকুমেন্ট (DOCX/DOC/PDF/TXT) • কথায় রূপান্তর (Number to Words)");
            let mut sub_rc = RECT {
                left: 80,
                top: 38,
                right: w - 96,
                bottom: 58,
            };
            DrawTextW(
                mem_dc,
                sub_txt.as_ptr(),
                -1,
                &mut sub_rc,
                DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS,
            );

            // 4. Subtle line separator above status bar
            let line_pen = CreatePen(PS_SOLID, 1, th.border);
            let old_lp = SelectObject(mem_dc, line_pen);
            MoveToEx(mem_dc, 20, 634, std::ptr::null_mut());
            LineTo(mem_dc, w - 20, 634);
            SelectObject(mem_dc, old_lp);
            DeleteObject(line_pen);

            WinTheme::draw_chrome_buttons(mem_dc, hwnd, w, true, &th);
            WinTheme::draw_window_border(mem_dc, w, h, &th);

            // Copy to screen DC
            BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);

            SelectObject(mem_dc, old_bmp);
            DeleteObject(mem_bmp);
            DeleteDC(mem_dc);
            EndPaint(hwnd, &ps);
            0
        }

        WM_CTLCOLORSTATIC => {
            let th = WinTheme::current();
            let hdc_ctl = wparam as HDC;
            SetBkMode(hdc_ctl, 1); // TRANSPARENT
            SetTextColor(hdc_ctl, if th.is_dark { th.text } else { rgb(6, 106, 74) });
            BRUSH_BG as LRESULT
        }

        WM_CTLCOLOREDIT => {
            let th = WinTheme::current();
            let hdc_ctl = wparam as HDC;
            SetBkColor(hdc_ctl, th.surface);
            SetTextColor(hdc_ctl, th.text);
            BRUSH_WHITE as LRESULT
        }

        WM_CTLCOLORBTN => BRUSH_BG as LRESULT,

        WM_COMMAND => {
            let id = wparam & 0xFFFF;
            let code = (wparam >> 16) & 0xFFFF;
            match id {
                IDC_TAB_TEXT => {
                    switch_tab(0);
                    InvalidateRect(hwnd, std::ptr::null(), 1);
                }

                IDC_TAB_DOC => {
                    switch_tab(1);
                    InvalidateRect(hwnd, std::ptr::null(), 1);
                }

                IDC_TAB_KOTHAY => {
                    switch_tab(2);
                    update_kothay_preview();
                    InvalidateRect(hwnd, std::ptr::null(), 1);
                }

                IDC_KOTHAY_INPUT => {
                    if code == EN_CHANGE {
                        update_kothay_preview();
                    }
                }

                IDC_EDIT_UNICODE | IDC_EDIT_ANSI => {
                    if code == EN_CHANGE {
                        update_text_stats();
                    }
                }

                IDC_KOTHAY_BTN_CONV | IDC_KOTHAY_CHK_CURRENCY => {
                    update_kothay_preview();
                }

                IDC_KOTHAY_PRESET_1 => {
                    set_edit_text(KOTHAY_INPUT_HWND, "১০০০");
                    update_kothay_preview();
                }

                IDC_KOTHAY_PRESET_2 => {
                    set_edit_text(KOTHAY_INPUT_HWND, "৫০০০০");
                    update_kothay_preview();
                }

                IDC_KOTHAY_PRESET_3 => {
                    set_edit_text(KOTHAY_INPUT_HWND, "420");
                    update_kothay_preview();
                }

                IDC_KOTHAY_PRESET_4 => {
                    set_edit_text(KOTHAY_INPUT_HWND, "১২৩৪৫৬৭.৭৫");
                    update_kothay_preview();
                }

                IDC_KOTHAY_BN_COPY => {
                    let txt = get_edit_text(KOTHAY_BN_OUT_HWND);
                    let _ = write_clipboard_text(hwnd, &txt);
                    SetWindowTextW(
                        STATUS_HWND,
                        to_wide("বাংলা কথায় রূপান্তর ক্লিপবোর্ডে কপি হয়েছে।").as_ptr(),
                    );
                }

                IDC_KOTHAY_EN_COPY => {
                    let txt = get_edit_text(KOTHAY_EN_OUT_HWND);
                    let _ = write_clipboard_text(hwnd, &txt);
                    SetWindowTextW(
                        STATUS_HWND,
                        to_wide("English words copied to clipboard.").as_ptr(),
                    );
                }

                IDC_BTN_U2A => {
                    let unicode_text = get_edit_text(EDIT_U_HWND);
                    let conv = BanglaConverter::new();
                    let (ansi_result, _) = conv.unicode_to_ansi(&unicode_text);
                    set_edit_text(EDIT_A_HWND, &ansi_result);
                    update_text_stats();

                    let status = format!(
                        "সফলভাবে ইউনিকোড থেকে বিজয় ANSI রূপান্তর সম্পন্ন ({} অক্ষর)।",
                        ansi_result.chars().count()
                    );
                    SetWindowTextW(STATUS_HWND, to_wide(&status).as_ptr());
                }

                IDC_BTN_A2U => {
                    let ansi_text = get_edit_text(EDIT_A_HWND);
                    let conv = BanglaConverter::new();
                    let unicode_result = conv.ansi_to_unicode(&ansi_text);
                    set_edit_text(EDIT_U_HWND, &unicode_result);
                    update_text_stats();

                    let status = format!(
                        "সফলভাবে বিজয় ANSI থেকে ইউনিকোড রূপান্তর সম্পন্ন ({} অক্ষর)।",
                        unicode_result.chars().count()
                    );
                    SetWindowTextW(STATUS_HWND, to_wide(&status).as_ptr());
                }

                IDC_BTN_BANGLISH => {
                    let unicode_text = get_edit_text(EDIT_U_HWND);
                    let cfg = AppConfig::load();
                    let mut eng = BornomalaEngine::new(InputScheme::Phonetic);
                    eng.apply_config(&cfg);
                    let converted = eng.convert_banglish_to_bangla(&unicode_text);
                    set_edit_text(EDIT_U_HWND, &converted);
                    update_text_stats();

                    let status = format!(
                        "Banglish থেকে বাংলা ইউনিকোডে রূপান্তর সম্পন্ন ({} অক্ষর)।",
                        converted.chars().count()
                    );
                    SetWindowTextW(STATUS_HWND, to_wide(&status).as_ptr());
                }

                IDC_BTN_DIGITS => {
                    let unicode_text = get_edit_text(EDIT_U_HWND);
                    let toggled = convert_digits_smart(&unicode_text);
                    set_edit_text(EDIT_U_HWND, &toggled);
                    update_text_stats();
                    SetWindowTextW(
                        STATUS_HWND,
                        to_wide("সংখ্যার ধরন (০-৯ ⇄ 0-9) পরিবর্তন করা হয়েছে।").as_ptr(),
                    );
                }

                IDC_BTN_AUTO_REPAIR => {
                    let mut src_text = get_edit_text(EDIT_U_HWND);
                    if src_text.trim().is_empty() {
                        src_text = get_edit_text(EDIT_A_HWND);
                    }
                    let conv = BanglaConverter::new();
                    let report = conv.detect_and_repair_text(&src_text);
                    if report.source == TextEncodingSource::EmptyOrAscii {
                        SetWindowTextW(
                            STATUS_HWND,
                            to_wide("মেরামতের মতো ভাঙা বাংলা ইউনিকোড বা Bijoy ANSI পাওয়া যায়নি।").as_ptr(),
                        );
                    } else if report.source == TextEncodingSource::UnicodeClean {
                        SetWindowTextW(
                            STATUS_HWND,
                            to_wide("✓ টেক্সট ইতিমধ্যেই সঠিক ইউনিকোড বাংলায় রয়েছে।").as_ptr(),
                        );
                    } else {
                        set_edit_text(EDIT_U_HWND, &report.output);
                        update_text_stats();
                        let summary = if report.issues_fixed.is_empty() {
                            "ভাঙা বাংলা এনকোডিং মেরামত সম্পন্ন হয়েছে।".to_string()
                        } else {
                            format!("✓ মেরামত সম্পন্ন: {}", report.issues_fixed.join(" • "))
                        };
                        SetWindowTextW(STATUS_HWND, to_wide(&summary).as_ptr());
                    }
                }

                IDC_BTN_SPELLCHECK => {
                    let unicode_text = get_edit_text(EDIT_U_HWND);
                    if unicode_text.trim().is_empty() {
                        SetWindowTextW(
                            STATUS_HWND,
                            to_wide("বানান পরীক্ষার জন্য উপরের ইউনিকোড বক্সে বাংলা টেক্সট লিখুন বা পেস্ট করুন।").as_ptr(),
                        );
                        return 0;
                    }
                    let checker = BanglaSpellchecker::new();
                    let report = checker.check_text(&unicode_text, 4);
                    if report.misspelled.is_empty() {
                        let status = format!(
                            "✓ বানান পরীক্ষা সম্পন্ন: {}টি বাংলা শব্দের মধ্যে কোনো ভুল পাওয়া যায়নি।",
                            report.total_bangla_words
                        );
                        SetWindowTextW(STATUS_HWND, to_wide(&status).as_ptr());
                        MessageBoxW(
                            hwnd,
                            to_wide(&status).as_ptr(),
                            to_wide("বাংলা বানান পরীক্ষক").as_ptr(),
                            0x0000_0040, // MB_OK | MB_ICONINFORMATION
                        );
                    } else {
                        let mut msg = format!(
                            "মোট {}টি শব্দে সম্ভাব্য বানান ত্রুটি পাওয়া গেছে:\n\n",
                            report.misspelled.len()
                        );
                        for m in report.misspelled.iter().take(10) {
                            let sug_txt = if m.suggestions.is_empty() {
                                "(অভিধানে প্রস্তাবনা নেই)".to_string()
                            } else {
                                m.suggestions.join(", ")
                            };
                            msg.push_str(&format!("• {}  ➔  {}\n", m.word, sug_txt));
                        }
                        if report.misspelled.len() > 10 {
                            msg.push_str(&format!("\n... এবং আরও {}টি শব্দ।\n", report.misspelled.len() - 10));
                        }
                        if let Some((fixed, count)) = checker.fix_text_inline(&unicode_text) {
                            msg.push_str(&format!(
                                "\nসবচেয়ে উপযুক্ত {}টি সংশোধন স্বয়ংক্রিয়ভাবে প্রয়োগ করবেন?",
                                count
                            ));
                            let res = MessageBoxW(
                                hwnd,
                                to_wide(&msg).as_ptr(),
                                to_wide("বাংলা বানান পরীক্ষক").as_ptr(),
                                0x0000_0024, // MB_YESNO | MB_ICONQUESTION
                            );
                            if res == 6 { // IDYES
                                set_edit_text(EDIT_U_HWND, &fixed);
                                update_text_stats();
                                let st = format!("✓ {}টি শব্দের বানান স্বয়ংক্রিয়ভাবে ঠিক করা হয়েছে।", count);
                                SetWindowTextW(STATUS_HWND, to_wide(&st).as_ptr());
                            } else {
                                let st = format!("বানান পরীক্ষা: {}টি শব্দের জন্য পরামর্শ পাওয়া গেছে।", report.misspelled.len());
                                SetWindowTextW(STATUS_HWND, to_wide(&st).as_ptr());
                            }
                        } else {
                            MessageBoxW(
                                hwnd,
                                to_wide(&msg).as_ptr(),
                                to_wide("বাংলা বানান পরীক্ষক").as_ptr(),
                                0x0000_0040, // MB_OK | MB_ICONINFORMATION
                            );
                        }
                    }
                }

                IDC_BTN_COPY_U => {
                    let text = get_edit_text(EDIT_U_HWND);
                    set_clipboard_text(hwnd, &text);
                    SetWindowTextW(
                        STATUS_HWND,
                        to_wide("ইউনিকোড টেক্সট ক্লিপবোর্ডে কপি করা হয়েছে।").as_ptr(),
                    );
                }

                IDC_BTN_COPY_A => {
                    let text = get_edit_text(EDIT_A_HWND);
                    set_clipboard_text(hwnd, &text);
                    SetWindowTextW(
                        STATUS_HWND,
                        to_wide("ANSI টেক্সট ক্লিপবোর্ডে কপি করা হয়েছে।").as_ptr(),
                    );
                }

                IDC_BTN_CLEAR => {
                    let empty = to_wide("");
                    SetWindowTextW(EDIT_U_HWND, empty.as_ptr());
                    SetWindowTextW(EDIT_A_HWND, empty.as_ptr());
                    update_text_stats();
                    SetWindowTextW(
                        STATUS_HWND,
                        to_wide("উভয় টেক্সট বক্স মুছে ফেলা হয়েছে।").as_ptr(),
                    );
                }

                IDC_DOC_SRC_BTN => {
                    if let Some(path) = prompt_open_document(hwnd) {
                        if let Ok(mut q) = BATCH_QUEUE.lock() {
                            q.clear();
                        }
                        set_edit_text(DOC_SRC_EDIT_HWND, &path.to_string_lossy());

                        let fmt = DocumentFormat::from_path(&path);
                        let badge_text = format!("ফরম্যাট: {}", fmt.display_name());
                        SetWindowTextW(DOC_FORMAT_BADGE_HWND, to_wide(&badge_text).as_ptr());

                        // Auto-suggest target output path
                        let is_a2u =
                            SendMessageW(DOC_RADIO_A2U_HWND, BM_GETCHECK, 0, 0) == BST_CHECKED;
                        let dir = if is_a2u {
                            ConversionDirection::AnsiToUnicode
                        } else {
                            ConversionDirection::UnicodeToAnsi
                        };
                        let out_path = default_output_path(&path, dir);
                        set_edit_text(DOC_OUT_EDIT_HWND, &out_path.to_string_lossy());

                        let msg = format!(
                            "ফাইল নির্বাচিত: {}",
                            path.file_name().unwrap_or_default().to_string_lossy()
                        );
                        SetWindowTextW(STATUS_HWND, to_wide(&msg).as_ptr());
                    }
                }

                IDC_DOC_BATCH_FILES_BTN => {
                    let files = prompt_open_multi_documents(hwnd);
                    if !files.is_empty() {
                        let count = files.len();
                        let summary = format!("[ব্যাচ: {} টি ফাইল নির্বাচিত]", count);
                        set_edit_text(DOC_SRC_EDIT_HWND, &summary);
                        if let Some(parent) = files[0].parent() {
                            set_edit_text(DOC_OUT_EDIT_HWND, &parent.to_string_lossy());
                        }
                        if let Ok(mut q) = BATCH_QUEUE.lock() {
                            *q = files;
                        }
                        let badge = format!("ব্যাচ কিউ: {} টি ফাইল প্রস্তুত (DOCX/DOC/PDF/TXT)", count);
                        SetWindowTextW(DOC_FORMAT_BADGE_HWND, to_wide(&badge).as_ptr());
                        SetWindowTextW(STATUS_HWND, to_wide(&badge).as_ptr());
                    }
                }

                IDC_DOC_BATCH_FOLDER_BTN => {
                    if let Some(folder) = prompt_select_folder(hwnd) {
                        let files = discover_convertible_files(&folder, false);
                        let count = files.len();
                        if count == 0 {
                            SetWindowTextW(
                                DOC_FORMAT_BADGE_HWND,
                                to_wide("নির্বাচিত ফোল্ডারে রূপান্তরযোগ্য (.docx/.doc/.pdf/.txt) ফাইল পাওয়া যায়নি।").as_ptr(),
                            );
                        } else {
                            set_edit_text(DOC_SRC_EDIT_HWND, &folder.to_string_lossy());
                            let out_folder = folder.join("Bornomala_Converted");
                            set_edit_text(DOC_OUT_EDIT_HWND, &out_folder.to_string_lossy());
                            if let Ok(mut q) = BATCH_QUEUE.lock() {
                                *q = files;
                            }
                            let badge = format!("ফোল্ডার ব্যাচ: {} টি ফাইল পাওয়া গেছে", count);
                            SetWindowTextW(DOC_FORMAT_BADGE_HWND, to_wide(&badge).as_ptr());
                            SetWindowTextW(STATUS_HWND, to_wide(&badge).as_ptr());
                        }
                    }
                }

                IDC_DOC_OUT_BTN => {
                    let queue_nonempty = BATCH_QUEUE.lock().map(|q| !q.is_empty()).unwrap_or(false);
                    if queue_nonempty {
                        if let Some(dir) = prompt_select_folder(hwnd) {
                            set_edit_text(DOC_OUT_EDIT_HWND, &dir.to_string_lossy());
                        }
                    } else {
                        let curr_src = get_edit_text(DOC_SRC_EDIT_HWND);
                        let filter_ext = Path::new(&curr_src)
                            .extension()
                            .and_then(|s| s.to_str())
                            .unwrap_or("docx");
                        if let Some(path) = prompt_save_document(hwnd, filter_ext) {
                            set_edit_text(DOC_OUT_EDIT_HWND, &path.to_string_lossy());
                        }
                    }
                }

                IDC_DOC_CONVERT_BTN => {
                    if BATCH_RUNNING.load(Ordering::SeqCst) {
                        return 0;
                    }
                    let is_a2u = SendMessageW(DOC_RADIO_A2U_HWND, BM_GETCHECK, 0, 0) == BST_CHECKED;
                    let direction = if is_a2u {
                        ConversionDirection::AnsiToUnicode
                    } else {
                        ConversionDirection::UnicodeToAnsi
                    };

                    let queued_files = BATCH_QUEUE.lock().map(|q| q.clone()).unwrap_or_default();
                    if !queued_files.is_empty() {
                        let out_dir_str = get_edit_text(DOC_OUT_EDIT_HWND);
                        let out_dir_opt = if out_dir_str.trim().is_empty() {
                            None
                        } else {
                            Some(PathBuf::from(out_dir_str.trim()))
                        };
                        BATCH_RUNNING.store(true, Ordering::SeqCst);
                        EnableWindow(DOC_CONVERT_BTN_HWND, 0);
                        SetWindowTextW(
                            DOC_RESULT_LBL_HWND,
                            to_wide("ব্যাচ রূপান্তর শুরু হচ্ছে...").as_ptr(),
                        );

                        std::thread::spawn(move || {
                            let results = convert_batch(
                                &queued_files,
                                out_dir_opt.as_deref(),
                                direction,
                                |done, total, p| {
                                    let fname = p.file_name().unwrap_or_default().to_string_lossy();
                                    let s = format!(
                                        "প্রক্রিয়াধীন: {}/{} — {}",
                                        done, total, fname
                                    );
                                    if let Ok(mut g) = BATCH_STATUS_MSG.lock() {
                                        *g = s;
                                    }
                                    if CONVERTER_HWND != 0 {
                                        PostMessageW(CONVERTER_HWND, WM_BATCH_PROGRESS, 0, 0);
                                    }
                                },
                            );

                            let mut ok_count = 0usize;
                            let mut err_count = 0usize;
                            let mut first_out: Option<PathBuf> = None;
                            for (_src, res) in &results {
                                match res {
                                    Ok(rep) => {
                                        ok_count += 1;
                                        if first_out.is_none() {
                                            first_out = Some(rep.output_path.clone());
                                        }
                                    }
                                    Err(_) => err_count += 1,
                                }
                            }
                            if let Some(p) = first_out {
                                if let Ok(mut g) = LAST_CONVERTED_OUTPUT.lock() {
                                    *g = Some(p);
                                }
                            }
                            let summary = format!(
                                "✓ ব্যাচ রূপান্তর সম্পন্ন! সফল: {} টি | ব্যর্থ: {} টি\nফলাফল গন্তব্য ফোল্ডারে সংরক্ষিত হয়েছে।",
                                ok_count, err_count
                            );
                            if let Ok(mut g) = BATCH_STATUS_MSG.lock() {
                                *g = summary;
                            }
                            BATCH_RUNNING.store(false, Ordering::SeqCst);
                            if CONVERTER_HWND != 0 {
                                PostMessageW(CONVERTER_HWND, WM_BATCH_DONE, 0, 0);
                            }
                        });
                        return 0;
                    }

                    let src_str = get_edit_text(DOC_SRC_EDIT_HWND);
                    let src_path = PathBuf::from(src_str.trim());
                    if !src_path.exists() {
                        let msg = "অনুগ্রহ করে প্রথমে রূপান্তরের জন্য ফাইল (.docx, .pdf, .txt) বা ফোল্ডার নির্বাচন করুন।";
                        SetWindowTextW(DOC_RESULT_LBL_HWND, to_wide(msg).as_ptr());
                        SetWindowTextW(STATUS_HWND, to_wide("ত্রুটি: উৎস ফাইল পাওয়া যায়নি।").as_ptr());
                        return 0;
                    }

                    let out_str = get_edit_text(DOC_OUT_EDIT_HWND);
                    let out_path = if out_str.trim().is_empty() {
                        None
                    } else {
                        Some(PathBuf::from(out_str.trim()))
                    };

                    SetWindowTextW(
                        STATUS_HWND,
                        to_wide("নথি রূপান্তর প্রক্রিয়াধীন, অনুগ্রহ করে অপেক্ষা করুন...").as_ptr(),
                    );

                    match convert_file(&src_path, out_path.as_deref(), direction) {
                        Ok(rep) => {
                            if let Ok(mut g) = LAST_CONVERTED_OUTPUT.lock() {
                                *g = Some(rep.output_path.clone());
                            }
                            let result_text = format!(
                                "✓ সফলভাবে রূপান্তর সম্পন্ন হয়েছে!\nফাইল: {}\nউপাদান: {} টি | রূপান্তর: {} টি অক্ষর | সময়: {} ms\nলেআউট, টেবিল, ফন্ট সাইজ ও মার্জিন ১০০% অক্ষত রয়েছে।",
                                rep.output_path.file_name().unwrap_or_default().to_string_lossy(),
                                rep.items_processed,
                                rep.characters_converted,
                                rep.duration_ms
                            );
                            SetWindowTextW(DOC_RESULT_LBL_HWND, to_wide(&result_text).as_ptr());
                            SetWindowTextW(
                                STATUS_HWND,
                                to_wide("নথি সফলভাবে সংরক্ষিত হয়েছে!").as_ptr(),
                            );
                            EnableWindow(DOC_OPEN_FOLDER_HWND, 1);
                            EnableWindow(DOC_OPEN_FILE_HWND, 1);
                        }
                        Err(e) => {
                            let err_text = format!("✕ রূপান্তর ত্রুটি: {}", e);
                            SetWindowTextW(DOC_RESULT_LBL_HWND, to_wide(&err_text).as_ptr());
                            SetWindowTextW(STATUS_HWND, to_wide("রূপান্তর ব্যর্থ হয়েছে।").as_ptr());
                        }
                    }
                }

                IDC_DOC_OPEN_FOLDER => {
                    let out_opt = LAST_CONVERTED_OUTPUT.lock().ok().and_then(|g| g.clone());
                    if let Some(out_path) = out_opt {
                        if let Some(parent) = out_path.parent() {
                            let parent_str = parent.to_string_lossy();
                            ShellExecuteW(
                                0,
                                to_wide("open").as_ptr(),
                                to_wide(&parent_str).as_ptr(),
                                std::ptr::null(),
                                std::ptr::null(),
                                SW_SHOWNORMAL,
                            );
                        }
                    }
                }

                IDC_DOC_OPEN_FILE => {
                    let out_opt = LAST_CONVERTED_OUTPUT.lock().ok().and_then(|g| g.clone());
                    if let Some(out_path) = out_opt {
                        let path_str = out_path.to_string_lossy();
                        ShellExecuteW(
                            0,
                            to_wide("open").as_ptr(),
                            to_wide(&path_str).as_ptr(),
                            std::ptr::null(),
                            std::ptr::null(),
                            SW_SHOWNORMAL,
                        );
                    }
                }

                _ => {}
            }
            0
        }

        WM_CLOSE => {
            if IS_STANDALONE.load(Ordering::SeqCst) {
                DestroyWindow(hwnd);
            } else {
                ShowWindow(hwnd, SW_HIDE);
            }
            0
        }

        WM_DESTROY => {
            CONVERTER_HWND = 0;
            if IS_STANDALONE.load(Ordering::SeqCst) {
                PostQuitMessage(0);
            }
            0
        }

        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

unsafe fn update_text_stats() {
    let fmt = |text: &str| -> String {
        let st = compute_text_stats(text);
        format!(
            "শব্দ: {}  •  অক্ষর: {} (ফাঁকা ছাড়া: {})  •  বাক্য: {}  •  লাইন: {}",
            st.words, st.chars_with_spaces, st.chars_no_spaces, st.sentences, st.lines
        )
    };
    if LBL_U_STATS_HWND != 0 && EDIT_U_HWND != 0 {
        let u = get_edit_text(EDIT_U_HWND);
        SetWindowTextW(LBL_U_STATS_HWND, to_wide(&fmt(&u)).as_ptr());
    }
    if LBL_A_STATS_HWND != 0 && EDIT_A_HWND != 0 {
        let a = get_edit_text(EDIT_A_HWND);
        SetWindowTextW(LBL_A_STATS_HWND, to_wide(&fmt(&a)).as_ptr());
    }
}

unsafe fn update_kothay_preview() {
    if KOTHAY_INPUT_HWND == 0 {
        return;
    }
    let raw = get_edit_text(KOTHAY_INPUT_HWND);
    if raw.trim().is_empty() {
        set_edit_text(KOTHAY_BN_OUT_HWND, "");
        set_edit_text(KOTHAY_EN_OUT_HWND, "");
        return;
    }
    let use_currency = KOTHAY_CHK_CURRENCY_HWND != 0
        && SendMessageW(KOTHAY_CHK_CURRENCY_HWND, BM_GETCHECK, 0, 0) == BST_CHECKED;
    if let Some(amount) = parse_numeric_amount(&raw) {
        let (bn, en) = if use_currency {
            (
                amount_to_bangla_words(amount),
                amount_to_english_words(amount),
            )
        } else {
            (
                number_to_bangla_words(amount),
                number_to_english_words(amount),
            )
        };
        set_edit_text(KOTHAY_BN_OUT_HWND, &bn);
        set_edit_text(KOTHAY_EN_OUT_HWND, &en);
        if STATUS_HWND != 0 && CURRENT_TAB == 2 {
            SetWindowTextW(
                STATUS_HWND,
                to_wide("কথায় রূপান্তর সফলভাবে আপডেট হয়েছে।").as_ptr(),
            );
        }
    } else {
        set_edit_text(
            KOTHAY_BN_OUT_HWND,
            "দয়া করে একটি বৈধ সংখ্যা লিখুন (যেমন: 420 বা ৪২০ বা ১২৫০.৫০)",
        );
        set_edit_text(KOTHAY_EN_OUT_HWND, "Please enter a valid number.");
    }
}

unsafe fn switch_tab(tab: usize) {
    CURRENT_TAB = tab;

    let show_text = if tab == 0 { SW_SHOW } else { SW_HIDE };
    let show_doc = if tab == 1 { SW_SHOW } else { SW_HIDE };
    let show_kothay = if tab == 2 { SW_SHOW } else { SW_HIDE };

    // Text controls
    ShowWindow(LBL_U_HWND, show_text);
    ShowWindow(BTN_REPAIR_HWND, show_text);
    ShowWindow(BTN_SPELL_HWND, show_text);
    ShowWindow(BTN_COPY_U_HWND, show_text);
    ShowWindow(EDIT_U_HWND, show_text);
    ShowWindow(LBL_U_STATS_HWND, show_text);
    ShowWindow(BTN_U2A_HWND, show_text);
    ShowWindow(BTN_A2U_HWND, show_text);
    ShowWindow(BTN_BANGLISH_HWND, show_text);
    ShowWindow(BTN_DIGITS_HWND, show_text);
    ShowWindow(BTN_CLEAR_HWND, show_text);
    ShowWindow(LBL_A_HWND, show_text);
    ShowWindow(BTN_COPY_A_HWND, show_text);
    ShowWindow(EDIT_A_HWND, show_text);
    ShowWindow(LBL_A_STATS_HWND, show_text);

    // Doc & Batch controls
    ShowWindow(DOC_SRC_LBL_HWND, show_doc);
    ShowWindow(DOC_SRC_EDIT_HWND, show_doc);
    ShowWindow(DOC_SRC_BTN_HWND, show_doc);
    ShowWindow(DOC_BATCH_FILES_BTN_HWND, show_doc);
    ShowWindow(DOC_BATCH_FOLDER_BTN_HWND, show_doc);
    ShowWindow(DOC_FORMAT_BADGE_HWND, show_doc);
    ShowWindow(DOC_DIR_LBL_HWND, show_doc);
    ShowWindow(DOC_RADIO_A2U_HWND, show_doc);
    ShowWindow(DOC_RADIO_U2A_HWND, show_doc);
    ShowWindow(DOC_OUT_LBL_HWND, show_doc);
    ShowWindow(DOC_OUT_EDIT_HWND, show_doc);
    ShowWindow(DOC_OUT_BTN_HWND, show_doc);
    ShowWindow(DOC_CONVERT_BTN_HWND, show_doc);
    ShowWindow(DOC_RESULT_LBL_HWND, show_doc);
    ShowWindow(DOC_OPEN_FOLDER_HWND, show_doc);
    ShowWindow(DOC_OPEN_FILE_HWND, show_doc);

    // Number to Words controls
    ShowWindow(KOTHAY_IN_LBL_HWND, show_kothay);
    ShowWindow(KOTHAY_INPUT_HWND, show_kothay);
    ShowWindow(KOTHAY_BTN_CONV_HWND, show_kothay);
    ShowWindow(KOTHAY_PRESET1_HWND, show_kothay);
    ShowWindow(KOTHAY_PRESET2_HWND, show_kothay);
    ShowWindow(KOTHAY_PRESET3_HWND, show_kothay);
    ShowWindow(KOTHAY_PRESET4_HWND, show_kothay);
    ShowWindow(KOTHAY_CHK_CURRENCY_HWND, show_kothay);
    ShowWindow(KOTHAY_BN_LBL_HWND, show_kothay);
    ShowWindow(KOTHAY_BN_OUT_HWND, show_kothay);
    ShowWindow(KOTHAY_BN_COPY_HWND, show_kothay);
    ShowWindow(KOTHAY_EN_LBL_HWND, show_kothay);
    ShowWindow(KOTHAY_EN_OUT_HWND, show_kothay);
    ShowWindow(KOTHAY_EN_COPY_HWND, show_kothay);
    ShowWindow(KOTHAY_HINT_LBL_HWND, show_kothay);
}

unsafe fn prompt_open_multi_documents(owner: HWND) -> Vec<PathBuf> {
    let mut file_buf = vec![0u16; 32768];
    let filter = to_wide_filter(&[
        (
            "সমর্থিত সকল নথি (*.docx, *.doc, *.pdf, *.txt)",
            "*.docx;*.doc;*.pdf;*.txt",
        ),
        ("Microsoft Word নথি (*.docx)", "*.docx"),
        ("Word ৯৭-২০০৩ নথি (*.doc)", "*.doc"),
        ("PDF দলিল (*.pdf)", "*.pdf"),
        ("টেক্সট ফাইল (*.txt)", "*.txt"),
    ]);
    let title = to_wide("ব্যাচ রূপান্তরের জন্য একাধিক ফাইল নির্বাচন করুন");

    let mut ofn: OPENFILENAMEW = std::mem::zeroed();
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
    ofn.hwndOwner = owner;
    ofn.lpstrFilter = filter.as_ptr();
    ofn.lpstrFile = file_buf.as_mut_ptr();
    ofn.nMaxFile = file_buf.len() as u32;
    ofn.lpstrTitle = title.as_ptr();
    ofn.Flags = OFN_FILEMUSTEXIST
        | OFN_PATHMUSTEXIST
        | OFN_NOCHANGEDIR
        | OFN_ALLOWMULTISELECT
        | OFN_EXPLORER;

    if GetOpenFileNameW(&mut ofn) == 0 {
        return Vec::new();
    }

    // Explorer multi-select format: `dir\0file1\0file2\0\0`, or `fullpath\0\0` if 1 file
    let mut parts: Vec<String> = Vec::new();
    let mut start = 0usize;
    while start < file_buf.len() {
        let len = file_buf[start..]
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(0);
        if len == 0 {
            break;
        }
        parts.push(String::from_utf16_lossy(&file_buf[start..start + len]));
        start += len + 1;
    }

    if parts.len() <= 1 {
        parts.into_iter().map(PathBuf::from).collect()
    } else {
        let dir = PathBuf::from(&parts[0]);
        parts[1..].iter().map(|f| dir.join(f)).collect()
    }
}

unsafe fn prompt_select_folder(owner: HWND) -> Option<PathBuf> {
    let mut disp_buf = [0u16; 512];
    let title = to_wide("ফোল্ডার নির্বাচন করুন");
    let mut bi: BROWSEINFOW = std::mem::zeroed();
    bi.hwndOwner = owner;
    bi.pszDisplayName = disp_buf.as_mut_ptr();
    bi.lpszTitle = title.as_ptr();
    bi.ulFlags = BIF_RETURNONLYFSDIRS | BIF_NEWDIALOGSTYLE;

    let pidl = SHBrowseForFolderW(&mut bi);
    if pidl.is_null() {
        return None;
    }
    let mut path_buf = [0u16; 1024];
    let ok = SHGetPathFromIDListW(pidl, path_buf.as_mut_ptr()) != 0;
    CoTaskMemFree(pidl);
    if ok {
        let len = path_buf.iter().position(|&c| c == 0).unwrap_or(path_buf.len());
        Some(PathBuf::from(String::from_utf16_lossy(&path_buf[..len])))
    } else {
        None
    }
}

unsafe fn prompt_open_document(owner: HWND) -> Option<PathBuf> {
    let mut file_buf = vec![0u16; 1024];

    let filter = to_wide_filter(&[
        (
            "সমর্থিত সকল নথি (*.docx, *.doc, *.pdf, *.txt)",
            "*.docx;*.doc;*.pdf;*.txt",
        ),
        ("Microsoft Word নথি (*.docx)", "*.docx"),
        ("Word ৯৭-২০০৩ নথি (*.doc)", "*.doc"),
        ("PDF দলিল (*.pdf)", "*.pdf"),
        ("টেক্সট ফাইল (*.txt)", "*.txt"),
        ("সকল ফাইল (*.*)", "*.*"),
    ]);

    let title = to_wide("রূপান্তরের জন্য নথি নির্বাচন করুন");

    let mut ofn: OPENFILENAMEW = std::mem::zeroed();
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
    ofn.hwndOwner = owner;
    ofn.lpstrFilter = filter.as_ptr();
    ofn.lpstrFile = file_buf.as_mut_ptr();
    ofn.nMaxFile = file_buf.len() as u32;
    ofn.lpstrTitle = title.as_ptr();
    ofn.Flags = OFN_FILEMUSTEXIST | OFN_PATHMUSTEXIST | OFN_NOCHANGEDIR;

    if GetOpenFileNameW(&mut ofn) != 0 {
        let len = file_buf
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(file_buf.len());
        let path_str = String::from_utf16_lossy(&file_buf[..len]);
        Some(PathBuf::from(path_str))
    } else {
        None
    }
}

unsafe fn prompt_save_document(owner: HWND, default_ext: &str) -> Option<PathBuf> {
    let mut file_buf = vec![0u16; 1024];

    let filter = match default_ext {
        "doc" => to_wide_filter(&[
            ("Word ৯৭-২০০৩ নথি (*.doc)", "*.doc"),
            ("Microsoft Word নথি (*.docx)", "*.docx"),
            ("সকল ফাইল (*.*)", "*.*"),
        ]),
        "pdf" => to_wide_filter(&[("PDF দলিল (*.pdf)", "*.pdf"), ("সকল ফাইল (*.*)", "*.*")]),
        "txt" => to_wide_filter(&[("টেক্সট ফাইল (*.txt)", "*.txt"), ("সকল ফাইল (*.*)", "*.*")]),
        _ => to_wide_filter(&[
            ("Microsoft Word নথি (*.docx)", "*.docx"),
            ("Word ৯৭-২০০৩ নথি (*.doc)", "*.doc"),
            ("সকল ফাইল (*.*)", "*.*"),
        ]),
    };

    let title = to_wide("রূপান্তরিত ফাইল সংরক্ষণের অবস্থান নির্ধারণ করুন");
    let def_ext = to_wide(default_ext);

    let mut ofn: OPENFILENAMEW = std::mem::zeroed();
    ofn.lStructSize = std::mem::size_of::<OPENFILENAMEW>() as u32;
    ofn.hwndOwner = owner;
    ofn.lpstrFilter = filter.as_ptr();
    ofn.lpstrFile = file_buf.as_mut_ptr();
    ofn.nMaxFile = file_buf.len() as u32;
    ofn.lpstrTitle = title.as_ptr();
    ofn.lpstrDefExt = def_ext.as_ptr();
    ofn.Flags = OFN_PATHMUSTEXIST | OFN_OVERWRITEPROMPT | OFN_NOCHANGEDIR;

    if GetSaveFileNameW(&mut ofn) != 0 {
        let len = file_buf
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(file_buf.len());
        let path_str = String::from_utf16_lossy(&file_buf[..len]);
        Some(PathBuf::from(path_str))
    } else {
        None
    }
}

fn to_wide_filter(filters: &[(&str, &str)]) -> Vec<u16> {
    let mut out = Vec::new();
    for (desc, pattern) in filters {
        out.extend(desc.encode_utf16());
        out.push(0);
        out.extend(pattern.encode_utf16());
        out.push(0);
    }
    out.push(0);
    out
}

unsafe fn get_edit_text(edit_hwnd: HWND) -> String {
    let len = GetWindowTextLengthW(edit_hwnd);
    if len <= 0 {
        return String::new();
    }
    let mut buf: Vec<u16> = vec![0; (len + 1) as usize];
    GetWindowTextW(edit_hwnd, buf.as_mut_ptr(), len + 1);
    buf.pop();
    String::from_utf16_lossy(&buf)
}

unsafe fn set_edit_text(edit_hwnd: HWND, text: &str) {
    let wide = to_wide(text);
    SetWindowTextW(edit_hwnd, wide.as_ptr());
}

unsafe fn set_clipboard_text(owner: HWND, text: &str) {
    let wide: Vec<u16> = text.encode_utf16().chain(Some(0)).collect();
    let bytes = wide.len() * 2;

    let hmem = GlobalAlloc(GMEM_MOVEABLE, bytes);
    if hmem == 0 {
        return;
    }

    let ptr = GlobalLock(hmem);
    if !ptr.is_null() {
        std::ptr::copy_nonoverlapping(wide.as_ptr() as *const u8, ptr as *mut u8, bytes);
        GlobalUnlock(hmem);

        if OpenClipboard(owner) != 0 {
            EmptyClipboard();
            SetClipboardData(CF_UNICODETEXT, hmem);
            CloseClipboard();
        }
    }
}
