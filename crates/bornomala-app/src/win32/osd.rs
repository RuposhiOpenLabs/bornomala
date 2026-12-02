//! Lightweight Non-Stealing Mode-Switch OSD Toast Window.
//! Briefly displays the active typing mode above the taskbar when switching via shortcuts
//! (`F12`, `Ctrl+Space`, `Ctrl+Alt+V/B/E`, or Per-App Auto-Switch), then fades out smoothly.

#![allow(static_mut_refs)]

use super::api::*;
use super::assets::{self, IconId};
use super::theme::WinTheme;
use bornomala_engine::InputScheme;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

const OSD_WIDTH: i32 = 256;
const OSD_HEIGHT: i32 = 42;
const TIMER_OSD_HOLD: usize = 7001;
const TIMER_OSD_FADE: usize = 7002;

static OSD_ENABLED: AtomicBool = AtomicBool::new(true);
static OSD_ARMED: AtomicBool = AtomicBool::new(false);
static OSD_ALPHA: AtomicU8 = AtomicU8::new(240);
static mut OSD_HWND: HWND = 0;
static mut OSD_SCHEME_CODE: u8 = 3; // 0=Unicode, 1=Ansi, 2=Phonetic, 3=PassThrough
static mut OSD_FONT: HFONT = 0;

pub fn set_enabled(enabled: bool) {
    OSD_ENABLED.store(enabled, Ordering::SeqCst);
}

pub fn arm() {
    OSD_ARMED.store(true, Ordering::SeqCst);
}

pub fn show_mode_toast(scheme: InputScheme) {
    if !OSD_ARMED.load(Ordering::SeqCst) || !OSD_ENABLED.load(Ordering::SeqCst) {
        return;
    }
    let code = match scheme {
        InputScheme::ClassicUnicode => 0,
        InputScheme::ClassicAnsi => 1,
        InputScheme::Phonetic => 2,
        InputScheme::PassThrough => 3,
    };

    unsafe {
        OSD_SCHEME_CODE = code;
        ensure_osd_window();
        if OSD_HWND == 0 {
            return;
        }

        KillTimer(OSD_HWND, TIMER_OSD_HOLD);
        KillTimer(OSD_HWND, TIMER_OSD_FADE);
        OSD_ALPHA.store(240, Ordering::SeqCst);
        SetLayeredWindowAttributes(OSD_HWND, 0, 240, LWA_ALPHA);

        let mut work: RECT = RECT {
            left: 0,
            top: 0,
            right: GetSystemMetrics(SM_CXSCREEN),
            bottom: GetSystemMetrics(SM_CYSCREEN),
        };
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            &mut work as *mut RECT as *mut std::ffi::c_void,
            0,
        );
        let x = work.left + ((work.right - work.left - OSD_WIDTH) / 2);
        let y = work.bottom - OSD_HEIGHT - 22;

        SetWindowPos(
            OSD_HWND,
            HWND_TOPMOST,
            x,
            y,
            OSD_WIDTH,
            OSD_HEIGHT,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
        InvalidateRect(OSD_HWND, std::ptr::null(), FALSE);
        SetTimer(OSD_HWND, TIMER_OSD_HOLD, 900, None);
    }
}

pub unsafe fn cleanup() {
    if OSD_HWND != 0 {
        KillTimer(OSD_HWND, TIMER_OSD_HOLD);
        KillTimer(OSD_HWND, TIMER_OSD_FADE);
        DestroyWindow(OSD_HWND);
        OSD_HWND = 0;
    }
    if OSD_FONT != 0 {
        DeleteObject(OSD_FONT);
        OSD_FONT = 0;
    }
}

unsafe fn ensure_osd_window() {
    if OSD_HWND != 0 && IsWindow(OSD_HWND) != 0 {
        return;
    }

    let hinst = GetModuleHandleW(std::ptr::null());
    let cls = to_wide("BornomalaModeOsdClass");
    let mut wc: WNDCLASSEXW = std::mem::zeroed();
    wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
    wc.lpfnWndProc = Some(osd_wnd_proc);
    wc.hInstance = hinst;
    wc.lpszClassName = cls.as_ptr();
    RegisterClassExW(&wc);

    OSD_FONT = CreateFontW(
        -15,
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
        to_wide("Nirmala UI").as_ptr(),
    );

    let hwnd = CreateWindowExW(
        WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_LAYERED | WS_EX_TRANSPARENT,
        cls.as_ptr(),
        to_wide("Bornomala OSD").as_ptr(),
        WS_POPUP,
        0,
        0,
        OSD_WIDTH,
        OSD_HEIGHT,
        0,
        0,
        hinst,
        std::ptr::null_mut(),
    );

    if hwnd != 0 {
        let rgn = CreateRoundRectRgn(0, 0, OSD_WIDTH + 1, OSD_HEIGHT + 1, 22, 22);
        SetWindowRgn(hwnd, rgn, TRUE);
        OSD_HWND = hwnd;
    }
}

