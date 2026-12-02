//! Caret-Anchored Searchable Snippet & Bangla Date Picker (`Ctrl+;`).
//!
//! Lets users quickly filter and insert government office templates, live Bangla dates
//! (`;date`, `;edate`), and user-defined custom snippets straight into any editor.

use super::api::*;
use super::theme::WinTheme;
use bornomala_engine::{AppConfig, SnippetEntry, TextExpander};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

static mut PICKER_HWND: HWND = 0;
static TARGET_HWND: AtomicUsize = AtomicUsize::new(0);
static FILTERED_SNIPPETS: Mutex<Vec<SnippetEntry>> = Mutex::new(Vec::new());

const IDC_SEARCH_EDIT: usize = 7201;
const IDC_SNIPPET_LIST: usize = 7202;
const IDC_PREVIEW_LBL: usize = 7203;
const IDC_BTN_INSERT: usize = 7204;
const IDC_BTN_COPY: usize = 7205;
const IDC_BTN_CLOSE: usize = 7206;

pub struct SnippetPickerWindow;

impl SnippetPickerWindow {
    pub fn open(target_hwnd: HWND) {
        unsafe {
            if target_hwnd != 0 && target_hwnd != PICKER_HWND {
                TARGET_HWND.store(target_hwnd as usize, Ordering::SeqCst);
            }

            if PICKER_HWND != 0 && IsWindowVisible(PICKER_HWND) != 0 {
                refresh_list_filter(PICKER_HWND, "");
                SetForegroundWindow(PICKER_HWND);
                return;
            }

            let hinst = GetModuleHandleW(std::ptr::null());
            let class_name = to_wide("BornomalaSnippetClass");
            let theme = WinTheme::current();

            let mut wc: WNDCLASSEXW = std::mem::zeroed();
            wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
            wc.lpfnWndProc = Some(snippet_wnd_proc);
            wc.hInstance = hinst;
            wc.hIcon = WinTheme::app_icon_large();
            wc.hIconSm = WinTheme::app_icon_small();
            wc.hCursor = LoadCursorW(0, 32512 as *const u16);
            wc.hbrBackground = CreateSolidBrush(theme.bg);
            wc.lpszClassName = class_name.as_ptr();
            RegisterClassExW(&wc);

            let width = 456;
            let height = 382;
            let anchor = get_caret_anchor_point();
            let hmon = MonitorFromPoint(anchor, MONITOR_DEFAULTTONEAREST);
            let mut mi: MONITORINFO = std::mem::zeroed();
            mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
            let (mut x, mut y) = (anchor.x, anchor.y);
            if GetMonitorInfoW(hmon, &mut mi) != 0 {
                if x + width > mi.rcWork.right {
                    x = mi.rcWork.right - width - 10;
                }
                if y + height > mi.rcWork.bottom {
                    y = (anchor.y - height - 24).max(mi.rcWork.top);
                }
                x = x.max(mi.rcWork.left + 8);
                y = y.max(mi.rcWork.top + 8);
            }

            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                class_name.as_ptr(),
                to_wide("⚡ স্নিপেট ও বাংলা তারিখ পিকার (Snippet Picker)").as_ptr(),
                WS_POPUP | WS_SYSMENU | WS_CLIPCHILDREN | WS_VISIBLE,
                x,
                y,
                width,
                height,
                0,
                0,
                hinst,
                std::ptr::null_mut(),
            );

            PICKER_HWND = hwnd;
            WinTheme::apply_custom_chrome(hwnd);
            ShowWindow(hwnd, SW_SHOW);
            SetForegroundWindow(hwnd);
            set_focus_safe(GetDlgItem(hwnd, IDC_SEARCH_EDIT as i32));
        }
    }
}

unsafe fn set_focus_safe(h: HWND) {
    #[link(name = "user32")]
    extern "system" {
        fn SetFocus(hWnd: HWND) -> HWND;
    }
    if h != 0 {
        SetFocus(h);
    }
}

fn load_all_entries() -> Vec<SnippetEntry> {
    let cfg = AppConfig::load();
    let mut exp = TextExpander::default();
    for rule in &cfg.custom_rules {
        if rule.enabled {
            exp.insert_snippet(rule.trigger.clone(), rule.replacement.clone());
        }
    }
    for (k, v) in &cfg.custom_snippets {
        if !k.trim().is_empty() && !v.is_empty() {
            exp.insert_snippet(k.clone(), v.clone());
        }
    }
    exp.list_all_snippets()
}

