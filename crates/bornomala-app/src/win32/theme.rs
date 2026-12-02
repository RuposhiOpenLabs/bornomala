//! Unified Win32 GDI Theme Bridge powered by `bornomala_ui::{ThemeMode, ThemePalette}`.
//! Translates Light (Desi Parchment & Flag Emerald), Dark, and High-Contrast modes
//! consistently across all native Bornomala windows and Windows 10/11 DWM titlebars.

use super::api::*;
use bornomala_ui::{ThemeMode, ThemePalette};
use std::sync::atomic::{AtomicU8, AtomicUsize, Ordering};

static ACTIVE_THEME_IDX: AtomicU8 = AtomicU8::new(0);
static ICON_LARGE_CACHE: AtomicUsize = AtomicUsize::new(0);
static ICON_SMALL_CACHE: AtomicUsize = AtomicUsize::new(0);
static CHROME_HOVER_HWND: AtomicUsize = AtomicUsize::new(0);
static CHROME_HOVER_BTN: AtomicU8 = AtomicU8::new(0); // 0=None, 1=Min, 2=Close
static CHROME_PRESS_HWND: AtomicUsize = AtomicUsize::new(0);
static CHROME_PRESS_BTN: AtomicU8 = AtomicU8::new(0);

const CHROME_BTN_W: i32 = 42;
const CHROME_BTN_H: i32 = 34;

#[repr(C)]
struct DwmMargins {
    cx_left: i32,
    cx_right: i32,
    cy_top: i32,
    cy_bottom: i32,
}

#[allow(dead_code)]
#[derive(Debug, Clone, Copy)]
pub struct WinTheme {
    pub mode: ThemeMode,
    pub bg: COLORREF,
    pub surface: COLORREF,
    pub surface_hover: COLORREF,
    pub header_bg: COLORREF,
    pub header_text: COLORREF,
    pub accent_red: COLORREF,
    pub text: COLORREF,
    pub muted: COLORREF,
    pub border: COLORREF,
    pub badge_bg: COLORREF,
    pub badge_text: COLORREF,
    pub is_dark: bool,
}

fn parse_hex_color(hex: &str, fallback: COLORREF) -> COLORREF {
    let clean = hex.trim().trim_start_matches('#');
    if clean.len() != 6 {
        return fallback;
    }
    let r = u8::from_str_radix(&clean[0..2], 16).unwrap_or(0);
    let g = u8::from_str_radix(&clean[2..4], 16).unwrap_or(0);
    let b = u8::from_str_radix(&clean[4..6], 16).unwrap_or(0);
    rgb(r, g, b)
}

impl WinTheme {
    pub fn mode_from_str(s: &str) -> ThemeMode {
        match s.trim().to_ascii_lowercase().as_str() {
            "dark" => ThemeMode::Dark,
            "high_contrast" | "highcontrast" | "hc" => ThemeMode::HighContrast,
            _ => ThemeMode::Light,
        }
    }

