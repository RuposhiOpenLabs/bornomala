//! Unified Win32 GDI Theme Bridge powered by `bornomala_ui::{ThemeMode, ThemePalette}`.
//! Translates Light (Desi Parchment & Flag Emerald), Dark, and High-Contrast modes
//! consistently across all native Bornomala windows and Windows 10/11 DWM titlebars.

use super::api::*;
use bornomala_ui::{ThemeMode, ThemePalette};
use std::sync::atomic::{AtomicU8, Ordering};

static ACTIVE_THEME_IDX: AtomicU8 = AtomicU8::new(0);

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
                // DWMWA_USE_IMMERSIVE_DARK_MODE (20 for Win11/Win10 20H1+, fallback 19)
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
}
