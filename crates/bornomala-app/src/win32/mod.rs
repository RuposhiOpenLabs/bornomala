//! Windows GUI Implementation Module for Bornomala.

pub mod about;
pub mod api;
pub mod assets;
pub mod candidate_window;
pub mod changelog;
pub mod converter;
pub mod hook;
pub mod layout_viewer;
pub mod menu_icons;
pub mod osd;
pub mod settings;
pub mod snippet_picker;
pub mod splash;
pub mod theme;
pub mod toolbar;
pub mod tray;
pub mod updater;

use api::*;
use candidate_window::CandidateWindow;
use converter::ConverterWindow;
use hook::{KeyboardHook, TIMER_ID_PER_APP_WATCH};
use splash::SplashWindow;
use theme::WinTheme;
use toolbar::FloatingToolbar;
use tray::SystemTray;

static mut MAIN_HWND: HWND = 0;
static mut SYSTEM_TRAY: Option<SystemTray> = None;

pub fn sync_tray_tooltip() {
    unsafe {
        if let Some(ref mut tray) = SYSTEM_TRAY {
            tray.update_tooltip(FloatingToolbar::get_scheme());
        }
    }
}

pub fn notify_tray_balloon(title: &str, body: &str) {
    unsafe {
        if let Some(ref mut tray) = SYSTEM_TRAY {
            tray.show_balloon(title, body);
        }
    }
}

pub fn broadcast_theme_reload() {
    FloatingToolbar::refresh_display();
    CandidateWindow::reload_theme();
    ConverterWindow::reload_theme();
    settings::SettingsWindow::reload_theme();
    layout_viewer::LayoutViewerWindow::reload_theme();
    changelog::ChangelogWindow::reload_theme();
}

unsafe fn enable_dpi_awareness() {
    let user32_name = to_wide("user32.dll");
    let h_user32 = LoadLibraryW(user32_name.as_ptr());
    if h_user32 != 0 {
        let proc = GetProcAddress(h_user32, b"SetProcessDpiAwarenessContext\0".as_ptr());
        if !proc.is_null() {
            let set_ctx: unsafe extern "system" fn(isize) -> BOOL = std::mem::transmute(proc);
            // DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2 (-4), fallback to PER_MONITOR_AWARE (-3)
            if set_ctx(-4) != 0 || set_ctx(-3) != 0 {
                return;
            }
        }
    }
    SetProcessDPIAware();
}

pub fn get_main_hwnd() -> HWND {
    unsafe { MAIN_HWND }
}

fn cleanup_stale_update_artifacts() {
    std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_millis(1200));
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                if let Ok(entries) = std::fs::read_dir(dir) {
                    for entry in entries.flatten() {
                        let name = entry.file_name();
                        let name_s = name.to_string_lossy();
                        if name_s.contains(".old.")
                            || name_s.ends_with(".old")
                            || name_s.ends_with(".new")
                        {
                            let _ = std::fs::remove_file(entry.path());
                        }
                    }
                }
            }
        }
        if let Ok(app_data) = std::env::var("LOCALAPPDATA") {
            let updater_copy = std::path::PathBuf::from(app_data)
                .join("Bornomala")
                .join("updates")
                .join("bornomala-updater.exe");
            let _ = std::fs::remove_file(updater_copy);
        }
    });
}

pub fn minimize_toolbar_to_tray() {
    unsafe {
        FloatingToolbar::minimize();

        // Persist preference: user chose to send to system tray
        let mut cfg = bornomala_engine::AppConfig::load();
        if !cfg.toolbar_minimized {
            cfg.toolbar_minimized = true;
            let _ = cfg.save();
        }

        if let Some(ref mut tray) = SYSTEM_TRAY {
            tray.notify_minimized();
            tray.update_tooltip(FloatingToolbar::get_scheme());
        }
    }
}

