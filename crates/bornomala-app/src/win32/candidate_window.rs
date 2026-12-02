//! Floating Candidate & Live Suggestion Window for Bornomala Phonetic Mode.
//!
//! Anchored just below the caret in the active target window, showing Roman input query,
//! paginated ranked Bangla suggestions (9 per page with PgUp/PgDn/MouseWheel), source badges,
//! and active selection highlight. Respects Light/Dark/High-Contrast themes cleanly.

use super::api::*;
use super::theme::WinTheme;
use bornomala_ui::ThemeMode;
use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, AtomicPtr, Ordering};
use std::sync::Mutex;

const WINDOW_CLASS_NAME: &str = "BornomalaCandidateWindow";
const PAGE_SIZE: usize = 9;
const CANDIDATE_ITEM_HEIGHT: i32 = 28;
const HEADER_HEIGHT: i32 = 26;
const FOOTER_HEIGHT: i32 = 22;
const MIN_WINDOW_WIDTH: i32 = 270;
const MAX_WINDOW_WIDTH: i32 = 460;
const WM_CANDIDATE_SYNC: u32 = WM_USER + 400;
const OBJID_CARET: u32 = 0xFFFFFFF8;

static mut CANDIDATE_HWND: HWND = 0;
static CANDIDATE_VISIBLE: AtomicBool = AtomicBool::new(false);
static CANDIDATE_STATE: Mutex<CandidateState> = Mutex::new(CandidateState::new());

struct CandidateState {
    roman_query: String,
    candidates: Vec<String>,
    sources: Vec<String>,
    selected_idx: usize,
    font_bengali: HFONT,
    font_header: HFONT,
    font_badge: HFONT,
    cached_theme_mode: Option<ThemeMode>,
    brush_bg: HBRUSH,
    brush_header: HBRUSH,
    brush_selected: HBRUSH,
    brush_border: HBRUSH,
    brush_footer: HBRUSH,
}

impl CandidateState {
    const fn new() -> Self {
        Self {
            roman_query: String::new(),
            candidates: Vec::new(),
            sources: Vec::new(),
            selected_idx: 0,
            font_bengali: 0,
            font_header: 0,
            font_badge: 0,
            cached_theme_mode: None,
            brush_bg: 0,
            brush_header: 0,
            brush_selected: 0,
            brush_border: 0,
            brush_footer: 0,
        }
    }

    unsafe fn ensure_theme_brushes(&mut self, theme: &WinTheme) {
        if self.cached_theme_mode == Some(theme.mode) && self.brush_bg != 0 {
            return;
        }
        for b in [
            &mut self.brush_bg,
            &mut self.brush_header,
            &mut self.brush_selected,
            &mut self.brush_border,
            &mut self.brush_footer,
        ] {
            if *b != 0 {
                DeleteObject(*b);
                *b = 0;
            }
        }
        self.brush_bg = CreateSolidBrush(theme.bg);
        self.brush_header = CreateSolidBrush(theme.header_bg);
        self.brush_selected = CreateSolidBrush(theme.accent_red);
        self.brush_border = CreateSolidBrush(theme.border);
        self.brush_footer = CreateSolidBrush(theme.surface_hover);
        self.cached_theme_mode = Some(theme.mode);
    }
}

#[repr(C)]
struct ComGuid {
    data1: u32,
    data2: u16,
    data3: u16,
    data4: [u8; 8],
}

#[repr(C)]
struct ComVariant {
    vt: u16,
    w_reserved1: u16,
    w_reserved2: u16,
    w_reserved3: u16,
    data: [usize; 2],
}

const IID_IACCESSIBLE: ComGuid = ComGuid {
    data1: 0x618736e0,
    data2: 0x3c3d,
    data3: 0x11cf,
    data4: [0x81, 0x0c, 0x00, 0xaa, 0x00, 0x38, 0x9b, 0x71],
};

type AccessibleObjectFromWindowFn =
    unsafe extern "system" fn(HWND, u32, *const ComGuid, *mut *mut c_void) -> i32;

static OLEACC_PROC: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());
static COM_INITIALIZED: AtomicBool = AtomicBool::new(false);

pub struct CandidateWindow;