unsafe fn refresh_list_filter(hwnd: HWND, query: &str) {
    let q = query.trim().to_ascii_lowercase();
    let entries: Vec<SnippetEntry> = load_all_entries()
        .into_iter()
        .filter(|e| {
            q.is_empty()
                || e.trigger.to_ascii_lowercase().contains(&q)
                || e.replacement.to_ascii_lowercase().contains(&q)
        })
        .collect();

    let lb = GetDlgItem(hwnd, IDC_SNIPPET_LIST as i32);
    SendMessageW(lb, LB_RESETCONTENT, 0, 0);
    for entry in &entries {
        let single_line = entry.replacement.replace('\n', " ↵ ");
        let row = format!("{}  ➔  {}", entry.trigger, single_line);
        SendMessageW(lb, LB_ADDSTRING, 0, to_wide(&row).as_ptr() as LPARAM);
    }

    if let Ok(mut guard) = FILTERED_SNIPPETS.lock() {
        *guard = entries;
    }

    if SendMessageW(lb, LB_SETCURSEL, 0, 0) >= 0 {
        update_preview_for_index(hwnd, 0);
    } else {
        SetWindowTextW(
            GetDlgItem(hwnd, IDC_PREVIEW_LBL as i32),
            to_wide("কোনো স্নিপেট পাওয়া যায়নি।").as_ptr(),
        );
    }
}

unsafe fn update_preview_for_index(hwnd: HWND, idx: usize) {
    let text = FILTERED_SNIPPETS
        .lock()
        .ok()
        .and_then(|v| v.get(idx).cloned())
        .map(|e| format!("প্রিভিউ [{}]: {}", e.trigger, e.replacement))
        .unwrap_or_default();
    SetWindowTextW(
        GetDlgItem(hwnd, IDC_PREVIEW_LBL as i32),
        to_wide(&text).as_ptr(),
    );
}

unsafe fn commit_selected_snippet(hwnd: HWND, copy_only: bool) {
    let lb = GetDlgItem(hwnd, IDC_SNIPPET_LIST as i32);
    let sel = SendMessageW(lb, LB_GETCURSEL, 0, 0);
    if sel < 0 {
        return;
    }
    let chosen = FILTERED_SNIPPETS
        .lock()
        .ok()
        .and_then(|v| v.get(sel as usize).map(|e| e.replacement.clone()));
    if let Some(text) = chosen {
        let _ = write_clipboard_text(hwnd, &text);
        DestroyWindow(hwnd);
        PICKER_HWND = 0;
        if !copy_only {
            let target = TARGET_HWND.load(Ordering::SeqCst);
            if target != 0 {
                super::hook::KeyboardHook::insert_into_window(target, &text);
            }
        }
    }
}