pub fn run_app(converter_only: bool, _startup_mode: bool, post_update: bool) {
    unsafe {
        enable_dpi_awareness();
        let hinst = GetModuleHandleW(std::ptr::null());

        // Initialize Win32 theme early for standalone Converter or main app
        let cfg_early = bornomala_engine::AppConfig::load();
        WinTheme::init_from_config(&cfg_early);

        // --------------------------------------------------------------------
        // 1. Standalone Converter Mode (--converter / -c)
        // --------------------------------------------------------------------
        if converter_only {
            let conv_class = to_wide("BornomalaConverterClass");
            let existing_conv = FindWindowW(conv_class.as_ptr(), std::ptr::null());
            if existing_conv != 0 {
                ShowWindow(existing_conv, SW_RESTORE);
                SetForegroundWindow(existing_conv);
                return;
            }

            ConverterWindow::open_standalone();

            let mut msg: MSG = std::mem::zeroed();
            while GetMessageW(&mut msg, 0, 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
            return;
        }

        // --------------------------------------------------------------------
        // 2. Main Bornomala Application (Typing Suite, Floating Bar, Tray)
        // --------------------------------------------------------------------
        let main_class = to_wide("BornomalaCoreMsgClass");
        let main_title = to_wide("Bornomala Core Event Window");

        // Check if main instance is already running
        let existing_main = FindWindowW(main_class.as_ptr(), main_title.as_ptr());
        if existing_main != 0 {
            // Already running! Signal existing instance to restore toolbar & bring to top
            PostMessageW(existing_main, WM_BORNOMALA_RESTORE_TOOLBAR, 0, 0);
            return;
        }

        // Enforce single instance via Windows Named Mutex
        let mutex_name = to_wide("Bornomala_SingleInstance_Mutex");
        let h_mutex = CreateMutexW(std::ptr::null_mut(), TRUE, mutex_name.as_ptr());
        if h_mutex != 0 && GetLastError() == 183 {
            return;
        }

        // Create main event message-handler window
        let mut wc: WNDCLASSEXW = std::mem::zeroed();
        wc.cbSize = std::mem::size_of::<WNDCLASSEXW>() as u32;
        wc.lpfnWndProc = Some(main_event_wnd_proc);
        wc.hInstance = hinst;
        wc.lpszClassName = main_class.as_ptr();
        RegisterClassExW(&wc);

        let hwnd = CreateWindowExW(
            0,
            main_class.as_ptr(),
            main_title.as_ptr(),
            0,
            0,
            0,
            0,
            0,
            0,
            0,
            hinst,
            std::ptr::null_mut(),
        );

        MAIN_HWND = hwnd;

        // 1. Initialize Authentic SVG Bitmap Assets & Tray Icons
        assets::init_assets(0);

        // Load user configuration
        let cfg = bornomala_engine::AppConfig::load();
        let initial_scheme = match cfg.default_mode.as_str() {
            "unicode" => bornomala_engine::InputScheme::ClassicUnicode,
            "ansi" => bornomala_engine::InputScheme::ClassicAnsi,
            "phonetic" => bornomala_engine::InputScheme::Phonetic,
            _ => bornomala_engine::InputScheme::PassThrough,
        };

        // 2. Initialize System Tray Notification Icon (No Dock pill widget!)
        let mut tray = SystemTray::new(hwnd, hinst);
        tray.update_tooltip(initial_scheme);
        SYSTEM_TRAY = Some(tray);

        // 3. Initialize Low-Level Keyboard Hook & Global Hotkeys
        KeyboardHook::init(hwnd, hinst);

        // 3b. Initialize Live Phonetic Candidate & Preview Window
        CandidateWindow::init(hinst);

        // 4. Create the Top Floating Toolbar
        let _tb = FloatingToolbar::create(hinst);
        FloatingToolbar::apply_scheme_visual(initial_scheme);
        FloatingToolbar::refresh_display();

        // 5. Respect user preference: Stay in System Tray or show floating toolbar
        let main_h_for_splash = hwnd;
        let post_up_val: WPARAM = if post_update { 1 } else { 0 };
        if cfg.toolbar_minimized {
            // Stay minimized in the Windows System Tray notification area
            PostMessageW(hwnd, WM_BORNOMALA_OPEN_CHANGELOG, post_up_val, 0);
        } else if cfg.show_splash_screen {
            let _splash = SplashWindow::show(hinst, move || {
                FloatingToolbar::show();
                SetForegroundWindow(FloatingToolbar::get_hwnd());
                PostMessageW(main_h_for_splash, WM_BORNOMALA_OPEN_CHANGELOG, post_up_val, 0);
            });
        } else {
            FloatingToolbar::show();
            SetForegroundWindow(FloatingToolbar::get_hwnd());
            PostMessageW(hwnd, WM_BORNOMALA_OPEN_CHANGELOG, post_up_val, 0);
        }

        // 6. Clean up any transient updater artifacts or .old files left after in-place upgrades
        cleanup_stale_update_artifacts();

        // 7. Synchronize Microsoft Store MSIX StartupTask state if packaged & launch_on_startup is enabled
        //    (Upgrades from v1.1.1 where manifest had Enabled="false" stay Disabled until requested).
        if is_msix_packaged() && cfg.launch_on_startup {
            std::thread::spawn(|| {
                let st = api::msix_startup_get_state(api::MSIX_STARTUP_TASK_ID);
                if st == api::MsixStartupState::Disabled {
                    let _ = api::msix_startup_set_enabled(api::MSIX_STARTUP_TASK_ID, true);
                }
            });
        }

        // 8. Start asynchronous background GitHub update check if enabled (skipped in Store MSIX builds)
        if cfg.auto_check_updates && !is_msix_packaged() {
            updater::init_update_checker(env!("CARGO_PKG_VERSION"));
        }

        // Standard Win32 Message Loop
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, 0, 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }

        // Cleanup
        assets::cleanup_assets();
        menu_icons::cleanup();
        osd::cleanup();
        KeyboardHook::cleanup(hwnd);
        SYSTEM_TRAY = None;
        if h_mutex != 0 {
            CloseHandle(h_mutex);
        }
    }
}