    #[allow(dead_code)]
    pub fn mode_to_str(mode: ThemeMode) -> &'static str {
        match mode {
            ThemeMode::Dark => "dark",
            ThemeMode::HighContrast => "high_contrast",
            _ => "light",
        }
    }

    pub fn init_from_config(cfg: &bornomala_engine::AppConfig) {
        Self::set_mode(Self::mode_from_str(&cfg.theme_mode));
    }

    pub fn set_mode(mode: ThemeMode) {
        let idx = match mode {
            ThemeMode::Light | ThemeMode::LargeText => 0,
            ThemeMode::Dark => 1,
            ThemeMode::HighContrast => 2,
        };
        ACTIVE_THEME_IDX.store(idx, Ordering::SeqCst);
    }

    pub fn active_mode() -> ThemeMode {
        match ACTIVE_THEME_IDX.load(Ordering::SeqCst) {
            1 => ThemeMode::Dark,
            2 => ThemeMode::HighContrast,
            _ => ThemeMode::Light,
        }
    }

    pub fn current() -> Self {
        Self::for_mode(Self::active_mode())
    }

    pub fn for_mode(mode: ThemeMode) -> Self {
        let pal = ThemePalette::for_mode(mode);
        match mode {
            ThemeMode::Dark => Self {
                mode,
                bg: parse_hex_color(pal.background, rgb(17, 23, 19)),
                surface: parse_hex_color(pal.surface, rgb(27, 36, 30)),
                surface_hover: parse_hex_color(pal.surface_hover, rgb(36, 49, 40)),
                header_bg: rgb(0, 94, 68),
                header_text: rgb(255, 255, 255),
                accent_red: parse_hex_color(pal.accent_red, rgb(244, 42, 65)),
                text: parse_hex_color(pal.text_primary, rgb(230, 237, 232)),
                muted: parse_hex_color(pal.text_secondary, rgb(139, 158, 145)),
                border: parse_hex_color(pal.border, rgb(44, 58, 48)),
                badge_bg: parse_hex_color(pal.badge_active_bg, rgb(0, 135, 100)),
                badge_text: parse_hex_color(pal.badge_active_text, rgb(255, 255, 255)),
                is_dark: true,
            },
            ThemeMode::HighContrast => Self {
                mode,
                bg: rgb(0, 0, 0),
                surface: rgb(16, 16, 16),
                surface_hover: rgb(32, 32, 32),
                header_bg: rgb(0, 0, 0),
                header_text: rgb(0, 255, 102),
                accent_red: parse_hex_color(pal.accent_red, rgb(255, 51, 51)),
                text: rgb(255, 255, 255),
                muted: rgb(255, 255, 0),
                border: rgb(255, 255, 255),
                badge_bg: rgb(255, 255, 0),
                badge_text: rgb(0, 0, 0),
                is_dark: true,
            },
            ThemeMode::Light | ThemeMode::LargeText => Self {
                mode,
                // Signature Bornomala Desi Parchment palette in Light mode
                bg: rgb(251, 243, 220),
                surface: rgb(255, 252, 242),
                surface_hover: rgb(240, 232, 206),
                header_bg: rgb(6, 106, 74),
                header_text: rgb(254, 247, 222),
                accent_red: rgb(224, 47, 45),
                text: rgb(26, 46, 36),
                muted: rgb(90, 107, 96),
                border: rgb(208, 198, 168),
                badge_bg: rgb(6, 106, 74),
                badge_text: rgb(255, 255, 255),
                is_dark: false,
            },
        }
    }

    pub unsafe fn create_nirmala_font(height: i32, weight: i32) -> HFONT {
        CreateFontW(
            height,
            0,
            0,
            0,
            weight,
            0,
            0,
            0,
            DEFAULT_CHARSET,
            0,
            0,
            CLEARTYPE_QUALITY,
            0,
            to_wide("Nirmala UI").as_ptr(),
        )
    }

    /// Requests Windows 10/11 DWM dark titlebar styling when Dark or HighContrast theme is active.
    pub unsafe fn apply_dwm_titlebar(hwnd: HWND) {
        let th = Self::current();
        let dwm = to_wide("dwmapi.dll");
        let h_dwm = LoadLibraryW(dwm.as_ptr());
        if h_dwm != 0 {
            let proc = GetProcAddress(h_dwm, b"DwmSetWindowAttribute\0".as_ptr());
            if !proc.is_null() {
                let set_attr: unsafe extern "system" fn(
                    HWND,
                    u32,
                    *const std::ffi::c_void,
                    u32,
                ) -> i32 = std::mem::transmute(proc);
                let enabled: i32 = if th.is_dark { 1 } else { 0 };
                let _ = set_attr(
                    hwnd,
                    20,
                    &enabled as *const i32 as *const std::ffi::c_void,
                    std::mem::size_of::<i32>() as u32,
                );
                let _ = set_attr(
                    hwnd,
                    19,
                    &enabled as *const i32 as *const std::ffi::c_void,
                    std::mem::size_of::<i32>() as u32,
                );
            }
        }
    }

    /// Embedded Bornomala application icon (32x32) from `bornomala.rc` resource ID 1.
    pub unsafe fn app_icon_large() -> HICON {
        let cached = ICON_LARGE_CACHE.load(Ordering::Acquire);
        if cached != 0 {
            return cached;
        }
        let hinst = GetModuleHandleW(std::ptr::null());
        let mut h = LoadImageW(hinst, 1 as *const u16, IMAGE_ICON, 32, 32, LR_SHARED);
        if h == 0 {
            h = LoadIconW(hinst, 1 as *const u16);
        }
        if h != 0 {
            ICON_LARGE_CACHE.store(h, Ordering::Release);
        }
        h
    }

    /// Embedded Bornomala application icon (20x20 / small) from `bornomala.rc` resource ID 1.
    pub unsafe fn app_icon_small() -> HICON {
        let cached = ICON_SMALL_CACHE.load(Ordering::Acquire);
        if cached != 0 {
            return cached;
        }
        let hinst = GetModuleHandleW(std::ptr::null());
        let mut h = LoadImageW(hinst, 1 as *const u16, IMAGE_ICON, 20, 20, LR_SHARED);
        if h == 0 {
            h = LoadIconW(hinst, 1 as *const u16);
        }
        if h != 0 {
            ICON_SMALL_CACHE.store(h, Ordering::Release);
        }
        h
    }

    /// Enables Win10/Win11 DWM drop-shadow and Win11 native rounded corners for custom-chrome
    /// borderless (`WS_POPUP`) windows, plus dark-mode DWM hints.
    pub unsafe fn apply_custom_chrome(hwnd: HWND) {
        if hwnd == 0 {
            return;
        }
        Self::apply_dwm_titlebar(hwnd);

        let dwm = to_wide("dwmapi.dll");
        let h_dwm = LoadLibraryW(dwm.as_ptr());
        if h_dwm == 0 {
            return;
        }

        let proc_attr = GetProcAddress(h_dwm, b"DwmSetWindowAttribute\0".as_ptr());
        if !proc_attr.is_null() {
            let set_attr: unsafe extern "system" fn(
                HWND,
                u32,
                *const std::ffi::c_void,
                u32,
            ) -> i32 = std::mem::transmute(proc_attr);
            // DWMWA_NCRENDERING_POLICY (2) = DWMNCRP_ENABLED (2)
            let ncrp: i32 = 2;
            let _ = set_attr(
                hwnd,
                2,
                &ncrp as *const i32 as *const std::ffi::c_void,
                std::mem::size_of::<i32>() as u32,
            );
            // DWMWA_WINDOW_CORNER_PREFERENCE (33) = DWMWCP_ROUND (2) [Win11, harmlessly ignored on Win10]
            let corner: i32 = 2;
            let _ = set_attr(
                hwnd,
                33,
                &corner as *const i32 as *const std::ffi::c_void,
                std::mem::size_of::<i32>() as u32,
            );
        }

        let proc_ext = GetProcAddress(h_dwm, b"DwmExtendFrameIntoClientArea\0".as_ptr());
        if !proc_ext.is_null() {
            let ext: unsafe extern "system" fn(HWND, *const DwmMargins) -> i32 =
                std::mem::transmute(proc_ext);
            // Extending bottom margin by 1px activates authentic Win10/11 DWM drop shadow on WS_POPUP
            let margins = DwmMargins {
                cx_left: 0,
                cx_right: 0,
                cy_top: 0,
                cy_bottom: 1,
            };
            let _ = ext(hwnd, &margins);
        }
    }

    fn chrome_hit_btn(w: i32, x: i32, y: i32, allow_min: bool) -> u8 {
        if !(0..CHROME_BTN_H).contains(&y) {
            return 0;
        }
        if x >= w - CHROME_BTN_W && x < w {
            return 2; // Close
        }
        if allow_min && x >= w - CHROME_BTN_W * 2 && x < w - CHROME_BTN_W {
            return 1; // Minimize
        }
        0
    }

    unsafe fn invalidate_chrome_strip(hwnd: HWND, w: i32) {
        let rc = RECT {
            left: (w - CHROME_BTN_W * 2 - 4).max(0),
            top: 0,
            right: w,
            bottom: CHROME_BTN_H + 2,
        };
        InvalidateRect(hwnd, &rc, FALSE);
    }

    /// Unified message handler for Bornomala custom title bar dragging, hover, Minimize, and Close.
    /// Returns `Some(LRESULT)` when handled directly.
    pub unsafe fn handle_chrome_message(
        hwnd: HWND,
        msg: u32,
        _wparam: WPARAM,
        lparam: LPARAM,
        drag_h: i32,
        allow_min: bool,
    ) -> Option<LRESULT> {
        let mut crc: RECT = std::mem::zeroed();
        GetClientRect(hwnd, &mut crc);
        let w = crc.right - crc.left;

        match msg {
            WM_NCHITTEST => {
                let mut pt = POINT {
                    x: (lparam & 0xFFFF) as i16 as i32,
                    y: ((lparam >> 16) & 0xFFFF) as i16 as i32,
                };
                ScreenToClient(hwnd, &mut pt);
                if Self::chrome_hit_btn(w, pt.x, pt.y, allow_min) != 0 {
                    return Some(HTCLIENT);
                }
                if pt.y >= 0 && pt.y < drag_h && pt.x >= 0 && pt.x < w {
                    return Some(HTCAPTION);
                }
                None
            }
            WM_MOUSEMOVE => {
                let x = (lparam & 0xFFFF) as i16 as i32;
                let y = ((lparam >> 16) as i16) as i32;
                let btn = Self::chrome_hit_btn(w, x, y, allow_min);
                let prev_hwnd = CHROME_HOVER_HWND.load(Ordering::Acquire);
                let prev_btn = CHROME_HOVER_BTN.load(Ordering::Acquire);
                if prev_hwnd != hwnd || prev_btn != btn {
                    if prev_hwnd != 0 && prev_hwnd != hwnd && IsWindow(prev_hwnd) != 0 {
                        let mut prc: RECT = std::mem::zeroed();
                        GetClientRect(prev_hwnd, &mut prc);
                        Self::invalidate_chrome_strip(prev_hwnd, prc.right - prc.left);
                    }
                    CHROME_HOVER_HWND.store(if btn != 0 { hwnd } else { 0 }, Ordering::Release);
                    CHROME_HOVER_BTN.store(btn, Ordering::Release);
                    Self::invalidate_chrome_strip(hwnd, w);
                }
                if btn != 0 {
                    let mut tme = TRACKMOUSEEVENT {
                        cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
                        dwFlags: TME_LEAVE,
                        hwndTrack: hwnd,
                        dwHoverTime: 0,
                    };
                    TrackMouseEvent(&mut tme);
                    return Some(0);
                }
                None
            }
            WM_MOUSELEAVE => {
                let mut changed = false;
                if CHROME_HOVER_HWND.load(Ordering::Acquire) == hwnd {
                    CHROME_HOVER_HWND.store(0, Ordering::Release);
                    CHROME_HOVER_BTN.store(0, Ordering::Release);
                    changed = true;
                }
                if CHROME_PRESS_HWND.load(Ordering::Acquire) == hwnd {
                    CHROME_PRESS_HWND.store(0, Ordering::Release);
                    CHROME_PRESS_BTN.store(0, Ordering::Release);
                    changed = true;
                }
                if changed {
                    Self::invalidate_chrome_strip(hwnd, w);
                }
                None
            }
            WM_LBUTTONDOWN => {
                let x = (lparam & 0xFFFF) as i16 as i32;
                let y = ((lparam >> 16) as i16) as i32;
                let btn = Self::chrome_hit_btn(w, x, y, allow_min);
                if btn != 0 {
                    CHROME_PRESS_HWND.store(hwnd, Ordering::Release);
                    CHROME_PRESS_BTN.store(btn, Ordering::Release);
                    SetCapture(hwnd);
                    Self::invalidate_chrome_strip(hwnd, w);
                    return Some(0);
                }
                None
            }
            WM_LBUTTONUP => {
                if CHROME_PRESS_HWND.load(Ordering::Acquire) == hwnd {
                    let pressed = CHROME_PRESS_BTN.swap(0, Ordering::AcqRel);
                    CHROME_PRESS_HWND.store(0, Ordering::Release);
                    if pressed != 0 {
                        ReleaseCapture();
                        Self::invalidate_chrome_strip(hwnd, w);
                        let x = (lparam & 0xFFFF) as i16 as i32;
                        let y = ((lparam >> 16) as i16) as i32;
                        if Self::chrome_hit_btn(w, x, y, allow_min) == pressed {
                            if pressed == 2 {
                                PostMessageW(hwnd, WM_CLOSE, 0, 0);
                            } else if pressed == 1 {
                                ShowWindow(hwnd, SW_MINIMIZE);
                            }
                        }
                        return Some(0);
                    }
                }
                None
            }
            _ => None,
        }
    }

    /// Draws the top-right custom Minimize (`—`) and Close (`✕`) caption buttons cleanly via GDI.
    pub unsafe fn draw_chrome_buttons(
        hdc: HDC,
        hwnd: HWND,
        w: i32,
        allow_min: bool,
        th: &WinTheme,
    ) {
        let hovered = if CHROME_HOVER_HWND.load(Ordering::Acquire) == hwnd {
            CHROME_HOVER_BTN.load(Ordering::Acquire)
        } else {
            0
        };
        let pressed = if CHROME_PRESS_HWND.load(Ordering::Acquire) == hwnd {
            CHROME_PRESS_BTN.load(Ordering::Acquire)
        } else {
            0
        };

        // 1. Close button (top-right, crimson highlight on hover/press)
        let close_rc = RECT {
            left: w - CHROME_BTN_W,
            top: 0,
            right: w,
            bottom: CHROME_BTN_H,
        };
        if hovered == 2 || pressed == 2 {
            let bg_c = if pressed == 2 {
                rgb(184, 28, 34)
            } else {
                th.accent_red
            };
            let br = CreateSolidBrush(bg_c);
            FillRect(hdc, &close_rc, br);
            DeleteObject(br);
        }

        let icon_color = th.header_text;
        let x_pen = CreatePen(PS_SOLID, 2, icon_color);
        let old_pen = SelectObject(hdc, x_pen);
        let cx = close_rc.left + CHROME_BTN_W / 2;
        let cy = CHROME_BTN_H / 2;
        MoveToEx(hdc, cx - 5, cy - 5, std::ptr::null_mut());
        LineTo(hdc, cx + 6, cy + 6);
        MoveToEx(hdc, cx + 5, cy - 5, std::ptr::null_mut());
        LineTo(hdc, cx - 6, cy + 6);

        // 2. Minimize button (optional, left of Close)
        if allow_min {
            let min_rc = RECT {
                left: w - CHROME_BTN_W * 2,
                top: 0,
                right: w - CHROME_BTN_W,
                bottom: CHROME_BTN_H,
            };
            if hovered == 1 || pressed == 1 {
                let min_bg = if pressed == 1 {
                    rgb(22, 134, 96)
                } else if th.mode == ThemeMode::HighContrast {
                    rgb(40, 40, 40)
                } else {
                    rgb(14, 126, 90)
                };
                let br = CreateSolidBrush(min_bg);
                FillRect(hdc, &min_rc, br);
                DeleteObject(br);
            }
            let mx = min_rc.left + CHROME_BTN_W / 2;
            let my = CHROME_BTN_H / 2;
            MoveToEx(hdc, mx - 5, my, std::ptr::null_mut());
            LineTo(hdc, mx + 6, my);
        }

        SelectObject(hdc, old_pen);
        DeleteObject(x_pen);
    }

    /// Draws a unified Bornomala custom emerald titlebar (`0..hdr_h`) with optional app icon,
    /// title text (`DT_END_ELLIPSIS`), and Minimize / Close caption buttons.
    #[allow(clippy::too_many_arguments)]
    pub unsafe fn draw_custom_titlebar(
        hdc: HDC,
        hwnd: HWND,
        w: i32,
        hdr_h: i32,
        title: &str,
        draw_small_icon: bool,
        allow_min: bool,
        th: &WinTheme,
    ) {
        let hdr_brush = CreateSolidBrush(th.header_bg);
        let h_rc = RECT {
            left: 0,
            top: 0,
            right: w,
            bottom: hdr_h,
        };
        FillRect(hdc, &h_rc, hdr_brush);
        DeleteObject(hdr_brush);

        let mut text_left = 16;
        if draw_small_icon {
            let icon = Self::app_icon_small();
            if icon != 0 {
                let iy = ((hdr_h - 20) / 2).max(4);
                DrawIconEx(hdc, 12, iy, icon, 20, 20, 0, 0, DI_NORMAL);
                text_left = 40;
            }
        }

        SetBkMode(hdc, TRANSPARENT);
        let f_hdr = Self::create_nirmala_font(-15, FW_BOLD);
        let old_f = SelectObject(hdc, f_hdr);
        SetTextColor(hdc, th.header_text);
        let right_pad = if allow_min {
            CHROME_BTN_W * 2 + 10
        } else {
            CHROME_BTN_W + 10
        };
        let mut t_rc = RECT {
            left: text_left,
            top: 0,
            right: (w - right_pad).max(text_left + 40),
            bottom: hdr_h,
        };
        DrawTextW(
            hdc,
            to_wide(title).as_ptr(),
            -1,
            &mut t_rc,
            DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX | DT_END_ELLIPSIS,
        );
        SelectObject(hdc, old_f);
        DeleteObject(f_hdr);

        Self::draw_chrome_buttons(hdc, hwnd, w, allow_min, th);
    }

    /// Draws a clean 1px border frame around borderless custom-chrome windows.
    pub unsafe fn draw_window_border(hdc: HDC, w: i32, h: i32, th: &WinTheme) {
        let br = CreateSolidBrush(th.border);
        let rc = RECT {
            left: 0,
            top: 0,
            right: w,
            bottom: h,
        };
        FrameRect(hdc, &rc, br);
        DeleteObject(br);
    }
}
