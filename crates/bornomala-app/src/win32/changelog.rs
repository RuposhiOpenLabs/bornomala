//! One-Time Post-Update Changelog Popup Screen for Bornomala.
//!
//! Displays structured What's New, Bug Fixes, and Changes once after an update completes
//! cleanly, and clears any one-shot upgrade marker so subsequent launches remain uninterrupted.

use super::api::*;
use super::theme::WinTheme;
use bornomala_engine::AppConfig;

static mut CHANGELOG_HWND: HWND = 0;

const IDC_CL_TEXT: usize = 7301;
const IDC_CL_BTN_GITHUB: usize = 7302;
const IDC_CL_BTN_OK: usize = 7303;

pub struct ChangelogWindow;

impl ChangelogWindow {
    /// Checks whether a newly updated session should display the one-time Changelog popup,
    /// clears one-shot markers, and opens the window if needed.
    pub fn maybe_show_after_update(post_update_flag: bool) {
        let current_ver = env!("CARGO_PKG_VERSION");
        let cfg_path = AppConfig::default_path();
        let cfg_existed = cfg_path.exists();
        let mut cfg = AppConfig::load_from(&cfg_path);

        let reg_pending = check_and_clear_pending_registry(current_ver);
        let effective_flag = post_update_flag || reg_pending;

        if cfg.should_show_post_update_changelog(current_ver, cfg_existed, effective_flag) {
            cfg.mark_changelog_seen(current_ver);
            let _ = cfg.save_to(&cfg_path);
            Self::open(false);
        } else if !cfg_existed && cfg.last_seen_version.is_none() {
            // Fresh first-time installation: record baseline cleanly without an update prompt
            cfg.mark_changelog_seen(current_ver);
            let _ = cfg.save_to(&cfg_path);
        }
    }

