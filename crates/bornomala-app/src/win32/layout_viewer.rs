//! Interactive Visual Keyboard Layout Viewer & Bangla On-Screen Keyboard (OSK).
//!
//! Renders an interactive color-coded 4-row + space keyboard supporting Phonetic reference,
//! Classic Unicode (Bijoy Style), UniJoy, National (Jatiya), Probhat, custom JSON layouts,
//! and SutonnyMJ ANSI.

use super::api::*;
use super::theme::WinTheme;
use bornomala_engine::{load_default_ansi_layout, LayoutDefinition, LayoutRegistry};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

static mut VIEWER_HWND: HWND = 0;
static TARGET_APP_HWND: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static SHIFT_ACTIVE: AtomicBool = AtomicBool::new(false);
static LAYOUT_CHOICE_IDX: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(1);

const IDC_CB_LAYOUT: usize = 7101;
const IDC_BTN_SHIFT: usize = 7102;
const IDC_BTN_COPY_CHAR: usize = 7103;
const IDC_LBL_STATUS: usize = 7104;

const BOARD_LEFT: i32 = 16;
const BOARD_TOP: i32 = 96;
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
        unsafe {
            let fg = GetForegroundWindow();
            if fg != 0 && fg != VIEWER_HWND {
                TARGET_APP_HWND.store(fg as usize, Ordering::SeqCst);
            }
            rebuild_choices();

            if VIEWER_HWND != 0 && IsWindowVisible(VIEWER_HWND) != 0 {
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
            wc.hCursor = LoadCursorW(0, 32512 as *const u16);
            wc.hbrBackground = CreateSolidBrush(theme.bg);
            wc.lpszClassName = class_name.as_ptr();
            RegisterClassExW(&wc);

            let width = 768;
            let height = 435;
            let sw = GetSystemMetrics(SM_CXSCREEN);
            let sh = GetSystemMetrics(SM_CYSCREEN);
            let x = (sw - width) / 2;
            let y = (sh - height) / 2;

            let title = to_wide("বর্ণমালা — ইন্টারঅ্যাক্টিভ কীবোর্ড লেআউট ভিউয়ার (Layout Viewer)");
            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_NOACTIVATE,
                class_name.as_ptr(),
                title.as_ptr(),
                WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_VISIBLE,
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
            WinTheme::apply_dwm_titlebar(hwnd);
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
    match msg {
        WM_CREATE => {
            let hinst = GetModuleHandleW(std::ptr::null());
            let font_ui = WinTheme::create_nirmala_font(-13, FW_BOLD);

            let cb = CreateWindowExW(
                0,
                to_wide("COMBOBOX").as_ptr(),
                std::ptr::null(),
                WS_CHILD | WS_VISIBLE | CBS_DROPDOWNLIST | WS_VSCROLL,
                16,
                56,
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

            let btn_shift = CreateWindowExW(
                0,
                to_wide("BUTTON").as_ptr(),
                to_wide("⇧ Shift লেয়ার চালু/বন্ধ").as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON,
                368,
                54,
                180,
                28,
                hwnd,
                IDC_BTN_SHIFT,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(btn_shift, WM_SETFONT, font_ui, 1);

            let lbl_status = CreateWindowExW(
                0,
                to_wide("STATIC").as_ptr(),
                to_wide("যেকোনো বর্ণে ক্লিক করলে তা সক্রিয় অ্যাপে টাইপ বা কপি হবে।").as_ptr(),
                WS_CHILD | WS_VISIBLE,
                16,
                364,
                730,
                24,
                hwnd,
                IDC_LBL_STATUS,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(lbl_status, WM_SETFONT, font_ui, 1);
            0
        }

        WM_MOUSEACTIVATE => MA_NOACTIVATE,

        WM_COMMAND => {
            let id = wparam & 0xFFFF;
            let code = (wparam >> 16) & 0xFFFF;
            if id == IDC_CB_LAYOUT && code == CBN_SELCHANGE {
                let cb = GetDlgItem(hwnd, IDC_CB_LAYOUT as i32);
                let sel = SendMessageW(cb, CB_GETCURSEL, 0, 0);
                if sel >= 0 {
                    LAYOUT_CHOICE_IDX.store(sel as usize, Ordering::SeqCst);
                    InvalidateRect(hwnd, std::ptr::null(), TRUE);
                }
            } else if id == IDC_BTN_SHIFT {
                let cur = SHIFT_ACTIVE.load(Ordering::SeqCst);
                SHIFT_ACTIVE.store(!cur, Ordering::SeqCst);
                InvalidateRect(hwnd, std::ptr::null(), TRUE);
            } else if id == IDC_BTN_COPY_CHAR {
                InvalidateRect(hwnd, std::ptr::null(), TRUE);
            }
            0
        }

        WM_LBUTTONDOWN => {
            let x = (lparam & 0xFFFF) as i16 as i32;
            let y = ((lparam >> 16) as i16) as i32;
            let pt = POINT { x, y };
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
                    let _ = write_clipboard_text(hwnd, &to_emit);
                    let target = TARGET_APP_HWND.load(Ordering::SeqCst);
                    if target != 0 && target != hwnd {
                        super::hook::KeyboardHook::insert_into_window(target, &to_emit);
                    }
                    let msg = format!(
                        "নির্বাচিত কী [{}]: \"{}\" — সক্রিয় অ্যাপে প্রেরিত ও ক্লিপবোর্ডে কপি সম্পন্ন।",
                        cap.eng, to_emit
                    );
                    SetWindowTextW(GetDlgItem(hwnd, IDC_LBL_STATUS as i32), to_wide(&msg).as_ptr());
                    break;
                }
            }
            0
        }

        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            let th = WinTheme::current();

            let mut crc: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut crc);
            let mem_dc = CreateCompatibleDC(hdc);
            let mem_bm = CreateCompatibleBitmap(hdc, crc.right, crc.bottom);
            let old_bm = SelectObject(mem_dc, mem_bm);

            let bg_brush = CreateSolidBrush(th.bg);
            FillRect(mem_dc, &crc, bg_brush);
            DeleteObject(bg_brush);

            // Header bar
            let hdr_brush = CreateSolidBrush(th.header_bg);
            let hdr_rc = RECT {
                left: 0,
                top: 0,
                right: crc.right,
                bottom: 44,
            };
            FillRect(mem_dc, &hdr_rc, hdr_brush);
            DeleteObject(hdr_brush);

            SetBkMode(mem_dc, TRANSPARENT);
            let f_hdr = WinTheme::create_nirmala_font(-15, FW_BOLD);
            let f_eng = WinTheme::create_nirmala_font(-10, FW_NORMAL);
            let f_bn = WinTheme::create_nirmala_font(-16, FW_BOLD);
            let f_hint = WinTheme::create_nirmala_font(-11, FW_NORMAL);

            let old_font = SelectObject(mem_dc, f_hdr);
            SetTextColor(mem_dc, th.header_text);
            let shift = SHIFT_ACTIVE.load(Ordering::SeqCst);
            let hdr_title = if shift {
                "⌨ ইন্টারঅ্যাক্টিভ কীবোর্ড লেআউট ভিউয়ার [Shift সক্রিয়]"
            } else {
                "⌨ ইন্টারঅ্যাক্টিভ কীবোর্ড লেআউট ভিউয়ার [Normal]"
            };
            let mut ht_rc = RECT {
                left: 16,
                top: 8,
                right: crc.right - 16,
                bottom: 38,
            };
            DrawTextW(
                mem_dc,
                to_wide(hdr_title).as_ptr(),
                -1,
                &mut ht_rc,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE,
            );

            // Draw keycaps
            let choice_idx = LAYOUT_CHOICE_IDX.load(Ordering::SeqCst);
            let key_bg = CreateSolidBrush(th.surface);
            let vowel_bg = CreateSolidBrush(th.surface_hover);
            let border_pen = CreatePen(PS_SOLID, 1, th.border);
            let old_pen = SelectObject(mem_dc, border_pen);
            let old_brush = SelectObject(mem_dc, key_bg);

            for (rc, cap) in compute_key_rects() {
                let primary = glyph_for_key(choice_idx, cap, shift);
                let is_kar_or_vowel = primary == "র্"
                    || primary.chars().any(|c| {
                        matches!(c, 'অ'..='ঔ' | 'া'..='ৌ' | '্' | 'ঁ' | 'ং' | 'ঃ')
                    });
                SelectObject(mem_dc, if is_kar_or_vowel { vowel_bg } else { key_bg });
                RoundRect(mem_dc, rc.left, rc.top, rc.right, rc.bottom, 6, 6);

                // Top-left English legend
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

                // Center Bangla glyph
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

            // Legend / Quick Conjunct Cheat-Sheet strip
            SelectObject(mem_dc, f_hint);
            SetTextColor(mem_dc, th.muted);
            let mut leg_rc = RECT {
                left: 16,
                top: 314,
                right: crc.right - 16,
                bottom: 356,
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

            SelectObject(mem_dc, old_brush);
            SelectObject(mem_dc, old_pen);
            SelectObject(mem_dc, old_font);
            DeleteObject(key_bg);
            DeleteObject(vowel_bg);
            DeleteObject(border_pen);
            DeleteObject(f_hdr);
            DeleteObject(f_eng);
            DeleteObject(f_bn);
            DeleteObject(f_hint);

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
