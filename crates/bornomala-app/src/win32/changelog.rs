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
        ✨ নতুন সুবিধাসমূহ (What's New / Added):\r\n\
        • ভাষা-সচেতন কথায় রূপান্তর (Script-Aware Number to Words): যেকোনো অ্যাপে\r\n  সংখ্যা লিখে বা সিলেক্ট করে Ctrl+Alt+W চাপলেই ইংরেজি সংখ্যা ➔ ইংরেজি কথা\r\n  ('Four Hundred Twenty') এবং বাংলা সংখ্যা ➔ সংযুক্ত বাংলা কথা ('চারশত বিশ')\r\n  রূপান্তর হবে; কোনো অপ্রয়োজনীয় মুদ্রা ('Taka Only' / 'টাকা মাত্র') ছাড়াই!\r\n  (কনভার্টার চেকবক্সে চাইলে মুদ্রা চালু রাখা যাবে)।\r\n\
        • ইনলাইন কুইক ক্যালকুলেটর (<expr>= + Enter): যেকোনো অ্যাপে সরাসরি\r\n  গাণিতিক হিসাব (যেমন: 125*8= + Enter ➔ 1000, ৪২০+৮০= + Enter ➔ ৫০০)।\r\n\
        • স্মার্ট ওয়ার্ড লার্নিং (Smart Phonetic Memory v2): সময়ের সাথে ক্ষয়মান\r\n  ফ্রিকোয়েন্সি, পূর্ববর্তী শব্দের প্রসঙ্গ (Context Bigram), ব্যাকস্পেস সংশোধন\r\n  শিক্ষা এবং এনক্রিপ্টেড BORNMEM2 স্টোরসহ বুদ্ধিমান ফোনেটিক সাজেশন।\r\n\
        • ইনলাইন বাংলিশ (Ctrl+Alt+P) ও সংখ্যা টগল (Ctrl+Alt+D): নির্বাচিত ইংরেজি\r\n  বাংলিশ টেক্সটকে তাৎক্ষণিক বাংলায় রূপান্তর এবং 0-9 ⇄ ০-৯ সংখ্যা পরিবর্তন।\r\n\
        • মোড-পরিবর্তন OSD টোস্ট ও লাইভ টেক্সট পরিসংখ্যান: কীবোর্ড মোড বদলালে\r\n  হালকা ফ্লোটিং টোস্ট এবং কনভার্টারে শব্দ/অক্ষর/বাক্য/লাইনের লাইভ গণনা।\r\n\
        • গ্রুপভিত্তিক ড্রপডাউন মেনু ও ২৫টি কাস্টম SVG আইকন: ট্রে ও কন্ট্রোল বারে\r\n  বর্ণমালার রঙের সামঞ্জস্যপূর্ণ ভিজ্যুয়াল আইকন।\r\n        • ইনলাইন সিলেকশন রূপান্তরকারী (Ctrl+Alt+R), ইন্টারঅ্যাক্টিভ OSK, বাংলা\r\n  তারিখ ও স্নিপেট পিকার (Ctrl+;), এবং ব্যাচ ডকুমেন্ট/ফোল্ডার রূপান্তর।\r\n\r\n\
        🛠 ত্রুটি সংশোধন (What Was Fixed):\r\n\
        • স্বয়ংক্রিয় ইন-অ্যাপ আপডেটার, ডাউনলোড সাইজ ও বাটন UI সমাধান: পুরনো\r\n  ভার্সন থেকে আপডেটের সময় ফাইল লক থাকার কারণে বাইনারি আপডেট না হওয়ার\r\n  সমস্যা, ডাউনলোডারে ফাইল সাইজ না দেখানো এবং সেটিংস/আপডেটার উইন্ডোর\r\n  বাটন টেক্সট বাইরে যাওয়ার সমস্যা সম্পূর্ণ সমাধান করা হয়েছে।\r\n\
        • Per-App অটো-মোড সুইচিংয়ের সময় সিস্টেম ল্যাগ (মিউটেক্স ডেডলক ও বারবার\r\n  প্রসেস পোলিং) সম্পূর্ণ দূর করে তাৎক্ষণিক ইভেন্ট-ভিত্তিক মোড সুইচিং ও\r\n  অ্যাপ প্রতি শেষ ব্যবহৃত মোড মনে রাখার সুবিধা ঠিক করা হয়েছে।\r\n\
        • NumPad দিয়ে ইনপুট, TSF Pass-Through অবস্থা বা আগে থেকেই থাকা সংখ্যায়\r\n  ইনলাইন ক্যালকুলেটর কাজ করার পাশাপাশি কথায় রূপান্তর শুধু Ctrl+Alt+W\r\n  কীবোর্ড শর্টকাট ও কনভার্টারে সরলীকরণ করা হয়েছে।\r\n\
        • ফোনেটিক সাজেশন বক্স খোলা থাকা অবস্থায় Ctrl+A/C/X/V/Z শর্টকাট কাজ না করার সমস্যা সমাধান।\r\n\
        • ইনস্টলারের লাইসেন্স বক্সে বাংলা ফন্ট □□□ ভাঙা প্রদর্শনের ত্রুটি সম্পূর্ণ নিরসন।\r\n\r\n\
        ⚡ পরিবর্তন ও উন্নতি (Changed & Improved):\r\n\
        • সংখ্যার কথায় রূপান্তরে সংযুক্ত বাংলা ('একশত', 'চারশত বিশ') ও ইংরেজি কথায়\r\n  অকারণ মুদ্রা শব্দ বাদ দেওয়া হয়েছে (দশমিক থাকলে পয়সা/Paisa প্রদর্শিত হয়)।\r\n\
        • কনভার্টার ৩-ট্যাবে এবং সেটিংস ৪-ট্যাবে (স্মার্ট লার্নিং রিসেট ও নতুন হটকিসহ) সাজানো হয়েছে।\r\n\
        • এই স্ক্রিনটি প্রতিবার নতুন ভার্সনে আপডেট হওয়ার পর কেবল একবারই প্রদর্শিত হবে।",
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
