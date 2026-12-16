//! Bornomala Secure Update System
//!
//! Provides:
//! 1. GitHub Releases checker for new stable versions.
//! 2. User update notification popup with [Update Now], [Later], and [Skip this version].
//! 3. Live downloading window with real-time transfer speed (e.g. MB/s) and progress bar.
//! 4. Cryptographic integrity & Ed25519 signature verification against official public key.
//! 5. UAC Administrator elevation for seamless, one-click Update Wizard (no manual re-setup).
//! 6. Automated silent upgrade and application restart.

use std::ffi::c_void;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use bornomala_update::{IntegrityVerifier, UpdateCandidate, UpdateChecker, UpdatePreferences};

use super::api::*;
use super::theme::WinTheme;

static SHOWN_THIS_SESSION: AtomicBool = AtomicBool::new(false);
static PENDING_CANDIDATE: Mutex<Option<UpdateCandidate>> = Mutex::new(None);
static CHECK_IN_PROGRESS: AtomicBool = AtomicBool::new(false);

#[derive(Debug, Clone)]
pub enum PromptAction {
    UpdateNow(UpdateCandidate),
    Later,
    Skip,
    Dismissed,
}

pub fn init_update_checker(current_version: &str) {
    if is_msix_packaged() {
        return;
    }
    let ver = current_version.to_string();
    std::thread::spawn(move || {
        // Wait 4 seconds after app launch before checking GitHub releases in the background
        std::thread::sleep(std::time::Duration::from_secs(4));
        check_for_updates(&ver, false);
    });
}

pub fn trigger_manual_update_check(current_version: &str) {
    if is_msix_packaged() {
        unsafe {
            let msg = format!(
                "আপনি বর্ণমালার Microsoft Store সংস্করণ (v{}) ব্যবহার করছেন।\nMicrosoft Store থেকেই নতুন আপডেট স্বয়ংক্রিয়ভাবে পাওয়া যাবে।",
                current_version
            );
            MessageBoxW(
                0,
                to_wide(&msg).as_ptr(),
                to_wide("বর্ণমালা আপডেট (Microsoft Store)").as_ptr(),
                0x00000040,
            );
        }
        return;
    }
    let ver = current_version.to_string();
    std::thread::spawn(move || {
        check_for_updates(&ver, true);
    });
}

fn check_for_updates(current_version: &str, is_manual: bool) {
    if CHECK_IN_PROGRESS
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return;
    }
    struct CheckGuard;
    impl Drop for CheckGuard {
        fn drop(&mut self) {
            CHECK_IN_PROGRESS.store(false, Ordering::SeqCst);
        }
    }
    let _guard = CheckGuard;

    let url = UpdateChecker::GITHUB_LATEST_RELEASE_URL;
    match fetch_url_string(url) {
        Ok(json_response) => {
            match UpdateChecker::parse_latest_release(&json_response, current_version) {
                Ok(Some(candidate)) => {
                    let prefs = UpdatePreferences::load();
                    if !is_manual
                        && !prefs.should_notify(
                            &candidate.version,
                            SHOWN_THIS_SESSION.load(Ordering::SeqCst),
                        )
                    {
                        return;
                    }

                    // Save candidate
                    if let Ok(mut lock) = PENDING_CANDIDATE.lock() {
                        *lock = Some(candidate.clone());
                    }

                    let action = unsafe {
                        UpdatePromptWindow::show(candidate.clone(), current_version)
                    };

                    match action {
                        PromptAction::UpdateNow(cand) => unsafe {
                            DownloaderWindow::run(cand);
                        },
                        PromptAction::Later => {
                            SHOWN_THIS_SESSION.store(true, Ordering::SeqCst);
                            let mut prefs = UpdatePreferences::load();
                            prefs.set_postponed(&candidate.version);
                        }
                        PromptAction::Skip => {
                            let mut prefs = UpdatePreferences::load();
                            prefs.set_skip_version(&candidate.version);
                        }
                        PromptAction::Dismissed => {}
                    }
                }
                Ok(None) => {
                    if is_manual {
                        unsafe {
                            let msg = format!(
                                "বর্ণমালা সর্বশেষ সংস্করণে রয়েছে (v{})। নতুন কোনো আপডেট নেই।",
                                current_version
                            );
                            let title = "বর্ণমালা আপডেট";
                            MessageBoxW(
                                0,
                                to_wide(&msg).as_ptr(),
                                to_wide(title).as_ptr(),
                                0x00000040,
                            );
                        }
                    }
                }
                Err(e) => {
                    if is_manual {
                        unsafe {
                            let msg = format!("আপডেট পরীক্ষা করতে ব্যর্থ হয়েছে:\n{}", e);
                            let title = "বর্ণমালা আপডেট ত্রুটি";
                            MessageBoxW(
                                0,
                                to_wide(&msg).as_ptr(),
                                to_wide(title).as_ptr(),
                                0x00000010,
                            );
                        }
                    }
                }
            }
        }
        Err(e) => {
            if is_manual {
                unsafe {
                    let msg = format!("সার্ভারের সাথে সংযোগ স্থাপন করা যায়নি:\n{}", e);
                    let title = "বর্ণমালা আপডেট ত্রুটি";
                    MessageBoxW(
                        0,
                        to_wide(&msg).as_ptr(),
                        to_wide(title).as_ptr(),
                        0x00000010,
                    );
                }
            }
        }
    }
}

// ----------------------------------------------------------------------------
// WinINet HTTP Fetching & Streaming Downloader
// ----------------------------------------------------------------------------

pub fn fetch_url_string(url: &str) -> Result<String, String> {
    unsafe {
        let ua = format!("Bornomala-UpdateChecker/{}", env!("CARGO_PKG_VERSION"));
        let user_agent = to_wide(&ua);
        let h_internet = InternetOpenW(
            user_agent.as_ptr(),
            INTERNET_OPEN_TYPE_PRECONFIG,
            std::ptr::null(),
            std::ptr::null(),
            0,
        );
        if h_internet == 0 {
            return Err("Failed to initialize Windows Internet connection (WinINet)".into());
        }

        let wide_url = to_wide(url);
        let flags = INTERNET_FLAG_RELOAD | INTERNET_FLAG_SECURE | INTERNET_FLAG_NO_CACHE_WRITE;
        let h_url = InternetOpenUrlW(h_internet, wide_url.as_ptr(), std::ptr::null(), 0, flags, 0);
        if h_url == 0 {
            InternetCloseHandle(h_internet);
            return Err("Failed to open remote URL".into());
        }

        let mut buffer = [0u8; 8192];
        let mut response_bytes = Vec::new();
        loop {
            let mut bytes_read: u32 = 0;
            let success = InternetReadFile(
                h_url,
                buffer.as_mut_ptr() as *mut c_void,
                buffer.len() as u32,
                &mut bytes_read,
            );
            if success == 0 || bytes_read == 0 {
                break;
            }
            response_bytes.extend_from_slice(&buffer[..bytes_read as usize]);
        }

        InternetCloseHandle(h_url);
        InternetCloseHandle(h_internet);

        String::from_utf8(response_bytes)
            .map_err(|e| format!("Invalid UTF-8 response from update server: {}", e))
    }
}