unsafe extern "system" fn osd_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_TIMER => {
            if wparam == TIMER_OSD_HOLD {
                KillTimer(hwnd, TIMER_OSD_HOLD);
                SetTimer(hwnd, TIMER_OSD_FADE, 28, None);
            } else if wparam == TIMER_OSD_FADE {
                let cur = OSD_ALPHA.load(Ordering::SeqCst);
                if cur <= 24 {
                    KillTimer(hwnd, TIMER_OSD_FADE);
                    OSD_ALPHA.store(0, Ordering::SeqCst);
                    ShowWindow(hwnd, SW_HIDE);
                } else {
                    let next = cur - 22;
                    OSD_ALPHA.store(next, Ordering::SeqCst);
                    SetLayeredWindowAttributes(hwnd, 0, next, LWA_ALPHA);
                }
            }
            0
        }

        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            let th = WinTheme::current();

            let mem_dc = CreateCompatibleDC(hdc);
            let mem_bmp = CreateCompatibleBitmap(hdc, OSD_WIDTH, OSD_HEIGHT);
            let old_bmp = SelectObject(mem_dc, mem_bmp);

            let rc = RECT {
                left: 0,
                top: 0,
                right: OSD_WIDTH,
                bottom: OSD_HEIGHT,
            };
            let bg_brush = CreateSolidBrush(th.header_bg);
            FillRect(mem_dc, &rc, bg_brush);
            DeleteObject(bg_brush);

            let pen = CreatePen(PS_SOLID, 2, th.accent_red);
            let old_pen = SelectObject(mem_dc, pen);
            let hollow = GetStockObject(5);
            let old_br = SelectObject(mem_dc, hollow);
            RoundRect(mem_dc, 1, 1, OSD_WIDTH - 1, OSD_HEIGHT - 1, 20, 20);
            SelectObject(mem_dc, old_br);
            SelectObject(mem_dc, old_pen);
            DeleteObject(pen);

            assets::draw_icon(mem_dc, IconId::Logo, 12, 9);

            let (label, badge_col) = match OSD_SCHEME_CODE {
                0 => ("ইউনিকোড (Unicode)", th.accent_red),
                1 => ("বিজয় (Bijoy ANSI)", th.accent_red),
                2 => ("ফোনেটিক (Avro Phonetic)", th.accent_red),
                _ => ("English (Pass-through)", th.border),
            };

            let dot_br = CreateSolidBrush(badge_col);
            let old_dbr = SelectObject(mem_dc, dot_br);
            let dot_pen = CreatePen(PS_NULL, 0, 0);
            let old_dpen = SelectObject(mem_dc, dot_pen);
            Ellipse(mem_dc, 46, 17, 54, 25);
            SelectObject(mem_dc, old_dpen);
            SelectObject(mem_dc, old_dbr);
            DeleteObject(dot_br);
            DeleteObject(dot_pen);

            SetBkMode(mem_dc, TRANSPARENT);
            SetTextColor(mem_dc, th.header_text);
            let old_font = if OSD_FONT != 0 {
                SelectObject(mem_dc, OSD_FONT)
            } else {
                0
            };
            let mut txt_rc = RECT {
                left: 62,
                top: 0,
                right: OSD_WIDTH - 12,
                bottom: OSD_HEIGHT,
            };
            DrawTextW(
                mem_dc,
                to_wide(label).as_ptr(),
                -1,
                &mut txt_rc,
                DT_LEFT | DT_VCENTER | DT_SINGLELINE,
            );
            if old_font != 0 {
                SelectObject(mem_dc, old_font);
            }

            BitBlt(hdc, 0, 0, OSD_WIDTH, OSD_HEIGHT, mem_dc, 0, 0, SRCCOPY);
            SelectObject(mem_dc, old_bmp);
            DeleteObject(mem_bmp);
            DeleteDC(mem_dc);
            EndPaint(hwnd, &ps);
            0
        }

        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