impl CandidateWindow {
    pub fn init(hinstance: HINSTANCE) {
        unsafe {
            let class_name_w = to_wide(WINDOW_CLASS_NAME);

            let wnd_class = WNDCLASSEXW {
                cbSize: std::mem::size_of::<WNDCLASSEXW>() as u32,
                style: CS_HREDRAW | CS_VREDRAW,
                lpfnWndProc: Some(candidate_window_proc),
                cbClsExtra: 0,
                cbWndExtra: 0,
                hInstance: hinstance,
                hIcon: 0,
                hCursor: LoadCursorW(0, 32512 as *const u16),
                hbrBackground: 0,
                lpszMenuName: std::ptr::null(),
                lpszClassName: class_name_w.as_ptr(),
                hIconSm: 0,
            };

            RegisterClassExW(&wnd_class);

            CANDIDATE_HWND = CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
                class_name_w.as_ptr(),
                class_name_w.as_ptr(),
                WS_POPUP,
                0,
                0,
                MIN_WINDOW_WIDTH,
                100,
                0,
                0,
                hinstance,
                std::ptr::null_mut(),
            );

            // Initialize GDI resources with Nirmala UI (Windows built-in Bengali + Latin ClearType font)
            if let Ok(mut state) = CANDIDATE_STATE.lock() {
                state.font_bengali = WinTheme::create_nirmala_font(-16, 600);
                state.font_header = WinTheme::create_nirmala_font(-12, FW_BOLD);
                state.font_badge = WinTheme::create_nirmala_font(-11, FW_NORMAL);
                let theme = WinTheme::current();
                state.ensure_theme_brushes(&theme);
            }
        }
    }

    pub fn reload_theme() {
        unsafe {
            if CANDIDATE_HWND != 0 {
                if let Ok(mut state) = CANDIDATE_STATE.lock() {
                    let theme = WinTheme::current();
                    state.ensure_theme_brushes(&theme);
                }
                if Self::is_visible() {
                    InvalidateRect(CANDIDATE_HWND, std::ptr::null(), TRUE);
                }
            }
        }
    }

    /// Update candidate list and schedule popup refresh asynchronously so WH_KEYBOARD_LL never blocks.
    #[allow(dead_code)]
    pub fn update_and_show(roman: &str, candidates: &[String], selected_idx: usize) {
        Self::update_and_show_with_sources(roman, candidates, &[], selected_idx);
    }

    pub fn update_and_show_with_sources(
        roman: &str,
        candidates: &[String],
        sources: &[String],
        selected_idx: usize,
    ) {
        unsafe {
            if CANDIDATE_HWND == 0 || candidates.is_empty() {
                Self::hide();
                return;
            }

            if let Ok(mut state) = CANDIDATE_STATE.lock() {
                state.roman_query = roman.to_string();
                state.candidates = candidates.to_vec();
                state.sources = sources.to_vec();
                state.selected_idx = selected_idx.min(candidates.len() - 1);
            }
            CANDIDATE_VISIBLE.store(true, Ordering::SeqCst);
            PostMessageW(CANDIDATE_HWND, WM_CANDIDATE_SYNC, 0, 0);
        }
    }

    pub fn hide() {
        CANDIDATE_VISIBLE.store(false, Ordering::SeqCst);
        unsafe {
            if CANDIDATE_HWND != 0 {
                ShowWindow(CANDIDATE_HWND, SW_HIDE);
            }
        }
    }

    pub fn is_visible() -> bool {
        CANDIDATE_VISIBLE.load(Ordering::SeqCst)
    }

    /// Fast lock-free check used by WH_MOUSE_LL to detect clicks outside the popup.
    pub fn contains_screen_point(pt: POINT) -> bool {
        unsafe {
            if CANDIDATE_HWND == 0 || !Self::is_visible() {
                return false;
            }
            let mut rc: RECT = std::mem::zeroed();
            if GetWindowRect(CANDIDATE_HWND, &mut rc) != 0 {
                PtInRect(&rc, pt) != 0
            } else {
                false
            }
        }
    }

    unsafe fn sync_window_layout_and_position(hwnd: HWND) {
        if !CANDIDATE_VISIBLE.load(Ordering::SeqCst) {
            ShowWindow(hwnd, SW_HIDE);
            return;
        }

        let (roman, page_items, has_pagination) = {
            match CANDIDATE_STATE.lock() {
                Ok(state) => {
                    if state.candidates.is_empty() {
                        ShowWindow(hwnd, SW_HIDE);
                        return;
                    }
                    let page = state.selected_idx / PAGE_SIZE;
                    let start = page * PAGE_SIZE;
                    let end = (start + PAGE_SIZE).min(state.candidates.len());
                    let items: Vec<String> = state.candidates[start..end].to_vec();
                    let has_pages = state.candidates.len() > PAGE_SIZE;
                    (state.roman_query.clone(), items, has_pages)
                }
                Err(_) => return,
            }
        };

        let display_count = page_items.len();
        let footer_h = if has_pagination { FOOTER_HEIGHT + 2 } else { 0 };
        let window_height =
            HEADER_HEIGHT + (display_count as i32 * CANDIDATE_ITEM_HEIGHT) + footer_h + 8;
        let window_width = Self::measure_width(hwnd, &roman, &page_items);
        let (anchor_x, anchor_y) = Self::get_caret_screen_pos(window_width, window_height);

        SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            anchor_x,
            anchor_y,
            window_width,
            window_height,
            SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );

        InvalidateRect(hwnd, std::ptr::null(), FALSE);
    }

    unsafe fn measure_width(hwnd: HWND, roman: &str, items: &[String]) -> i32 {
        let mut max_w = MIN_WINDOW_WIDTH;
        let hdc = GetDC(hwnd);
        if hdc != 0 {
            if let Ok(state) = CANDIDATE_STATE.lock() {
                let old_font = SelectObject(hdc, state.font_header);
                let header_label = format!("  বর্ণমালা  •  [{}]  ", roman);
                let mut rc = RECT {
                    left: 0,
                    top: 0,
                    right: 0,
                    bottom: 0,
                };
                let wide_header = to_wide(&header_label);
                DrawTextW(
                    hdc,
                    wide_header.as_ptr(),
                    -1,
                    &mut rc,
                    DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX,
                );
                max_w = max_w.max(rc.right + 24);

                SelectObject(hdc, state.font_bengali);
                for (i, item) in items.iter().enumerate() {
                    let cand_str = format!(" {}. {}   [অভিধান] ", i + 1, item);
                    let wide_cand = to_wide(&cand_str);
                    let mut c_rc = RECT {
                        left: 0,
                        top: 0,
                        right: 0,
                        bottom: 0,
                    };
                    DrawTextW(
                        hdc,
                        wide_cand.as_ptr(),
                        -1,
                        &mut c_rc,
                        DT_CALCRECT | DT_SINGLELINE | DT_NOPREFIX,
                    );
                    max_w = max_w.max(c_rc.right + 24);
                }
                SelectObject(hdc, old_font);
            }
            ReleaseDC(hwnd, hdc);
        }
        max_w.clamp(MIN_WINDOW_WIDTH, MAX_WINDOW_WIDTH)
    }

    unsafe fn query_msaa_caret(target_hwnd: HWND) -> Option<POINT> {
        if target_hwnd == 0 {
            return None;
        }
        if !COM_INITIALIZED.swap(true, Ordering::SeqCst) {
            let ole32 = to_wide("ole32.dll");
            let h_ole32 = LoadLibraryW(ole32.as_ptr());
            if h_ole32 != 0 {
                let proc = GetProcAddress(h_ole32, b"CoInitializeEx\0".as_ptr());
                if !proc.is_null() {
                    let co_init: unsafe extern "system" fn(*mut c_void, u32) -> i32 =
                        std::mem::transmute(proc);
                    let _ = co_init(std::ptr::null_mut(), 2); // COINIT_APARTMENTTHREADED
                }
            }
        }

        let mut proc_ptr = OLEACC_PROC.load(Ordering::Acquire);
        if proc_ptr.is_null() {
            let oleacc = to_wide("oleacc.dll");
            let h_oleacc = LoadLibraryW(oleacc.as_ptr());
            if h_oleacc != 0 {
                let proc = GetProcAddress(h_oleacc, b"AccessibleObjectFromWindow\0".as_ptr());
                if !proc.is_null() {
                    OLEACC_PROC.store(proc, Ordering::Release);
                    proc_ptr = proc;
                }
            }
        }

        if proc_ptr.is_null() {
            return None;
        }
        let acc_fn: AccessibleObjectFromWindowFn = std::mem::transmute(proc_ptr);
        let mut p_acc: *mut c_void = std::ptr::null_mut();
        let hr = acc_fn(target_hwnd, OBJID_CARET, &IID_IACCESSIBLE, &mut p_acc);
        if hr < 0 || p_acc.is_null() {
            return None;
        }

        let vtbl = *(p_acc as *const *const *const c_void);
        let acc_location: unsafe extern "system" fn(
            *mut c_void,
            *mut i32,
            *mut i32,
            *mut i32,
            *mut i32,
            ComVariant,
        ) -> i32 = std::mem::transmute(*vtbl.add(22));
        let release: unsafe extern "system" fn(*mut c_void) -> u32 =
            std::mem::transmute(*vtbl.add(2));

        let var_self = ComVariant {
            vt: 3, // VT_I4 (CHILDID_SELF = 0)
            w_reserved1: 0,
            w_reserved2: 0,
            w_reserved3: 0,
            data: [0, 0],
        };

        let (mut left, mut top, mut width, mut height) = (0i32, 0i32, 0i32, 0i32);
        let loc_hr = acc_location(p_acc, &mut left, &mut top, &mut width, &mut height, var_self);
        release(p_acc);

        if loc_hr == 0 && (width > 0 || height > 0) && (left != 0 || top != 0) {
            Some(POINT {
                x: left,
                y: top + height.max(16) + 4,
            })
        } else {
            None
        }
    }

    /// Calculate screen anchor coordinates for caret, clamped to active monitor.
    unsafe fn get_caret_screen_pos(window_width: i32, window_height: i32) -> (i32, i32) {
        let mut caret_pt = POINT { x: 0, y: 0 };
        let mut found_caret = false;

        let hwnd_fg = GetForegroundWindow();
        if hwnd_fg != 0 {
            let thread_id = GetWindowThreadProcessId(hwnd_fg, std::ptr::null_mut());
            let mut gui_info: GUITHREADINFO = std::mem::zeroed();
            gui_info.cbSize = std::mem::size_of::<GUITHREADINFO>() as u32;

            let got_gui = GetGUIThreadInfo(thread_id, &mut gui_info) != 0;
            if got_gui
                && gui_info.hwndCaret != 0
                && (gui_info.rcCaret.right > gui_info.rcCaret.left
                    || gui_info.rcCaret.bottom > gui_info.rcCaret.top)
            {
                caret_pt.x = gui_info.rcCaret.left;
                caret_pt.y = gui_info.rcCaret.bottom + 4;
                ClientToScreen(gui_info.hwndCaret, &mut caret_pt);
                found_caret = true;
            }

            if !found_caret {
                let acc_target = if got_gui && gui_info.hwndFocus != 0 {
                    gui_info.hwndFocus
                } else {
                    hwnd_fg
                };
                if let Some(pt) = Self::query_msaa_caret(acc_target) {
                    caret_pt = pt;
                    found_caret = true;
                }
            }

            // Smart fallback: keep popup inside active window rather than at a distant idle mouse cursor
            if !found_caret {
                let mut cursor_pt = POINT { x: 0, y: 0 };
                let mut fg_rc: RECT = std::mem::zeroed();
                if GetCursorPos(&mut cursor_pt) != 0
                    && GetWindowRect(hwnd_fg, &mut fg_rc) != 0
                    && PtInRect(&fg_rc, cursor_pt) != 0
                {
                    caret_pt = POINT {
                        x: cursor_pt.x,
                        y: cursor_pt.y + 18,
                    };
                    found_caret = true;
                } else {
                    let anchor_hwnd = if got_gui && gui_info.hwndFocus != 0 {
                        gui_info.hwndFocus
                    } else {
                        hwnd_fg
                    };
                    let mut focus_rc: RECT = std::mem::zeroed();
                    if GetWindowRect(anchor_hwnd, &mut focus_rc) != 0 {
                        caret_pt = POINT {
                            x: focus_rc.left + 20,
                            y: focus_rc.top + 40,
                        };
                        found_caret = true;
                    }
                }
            }
        }

        if !found_caret {
            GetCursorPos(&mut caret_pt);
            caret_pt.y += 18;
        }

        // Clamp to monitor work area
        let hmon = MonitorFromPoint(caret_pt, MONITOR_DEFAULTTONEAREST);
        let mut mi: MONITORINFO = std::mem::zeroed();
        mi.cbSize = std::mem::size_of::<MONITORINFO>() as u32;

        let (mut final_x, mut final_y) = (caret_pt.x, caret_pt.y);

        if GetMonitorInfoW(hmon, &mut mi) != 0 {
            let work_left = mi.rcWork.left;
            let work_top = mi.rcWork.top;
            let work_right = mi.rcWork.right;
            let work_bottom = mi.rcWork.bottom;

            // Flip above caret if overflowing bottom
            if final_y + window_height > work_bottom {
                final_y = (caret_pt.y - window_height - 24).max(work_top);
            }

            // Clamp horizontal
            if final_x + window_width > work_right {
                final_x = work_right - window_width - 8;
            }
            if final_x < work_left {
                final_x = work_left + 8;
            }
        }

        (final_x, final_y)
    }
}