pub fn download_file_with_progress<F>(
    url: &str,
    dest_path: &Path,
    expected_total_bytes: u64,
    cancel_flag: Arc<AtomicBool>,
    mut on_progress: F,
) -> Result<(), String>
where
    F: FnMut(u64, u64, f64), // (downloaded_bytes, total_bytes, speed_bytes_per_sec)
{
    unsafe {
        let ua = format!("Bornomala-Downloader/{}", env!("CARGO_PKG_VERSION"));
        let user_agent = to_wide(&ua);
        let h_internet = InternetOpenW(
            user_agent.as_ptr(),
            INTERNET_OPEN_TYPE_PRECONFIG,
            std::ptr::null(),
            std::ptr::null(),
            0,
        );
        if h_internet == 0 {
            return Err("Failed to initialize Windows Internet session".into());
        }

        let wide_url = to_wide(url);
        let flags = INTERNET_FLAG_RELOAD | INTERNET_FLAG_SECURE | INTERNET_FLAG_NO_CACHE_WRITE;
        let h_url = InternetOpenUrlW(h_internet, wide_url.as_ptr(), std::ptr::null(), 0, flags, 0);
        if h_url == 0 {
            InternetCloseHandle(h_internet);
            return Err("Failed to connect to download source".into());
        }

        // Query total Content-Length from HTTP headers (HTTP_QUERY_CONTENT_LENGTH = 5),
        // falling back to GitHub API asset size if omitted or redirected via chunked encoding.
        let mut content_length: u32 = 0;
        let mut buf_len: u32 = std::mem::size_of::<u32>() as u32;
        let mut index: u32 = 0;
        let header_size = if HttpQueryInfoW(
            h_url,
            HTTP_QUERY_CONTENT_LENGTH | HTTP_QUERY_FLAG_NUMBER,
            &mut content_length as *mut u32 as *mut c_void,
            &mut buf_len,
            &mut index,
        ) != 0
        {
            content_length as u64
        } else {
            0
        };
        let total_size = if header_size > 0 {
            header_size
        } else {
            expected_total_bytes
        };

        if let Some(parent) = dest_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let mut file = fs::File::create(dest_path)
            .map_err(|e| format!("Cannot create local download file: {}", e))?;

        on_progress(0, total_size, 0.0);

        let mut buffer = [0u8; 16384];
        let mut downloaded: u64 = 0;
        let mut last_tick = Instant::now();
        let mut bytes_since_tick: u64 = 0;
        let mut current_speed: f64 = 0.0;

        loop {
            if cancel_flag.load(Ordering::SeqCst) {
                InternetCloseHandle(h_url);
                InternetCloseHandle(h_internet);
                drop(file);
                let _ = fs::remove_file(dest_path);
                return Err("Download cancelled by user".into());
            }

            let mut bytes_read: u32 = 0;
            let success = InternetReadFile(
                h_url,
                buffer.as_mut_ptr() as *mut c_void,
                buffer.len() as u32,
                &mut bytes_read,
            );
            if success == 0 || bytes_read == 0 {
                break;
            }

            use std::io::Write;
            file.write_all(&buffer[..bytes_read as usize])
                .map_err(|e| format!("Disk write error: {}", e))?;

            downloaded += bytes_read as u64;
            bytes_since_tick += bytes_read as u64;

            let elapsed = last_tick.elapsed().as_secs_f64();
            if elapsed >= 0.25 {
                current_speed = (bytes_since_tick as f64) / elapsed;
                bytes_since_tick = 0;
                last_tick = Instant::now();
                on_progress(downloaded, total_size.max(downloaded), current_speed);
            }
        }

        InternetCloseHandle(h_url);
        InternetCloseHandle(h_internet);

        on_progress(downloaded, total_size.max(downloaded), current_speed);
        Ok(())
    }
}

// ----------------------------------------------------------------------------
// 1. Update Available Notification Popup (UpdatePromptWindow)
// ----------------------------------------------------------------------------

const BTN_UPDATE_NOW: usize = 1001;
const BTN_LATER: usize = 1002;
const BTN_SKIP: usize = 1003;
const EDIT_PROMPT_NOTES: usize = 1004;

pub(crate) fn format_asset_size_label(bytes: u64) -> String {
    if bytes == 0 {
        return String::new();
    }
    if bytes >= 1024 * 1024 {
        format!("{:.1} MB", (bytes as f64) / (1024.0 * 1024.0))
    } else {
        format!("{} KB", (bytes / 1024).max(1))
    }
}

pub(crate) fn format_release_notes_preview(notes: &str) -> String {
    let mut lines: Vec<String> = Vec::new();
    for raw in notes.lines() {
        let trimmed = raw.trim();
        if trimmed.starts_with("BORNOMALA_SHA256:")
            || trimmed.starts_with("BORNOMALA_SIG:")
            || trimmed.starts_with("| Asset")
            || trimmed.starts_with("| ---")
            || trimmed.starts_with("| `")
            || trimmed == "---"
        {
            continue;
        }
        let cleaned = trimmed
            .replace("**", "")
            .replace('`', "");
        let formatted = if let Some(h) = cleaned.strip_prefix("### ") {
            format!("◆ {}", h.trim())
        } else if let Some(h) = cleaned.strip_prefix("## ") {
            h.trim().to_string()
        } else if let Some(h) = cleaned.strip_prefix("# ") {
            h.trim().to_string()
        } else if let Some(b) = cleaned.strip_prefix("- ") {
            format!("  • {}", b.trim())
        } else if let Some(b) = cleaned.strip_prefix("* ") {
            format!("  • {}", b.trim())
        } else if let Some(q) = cleaned.strip_prefix("> ") {
            q.trim().to_string()
        } else {
            cleaned
        };
        if formatted.is_empty() && lines.last().map(|l| l.is_empty()).unwrap_or(true) {
            continue;
        }
        lines.push(formatted);
    }
    while lines.last().map(|l| l.is_empty()).unwrap_or(false) {
        lines.pop();
    }
    if lines.is_empty() {
        "এই সংস্করণে নতুন ফিচার, গতি বৃদ্ধি ও নিরাপত্তা হালনাগাদ যুক্ত হয়েছে।\r\nআপডেটটি সম্পূর্ণ স্বয়ংক্রিয় এবং কোনো ফাইল পুনরায় কনফিগার করতে হবে না।".to_string()
    } else {
        lines.join("\r\n")
    }
}

