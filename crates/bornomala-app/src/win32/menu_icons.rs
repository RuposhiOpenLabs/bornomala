//! Pre-rasterized Custom SVG Menu Icons (Bornomala Logo Palette).
//!
//! Embeds 25 premultiplied PARGB32 bitmaps rasterized from `assets/icons/menu/*.svg`
//! at three Win32 DPI buckets (`16x16`, `20x20`, `24x24`) so `HMENU` popup items
//! render crisply at any monitor scale on Windows 10 and Windows 11.

#![allow(dead_code, static_mut_refs)]

use super::api::*;
use std::ffi::c_void;

const MENU_ICON_COUNT: usize = 25;
const SIZES: [i32; 3] = [16, 20, 24];
const MENU_ICONS_BGRA: &[u8] = include_bytes!("menu_icons_bgra.bin");

#[repr(usize)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuIconId {
    BrandLogo = 0,
    GroupModes = 1,
    GroupTyping = 2,
    GroupTools = 3,
    ToggleBar = 4,
    SendToTray = 5,
    Settings = 6,
    GroupHelp = 7,
    Exit = 8,
    ModeUnicode = 9,
    ModeAnsi = 10,
    ModePhonetic = 11,
    ModeEnglish = 12,
    OptBanglaDigits = 13,
    OptAtomicBackspace = 14,
    OptPerAppSwitch = 15,
    ToolDate = 16,
    ToolConverter = 17,
    ToolKothay = 18,
    ToolOsk = 19,
    ToolSnippet = 20,
    HelpWhatsNew = 21,
    HelpUpdate = 22,
    HelpAbout = 23,
    HelpGitHub = 24,
}

static mut CACHED_HBITMAPS: [[HBITMAP; MENU_ICON_COUNT]; 3] = [[0; MENU_ICON_COUNT]; 3];

/// Maps Windows `SM_CXSMICON` to our nearest pre-rasterized bucket index & pixel size.
pub fn select_bucket(sm_cxsmicon: i32) -> (usize, i32) {
    if sm_cxsmicon >= 23 {
        (2, SIZES[2])
    } else if sm_cxsmicon >= 19 {
        (1, SIZES[1])
    } else {
        (0, SIZES[0])
    }
}

/// Returns the premultiplied top-down BGRA slice for `id` in `bucket` (`0..3`).
pub fn icon_bytes(id: MenuIconId, bucket: usize) -> Option<&'static [u8]> {
    let sz = *SIZES.get(bucket)? as usize;
    let icon_bytes_len = sz * sz * 4;
    let mut bucket_offset = 0usize;
    for b in 0..bucket {
        let prev_sz = SIZES[b] as usize;
        bucket_offset += MENU_ICON_COUNT * prev_sz * prev_sz * 4;
    }
    let start = bucket_offset + (id as usize) * icon_bytes_len;
    let end = start + icon_bytes_len;
    MENU_ICONS_BGRA.get(start..end)
}

unsafe fn get_or_create_bitmap(id: MenuIconId) -> HBITMAP {
    let (bucket, px) = select_bucket(GetSystemMetrics(SM_CXSMICON));
    let idx = id as usize;
    let cached = CACHED_HBITMAPS[bucket][idx];
    if cached != 0 {
        return cached;
    }

    let Some(src) = icon_bytes(id, bucket) else {
        return 0;
    };

    let hdc = GetDC(0);
    let mut bmi: BITMAPINFO = std::mem::zeroed();
    bmi.bmiHeader.biSize = std::mem::size_of::<BITMAPINFOHEADER>() as u32;
    bmi.bmiHeader.biWidth = px;
    bmi.bmiHeader.biHeight = -px; // Top-down 32-bit PARGB DIB for Vista+/Win10/Win11 HMENU
    bmi.bmiHeader.biPlanes = 1;
    bmi.bmiHeader.biBitCount = 32;
    bmi.bmiHeader.biCompression = BI_RGB;

    let mut bits: *mut c_void = std::ptr::null_mut();
    let hbm = CreateDIBSection(hdc, &bmi, DIB_RGB_COLORS, &mut bits, 0, 0);
    if hdc != 0 {
        ReleaseDC(0, hdc);
    }

    if hbm != 0 && !bits.is_null() {
        std::ptr::copy_nonoverlapping(src.as_ptr(), bits as *mut u8, src.len());
        CACHED_HBITMAPS[bucket][idx] = hbm;
        return hbm;
    }

    if hbm != 0 {
        DeleteObject(hbm);
    }
    0
}

