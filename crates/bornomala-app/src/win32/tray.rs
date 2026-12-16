//! System Tray Integration for Bornomala.
//! Adds a tray notification icon, mode status tooltip, and right-click menu
//! for seamless background operation.

use super::api::*;
use super::menu_icons::{self, MenuIconId};
use super::toolbar::{FloatingToolbar, CURRENT_SCHEME};
use bornomala_engine::{AppConfig, InputScheme, TextExpander};
use std::sync::atomic::Ordering;

pub const ID_TRAY_ICON: u32 = 1001;

// Menu Command IDs (shared by System Tray & Floating Toolbar)
const ID_MENU_HEADER: usize = 2000;
pub const ID_MENU_UNICODE: usize = 2001;
pub const ID_MENU_ANSI: usize = 2002;
pub const ID_MENU_PHONETIC: usize = 2003;
pub const ID_MENU_ENGLISH: usize = 2004;
const ID_MENU_CONVERTER: usize = 2005;
const ID_MENU_TOOLBAR: usize = 2006;
const ID_MENU_GITHUB: usize = 2007;
const ID_MENU_ABOUT: usize = 2008;
const ID_MENU_UPDATE: usize = 2010;
const ID_MENU_SETTINGS: usize = 2011;
const ID_MENU_EXIT: usize = 2009;
const ID_MENU_BANG_DATE: usize = 2012;
const ID_MENU_TOGGLE_DIGITS: usize = 2013;
const ID_MENU_TOGGLE_ATOMIC_BS: usize = 2014;
const ID_MENU_TOGGLE_PER_APP: usize = 2015;
const ID_MENU_LAYOUT_VIEWER: usize = 2016;
const ID_MENU_SNIPPET_PICKER: usize = 2017;
const ID_MENU_CHANGELOG: usize = 2018;
const ID_MENU_KOTHAY: usize = 2019;
const ID_MENU_SEND_TRAY: usize = 2020;
const ID_MENU_JUKTOBORNO: usize = 2021;

#[allow(dead_code)]
pub struct SystemTray {
    pub hwnd: HWND,
    nid: NOTIFYICONDATAW,
}

impl SystemTray {
    pub fn new(hwnd: HWND, hinstance: HINSTANCE) -> Self {
        unsafe {
            let mut nid: NOTIFYICONDATAW = std::mem::zeroed();
            nid.cbSize = std::mem::size_of::<NOTIFYICONDATAW>() as u32;
            nid.hWnd = hwnd;
            nid.uID = ID_TRAY_ICON;
            nid.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
            nid.uCallbackMessage = WM_BORNOMALA_TRAY;

            // Load native embedded icon resource (104: English by default)
            let mut hicon = LoadIconW(hinstance, 104 as *const u16);
            if hicon == 0 {
                hicon = super::assets::get_tray_hicon(3);
            }
            if hicon == 0 {
                hicon = LoadIconW(0, 32512 as *const u16);
            }
            nid.hIcon = hicon;

            let tip = to_wide("Bornomala (বর্ণমালা) — English (Pass-through)");
            for (i, &ch) in tip.iter().take(127).enumerate() {
                nid.szTip[i] = ch;
            }

            Shell_NotifyIconW(NIM_ADD, &nid);

            Self { hwnd, nid }
        }
    }

    pub fn update_tooltip(&mut self, scheme: InputScheme) {
        let (scheme_str, res_id, mode_idx) = match scheme {
            InputScheme::ClassicUnicode => ("ইউনিকোড (Unicode)", 101, 0),
            InputScheme::ClassicAnsi => ("বিজয় (SutonnyMJ ANSI)", 102, 1),
            InputScheme::Phonetic => ("ফোনেটিক (Avro Phonetic)", 103, 2),
            InputScheme::PassThrough => ("English (Pass-through)", 104, 3),
        };
        let tip_text = format!("Bornomala (বর্ণমালা) — {}", scheme_str);
        let wide = to_wide(&tip_text);

        for c in self.nid.szTip.iter_mut() {
            *c = 0;
        }
        for (i, &ch) in wide.iter().take(127).enumerate() {
            self.nid.szTip[i] = ch;
        }

        unsafe {
            let hinst = GetModuleHandleW(std::ptr::null());
            let mut hicon = LoadIconW(hinst, res_id as *const u16);
            if hicon == 0 {
                hicon = super::assets::get_tray_hicon(mode_idx);
            }
            if hicon != 0 {
                self.nid.hIcon = hicon;
            }
            Shell_NotifyIconW(NIM_MODIFY, &self.nid);
        }
    }