pub struct UpdatePromptWindow;

static mut PROMPT_HWND: HWND = 0;
static PROMPT_INFO: Mutex<Option<(UpdateCandidate, String)>> = Mutex::new(None);
static PROMPT_ACTION: Mutex<Option<PromptAction>> = Mutex::new(None);

impl UpdatePromptWindow {
    pub unsafe fn show(candidate: UpdateCandidate, current_version: &str) -> PromptAction {
        if let Ok(mut lock) = PROMPT_INFO.lock() {
            *lock = Some((candidate.clone(), current_version.to_string()));
        }
        if let Ok(mut lock) = PROMPT_ACTION.lock() {
            *lock = None;
        }

        let hinst = GetModuleHandleW(std::ptr::null());
        let class_name = to_wide("BornomalaUpdatePromptClass");

        let mut wc: WNDCLASSEXW = std::mem::zeroed();
        wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
        wc.lpfnWndProc = Some(prompt_wnd_proc);
        wc.hInstance = hinst;
        wc.hIcon = WinTheme::app_icon_large();
        wc.hIconSm = WinTheme::app_icon_small();
        wc.lpszClassName = class_name.as_ptr();
        wc.hbrBackground = CreateSolidBrush(rgb(251, 243, 220)); // Parchment #fbf3dc
        wc.hCursor = LoadCursorW(0, 32512 as *const u16); // IDC_ARROW
        RegisterClassExW(&wc);

        let screen_w = GetSystemMetrics(SM_CXSCREEN);
        let screen_h = GetSystemMetrics(SM_CYSCREEN);
        let width = 620;
        let height = 392;
        let x = (screen_w - width) / 2;
        let y = (screen_h - height) / 2;

        let title = to_wide("বর্ণমালা — নতুন সংস্করণ উপলব্ধ (Update Available)");
        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST,
            class_name.as_ptr(),
            title.as_ptr(),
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

        PROMPT_HWND = hwnd;
        WinTheme::apply_custom_chrome(hwnd);

        // Release notes preview box (scrollable)
        let notes_font = WinTheme::create_nirmala_font(-12, FW_NORMAL);
        let notes_text = format_release_notes_preview(&candidate.release_notes);
        let edit_notes = CreateWindowExW(
            WS_EX_CLIENTEDGE,
            to_wide("EDIT").as_ptr(),
            to_wide(&notes_text).as_ptr(),
            WS_CHILD | WS_VISIBLE | WS_VSCROLL | ES_MULTILINE | ES_AUTOVSCROLL | ES_READONLY,
            24,
            106,
            572,
            204,
            hwnd,
            EDIT_PROMPT_NOTES,
            hinst,
            std::ptr::null_mut(),
        );
        SendMessageW(edit_notes, WM_SETFONT, notes_font, 1);

        // Create Buttons
        let btn_font = CreateFontW(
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
            to_wide("Nirmala UI").as_ptr(),
        );

        // 1. Update Now button
        let btn_now = CreateWindowExW(
            0,
            to_wide("BUTTON").as_ptr(),
            to_wide("এখনই আপডেট করুন (Update Now)").as_ptr(),
            WS_CHILD | WS_VISIBLE | BS_DEFPUSHBUTTON,
            24,
            328,
            246,
            38,
            hwnd,
            BTN_UPDATE_NOW,
            hinst,
            std::ptr::null_mut(),
        );
        SendMessageW(btn_now, WM_SETFONT, btn_font, 1);

        // 2. Later button
        let btn_lat = CreateWindowExW(
            0,
            to_wide("BUTTON").as_ptr(),
            to_wide("পরে মনে করিয়ে দিন (Later)").as_ptr(),
            WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON,
            280,
            328,
            188,
            38,
            hwnd,
            BTN_LATER,
            hinst,
            std::ptr::null_mut(),
        );
        SendMessageW(btn_lat, WM_SETFONT, btn_font, 1);

        // 3. Skip version button
        let btn_skp = CreateWindowExW(
            0,
            to_wide("BUTTON").as_ptr(),
            to_wide("বাদ দিন (Skip)").as_ptr(),
            WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON,
            478,
            328,
            118,
            38,
            hwnd,
            BTN_SKIP,
            hinst,
            std::ptr::null_mut(),
        );
        SendMessageW(btn_skp, WM_SETFONT, btn_font, 1);

        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);
        SetForegroundWindow(hwnd);

        // Run modal message pump on this thread
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        PROMPT_ACTION
            .lock()
            .ok()
            .and_then(|mut a| a.take())
            .unwrap_or(PromptAction::Dismissed)
    }
}