/// Applies `MNS_CHECKORBMP` so non-checkable menus collapse the check gutter and
/// place each item's `hbmpItem` icon cleanly in a single aligned left margin.
pub unsafe fn enable_compact_icon_gutter(hmenu: HMENU) {
    if hmenu == 0 {
        return;
    }
    let mut mi: MENUINFO = std::mem::zeroed();
    mi.cbSize = std::mem::size_of::<MENUINFO>() as u32;
    mi.fMask = MIM_STYLE;
    mi.dwStyle = MNS_CHECKORBMP;
    SetMenuInfo(hmenu, &mi);
}

/// Attaches a cached premultiplied ARGB menu bitmap to the most recently appended item.
pub unsafe fn attach_to_last_item(hmenu: HMENU, id: MenuIconId) {
    if hmenu == 0 {
        return;
    }
    let count = GetMenuItemCount(hmenu);
    if count <= 0 {
        return;
    }
    let hbm = get_or_create_bitmap(id);
    if hbm == 0 {
        return;
    }
    let mut mii: MENUITEMINFOW = std::mem::zeroed();
    mii.cbSize = std::mem::size_of::<MENUITEMINFOW>() as u32;
    mii.fMask = MIIM_BITMAP;
    mii.hbmpItem = hbm;
    SetMenuItemInfoW(hmenu, (count - 1) as u32, TRUE, &mii);
}

/// Releases all cached GDI `HBITMAP` menu icon handles on application shutdown.
pub unsafe fn cleanup() {
    for bucket in CACHED_HBITMAPS.iter_mut() {
        for hbm in bucket.iter_mut() {
            if *hbm != 0 {
                DeleteObject(*hbm);
                *hbm = 0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atlas_binary_matches_expected_size_and_slices() {
        let expected: usize = SIZES
            .iter()
            .map(|&s| MENU_ICON_COUNT * (s as usize) * (s as usize) * 4)
            .sum();
        assert_eq!(MENU_ICONS_BGRA.len(), expected);

        for b in 0..SIZES.len() {
            let len = (SIZES[b] as usize) * (SIZES[b] as usize) * 4;
            assert_eq!(icon_bytes(MenuIconId::BrandLogo, b).unwrap().len(), len);
            assert_eq!(icon_bytes(MenuIconId::HelpGitHub, b).unwrap().len(), len);
        }
        assert!(icon_bytes(MenuIconId::BrandLogo, 3).is_none());
    }

    #[test]
    fn dpi_bucket_selection_covers_windows_scales() {
        assert_eq!(select_bucket(16), (0, 16));
        assert_eq!(select_bucket(18), (0, 16));
        assert_eq!(select_bucket(20), (1, 20));
        assert_eq!(select_bucket(24), (2, 24));
        assert_eq!(select_bucket(32), (2, 24));
    }

    #[test]
    fn win32_menu_struct_sizes_match_windows_abi() {
        if cfg!(target_pointer_width = "64") {
            assert_eq!(std::mem::size_of::<MENUINFO>(), 40);
            assert_eq!(std::mem::size_of::<MENUITEMINFOW>(), 80);
        } else {
            assert_eq!(std::mem::size_of::<MENUINFO>(), 28);
            assert_eq!(std::mem::size_of::<MENUITEMINFOW>(), 48);
        }
    }
}