unsafe extern "system" fn snippet_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if let Some(res) = WinTheme::handle_chrome_message(hwnd, msg, wparam, lparam, 38, false) {
        return res;
    }

    match msg {
        WM_CREATE => {
            let hinst = GetModuleHandleW(std::ptr::null());
            let f_ui = WinTheme::create_nirmala_font(-13, FW_NORMAL);
            let f_bold = WinTheme::create_nirmala_font(-13, FW_BOLD);

            let lbl_hint = CreateWindowExW(
                0,
                to_wide("STATIC").as_ptr(),
                to_wide("খুঁজুন (যেমন ;date, ;gov, ;sub):").as_ptr(),
                WS_CHILD | WS_VISIBLE,
                14,
                46,
                428,
                20,
                hwnd,
                0,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(lbl_hint, WM_SETFONT, f_bold, 1);

            let search = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                to_wide("EDIT").as_ptr(),
                std::ptr::null(),
                WS_CHILD | WS_VISIBLE | ES_AUTOHSCROLL | WS_TABSTOP,
                14,
                70,
                428,
                28,
                hwnd,
                IDC_SEARCH_EDIT,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(search, WM_SETFONT, f_ui, 1);

            let lb = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                to_wide("LISTBOX").as_ptr(),
                std::ptr::null(),
                WS_CHILD | WS_VISIBLE | WS_VSCROLL | LBS_NOTIFY | LBS_NOINTEGRALHEIGHT | WS_TABSTOP,
                14,
                106,
                428,
                168,
                hwnd,
                IDC_SNIPPET_LIST,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(lb, WM_SETFONT, f_ui, 1);

            let preview = CreateWindowExW(
                0,
                to_wide("STATIC").as_ptr(),
                std::ptr::null(),
                WS_CHILD | WS_VISIBLE,
                14,
                280,
                428,
                38,
                hwnd,
                IDC_PREVIEW_LBL,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(preview, WM_SETFONT, f_ui, 1);

            let btn_insert = CreateWindowExW(
                0,
                to_wide("BUTTON").as_ptr(),
                to_wide("✔ সন্নিবেশ করুন (Insert)").as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_DEFPUSHBUTTON,
                14,
                326,
                188,
                34,
                hwnd,
                IDC_BTN_INSERT,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(btn_insert, WM_SETFONT, f_bold, 1);

            let btn_copy = CreateWindowExW(
                0,
                to_wide("BUTTON").as_ptr(),
                to_wide("📋 কপি করুন").as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON,
                210,
                326,
                118,
                34,
                hwnd,
                IDC_BTN_COPY,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(btn_copy, WM_SETFONT, f_bold, 1);

            let btn_close = CreateWindowExW(
                0,
                to_wide("BUTTON").as_ptr(),
                to_wide("বন্ধ (Esc)").as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON,
                336,
                326,
                106,
                34,
                hwnd,
                IDC_BTN_CLOSE,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(btn_close, WM_SETFONT, f_bold, 1);

            refresh_list_filter(hwnd, "");
            0
        }

        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            let th = WinTheme::current();
            let mut crc: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut crc);
            let w = crc.right - crc.left;
            let h = crc.bottom - crc.top;

            let mem_dc = CreateCompatibleDC(hdc);
            let mem_bm = CreateCompatibleBitmap(hdc, w, h);
            let old_bm = SelectObject(mem_dc, mem_bm);

            let bg_brush = CreateSolidBrush(th.bg);
            FillRect(mem_dc, &crc, bg_brush);
            DeleteObject(bg_brush);

            WinTheme::draw_custom_titlebar(
                mem_dc,
                hwnd,
                w,
                38,
                "দ্রুত স্নিপেট ও বাংলা তারিখ (Ctrl+;)",
                true,
                false,
                &th,
            );
            WinTheme::draw_window_border(mem_dc, w, h, &th);

            BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);
            SelectObject(mem_dc, old_bm);
            DeleteObject(mem_bm);
            DeleteDC(mem_dc);
            EndPaint(hwnd, &ps);
            0
        }

        WM_COMMAND => {
            let id = wparam & 0xFFFF;
            let code = (wparam >> 16) & 0xFFFF;
            if id == IDC_SEARCH_EDIT && code == EN_CHANGE {
                let edit = GetDlgItem(hwnd, IDC_SEARCH_EDIT as i32);
                let len = GetWindowTextLengthW(edit);
                let q = if len > 0 {
                    let mut buf = vec![0u16; (len + 1) as usize];
                    GetWindowTextW(edit, buf.as_mut_ptr(), len + 1);
                    buf.pop();
                    String::from_utf16_lossy(&buf)
                } else {
                    String::new()
                };
                refresh_list_filter(hwnd, &q);
            } else if id == IDC_SNIPPET_LIST && code == LBN_SELCHANGE {
                let lb = GetDlgItem(hwnd, IDC_SNIPPET_LIST as i32);
                let sel = SendMessageW(lb, LB_GETCURSEL, 0, 0);
                if sel >= 0 {
                    update_preview_for_index(hwnd, sel as usize);
                }
            } else if (id == IDC_SNIPPET_LIST && code == LBN_DBLCLK) || id == IDC_BTN_INSERT {
                commit_selected_snippet(hwnd, false);
            } else if id == IDC_BTN_COPY {
                commit_selected_snippet(hwnd, true);
            } else if id == IDC_BTN_CLOSE {
                DestroyWindow(hwnd);
                PICKER_HWND = 0;
            }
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

        WM_CLOSE => {
            DestroyWindow(hwnd);
            PICKER_HWND = 0;
            0
        }

        WM_DESTROY => {
            PICKER_HWND = 0;
            0
        }

        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