unsafe extern "system" fn prompt_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if let Some(res) = WinTheme::handle_chrome_message(hwnd, msg, wparam, lparam, 58, false) {
        return res;
    }

    match msg {
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            let th = WinTheme::current();
            let mut rc: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut rc);
            let w = rc.right - rc.left;
            let h = rc.bottom - rc.top;

            // 1. Custom Header Banner with Icon & Close Chrome
            WinTheme::draw_custom_titlebar(
                hdc,
                hwnd,
                w,
                58,
                "বর্ণমালার নতুন সংস্করণ প্রকাশিত হয়েছে!",
                true,
                false,
                &th,
            );
            let old_font = SelectObject(hdc, GetStockObject(17)); // preserve restore handle cleanly
            SetBkMode(hdc, TRANSPARENT);

            // 2. Body Text
            let info_clone = PROMPT_INFO.lock().ok().and_then(|c| c.clone());
            if let Some((ref cand, ref cur_ver)) = info_clone {
                SetTextColor(hdc, rgb(6, 106, 74));
                let body_font = CreateFontW(
                    -14,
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
                SelectObject(hdc, body_font);

                let size_lbl = format_asset_size_label(cand.asset_size);
                let ver_str = if size_lbl.is_empty() {
                    format!("নতুন সংস্করণ: v{}  (আপনার সংস্করণ: v{})", cand.version, cur_ver)
                } else {
                    format!(
                        "নতুন সংস্করণ: v{}  (আপনার সংস্করণ: v{})  •  সাইজ: {}",
                        cand.version, cur_ver, size_lbl
                    )
                };
                let mut v_rect = RECT {
                    left: 24,
                    top: 70,
                    right: 596,
                    bottom: 98,
                };
                DrawTextW(
                    hdc,
                    to_wide(&ver_str).as_ptr(),
                    -1,
                    &mut v_rect,
                    DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS,
                );

                DeleteObject(body_font);
            }

            SelectObject(hdc, old_font);
            WinTheme::draw_window_border(hdc, w, h, &th);
            EndPaint(hwnd, &ps);
            0
        }

        WM_CTLCOLOREDIT | WM_CTLCOLORSTATIC => {
            let th = WinTheme::current();
            let hdc_ctrl = wparam as HDC;
            SetBkColor(hdc_ctrl, th.surface);
            SetTextColor(hdc_ctrl, th.text);
            CreateSolidBrush(th.surface) as LRESULT
        }

        WM_COMMAND => {
            let id = wparam & 0xFFFF;
            match id {
                BTN_UPDATE_NOW => {
                    let cand = PROMPT_INFO.lock().ok().and_then(|c| c.as_ref().map(|(cand, _)| cand.clone()));
                    if let Some(cand) = cand {
                        if let Ok(mut lock) = PROMPT_ACTION.lock() {
                            *lock = Some(PromptAction::UpdateNow(cand));
                        }
                    }
                    DestroyWindow(hwnd);
                }
                BTN_LATER => {
                    if let Ok(mut lock) = PROMPT_ACTION.lock() {
                        *lock = Some(PromptAction::Later);
                    }
                    DestroyWindow(hwnd);
                }
                BTN_SKIP => {
                    if let Ok(mut lock) = PROMPT_ACTION.lock() {
                        *lock = Some(PromptAction::Skip);
                    }
                    DestroyWindow(hwnd);
                }
                _ => {}
            }
            0
        }

        WM_CLOSE => {
            if let Ok(mut lock) = PROMPT_ACTION.lock() {
                if lock.is_none() {
                    *lock = Some(PromptAction::Later);
                }
            }
            DestroyWindow(hwnd);
            0
        }

        WM_DESTROY => {
            PROMPT_HWND = 0;
            PostQuitMessage(0);
            0
        }

        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

// ----------------------------------------------------------------------------
// 2. Live Downloader Window (DownloaderWindow)
// ----------------------------------------------------------------------------

const BTN_CANCEL_DOWNLOAD: usize = 2001;
const WM_DL_PROGRESS: u32 = WM_USER + 310;
const WM_DL_FINISHED: u32 = WM_USER + 311;

pub struct DownloaderWindow;

static mut DL_HWND: HWND = 0;
static DL_PROGRESS_PCT: AtomicU64 = AtomicU64::new(0);
static DL_DOWNLOADED_BYTES: AtomicU64 = AtomicU64::new(0);
static DL_TOTAL_BYTES: AtomicU64 = AtomicU64::new(0);
static DL_SPEED_BPS: AtomicU64 = AtomicU64::new(0);
static DL_CANCEL_FLAG: Mutex<Option<Arc<AtomicBool>>> = Mutex::new(None);

fn format_dl_progress_text(down_bytes: u64, total_bytes: u64, pct: u64) -> String {
    if total_bytes == 0 {
        let down_str = if down_bytes >= 1024 * 1024 {
            format!("{:.1} MB", (down_bytes as f64) / (1024.0 * 1024.0))
        } else {
            format!("{} KB", down_bytes / 1024)
        };
        format!("{} (ডাউনলোড হচ্ছে...)", down_str)
    } else if total_bytes >= 1024 * 1024 {
        format!(
            "{:.1} MB / {:.1} MB ({}%)",
            (down_bytes as f64) / (1024.0 * 1024.0),
            (total_bytes as f64) / (1024.0 * 1024.0),
            pct
        )
    } else {
        format!("{} KB / {} KB ({}%)", down_bytes / 1024, total_bytes / 1024, pct)
    }
}

fn format_dl_speed_text(bps: u64) -> String {
    if bps >= 1024 * 1024 {
        format!("{:.2} MB/s", (bps as f64) / (1024.0 * 1024.0))
    } else {
        format!("{} KB/s", bps / 1024)
    }
}
static DL_STATUS_MSG: Mutex<String> = Mutex::new(String::new());
static DL_ERROR_MSG: Mutex<String> = Mutex::new(String::new());
static DL_TARGET_INFO: Mutex<Option<(PathBuf, String)>> = Mutex::new(None);

fn set_dl_status(msg: &str) {
    if let Ok(mut lock) = DL_STATUS_MSG.lock() {
        *lock = msg.to_string();
    }
}

fn get_dl_status() -> String {
    DL_STATUS_MSG.lock().map(|s| s.clone()).unwrap_or_default()
}

fn set_dl_error(msg: &str) {
    if let Ok(mut lock) = DL_ERROR_MSG.lock() {
        *lock = msg.to_string();
    }
}

fn get_dl_error() -> String {
    DL_ERROR_MSG.lock().map(|s| s.clone()).unwrap_or_default()
}

impl DownloaderWindow {
    pub unsafe fn run(candidate: UpdateCandidate) {
        let app_data = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into());
        let update_dir = PathBuf::from(app_data).join("Bornomala").join("updates");
        let target_file = update_dir.join(&candidate.asset_name);

        if let Ok(mut lock) = DL_TARGET_INFO.lock() {
            *lock = Some((target_file.clone(), candidate.version.clone()));
        }

        DL_PROGRESS_PCT.store(0, Ordering::SeqCst);
        DL_DOWNLOADED_BYTES.store(0, Ordering::SeqCst);
        DL_TOTAL_BYTES.store(candidate.asset_size, Ordering::SeqCst);
        DL_SPEED_BPS.store(0, Ordering::SeqCst);
        set_dl_status("গিটহাব থেকে আপডেট ফাইল ডাউনলোড হচ্ছে...");
        set_dl_error("");

        let hinst = GetModuleHandleW(std::ptr::null());
        let class_name = to_wide("BornomalaDownloaderClass");