unsafe extern "system" fn candidate_window_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_CANDIDATE_SYNC => {
            CandidateWindow::sync_window_layout_and_position(hwnd);
            0
        }
        WM_MOUSEACTIVATE => MA_NOACTIVATE,
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);

            let mut rect: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut rect);
            let theme = WinTheme::current();

            if let Ok(mut state) = CANDIDATE_STATE.lock() {
                state.ensure_theme_brushes(&theme);
                // Double buffering
                let mem_dc = CreateCompatibleDC(hdc);
                let mem_bm = CreateCompatibleBitmap(hdc, rect.right, rect.bottom);
                let old_bm = SelectObject(mem_dc, mem_bm);

                // 1. Background & Outer Border
                FillRect(mem_dc, &rect, state.brush_bg);
                FrameRect(mem_dc, &rect, state.brush_border);

                // 3. Header: Roman Query Bar
                let header_rc = RECT {
                    left: 2,
                    top: 2,
                    right: rect.right - 2,
                    bottom: HEADER_HEIGHT,
                };
                FillRect(mem_dc, &header_rc, state.brush_header);

                SetBkMode(mem_dc, TRANSPARENT);
                SetTextColor(mem_dc, theme.header_text);
                let old_font = SelectObject(mem_dc, state.font_header);

                let total_pages = (state.candidates.len() + PAGE_SIZE - 1) / PAGE_SIZE;
                let cur_page = state.selected_idx / PAGE_SIZE;
                let header_label = if total_pages > 1 {
                    format!(
                        " বর্ণমালা  •  [{}]  ({}/{})",
                        state.roman_query,
                        cur_page + 1,
                        total_pages
                    )
                } else {
                    format!(" বর্ণমালা  •  [{}]", state.roman_query)
                };
                let wide_header = to_wide(&header_label);
                let mut text_rc = header_rc;
                text_rc.left += 6;
                text_rc.right -= 6;
                DrawTextW(
                    mem_dc,
                    wide_header.as_ptr(),
                    -1,
                    &mut text_rc,
                    DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
                );

                // 4. Paginated Candidate Items List
                let start = cur_page * PAGE_SIZE;
                let end = (start + PAGE_SIZE).min(state.candidates.len());
                let page_count = end.saturating_sub(start);

                for local_i in 0..page_count {
                    let global_i = start + local_i;
                    let top = HEADER_HEIGHT + 4 + (local_i as i32 * CANDIDATE_ITEM_HEIGHT);
                    let item_rc = RECT {
                        left: 4,
                        top,
                        right: rect.right - 4,
                        bottom: top + CANDIDATE_ITEM_HEIGHT - 2,
                    };

                    let is_selected = global_i == state.selected_idx;

                    if is_selected {
                        FillRect(mem_dc, &item_rc, state.brush_selected);
                        SetTextColor(mem_dc, rgb(255, 255, 255));
                    } else {
                        SetTextColor(mem_dc, theme.text);
                    }

                    SelectObject(mem_dc, state.font_bengali);
                    let candidate_text = format!(" {}. {}", local_i + 1, state.candidates[global_i]);
                    let wide_cand = to_wide(&candidate_text);
                    let mut cand_rc = item_rc;
                    cand_rc.left += 6;
                    cand_rc.right -= 72;

                    DrawTextW(
                        mem_dc,
                        wide_cand.as_ptr(),
                        -1,
                        &mut cand_rc,
                        DT_LEFT | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
                    );

                    // Subtle source badge right-aligned
                    if let Some(src_badge) = state.sources.get(global_i) {
                        if !src_badge.is_empty() {
                            SelectObject(mem_dc, state.font_badge);
                            SetTextColor(
                                mem_dc,
                                if is_selected {
                                    rgb(255, 240, 220)
                                } else {
                                    theme.muted
                                },
                            );
                            let mut badge_rc = item_rc;
                            badge_rc.right -= 8;
                            badge_rc.left = (rect.right - 84).max(item_rc.left + 80);
                            DrawTextW(
                                mem_dc,
                                to_wide(src_badge).as_ptr(),
                                -1,
                                &mut badge_rc,
                                DT_RIGHT | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                            );
                        }
                    }
                }

                // 5. Pagination footer when more than 9 items
                if total_pages > 1 {
                    let f_top = HEADER_HEIGHT + 4 + (page_count as i32 * CANDIDATE_ITEM_HEIGHT) + 2;
                    let f_rc = RECT {
                        left: 4,
                        top: f_top,
                        right: rect.right - 4,
                        bottom: f_top + FOOTER_HEIGHT,
                    };
                    FillRect(mem_dc, &f_rc, state.brush_footer);
                    SelectObject(mem_dc, state.font_badge);
                    SetTextColor(mem_dc, theme.muted);
                    let footer_txt = format!(
                        "◀ পূর্বের   পৃষ্ঠা {}/{} (PgUp/PgDn)   পরের ▶",
                        cur_page + 1,
                        total_pages
                    );
                    let mut ft_rc = f_rc;
                    DrawTextW(
                        mem_dc,
                        to_wide(&footer_txt).as_ptr(),
                        -1,
                        &mut ft_rc,
                        DT_CENTER | DT_VCENTER | DT_SINGLELINE | DT_NOPREFIX,
                    );
                }

                // Restore GDI objects
                SelectObject(mem_dc, old_font);

                // Blit buffer to screen
                BitBlt(hdc, 0, 0, rect.right, rect.bottom, mem_dc, 0, 0, SRCCOPY);

                SelectObject(mem_dc, old_bm);
                DeleteObject(mem_bm);
                DeleteDC(mem_dc);
            }

            EndPaint(hwnd, &ps);
            0
        }
        WM_MOUSEWHEEL => {
            let delta = ((wparam >> 16) as u16) as i16;
            if delta > 0 {
                super::hook::KeyboardHook::on_candidate_page_delta(-1);
            } else if delta < 0 {
                super::hook::KeyboardHook::on_candidate_page_delta(1);
            }
            0
        }
        WM_LBUTTONDOWN => {
            let x = ((lparam & 0xFFFF) as u16) as i16 as i32;
            let y = ((lparam >> 16) as i16) as i32;
            let (cur_page, page_count, total_pages, width) = {
                let mut rc: RECT = std::mem::zeroed();
                GetClientRect(hwnd, &mut rc);
                CANDIDATE_STATE
                    .lock()
                    .map(|s| {
                        let tp = (s.candidates.len() + PAGE_SIZE - 1) / PAGE_SIZE;
                        let cp = s.selected_idx / PAGE_SIZE;
                        let start = cp * PAGE_SIZE;
                        let end = (start + PAGE_SIZE).min(s.candidates.len());
                        (cp, end.saturating_sub(start), tp, rc.right)
                    })
                    .unwrap_or((0, 0, 1, 260))
            };
            let list_bottom = HEADER_HEIGHT + 4 + (page_count as i32 * CANDIDATE_ITEM_HEIGHT);
            if total_pages > 1 && y >= list_bottom {
                let delta = if x < width / 2 { -1 } else { 1 };
                super::hook::KeyboardHook::on_candidate_page_delta(delta);
            } else if y >= HEADER_HEIGHT + 4 && y < list_bottom {
                let local_idx = ((y - HEADER_HEIGHT - 4) / CANDIDATE_ITEM_HEIGHT) as usize;
                if local_idx < page_count {
                    super::hook::KeyboardHook::on_candidate_clicked(cur_page * PAGE_SIZE + local_idx);
                }
            }
            0
        }
        WM_DESTROY => 0,
        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