    pub fn notify_minimized(&mut self) {
        self.show_balloon(
            "বর্ণমালা (Bornomala)",
            "টুলবার সিস্টেম ট্রে-তে মিনিমাইজ করা হয়েছে। পুনরায় দেখতে এখানে বা ট্রে আইকনে ক্লিক করুন।",
        );
    }

    pub fn show_balloon(&mut self, title_str: &str, body_str: &str) {
        let title = to_wide(title_str);
        let info = to_wide(body_str);

        for c in self.nid.szInfoTitle.iter_mut() {
            *c = 0;
        }
        for (i, &ch) in title.iter().take(63).enumerate() {
            self.nid.szInfoTitle[i] = ch;
        }

        for c in self.nid.szInfo.iter_mut() {
            *c = 0;
        }
        for (i, &ch) in info.iter().take(255).enumerate() {
            self.nid.szInfo[i] = ch;
        }

        self.nid.uFlags |= NIF_INFO;
        self.nid.dwInfoFlags = NIIF_INFO;

        unsafe {
            Shell_NotifyIconW(NIM_MODIFY, &self.nid);
            // Clear info flag so future updates don't keep popping balloon
            self.nid.uFlags &= !NIF_INFO;
        }
    }

    pub fn handle_tray_message(hwnd: HWND, lparam: LPARAM) {
        let event = lparam as u32;
        unsafe {
            match event {
                WM_LBUTTONUP | WM_LBUTTONDOWN => {
                    FloatingToolbar::toggle_visibility();
                }

                WM_RBUTTONUP => {
                    let mut pt: POINT = std::mem::zeroed();
                    GetCursorPos(&mut pt);
                    Self::show_context_menu(hwnd, pt, false, true, true);
                }

                _ => {}
            }
        }
    }

    /// Appends the four Bornomala input mode items with checkmarks and custom SVG icons.
    pub unsafe fn append_scheme_items(menu: HMENU, current: u32, show_ctrl_space_hint: bool) {
        let phonetic_lbl = if show_ctrl_space_hint {
            "ফোনেটিক (Avro Phonetic)\tF12 / Ctrl+Space"
        } else {
            "ফোনেটিক মোড (Avro Phonetic)\tF12"
        };
        let items = [
            (
                ID_MENU_UNICODE,
                "ইউনিকোড মোড (Unicode)\tCtrl+Alt+V",
                MenuIconId::ModeUnicode,
                current == 0,
            ),
            (
                ID_MENU_ANSI,
                "বিজয় এএনএসআই মোড (Bijoy ANSI)\tCtrl+Alt+B",
                MenuIconId::ModeAnsi,
                current == 1,
            ),
            (
                ID_MENU_PHONETIC,
                phonetic_lbl,
                MenuIconId::ModePhonetic,
                current == 2,
            ),
        ];
        for (id, label, icon, checked) in items {
            let flags = MF_STRING | if checked { MF_CHECKED } else { 0 };
            let wide = to_wide(label);
            AppendMenuW(menu, flags, id, wide.as_ptr());
            menu_icons::attach_to_last_item(menu, icon);
        }

        AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());