        let mut wc: WNDCLASSEXW = std::mem::zeroed();
        wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
        wc.lpfnWndProc = Some(dl_wnd_proc);
        wc.hInstance = hinst;
        wc.hIcon = WinTheme::app_icon_large();
        wc.hIconSm = WinTheme::app_icon_small();
        wc.lpszClassName = class_name.as_ptr();
        wc.hbrBackground = CreateSolidBrush(rgb(251, 243, 220));
        wc.hCursor = LoadCursorW(0, 32512 as *const u16);
        RegisterClassExW(&wc);

        let screen_w = GetSystemMetrics(SM_CXSCREEN);
        let screen_h = GetSystemMetrics(SM_CYSCREEN);
        let width = 520;
        let height = 234;
        let x = (screen_w - width) / 2;
        let y = (screen_h - height) / 2;

        let title = to_wide("বর্ণমালা ডাউনলোডার (Downloading Update)");
        let hwnd = CreateWindowExW(
            WS_EX_TOPMOST,
            class_name.as_ptr(),
            title.as_ptr(),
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

        DL_HWND = hwnd;
        WinTheme::apply_custom_chrome(hwnd);

        let cancel_btn = CreateWindowExW(
            0,
            to_wide("BUTTON").as_ptr(),
            to_wide("বাতিল (Cancel)").as_ptr(),
            WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON,
            344,
            174,
            150,
            36,
            hwnd,
            BTN_CANCEL_DOWNLOAD,
            hinst,
            std::ptr::null_mut(),
        );
        let btn_font = CreateFontW(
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
            to_wide("Nirmala UI").as_ptr(),
        );
        SendMessageW(cancel_btn, WM_SETFONT, btn_font, 1);

        ShowWindow(hwnd, SW_SHOW);
        UpdateWindow(hwnd);
        SetForegroundWindow(hwnd);

        // Spawn background download task
        let cancel_flag = Arc::new(AtomicBool::new(false));
        if let Ok(mut lock) = DL_CANCEL_FLAG.lock() {
            *lock = Some(cancel_flag.clone());
        }

        let cand_clone = candidate.clone();
        let target_file_clone = target_file.clone();
        let dl_hwnd = hwnd;

        std::thread::spawn(move || {
            let res = download_file_with_progress(
                &cand_clone.download_url,
                &target_file_clone,
                cand_clone.asset_size,
                cancel_flag.clone(),
                |downloaded, total, speed| {
                    let pct = if total > 0 {
                        ((downloaded * 100) / total).min(100)
                    } else {
                        0
                    };
                    DL_PROGRESS_PCT.store(pct, Ordering::Relaxed);
                    DL_DOWNLOADED_BYTES.store(downloaded, Ordering::Relaxed);
                    DL_TOTAL_BYTES.store(total, Ordering::Relaxed);
                    DL_SPEED_BPS.store(speed.max(0.0) as u64, Ordering::Relaxed);

                    unsafe {
                        PostMessageW(dl_hwnd, WM_DL_PROGRESS, 0, 0);
                    }
                },
            );

            if cancel_flag.load(Ordering::SeqCst) {
                unsafe {
                    PostMessageW(dl_hwnd, WM_DL_FINISHED, 0, 0);
                }
                return;
            }

            match res {
                Ok(()) => {
                    set_dl_status("ক্রিপ্টোগ্রাফিক ডিজিটাল স্বাক্ষর ও হ্যাশ যাচাই করা হচ্ছে...");
                    unsafe {
                        PostMessageW(dl_hwnd, WM_DL_PROGRESS, 0, 0);
                    }

                    // Cryptographic Ed25519 & SHA-256 Verification
                    let verifier_res = IntegrityVerifier::official();
                    let verified = match verifier_res {
                        Ok(verifier) => verifier.verify_downloaded_payload(
                            &target_file_clone,
                            cand_clone.expected_sha256.as_deref(),
                            cand_clone.ed25519_signature.as_deref(),
                        ),
                        Err(e) => Err(e),
                    };

                    match verified {
                        Ok(_) => unsafe {
                            PostMessageW(dl_hwnd, WM_DL_FINISHED, 1, 0);
                        },
                        Err(err) => {
                            let _ = fs::remove_file(&target_file_clone);
                            set_dl_error(&format!(
                                "নিরাপত্তা সতর্কতা: ডাউনলোড করা ফাইলের ক্রিপ্টোগ্রাফিক যাচাইকরণ ব্যর্থ হয়েছে!\n({})\n\nসম্ভাব্য ম্যালওয়্যার প্রতিরোধে ফাইলটি মুছে ফেলা হয়েছে।",
                                err
                            ));
                            unsafe {
                                PostMessageW(dl_hwnd, WM_DL_FINISHED, 2, 0);
                            }
                        }
                    }
                }
                Err(err) => {
                    if err.contains("cancelled") {
                        unsafe {
                            PostMessageW(dl_hwnd, WM_DL_FINISHED, 0, 0);
                        }
                    } else {
                        set_dl_error(&format!("ডাউনলোড সম্পন্ন করা সম্ভব হয়নি:\n{}", err));
                        unsafe {
                            PostMessageW(dl_hwnd, WM_DL_FINISHED, 3, 0);
                        }
                    }
                }
            }
        });

        // Run modal message pump on this thread
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}

unsafe extern "system" fn dl_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if let Some(res) = WinTheme::handle_chrome_message(hwnd, msg, wparam, lparam, 38, false) {
        return res;
    }

    match msg {
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            let th = WinTheme::current();

            // Double buffering
            let mut client_rc: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut client_rc);
            let w = client_rc.right - client_rc.left;
            let h = client_rc.bottom - client_rc.top;

            let mem_dc = CreateCompatibleDC(hdc);
            let mem_bmp = CreateCompatibleBitmap(hdc, w, h);
            let old_bmp = SelectObject(mem_dc, mem_bmp);

            // Background
            let bg_brush = CreateSolidBrush(rgb(251, 243, 220));
            FillRect(mem_dc, &client_rc, bg_brush);
            DeleteObject(bg_brush);

            WinTheme::draw_custom_titlebar(
                mem_dc,
                hwnd,
                w,
                38,
                "বর্ণমালা আপডেট ডাউনলোড হচ্ছে...",
                true,
                false,
                &th,
            );
            SetBkMode(mem_dc, TRANSPARENT);
            let old_font = SelectObject(mem_dc, GetStockObject(17));

            // Progress Bar Track
            let track_right = w - 24;
            let track_brush = CreateSolidBrush(rgb(230, 220, 195));
            let border_pen = CreatePen(PS_SOLID, 1, rgb(6, 106, 74));
            let old_pen = SelectObject(mem_dc, border_pen);
            let old_track_brush = SelectObject(mem_dc, track_brush);
            RoundRect(mem_dc, 24, 62, track_right, 86, 10, 10);