    pub fn open(mark_seen: bool) {
        unsafe {
            if mark_seen {
                let mut cfg = AppConfig::load();
                cfg.mark_changelog_seen(env!("CARGO_PKG_VERSION"));
                let _ = cfg.save();
            }

            if CHANGELOG_HWND != 0 && IsWindowVisible(CHANGELOG_HWND) != 0 {
                ShowWindow(CHANGELOG_HWND, SW_RESTORE);
                SetForegroundWindow(CHANGELOG_HWND);
                return;
            }

            let hinst = GetModuleHandleW(std::ptr::null());
            let class_name = to_wide("BornomalaChangelogClass");
            let theme = WinTheme::current();

            let mut wc: WNDCLASSEXW = std::mem::zeroed();
            wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
            wc.lpfnWndProc = Some(changelog_wnd_proc);
            wc.hInstance = hinst;
            wc.hIcon = WinTheme::app_icon_large();
            wc.hIconSm = WinTheme::app_icon_small();
            wc.hCursor = LoadCursorW(0, 32512 as *const u16);
            wc.hbrBackground = CreateSolidBrush(theme.bg);
            wc.lpszClassName = class_name.as_ptr();
            RegisterClassExW(&wc);

            let width = 644;
            let height = 530;
            let sw = GetSystemMetrics(SM_CXSCREEN);
            let sh = GetSystemMetrics(SM_CYSCREEN);
            let x = (sw - width) / 2;
            let y = (sh - height) / 2;

            let title = format!(
                "বর্ণমালা হালনাগাদ সম্পন্ন — What's New in v{}",
                env!("CARGO_PKG_VERSION")
            );
            let hwnd = CreateWindowExW(
                WS_EX_TOPMOST,
                class_name.as_ptr(),
                to_wide(&title).as_ptr(),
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
            CHANGELOG_HWND = hwnd;
            WinTheme::apply_custom_chrome(hwnd);
            ShowWindow(hwnd, SW_SHOW);
            SetForegroundWindow(hwnd);
        }
    }

    pub fn reload_theme() {
        unsafe {
            if CHANGELOG_HWND != 0 {
                WinTheme::apply_dwm_titlebar(CHANGELOG_HWND);
                InvalidateRect(CHANGELOG_HWND, std::ptr::null(), TRUE);
            }
        }
    }
}

fn check_and_clear_pending_registry(current_ver: &str) -> bool {
    let out = std::process::Command::new("reg")
        .args([
            "query",
            r"HKLM\Software\Bornomala",
            "/v",
            "PendingChangelog",
        ])
        .output();
    if let Ok(res) = out {
        if res.status.success() {
            let stdout = String::from_utf8_lossy(&res.stdout);
            if stdout.contains(current_ver) {
                let _ = std::process::Command::new("reg")
                    .args([
                        "delete",
                        r"HKLM\Software\Bornomala",
                        "/v",
                        "PendingChangelog",
                        "/f",
                    ])
                    .status();
                return true;
            }
        }
    }
    false
}

fn build_changelog_body() -> String {
    format!(
        "বর্ণমালা v{} হালনাগাদ সফলভাবে সম্পন্ন হয়েছে!\r\n\
        ------------------------------------------------------------------------\r\n\r\n\
        ✨ v1.2.0 নতুন সুবিধাসমূহ (What's New in v1.2.0):\r\n\
        • অফলাইন বাংলা বানান পরীক্ষক ও সংশোধক (Offline Bangla Spellchecker):\r\n  ১,৫৯,০০০+ শব্দের অফলাইন ডিকশনারি দিয়ে কনভার্টারে ('✓ বানান পরীক্ষা')\r\n  অথবা যেকোনো অ্যাপে টেক্সট সিলেক্ট করে Ctrl+Alt+S চাপলেই ভুল বানান\r\n  শনাক্ত ও সংশোধন হবে (শ/ষ/স, ি/ী, ু/ূ, ন/ণ ও বিভক্তি-সহ)।\r\n\
        • ইউনিকোড মোজিব্যাক ও ভাঙা এনকোডিং ডাক্তার (Encoding Doctor):\r\n  কনভার্টারের '🩺 অটো-ডিটেক্ট ও মেরামত' বাটনে ক্লিক করলেই Bijoy ANSI,\r\n  ভাঙা PDF/NFD ইউনিকোড (ে+া ➔ ো, ড+় ➔ ড়, উল্টে যাওয়া ি/ে/ৈ কার)\r\n  এবং বাড়তি হসন্ত স্বয়ংক্রিয়ভাবে ঠিক হয়ে যাবে।\r\n\
        • যুক্তবর্ণ খুঁজুন ও প্রতীক প্যালেট (Juktoborno Finder & Symbols):\r\n  লেআউট ভিউয়ারের নতুন '🧩 যুক্তবর্ণ খুঁজুন' ও '🔣 প্রতীক ও চিহ্ন' ট্যাবে\r\n  যেকোনো যুক্তবর্ণের বিশ্লেষণ, ইউনিজয়/প্রভাত/জাতীয় লেআউটের কী-স্ট্রোক\r\n  এবং ৳, ।, ×, ÷, ±, √ সহ প্রয়োজনীয় প্রতীক ১-ক্লিকে টাইপ/কপি করুন।\r\n\
        • সম্পূর্ণ লাইভ রিলিজ নোটসহ আপডেট প্রম্পট (Updated Update Screen):\r\n  নতুন আপডেট এলে এখন ডাউনলোডের আগেই পরিবর্তনের তালিকা ও সাইজ দেখা যাবে।\r\n\r\n\
        🛠 v1.2.0 ত্রুটি সংশোধন (What Was Fixed):\r\n\
        • Microsoft Store (MSIX) স্টার্টআপ সমাধান: Store সংস্করণে কম্পিউটার\r\n  চালুর সাথে বর্ণমালা শুরু না হওয়ার সমস্যা সমাধান করা হয়েছে — ম্যানিফেস্টে\r\n  desktop:StartupTask সক্রিয় করা হয়েছে এবং সেটিংস চেকবক্স সরাসরি\r\n  Windows StartupTask WinRT API-এর সাথে সিঙ্ক করা হয়েছে।\r\n\r\n\
        📦 পূর্ববর্তী সংস্করণের সুবিধাসমূহ (v1.1.x Highlights):\r\n\
        • ভাষা-সচেতন কথায় রূপান্তর (Ctrl+Alt+W), ইনলাইন কুইক ক্যালকুলেটর\r\n  (<expr>= + Enter), স্মার্ট ওয়ার্ড লার্নিং (BORNMEM2), ইনলাইন বাংলিশ\r\n  (Ctrl+Alt+P), সংখ্যা টগল (Ctrl+Alt+D), এবং ইনলাইন ANSI/ইউনিকোড (Ctrl+Alt+R)।\r\n\
        • ইউনিজয়, জাতীয়, প্রভাত ও কাস্টম JSON লেআউট, TSF (x64/x86),\r\n  Per-App অটো-মোড, OSD টোস্ট, ২৫টি SVG আইকন এবং ৩টি থিম।\r\n\
        • জিরো-লক ইন-প্লেস আপডেটার ও লাইভ ডাউনলোড সাইজ প্রোগ্রেস বার।\r\n\r\n\
        ⚡ তথ্য: এই স্ক্রিনটি প্রতিবার নতুন ভার্সনে আপডেট হওয়ার পর কেবল একবারই\r\n  প্রদর্শিত হবে; যেকোনো সময় About বা ট্রে মেনু থেকে আবার দেখা যাবে।",
        env!("CARGO_PKG_VERSION")
    )
}

unsafe extern "system" fn changelog_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if let Some(res) = WinTheme::handle_chrome_message(hwnd, msg, wparam, lparam, 70, true) {
        return res;
    }