        let en_flags = MF_STRING | if current == 3 { MF_CHECKED } else { 0 };
        let en_wide = to_wide("ইংরেজি মোড (Pass-through)\tCtrl+Alt+E");
        AppendMenuW(menu, en_flags, ID_MENU_ENGLISH, en_wide.as_ptr());
        menu_icons::attach_to_last_item(menu, MenuIconId::ModeEnglish);
    }

    /// Displays the compact grouped Bornomala popup menu with hover-expandable submenus
    /// (`MF_POPUP`). Shared across System Tray right-click and Floating Toolbar menus.
    pub unsafe fn show_context_menu(
        hwnd: HWND,
        screen_pt: POINT,
        from_toolbar: bool,
        include_modes: bool,
        bottom_align: bool,
    ) {
        let hmenu = CreatePopupMenu();
        menu_icons::enable_compact_icon_gutter(hmenu);
        let current = CURRENT_SCHEME.load(Ordering::SeqCst);
        let cfg = AppConfig::load();

        let add_item = |menu: HMENU,
                        id: usize,
                        text: &str,
                        icon: MenuIconId,
                        checked: bool,
                        disabled: bool| {
            let mut flags = MF_STRING;
            if checked {
                flags |= MF_CHECKED;
            }
            if disabled {
                flags |= MF_GRAYED;
            }
            let wide = to_wide(text);
            AppendMenuW(menu, flags, id, wide.as_ptr());
            menu_icons::attach_to_last_item(menu, icon);
        };

        let add_sep = |menu: HMENU| {
            AppendMenuW(menu, MF_SEPARATOR, 0, std::ptr::null());
        };

        let add_group = |parent: HMENU, sub: HMENU, label: &str, icon: MenuIconId| {
            let wide = to_wide(label);
            AppendMenuW(parent, MF_POPUP, sub, wide.as_ptr());
            menu_icons::attach_to_last_item(parent, icon);
        };

        let header_lbl = format!("Bornomala (বর্ণমালা) v{}", env!("CARGO_PKG_VERSION"));
        add_item(
            hmenu,
            ID_MENU_HEADER,
            &header_lbl,
            MenuIconId::BrandLogo,
            false,
            true,
        );
        add_sep(hmenu);

        // Group 1: Keyboard Modes (collapsible hover submenu, two-column check + icon)
        if include_modes {
            let mode_sub = CreatePopupMenu();
            Self::append_scheme_items(mode_sub, current, false);

            let active_name = match current {
                0 => "ইউনিকোড",
                1 => "বিজয় ANSI",
                2 => "ফোনেটিক",
                _ => "ইংরেজি",
            };
            let group_lbl = format!("কীবোর্ড মোড (সক্রিয়: {})", active_name);
            add_group(hmenu, mode_sub, &group_lbl, MenuIconId::GroupModes);
        }

        // Group 2: Typing Options & Toggles (collapsible hover submenu, two-column check + icon)
        let opt_sub = CreatePopupMenu();
        add_item(
            opt_sub,
            ID_MENU_TOGGLE_DIGITS,
            "বাংলা সংখ্যা (০–৯) ব্যবহার করুন",
            MenuIconId::OptBanglaDigits,
            cfg.bangla_digits,
            false,
        );
        add_item(
            opt_sub,
            ID_MENU_TOGGLE_ATOMIC_BS,
            "অ্যাটমিক ব্যাকস্পেস (পুরো যুক্তবর্ণ)",
            MenuIconId::OptAtomicBackspace,
            cfg.atomic_backspace,
            false,
        );
        add_item(
            opt_sub,
            ID_MENU_TOGGLE_PER_APP,
            "অ্যাপ অনুযায়ী অটো-মোড (Per-App Switch)",
            MenuIconId::OptPerAppSwitch,
            cfg.per_app_mode_switching,
            false,
        );
        add_group(
            hmenu,
            opt_sub,
            "টাইপিং ও আচরণ (Typing Options)",
            MenuIconId::GroupTyping,
        );

        // Group 3: Tools & Utilities (collapsible hover submenu)
        let tools_sub = CreatePopupMenu();
        menu_icons::enable_compact_icon_gutter(tools_sub);
        let date_lbl = format!(
            "আজকের তারিখ: {} (কপি)",
            TextExpander::current_bangla_date_string()
        );
        add_item(
            tools_sub,
            ID_MENU_BANG_DATE,
            &date_lbl,
            MenuIconId::ToolDate,
            false,
            false,
        );
        add_sep(tools_sub);
        add_item(
            tools_sub,
            ID_MENU_CONVERTER,
            "বাংলা রূপান্তরকারী (Converter)...",
            MenuIconId::ToolConverter,
            false,
            false,
        );
        add_item(
            tools_sub,
            ID_MENU_KOTHAY,
            "সংখ্যা থেকে কথায় রূপান্তর (Number to Words)...",
            MenuIconId::ToolKothay,
            false,
            false,
        );
        add_item(
            tools_sub,
            ID_MENU_LAYOUT_VIEWER,
            "কীবোর্ড লেআউট ভিউয়ার (Visual OSK)...",
            MenuIconId::ToolOsk,
            false,
            false,
        );
        add_item(
            tools_sub,
            ID_MENU_JUKTOBORNO,
            "যুক্তবর্ণ খুঁজুন ও প্রতীক (Juktoborno & Symbols)...",
            MenuIconId::ToolOsk,
            false,
            false,
        );
        add_item(
            tools_sub,
            ID_MENU_SNIPPET_PICKER,
            "স্নিপেট ও বাংলা তারিখ পিকার...\tCtrl+;",
            MenuIconId::ToolSnippet,
            false,
            false,
        );
        add_group(
            hmenu,
            tools_sub,
            "টুলস ও রূপান্তরকারী (Tools)",
            MenuIconId::GroupTools,
        );

        add_sep(hmenu);

        // Quick 1-click Actions
        if from_toolbar {
            add_item(
                hmenu,
                ID_MENU_SEND_TRAY,
                "টাস্কবারে পাঠান (Send to Tray)",
                MenuIconId::SendToTray,
                false,
                false,
            );
        } else {
            add_item(
                hmenu,
                ID_MENU_TOOLBAR,
                "ফ্লোটিং বার দেখান/লুকান (Toggle Floating Bar)",
                MenuIconId::ToggleBar,
                false,
                false,
            );
        }
        add_item(
            hmenu,
            ID_MENU_SETTINGS,
            "কনফিগারেশন ও সেটিংস (Settings)...",
            MenuIconId::Settings,
            false,
            false,
        );

        // Group 4: Help & Updates (collapsible hover submenu)
        let help_sub = CreatePopupMenu();
        menu_icons::enable_compact_icon_gutter(help_sub);
        add_item(
            help_sub,
            ID_MENU_CHANGELOG,
            "নতুন পরিবর্তনসমূহ (What's New)",
            MenuIconId::HelpWhatsNew,
            false,
            false,
        );
        add_item(
            help_sub,
            ID_MENU_UPDATE,
            "আপডেট পরীক্ষা করুন (Check for Updates)...",
            MenuIconId::HelpUpdate,
            false,
            false,
        );
        add_item(
            help_sub,
            ID_MENU_ABOUT,
            "বর্ণমালা পরিচিতি (About Bornomala)",
            MenuIconId::HelpAbout,
            false,
            false,
        );
        add_item(
            help_sub,
            ID_MENU_GITHUB,
            "সোর্স কোড ও ডকুমেন্টেশন (GitHub)",
            MenuIconId::HelpGitHub,
            false,
            false,
        );
        add_group(
            hmenu,
            help_sub,
            "সহায়তা ও আপডেট (Help & Updates)",
            MenuIconId::GroupHelp,
        );

        add_sep(hmenu);
        add_item(
            hmenu,
            ID_MENU_EXIT,
            "সম্পূর্ণ প্রস্থান করুন (Exit Bornomala)",
            MenuIconId::Exit,
            false,
            false,
        );

        let mut track_flags = TPM_LEFTALIGN | TPM_RIGHTBUTTON;
        if bottom_align {
            track_flags |= TPM_BOTTOMALIGN;
        }

        SetForegroundWindow(hwnd);
        TrackPopupMenu(
            hmenu,
            track_flags,
            screen_pt.x,
            screen_pt.y,
            0,
            hwnd,
            std::ptr::null(),
        );
        PostMessageW(hwnd, WM_NULL, 0, 0);
        DestroyMenu(hmenu);
    }

    pub fn handle_menu_command(id: usize) {
        match id {
            ID_MENU_UNICODE => {
                FloatingToolbar::set_scheme(InputScheme::ClassicUnicode);
            }
            ID_MENU_ANSI => {
                FloatingToolbar::set_scheme(InputScheme::ClassicAnsi);
            }
            ID_MENU_PHONETIC => {
                FloatingToolbar::set_scheme(InputScheme::Phonetic);
            }
            ID_MENU_ENGLISH => {
                FloatingToolbar::set_scheme(InputScheme::PassThrough);
            }
            ID_MENU_TOOLBAR => {
                FloatingToolbar::toggle_visibility();
            }
            ID_MENU_SEND_TRAY => {
                super::minimize_toolbar_to_tray();
            }
            ID_MENU_CONVERTER => {
                super::converter::ConverterWindow::open();
            }
            ID_MENU_KOTHAY => {
                super::converter::ConverterWindow::open_kothay_tab();
            }
            ID_MENU_BANG_DATE => unsafe {
                let date_str = TextExpander::current_bangla_date_string();
                let main_h = super::get_main_hwnd();
                if write_clipboard_text(main_h, &date_str) && main_h != 0 {
                    let msg = format!("ক্লিপবোর্ডে কপি হয়েছে: {}", date_str);
                    super::notify_tray_balloon("বাংলা তারিখ কপি সম্পন্ন", &msg);
                }
            },
            ID_MENU_TOGGLE_DIGITS => {
                let on = super::hook::KeyboardHook::toggle_bangla_digits();
                super::notify_tray_balloon(
                    "সংখ্যা পদ্ধতি পরিবর্তিত",
                    if on {
                        "এখন বাংলা সংখ্যা (০–৯) টাইপ হবে।"
                    } else {
                        "এখন ইংরেজি সংখ্যা (0–9) টাইপ হবে।"
                    },
                );
            }
            ID_MENU_TOGGLE_ATOMIC_BS => {
                let on = super::hook::KeyboardHook::toggle_atomic_backspace();
                super::notify_tray_balloon(
                    "ব্যাকস্পেস মোড পরিবর্তিত",
                    if on {
                        "অ্যাটমিক ব্যাকস্পেস চালু করা হয়েছে।"
                    } else {
                        "কম্পোনেন্ট ব্যাকস্পেস চালু করা হয়েছে।"
                    },
                );
            }
            ID_MENU_TOGGLE_PER_APP => {
                let on = super::hook::KeyboardHook::toggle_per_app_switching();
                super::notify_tray_balloon(
                    "অ্যাপ অনুযায়ী অটো-মোড",
                    if on {
                        "Per-App স্বয়ংক্রিয় মোড সুইচিং চালু হয়েছে।"
                    } else {
                        "Per-App স্বয়ংক্রিয় মোড সুইচিং বন্ধ করা হয়েছে।"
                    },
                );
            }
            ID_MENU_LAYOUT_VIEWER => {
                super::layout_viewer::LayoutViewerWindow::open();
            }
            ID_MENU_JUKTOBORNO => {
                super::layout_viewer::LayoutViewerWindow::open_tab(1);
            }
            ID_MENU_SNIPPET_PICKER => unsafe {
                super::snippet_picker::SnippetPickerWindow::open(GetForegroundWindow());
            },
            ID_MENU_CHANGELOG => {
                super::changelog::ChangelogWindow::open(false);
            }
            ID_MENU_SETTINGS => {
                super::settings::SettingsWindow::open();
            }
            ID_MENU_GITHUB => unsafe {
                let open_op = to_wide("open");
                let url = to_wide("https://github.com/RuposhiOpenLabs/bornomala");
                ShellExecuteW(
                    0,
                    open_op.as_ptr(),
                    url.as_ptr(),
                    std::ptr::null(),
                    std::ptr::null(),
                    SW_SHOWNORMAL,
                );
            },
            ID_MENU_ABOUT => {
                super::about::AboutWindow::open();
            }
            ID_MENU_UPDATE => {
                super::updater::trigger_manual_update_check(env!("CARGO_PKG_VERSION"));
            }
            ID_MENU_EXIT => unsafe {
                PostQuitMessage(0);
            },
            _ => {}
        }
    }
}

impl Drop for SystemTray {
    fn drop(&mut self) {
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &self.nid);
        }
    }
}