            // Progress Bar Fill
            let pct = DL_PROGRESS_PCT.load(Ordering::Relaxed).min(100);
            let fill_width = (((track_right - 24) as u64 * pct) / 100) as i32;
            if fill_width > 0 {
                let fill_brush = CreateSolidBrush(rgb(6, 106, 74));
                SelectObject(mem_dc, fill_brush);
                RoundRect(mem_dc, 24, 62, 24 + fill_width, 86, 10, 10);
                DeleteObject(fill_brush);
            }

            SelectObject(mem_dc, old_track_brush);
            SelectObject(mem_dc, old_pen);
            DeleteObject(track_brush);
            DeleteObject(border_pen);

            // Stats: Left = Downloaded / Total (Pct), Right = Live Speed
            let stats_font = CreateFontW(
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
                to_wide("Nirmala UI").as_ptr(),
            );
            SelectObject(mem_dc, stats_font);
            SetTextColor(mem_dc, rgb(30, 50, 40));

            let down_bytes = DL_DOWNLOADED_BYTES.load(Ordering::Relaxed);
            let tot_bytes = DL_TOTAL_BYTES.load(Ordering::Relaxed);
            let speed_bps = DL_SPEED_BPS.load(Ordering::Relaxed);

            let stats_left = format_dl_progress_text(down_bytes, tot_bytes, pct);
            let stats_right = format_dl_speed_text(speed_bps);

            let mut sl_rect = RECT {
                left: 26,
                top: 94,
                right: w - 170,
                bottom: 120,
            };
            DrawTextW(
                mem_dc,
                to_wide(&stats_left).as_ptr(),
                -1,
                &mut sl_rect,
                DT_LEFT | DT_SINGLELINE,
            );

            let mut sr_rect = RECT {
                left: w - 166,
                top: 94,
                right: w - 26,
                bottom: 120,
            };
            DrawTextW(
                mem_dc,
                to_wide(&stats_right).as_ptr(),
                -1,
                &mut sr_rect,
                DT_RIGHT | DT_SINGLELINE,
            );

            // Status message
            let status_text = get_dl_status();
            let mut st_rect = RECT {
                left: 26,
                top: 126,
                right: w - 26,
                bottom: 156,
            };
            DrawTextW(
                mem_dc,
                to_wide(&status_text).as_ptr(),
                -1,
                &mut st_rect,
                DT_LEFT | DT_SINGLELINE,
            );

            WinTheme::draw_window_border(mem_dc, w, h, &th);
            // Copy to screen DC
            BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, 0x00CC0020);

            SelectObject(mem_dc, old_font);
            SelectObject(mem_dc, old_bmp);
            DeleteObject(stats_font);
            DeleteObject(mem_bmp);
            DeleteDC(mem_dc);

            EndPaint(hwnd, &ps);
            0
        }

        WM_DL_PROGRESS => {
            InvalidateRect(hwnd, std::ptr::null(), FALSE);
            0
        }

        WM_DL_FINISHED => {
            let code = wparam;
            match code {
                1 => {
                    // Succeeded!
                    ShowWindow(hwnd, SW_HIDE);
                    DestroyWindow(hwnd);

                    let target_info = DL_TARGET_INFO.lock().ok().and_then(|mut t| t.take());
                    if let Some((target_file, version)) = target_info {
                        if let Ok(current_exe) = std::env::current_exe() {
                            // Copy self outside the install directory so the elevated wizard
                            // never holds C:\Program Files\Bornomala\bornomala.exe locked during setup.
                            let updater_copy = target_file
                                .parent()
                                .map(|dir| dir.join("bornomala-updater.exe"));
                            let launch_exe = match updater_copy {
                                Some(ref copy_path) if fs::copy(&current_exe, copy_path).is_ok() => {
                                    copy_path.clone()
                                }
                                _ => current_exe.clone(),
                            };

                            let runas = to_wide("runas");
                            let exe_wide = to_wide(&launch_exe.to_string_lossy());
                            let params = format!(
                                "--update-wizard \"{}\" \"{}\" \"{}\"",
                                target_file.to_string_lossy(),
                                version,
                                current_exe.to_string_lossy()
                            );
                            let params_wide = to_wide(&params);

                            ShellExecuteW(
                                0,
                                runas.as_ptr(),
                                exe_wide.as_ptr(),
                                params_wide.as_ptr(),
                                std::ptr::null(),
                                SW_SHOWNORMAL,
                            );
                        }
                    }
                }
                2 => {
                    // Verification failed
                    let err = get_dl_error();
                    MessageBoxW(
                        hwnd,
                        to_wide(&err).as_ptr(),
                        to_wide("নিরাপত্তা ত্রুটি").as_ptr(),
                        0x00000010,
                    );
                    DestroyWindow(hwnd);
                }
                3 => {
                    // Download error
                    let err = get_dl_error();
                    MessageBoxW(
                        hwnd,
                        to_wide(&err).as_ptr(),
                        to_wide("ডাউনলোড ত্রুটি").as_ptr(),
                        0x00000010,
                    );
                    DestroyWindow(hwnd);
                }
                _ => {
                    // Cancelled
                    DestroyWindow(hwnd);
                }
            }
            0
        }

        WM_COMMAND => {
            let id = wparam & 0xFFFF;
            if id == BTN_CANCEL_DOWNLOAD {
                if let Ok(lock) = DL_CANCEL_FLAG.lock() {
                    if let Some(ref flag) = *lock {
                        flag.store(true, Ordering::SeqCst);
                    }
                }
                DestroyWindow(hwnd);
            }
            0
        }

        WM_CLOSE => {
            if let Ok(lock) = DL_CANCEL_FLAG.lock() {
                if let Some(ref flag) = *lock {
                    flag.store(true, Ordering::SeqCst);
                }
            }
            DestroyWindow(hwnd);
            0
        }

        WM_DESTROY => {
            DL_HWND = 0;
            PostQuitMessage(0);
            0
        }

        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

// ----------------------------------------------------------------------------
// 3. Elevated Update Wizard Window (UpdateWizardWindow)
// ----------------------------------------------------------------------------

const BTN_WIZARD_UPDATE: usize = 3001;
const BTN_WIZARD_CANCEL: usize = 3002;