unsafe extern "system" fn main_event_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_TIMER => {
            if wparam == TIMER_ID_PER_APP_WATCH && KeyboardHook::on_timer_per_app_watch() {
                if let Some(ref mut tray) = SYSTEM_TRAY {
                    tray.update_tooltip(FloatingToolbar::get_scheme());
                }
            }
            0
        }

        WM_HOTKEY => {
            let hotkey_id = wparam as i32;
            KeyboardHook::handle_hotkey(hotkey_id);
            if let Some(ref mut tray) = SYSTEM_TRAY {
                tray.update_tooltip(FloatingToolbar::get_scheme());
            }
            0
        }

        WM_COMMAND => {
            let cmd_id = wparam & 0xFFFF;
            tray::SystemTray::handle_menu_command(cmd_id);
            if let Some(ref mut tray) = SYSTEM_TRAY {
                tray.update_tooltip(FloatingToolbar::get_scheme());
            }
            0
        }

        WM_BORNOMALA_TRAY => {
            tray::SystemTray::handle_tray_message(hwnd, lparam);
            0
        }

        WM_BORNOMALA_RESTORE_TOOLBAR => {
            // Restore and focus the top floating toolbar
            FloatingToolbar::show();
            SetForegroundWindow(FloatingToolbar::get_hwnd());
            0
        }

        WM_BORNOMALA_OPEN_CONVERTER => {
            ConverterWindow::open();
            0
        }

        WM_BORNOMALA_OPEN_SETTINGS => {
            settings::SettingsWindow::open();
            0
        }

        WM_BORNOMALA_OPEN_ABOUT => {
            about::AboutWindow::open();
            0
        }

        WM_BORNOMALA_OPEN_LAYOUT_VIEWER => {
            layout_viewer::LayoutViewerWindow::open();
            0
        }

        WM_BORNOMALA_OPEN_CHANGELOG => {
            changelog::ChangelogWindow::maybe_show_after_update(wparam != 0);
            0
        }

        WM_BORNOMALA_OPEN_SNIPPET_PICKER => {
            snippet_picker::SnippetPickerWindow::open(GetForegroundWindow());
            0
        }

        WM_BORNOMALA_TRIGGER_UPDATE_CHECK => {
            updater::trigger_manual_update_check(env!("CARGO_PKG_VERSION"));
            0
        }

        WM_BORNOMALA_CANCEL_COMPOSITION => {
            KeyboardHook::cancel_active_composition();
            0
        }

        WM_BORNOMALA_SYNC_PER_APP => {
            if KeyboardHook::on_per_app_sync_now() {
                sync_tray_tooltip();
            }
            0
        }

        WM_CLOSE => {
            DestroyWindow(hwnd);
            0
        }

        WM_DESTROY => {
            PostQuitMessage(0);
            0
        }

        _ => DefWindowProcW(hwnd, msg, wparam, lparam),
    }
}