    match msg {
        WM_CREATE => {
            let hinst = GetModuleHandleW(std::ptr::null());
            let f_body = WinTheme::create_nirmala_font(-14, FW_NORMAL);
            let f_btn = WinTheme::create_nirmala_font(-13, FW_BOLD);

            let edit = CreateWindowExW(
                WS_EX_CLIENTEDGE,
                to_wide("EDIT").as_ptr(),
                to_wide(&build_changelog_body()).as_ptr(),
                WS_CHILD
                    | WS_VISIBLE
                    | WS_VSCROLL
                    | ES_MULTILINE
                    | ES_AUTOVSCROLL
                    | ES_READONLY,
                20,
                84,
                604,
                372,
                hwnd,
                IDC_CL_TEXT,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(edit, WM_SETFONT, f_body, 1);

            let btn_gh = CreateWindowExW(
                0,
                to_wide("BUTTON").as_ptr(),
                to_wide("🌐 গিটহাব রিলিজ (Release Notes)").as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_PUSHBUTTON,
                20,
                470,
                292,
                38,
                hwnd,
                IDC_CL_BTN_GITHUB,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(btn_gh, WM_SETFONT, f_btn, 1);

            let btn_ok = CreateWindowExW(
                0,
                to_wide("BUTTON").as_ptr(),
                to_wide("✔ ঠিক আছে / শুরু করুন (Got It)").as_ptr(),
                WS_CHILD | WS_VISIBLE | BS_DEFPUSHBUTTON,
                332,
                470,
                292,
                38,
                hwnd,
                IDC_CL_BTN_OK,
                hinst,
                std::ptr::null_mut(),
            );
            SendMessageW(btn_ok, WM_SETFONT, f_btn, 1);
            0
        }

        WM_PAINT => {
            let mut ps: PAINTSTRUCT = std::mem::zeroed();
            let hdc = BeginPaint(hwnd, &mut ps);
            let th = WinTheme::current();

            let mut rc: RECT = std::mem::zeroed();
            GetClientRect(hwnd, &mut rc);
            let w = rc.right - rc.left;
            let h = rc.bottom - rc.top;

            let mem_dc = CreateCompatibleDC(hdc);
            let mem_bmp = CreateCompatibleBitmap(hdc, w, h);
            let old_bmp = SelectObject(mem_dc, mem_bmp);

            let bg = CreateSolidBrush(th.bg);
            FillRect(mem_dc, &rc, bg);
            DeleteObject(bg);

            let hdr = CreateSolidBrush(th.header_bg);
            let hrc = RECT {
                left: 0,
                top: 0,
                right: w,
                bottom: 70,
            };
            FillRect(mem_dc, &hrc, hdr);
            DeleteObject(hdr);

            let mut text_left = 18;
            let icon = WinTheme::app_icon_small();
            if icon != 0 {
                DrawIconEx(mem_dc, 14, 14, icon, 24, 24, 0, 0, DI_NORMAL);
                text_left = 46;
            }

            SetBkMode(mem_dc, TRANSPARENT);
            let f_t = WinTheme::create_nirmala_font(-18, FW_BOLD);
            let f_s = WinTheme::create_nirmala_font(-12, FW_NORMAL);
            let old = SelectObject(mem_dc, f_t);
            SetTextColor(mem_dc, th.header_text);

            let title = format!("✨ বর্ণমালা v{} — নতুন যা যুক্ত হয়েছে", env!("CARGO_PKG_VERSION"));
            let mut t_rc = RECT {
                left: text_left,
                top: 12,
                right: w - 96,
                bottom: 40,
            };
            DrawTextW(
                mem_dc,
                to_wide(&title).as_ptr(),
                -1,
                &mut t_rc,
                DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS,
            );

            SelectObject(mem_dc, f_s);
            SetTextColor(mem_dc, rgb(245, 210, 80));
            let mut s_rc = RECT {
                left: text_left,
                top: 42,
                right: w - 96,
                bottom: 64,
            };
            DrawTextW(
                mem_dc,
                to_wide("আপডেট সম্পন্ন হয়েছে — নিচে নতুন ফিচার, সমাধান ও পরিবর্তনের তালিকা দেখুন").as_ptr(),
                -1,
                &mut s_rc,
                DT_LEFT | DT_SINGLELINE | DT_END_ELLIPSIS,
            );

            SelectObject(mem_dc, old);
            DeleteObject(f_t);
            DeleteObject(f_s);

            WinTheme::draw_chrome_buttons(mem_dc, hwnd, w, true, &th);
            WinTheme::draw_window_border(mem_dc, w, h, &th);
            BitBlt(hdc, 0, 0, w, h, mem_dc, 0, 0, SRCCOPY);
            SelectObject(mem_dc, old_bmp);
            DeleteObject(mem_bmp);
            DeleteDC(mem_dc);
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
            if id == IDC_CL_BTN_GITHUB {
                let url = to_wide("https://github.com/RuposhiOpenLabs/bornomala/releases");
                ShellExecuteW(
                    hwnd,
                    to_wide("open").as_ptr(),
                    url.as_ptr(),
                    std::ptr::null(),
                    std::ptr::null(),
                    SW_SHOWNORMAL,
                );
            } else if id == IDC_CL_BTN_OK {
                DestroyWindow(hwnd);
                CHANGELOG_HWND = 0;
            }
            0
        }

        WM_CLOSE => {
            DestroyWindow(hwnd);
            CHANGELOG_HWND = 0;
            0
        }

        WM_DESTROY => {
            CHANGELOG_HWND = 0;
            0
        }

        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