static mut WIZARD_HWND: HWND = 0;
static WIZARD_PAYLOAD: Mutex<String> = Mutex::new(String::new());
static WIZARD_VERSION: Mutex<String> = Mutex::new(String::new());
static WIZARD_TARGET_APP: Mutex<String> = Mutex::new(String::new());
static WIZARD_UPDATING: AtomicBool = AtomicBool::new(false);

unsafe fn close_window_class_and_wait(class_name: &str) {
    let cls = to_wide(class_name);
    let my_pid = std::process::id();
    for _ in 0..5 {
        let hwnd = FindWindowW(cls.as_ptr(), std::ptr::null());
        if hwnd == 0 {
            break;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 || pid == my_pid {
            break;
        }
        let hproc = OpenProcess(SYNCHRONIZE | PROCESS_TERMINATE, 0, pid);
        PostMessageW(hwnd, WM_CLOSE, 0, 0);
        if hproc != 0 {
            let wait_res = WaitForSingleObject(hproc, 1200);
            if wait_res != WAIT_OBJECT_0 {
                TerminateProcess(hproc, 0);
                WaitForSingleObject(hproc, 1000);
            }
            CloseHandle(hproc);
        } else {
            std::thread::sleep(std::time::Duration::from_millis(250));
        }
    }
}

unsafe fn close_running_bornomala_windows() {
    for cls in [
        "BornomalaCoreMsgClass",
        "BornomalaToolbarClass",
        "BornomalaConverterClass",
        "BornomalaSettingsClass",
        "BornomalaAboutClass",
        "BornomalaLayoutViewerClass",
        "BornomalaSnippetClass",
        "BornomalaChangelogClass",
        "BornomalaAppClass",
    ] {
        close_window_class_and_wait(cls);
    }
}

fn resolve_installed_bornomala_exe() -> String {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    if let Ok(out) = std::process::Command::new("reg")
        .args(["query", r"HKLM\Software\Bornomala", "/v", "InstallDir"])
        .creation_flags(CREATE_NO_WINDOW)
        .output()
    {
        if out.status.success() {
            let stdout = String::from_utf8_lossy(&out.stdout);
            for line in stdout.lines() {
                if let Some((_, val)) = line.split_once("REG_SZ") {
                    let dir = val.trim();
                    if !dir.is_empty() {
                        let candidate = Path::new(dir).join("bornomala.exe");
                        if candidate.exists() {
                            return candidate.to_string_lossy().to_string();
                        }
                    }
                }
            }
        }
    }

    if let Ok(target) = WIZARD_TARGET_APP.lock() {
        if !target.is_empty() && Path::new(target.as_str()).exists() {
            return target.clone();
        }
    }

    let default_64 = r"C:\Program Files\Bornomala\bornomala.exe";
    if Path::new(default_64).exists() {
        return default_64.to_string();
    }

    std::env::current_exe()
        .map(|p| p.to_string_lossy().to_string())
        .unwrap_or_else(|_| default_64.to_string())
}

pub unsafe fn run_update_wizard(
    payload_path: &str,
    target_version: &str,
    target_app_exe: Option<&str>,
) {
    if let Ok(mut lock) = WIZARD_PAYLOAD.lock() {
        *lock = payload_path.to_string();
    }
    if let Ok(mut lock) = WIZARD_VERSION.lock() {
        *lock = target_version.to_string();
    }
    if let Ok(mut lock) = WIZARD_TARGET_APP.lock() {
        *lock = target_app_exe.unwrap_or_default().to_string();
    }
    WIZARD_UPDATING.store(false, Ordering::SeqCst);

    let hinst = GetModuleHandleW(std::ptr::null());
    let class_name = to_wide("BornomalaUpdateWizardClass");

    let mut wc: WNDCLASSEXW = std::mem::zeroed();
    wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
    wc.lpfnWndProc = Some(wizard_wnd_proc);
    wc.hInstance = hinst;
    wc.hIcon = WinTheme::app_icon_large();
    wc.hIconSm = WinTheme::app_icon_small();
    wc.lpszClassName = class_name.as_ptr();
    wc.hbrBackground = CreateSolidBrush(rgb(251, 243, 220));
    wc.hCursor = LoadCursorW(0, 32512 as *const u16);
    RegisterClassExW(&wc);

    let screen_w = GetSystemMetrics(SM_CXSCREEN);
    let screen_h = GetSystemMetrics(SM_CYSCREEN);
    let width = 560;
    let height = 276;
    let x = (screen_w - width) / 2;
    let y = (screen_h - height) / 2;

    let title = to_wide("বর্ণমালা আপডেট উইজার্ড (Bornomala Update Wizard)");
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

    WIZARD_HWND = hwnd;
    WinTheme::apply_custom_chrome(hwnd);

    let btn_font = CreateFontW(
        -14,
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

    // Update button
    let btn_up = CreateWindowExW(
        0,
        to_wide("BUTTON").as_ptr(),
        to_wide("আপডেট করুন (Update)").as_ptr(),
        WS_CHILD | WS_VISIBLE | BS_DEFPUSHBUTTON,
        180,
        196,
        216,
        42,
        hwnd,
        BTN_WIZARD_UPDATE,
        hinst,
        std::ptr::null_mut(),
    );
    SendMessageW(btn_up, WM_SETFONT, btn_font, 1);

    // Cancel button
    let btn_can = CreateWindowExW(
        0,
        to_wide("BUTTON").as_ptr(),
        to_wide("বাতিল (Cancel)").as_ptr(),
        WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON,
        408,
        196,
        128,
        42,
        hwnd,
        BTN_WIZARD_CANCEL,
        hinst,
        std::ptr::null_mut(),
    );
    SendMessageW(btn_can, WM_SETFONT, btn_font, 1);

    ShowWindow(hwnd, SW_SHOW);
    SetForegroundWindow(hwnd);

    let mut msg: MSG = std::mem::zeroed();
    while GetMessageW(&mut msg, 0, 0, 0) > 0 {
        TranslateMessage(&msg);
        DispatchMessageW(&msg);
    }
}

unsafe extern "system" fn wizard_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if let Some(res) = WinTheme::handle_chrome_message(hwnd, msg, wparam, lparam, 64, true) {
        return res;
    }

    match msg {
        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            let th = WinTheme::current();
            let mut rc: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut rc);
            let w = rc.right - rc.left;
            let h = rc.bottom - rc.top;

            WinTheme::draw_custom_titlebar(
                hdc,
                hwnd,
                w,
                64,
                "বর্ণমালা আপডেট করতে প্রস্তুত (Ready to Update)",
                true,
                true,
                &th,
            );
            let old_font = SelectObject(hdc, GetStockObject(17));
            SetBkMode(hdc, TRANSPARENT);

            // Body Area
            SetTextColor(hdc, rgb(6, 106, 74));
            let b_font = CreateFontW(
                -14,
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
            SelectObject(hdc, b_font);

            let cur_target_ver = WIZARD_VERSION.lock().map(|v| v.clone()).unwrap_or_default();
            let trans_text = format!(
                "হালনাগাদ সংস্করণ: v{} (এক-ক্লিকে স্বয়ংক্রিয় আপডেট)",
                cur_target_ver
            );
            let mut v_rect = RECT {
                left: 24,
                top: 80,
                right: 536,
                bottom: 106,
            };
            DrawTextW(
                hdc,
                to_wide(&trans_text).as_ptr(),
                -1,
                &mut v_rect,
                DT_LEFT | DT_SINGLELINE,
            );

            let note_font = CreateFontW(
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
                to_wide("Nirmala UI").as_ptr(),
            );
            SelectObject(hdc, note_font);
            SetTextColor(hdc, rgb(40, 50, 45));

            let is_updating = WIZARD_UPDATING.load(Ordering::SeqCst);
            let instructions = if is_updating {
                "বর্ণমালা আপডেট প্রয়োগ করা হচ্ছে... দয়া করে অপেক্ষা করুন।"
            } else {
                "আপডেট প্যাকেজটি সফলভাবে ডাউনলোড ও ডিজিটাল স্বাক্ষর যাচাই করা হয়েছে।\n'আপডেট করুন' বাটনে ক্লিক করলে বর্ণমালা স্বয়ংক্রিয়ভাবে আপডেট হয়ে পুনরায় চালু হবে।"
            };

            let mut i_rect = RECT {
                left: 24,
                top: 114,
                right: 536,
                bottom: 180,
            };
            DrawTextW(
                hdc,
                to_wide(instructions).as_ptr(),
                -1,
                &mut i_rect,
                DT_LEFT | DT_WORDBREAK,
            );

            SelectObject(hdc, old_font);
            DeleteObject(b_font);
            DeleteObject(note_font);
            WinTheme::draw_window_border(hdc, w, h, &th);

            EndPaint(hwnd, &ps);
            0
        }

        WM_COMMAND => {
            let id = wparam & 0xFFFF;
            if id == BTN_WIZARD_UPDATE && !WIZARD_UPDATING.load(Ordering::SeqCst) {
                WIZARD_UPDATING.store(true, Ordering::SeqCst);
                InvalidateRect(hwnd, std::ptr::null(), TRUE);

                // Disable buttons
                let btn_up = GetDlgItem(hwnd, BTN_WIZARD_UPDATE as i32);
                EnableWindow(btn_up, FALSE);
                let btn_can = GetDlgItem(hwnd, BTN_WIZARD_CANCEL as i32);
                EnableWindow(btn_can, FALSE);

                let payload = WIZARD_PAYLOAD.lock().map(|p| p.clone()).unwrap_or_default();

                std::thread::spawn(move || {
                    // 1. Close existing running Bornomala windows and wait cleanly for process exit
                    unsafe {
                        close_running_bornomala_windows();
                    }
                    std::thread::sleep(std::time::Duration::from_millis(300));

                    // 2. Execute verified setup with /S (Silent update - no manual setup required)
                    let status = std::process::Command::new(&payload).arg("/S").status();
                    let ok = status.as_ref().map(|s| s.success()).unwrap_or(false);

                    if ok {
                        // 3. Restart the newly updated Bornomala app with one-time Changelog trigger
                        let target_exe = resolve_installed_bornomala_exe();
                        let _ = std::process::Command::new(&target_exe)
                            .arg("--post-update")
                            .spawn();
                    } else {
                        let detail = match status {
                            Ok(code) => format!(
                                "ইনস্টলার সম্পূর্ণ হতে পারেনি (Exit code: {:?})।\nদয়া করে ম্যানুয়ালি ইনস্টলারটি চালান।\n\n{}",
                                code.code(),
                                payload
                            ),
                            Err(e) => format!(
                                "আপডেট ইনস্টলার চালু করা যায়নি: {}\n\n{}",
                                e, payload
                            ),
                        };
                        unsafe {
                            MessageBoxW(
                                0,
                                to_wide(&detail).as_ptr(),
                                to_wide("বর্ণমালা আপডেট ত্রুটি (Update Failed)").as_ptr(),
                                0x00000010,
                            );
                        }
                    }

                    // 4. Exit wizard
                    std::process::exit(0);
                });
            } else if id == BTN_WIZARD_CANCEL && !WIZARD_UPDATING.load(Ordering::SeqCst) {
                DestroyWindow(hwnd);
                PostQuitMessage(0);
            }
            0
        }

        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }

        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        format_asset_size_label, format_dl_progress_text, format_dl_speed_text,
        format_release_notes_preview,
    };

    #[test]
    fn test_format_dl_progress_text_mb_and_kb() {
        assert_eq!(
            format_dl_progress_text(0, 25_000_000, 0),
            "0.0 MB / 23.8 MB (0%)"
        );
        assert_eq!(
            format_dl_progress_text(12_500_000, 25_000_000, 50),
            "11.9 MB / 23.8 MB (50%)"
        );
        assert_eq!(
            format_dl_progress_text(256 * 1024, 512 * 1024, 50),
            "256 KB / 512 KB (50%)"
        );
        assert_eq!(
            format_dl_progress_text(2 * 1024 * 1024, 0, 0),
            "2.0 MB (ডাউনলোড হচ্ছে...)"
        );
    }

    #[test]
    fn test_format_dl_speed_text() {
        assert_eq!(format_dl_speed_text(512 * 1024), "512 KB/s");
        assert_eq!(format_dl_speed_text(2 * 1024 * 1024 + 512 * 1024), "2.50 MB/s");
    }

    #[test]
    fn test_format_release_notes_preview_and_size_badge() {
        assert_eq!(format_asset_size_label(25_000_000), "23.8 MB");
        assert_eq!(format_asset_size_label(0), "");
        let raw = "## What's New in v1.2.0\n- **Spellchecker**: Fixed spelling\n| Asset | Size |\nBORNOMALA_SHA256:abcd\n";
        let formatted = format_release_notes_preview(raw);
        assert!(formatted.contains("What's New in v1.2.0"));
        assert!(formatted.contains("• Spellchecker: Fixed spelling"));
        assert!(!formatted.contains("BORNOMALA_SHA256"));
        assert!(!formatted.contains("| Asset"));
    }
}
