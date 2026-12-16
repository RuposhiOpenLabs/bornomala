//! Global Keyboard Interception & Hotkeys for Bornomala.
//! Registers F12, Ctrl+Alt+V/B/E/C/R/W, Ctrl+; and installs WH_KEYBOARD_LL / WH_MOUSE_LL hooks
//! to drive the Bornomala typing engine, inline selection conversion, Kothay macros, and
//! opt-in Per-App automatic mode switching.

use super::api::*;
use super::toolbar::FloatingToolbar;
use bornomala_engine::{
    convert_digits_smart, number_to_words_auto, AppConfig, BanglaConverter, BanglaSpellchecker,
    BornomalaEngine, InputScheme, KeyEvent, TextEdit,
};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;

const ID_HOTKEY_F12: i32 = 1;
const ID_HOTKEY_UNICODE: i32 = 2;
const ID_HOTKEY_ANSI: i32 = 3;
const ID_HOTKEY_ENGLISH: i32 = 4;
const ID_HOTKEY_CTRL_SPACE: i32 = 5;
const ID_HOTKEY_CONVERTER: i32 = 6;
const ID_HOTKEY_INLINE_CONVERT: i32 = 7;
const ID_HOTKEY_KOTHAY_INLINE: i32 = 8;
const ID_HOTKEY_SNIPPET_PICKER: i32 = 9;
const ID_HOTKEY_BANGLISH_CONVERT: i32 = 10;
const ID_HOTKEY_DIGIT_CONVERT: i32 = 11;
const ID_HOTKEY_SPELLCHECK: i32 = 12;
pub const TIMER_ID_PER_APP_WATCH: usize = 9001;

fn parse_hotkey_str(s: &str) -> Option<(u32, u32)> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    let parts: Vec<&str> = s.split('+').map(|p| p.trim()).collect();
    let mut mods = 0u32;
    let mut key_part = "";

    for part in parts {
        let lower = part.to_lowercase();
        match lower.as_str() {
            "ctrl" | "control" => mods |= MOD_CONTROL,
            "alt" => mods |= MOD_ALT,
            "shift" => mods |= MOD_SHIFT,
            "win" | "windows" => mods |= MOD_WIN,
            _ => key_part = part,
        }
    }

    let vk = match key_part.to_uppercase().as_str() {
        "F1" => 0x70,
        "F2" => 0x71,
        "F3" => 0x72,
        "F4" => 0x73,
        "F5" => 0x74,
        "F6" => 0x75,
        "F7" => 0x76,
        "F8" => 0x77,
        "F9" => 0x78,
        "F10" => 0x79,
        "F11" => 0x7A,
        "F12" => 0x7B,
        "SPACE" => VK_SPACE,
        "RETURN" | "ENTER" => VK_RETURN,
        ";" | ":" => 0xBA,
        "=" | "+" => 0xBB,
        "," | "<" => 0xBC,
        "-" | "_" => 0xBD,
        "." | ">" => 0xBE,
        "/" | "?" => 0xBF,
        "`" | "~" => 0xC0,
        "[" | "{" => 0xDB,
        "\\" | "|" => 0xDC,
        "]" | "}" => 0xDD,
        "'" | "\"" => 0xDE,
        s if s.len() == 1 => {
            let c = s.chars().next().unwrap();
            if c.is_ascii_alphanumeric() {
                c.to_ascii_uppercase() as u32
            } else {
                return None;
            }
        }
        _ => return None,
    };

    Some((mods, vk))
}

static mut HOOK_HANDLE: HHOOK = 0;
static mut MOUSE_HOOK_HANDLE: HHOOK = 0;
static mut PER_APP_EVENT_HOOK: HWINEVENTHOOK = 0;
static mut MAIN_MSG_HWND: HWND = 0;
static mut LAST_TARGET_HWND: HWND = 0;
static mut GLOBAL_ENGINE: Option<Mutex<BornomalaEngine>> = None;
static LAST_FG_HWND: AtomicUsize = AtomicUsize::new(0);
static LAST_FG_EXE: Mutex<Option<String>> = Mutex::new(None);
static PER_APP_SWITCHING_ENABLED: AtomicBool = AtomicBool::new(false);
static PER_APP_SYNC_BUSY: AtomicBool = AtomicBool::new(false);
static TRANSFORM_BUSY: AtomicBool = AtomicBool::new(false);

fn tsf_composition_active() -> bool {
    unsafe {
        let name = to_wide("Local\\Bornomala_TSF_ActiveComposition");
        let h = OpenMutexW(0x0010_0000, FALSE, name.as_ptr());
        if h != 0 {
            CloseHandle(h);
            return true;
        }
    }
    false
}

fn is_vk_down_async(vk: u32) -> bool {
    unsafe { (GetAsyncKeyState(vk as i32) as u16 & 0x8000) != 0 }
}

fn is_modifier_or_lock_vk(vk: u32) -> bool {
    matches!(
        vk,
        VK_SHIFT
            | VK_LSHIFT
            | VK_RSHIFT
            | VK_CONTROL
            | VK_LCONTROL
            | VK_RCONTROL
            | VK_MENU
            | VK_LMENU
            | VK_RMENU
            | VK_LWIN
            | VK_RWIN
            | VK_APPS
            | VK_CAPITAL
            | VK_NUMLOCK
            | VK_SCROLL
    )
}

unsafe fn get_active_focus_hwnd() -> HWND {
    let hwnd_fg = GetForegroundWindow();
    if hwnd_fg == 0 {
        return 0;
    }
    let tid = GetWindowThreadProcessId(hwnd_fg, std::ptr::null_mut());
    let mut gui: GUITHREADINFO = std::mem::zeroed();
    gui.cbSize = std::mem::size_of::<GUITHREADINFO>() as u32;
    if GetGUIThreadInfo(tid, &mut gui) != 0 && gui.hwndFocus != 0 {
        gui.hwndFocus
    } else {
        hwnd_fg
    }
}

pub struct KeyboardHook;

impl KeyboardHook {
    pub fn init(hwnd: HWND, hinstance: HINSTANCE) {
        unsafe {
            MAIN_MSG_HWND = hwnd;
            let cfg = bornomala_engine::AppConfig::load();
            let initial_scheme = match cfg.default_mode.as_str() {
                "unicode" => InputScheme::ClassicUnicode,
                "ansi" => InputScheme::ClassicAnsi,
                "phonetic" => InputScheme::Phonetic,
                _ => InputScheme::PassThrough,
            };

            let mut engine = BornomalaEngine::new(initial_scheme);
            engine.apply_config(&cfg);
            PER_APP_SWITCHING_ENABLED.store(cfg.per_app_mode_switching, Ordering::SeqCst);
            super::osd::set_enabled(cfg.show_mode_switch_osd);
            GLOBAL_ENGINE = Some(Mutex::new(engine));

            Self::register_all_hotkeys(hwnd, &cfg);

            // Install low-level keyboard and mouse hooks
            HOOK_HANDLE = SetWindowsHookExW(WH_KEYBOARD_LL, low_level_keyboard_proc, hinstance, 0);
            MOUSE_HOOK_HANDLE = SetWindowsHookExW(WH_MOUSE_LL, low_level_mouse_proc, hinstance, 0);
            Self::sync_per_app_watchers(hwnd, cfg.per_app_mode_switching);
            super::osd::arm();
        }
    }

    fn register_all_hotkeys(hwnd: HWND, cfg: &bornomala_engine::AppConfig) {
        unsafe {
            let reg = |id: i32, raw: &str, def_mods: u32, def_vk: u32| {
                if let Some((mods, vk)) = parse_hotkey_str(raw) {
                    RegisterHotKey(hwnd, id, mods, vk);
                } else {
                    RegisterHotKey(hwnd, id, def_mods, def_vk);
                }
            };
            reg(ID_HOTKEY_F12, &cfg.hotkey_phonetic, 0, VK_F12);
            RegisterHotKey(hwnd, ID_HOTKEY_CTRL_SPACE, MOD_CONTROL, VK_SPACE);
            reg(
                ID_HOTKEY_UNICODE,
                &cfg.hotkey_unicode,
                MOD_CONTROL | MOD_ALT,
                'V' as u32,
            );
            reg(
                ID_HOTKEY_ANSI,
                &cfg.hotkey_ansi,
                MOD_CONTROL | MOD_ALT,
                'B' as u32,
            );
            reg(
                ID_HOTKEY_ENGLISH,
                &cfg.hotkey_english,
                MOD_CONTROL | MOD_ALT,
                'E' as u32,
            );
            reg(
                ID_HOTKEY_CONVERTER,
                &cfg.hotkey_converter,
                MOD_CONTROL | MOD_ALT,
                'C' as u32,
            );
            reg(
                ID_HOTKEY_INLINE_CONVERT,
                &cfg.hotkey_inline_convert,
                MOD_CONTROL | MOD_ALT,
                'R' as u32,
            );
            reg(
                ID_HOTKEY_KOTHAY_INLINE,
                &cfg.hotkey_kothay_inline,
                MOD_CONTROL | MOD_ALT,
                'W' as u32,
            );
            reg(
                ID_HOTKEY_SNIPPET_PICKER,
                &cfg.hotkey_snippet_picker,
                MOD_CONTROL,
                0xBA,
            );
            reg(
                ID_HOTKEY_BANGLISH_CONVERT,
                &cfg.hotkey_banglish_convert,
                MOD_CONTROL | MOD_ALT,
                'P' as u32,
            );
            reg(
                ID_HOTKEY_DIGIT_CONVERT,
                &cfg.hotkey_digit_convert,
                MOD_CONTROL | MOD_ALT,
                'D' as u32,
            );
            reg(
                ID_HOTKEY_SPELLCHECK,
                &cfg.hotkey_spellcheck,
                MOD_CONTROL | MOD_ALT,
                'S' as u32,
            );
        }
    }

    pub fn reload_config(hwnd: HWND) {
        unsafe {
            for id in 1..=12 {
                UnregisterHotKey(hwnd, id);
            }

            let cfg = bornomala_engine::AppConfig::load();
            PER_APP_SWITCHING_ENABLED.store(cfg.per_app_mode_switching, Ordering::SeqCst);
            super::osd::set_enabled(cfg.show_mode_switch_osd);
            Self::register_all_hotkeys(hwnd, &cfg);

            if let Some(ref engine_mutex) = GLOBAL_ENGINE {
                if let Ok(mut engine) = engine_mutex.lock() {
                    engine.apply_config(&cfg);
                }
            }

            Self::sync_per_app_watchers(hwnd, cfg.per_app_mode_switching);
            if cfg.per_app_mode_switching {
                PostMessageW(hwnd, WM_BORNOMALA_SYNC_PER_APP, 0, 0);
            }
        }
    }

    /// Synchronizes a manual scheme selection (hotkey or menu click) into `GLOBAL_ENGINE`
    /// and remembers the choice for the currently active app when Per-App Switching is enabled.
    pub fn on_manual_scheme_change(scheme: InputScheme) {
        unsafe {
            let fg_exe = if PER_APP_SWITCHING_ENABLED.load(Ordering::Relaxed) {
                let cached = LAST_FG_EXE.lock().ok().and_then(|g| g.clone());
                if cached.is_some() {
                    cached
                } else {
                    resolve_external_app_exe(GetForegroundWindow()).0
                }
            } else {
                None
            };

            if let Some(ref engine_mutex) = GLOBAL_ENGINE {
                if let Ok(mut engine) = engine_mutex.lock() {
                    engine.interrupt_composition();
                    engine.set_scheme(scheme);
                    if let Some(ref exe) = fg_exe {
                        engine.record_scheme_for_app_if_enabled(exe, scheme);
                    }
                }
            }
        }
    }

    unsafe fn sync_per_app_watchers(hwnd: HWND, enabled: bool) {
        LAST_FG_HWND.store(0, Ordering::SeqCst);
        if let Ok(mut guard) = LAST_FG_EXE.lock() {
            *guard = None;
        }
        if enabled {
            if PER_APP_EVENT_HOOK == 0 {
                PER_APP_EVENT_HOOK = SetWinEventHook(
                    EVENT_SYSTEM_FOREGROUND,
                    EVENT_SYSTEM_FOREGROUND,
                    0,
                    per_app_win_event_proc,
                    0,
                    0,
                    WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS,
                );
            }
            if hwnd != 0 {
                SetTimer(hwnd, TIMER_ID_PER_APP_WATCH, 750, None);
            }
        } else {
            if hwnd != 0 {
                KillTimer(hwnd, TIMER_ID_PER_APP_WATCH);
            }
            if PER_APP_EVENT_HOOK != 0 {
                UnhookWinEvent(PER_APP_EVENT_HOOK);
                PER_APP_EVENT_HOOK = 0;
            }
        }
    }

    pub fn cancel_active_composition() {
        unsafe {
            if let Some(ref engine_mutex) = GLOBAL_ENGINE {
                if let Ok(mut engine) = engine_mutex.lock() {
                    engine.interrupt_composition();
                }
            }
            super::candidate_window::CandidateWindow::hide();
        }
    }

    pub fn handle_hotkey(id: i32) {
        match id {
            ID_HOTKEY_F12 | ID_HOTKEY_CTRL_SPACE => {
                let cur = FloatingToolbar::get_scheme();
                if cur == InputScheme::Phonetic {
                    FloatingToolbar::set_scheme(InputScheme::PassThrough);
                } else {
                    FloatingToolbar::set_scheme(InputScheme::Phonetic);
                }
            }
            ID_HOTKEY_UNICODE => {
                let cur = FloatingToolbar::get_scheme();
                if cur == InputScheme::ClassicUnicode {
                    FloatingToolbar::set_scheme(InputScheme::PassThrough);
                } else {
                    FloatingToolbar::set_scheme(InputScheme::ClassicUnicode);
                }
            }
            ID_HOTKEY_ANSI => {
                let cur = FloatingToolbar::get_scheme();
                if cur == InputScheme::ClassicAnsi {
                    FloatingToolbar::set_scheme(InputScheme::PassThrough);
                } else {
                    FloatingToolbar::set_scheme(InputScheme::ClassicAnsi);
                }
            }
            ID_HOTKEY_ENGLISH => {
                FloatingToolbar::set_scheme(InputScheme::PassThrough);
            }
            ID_HOTKEY_CONVERTER => {
                super::converter::ConverterWindow::open();
            }
            ID_HOTKEY_INLINE_CONVERT => {
                Self::cancel_active_composition();
                spawn_inline_selection_convert();
                return;
            }
            ID_HOTKEY_KOTHAY_INLINE => {
                Self::cancel_active_composition();
                spawn_inline_kothay_convert();
                return;
            }
            ID_HOTKEY_BANGLISH_CONVERT => {
                Self::cancel_active_composition();
                spawn_inline_banglish_convert();
                return;
            }
            ID_HOTKEY_DIGIT_CONVERT => {
                Self::cancel_active_composition();
                spawn_inline_digit_convert();
                return;
            }
            ID_HOTKEY_SPELLCHECK => {
                Self::cancel_active_composition();
                spawn_inline_spellcheck();
                return;
            }
            ID_HOTKEY_SNIPPET_PICKER => {
                Self::cancel_active_composition();
                let fg = unsafe { GetForegroundWindow() };
                super::snippet_picker::SnippetPickerWindow::open(fg);
                return;
            }
            _ => {}
        }
        Self::cancel_active_composition();
    }

    /// Periodic fallback check for Per-App Automatic Mode Switching.
    /// Exits in one atomic load when foreground `HWND` has not changed (zero kernel queries).
    pub fn on_timer_per_app_watch() -> bool {
        if !PER_APP_SWITCHING_ENABLED.load(Ordering::Relaxed) {
            return false;
        }
        let fg = unsafe { GetForegroundWindow() };
        Self::on_per_app_focus_event(fg, false)
    }

    /// Forces an immediate Per-App focus evaluation (used right after enabling Per-App or saving Settings).
    pub fn on_per_app_sync_now() -> bool {
        if !PER_APP_SWITCHING_ENABLED.load(Ordering::Relaxed) {
            return false;
        }
        let fg = unsafe { GetForegroundWindow() };
        Self::on_per_app_focus_event(fg, true)
    }

    /// Handles foreground window focus changes (via `SetWinEventHook` or safety timer).
    /// Releases `GLOBAL_ENGINE` lock BEFORE updating UI/toolbar/OSD so it can never deadlock.
    pub fn on_per_app_focus_event(hwnd: HWND, force: bool) -> bool {
        if !PER_APP_SWITCHING_ENABLED.load(Ordering::Relaxed) || hwnd == 0 {
            return false;
        }
        if PER_APP_SYNC_BUSY
            .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .is_err()
        {
            return false;
        }
        struct SyncGuard;
        impl Drop for SyncGuard {
            fn drop(&mut self) {
                PER_APP_SYNC_BUSY.store(false, Ordering::SeqCst);
            }
        }
        let _guard = SyncGuard;

        unsafe {
            if !force && hwnd == LAST_FG_HWND.load(Ordering::Relaxed) {
                return false;
            }

            let (exe_opt, should_cache_hwnd) = resolve_external_app_exe(hwnd);
            if should_cache_hwnd {
                LAST_FG_HWND.store(hwnd, Ordering::Relaxed);
            }
            let Some(exe) = exe_opt else {
                return false;
            };

            let changed_app = if let Ok(mut guard) = LAST_FG_EXE.lock() {
                if !force && guard.as_deref() == Some(exe.as_str()) {
                    false
                } else {
                    *guard = Some(exe.clone());
                    true
                }
            } else {
                false
            };
            if !changed_app {
                return false;
            }

            // Lock engine briefly, evaluate per-app profile, and DROP guard before updating UI
            let switched_scheme: Option<InputScheme> = if let Some(ref engine_mutex) = GLOBAL_ENGINE {
                if let Ok(mut engine) = engine_mutex.lock() {
                    let toolbar_scheme = FloatingToolbar::get_scheme();
                    if engine.active_scheme() != toolbar_scheme {
                        engine.set_scheme(toolbar_scheme);
                    }
                    if engine.on_application_focus(&exe) {
                        engine.interrupt_composition();
                        Some(engine.active_scheme())
                    } else {
                        None
                    }
                } else {
                    None
                }
            } else {
                None
            };

            if let Some(new_scheme) = switched_scheme {
                super::candidate_window::CandidateWindow::hide();
                FloatingToolbar::apply_scheme_visual(new_scheme);
                return true;
            }
        }
        false
    }

    pub fn toggle_bangla_digits() -> bool {
        let mut cfg = bornomala_engine::AppConfig::load();
        cfg.bangla_digits = !cfg.bangla_digits;
        let _ = cfg.save();
        if main_msg_hwnd_safe() != 0 {
            Self::reload_config(main_msg_hwnd_safe());
        } else {
            unsafe {
                if let Some(ref engine_mutex) = GLOBAL_ENGINE {
                    if let Ok(mut engine) = engine_mutex.lock() {
                        engine.apply_config(&cfg);
                    }
                }
            }
        }
        FloatingToolbar::refresh_display();
        cfg.bangla_digits
    }

    pub fn toggle_atomic_backspace() -> bool {
        let mut cfg = bornomala_engine::AppConfig::load();
        cfg.atomic_backspace = !cfg.atomic_backspace;
        let _ = cfg.save();
        if main_msg_hwnd_safe() != 0 {
            Self::reload_config(main_msg_hwnd_safe());
        }
        cfg.atomic_backspace
    }

    pub fn toggle_per_app_switching() -> bool {
        let mut cfg = bornomala_engine::AppConfig::load();
        cfg.per_app_mode_switching = !cfg.per_app_mode_switching;
        let _ = cfg.save();
        if main_msg_hwnd_safe() != 0 {
            Self::reload_config(main_msg_hwnd_safe());
        } else {
            PER_APP_SWITCHING_ENABLED.store(cfg.per_app_mode_switching, Ordering::SeqCst);
        }
        cfg.per_app_mode_switching
    }

    pub fn on_candidate_page_delta(delta: isize) {
        unsafe {
            if let Some(ref engine_mutex) = GLOBAL_ENGINE {
                if let Ok(mut engine) = engine_mutex.lock() {
                    let action = engine.phonetic_engine_mut().switch_candidate_page(delta);
                    if !action.edits.is_empty() {
                        apply_text_edits(&action.edits);
                        sync_candidate_popup(&engine);
                    }
                }
            }
        }
    }

    pub fn on_candidate_clicked(idx: usize) {
        unsafe {
            if let Some(ref engine_mutex) = GLOBAL_ENGINE {
                if let Ok(mut engine) = engine_mutex.lock() {
                    if let Some(action) = engine
                        .phonetic_engine_mut()
                        .select_candidate_and_commit(idx)
                    {
                        apply_text_edits(&action.edits);
                    }
                    super::candidate_window::CandidateWindow::hide();
                }
            }
        }
    }

    /// Inserts Unicode text into a target window (used by Layout Viewer OSK & Snippet Picker).
    pub fn insert_into_window(target_hwnd: HWND, text: &str) {
        if text.is_empty() {
            return;
        }
        unsafe {
            if target_hwnd != 0 && IsWindow(target_hwnd) != 0 {
                SetForegroundWindow(target_hwnd);
            }
            send_replacement(0, text);
        }
    }

    pub fn clear_learned_memory() {
        unsafe {
            if let Some(ref engine_mutex) = GLOBAL_ENGINE {
                if let Ok(mut engine) = engine_mutex.lock() {
                    engine.phonetic_engine_mut().clear_learned_memory();
                }
            }
        }
    }

    pub fn learned_memory_stats() -> (usize, usize) {
        unsafe {
            if let Some(ref engine_mutex) = GLOBAL_ENGINE {
                if let Ok(engine) = engine_mutex.lock() {
                    return engine.phonetic_engine().core().learned_memory_stats();
                }
            }
        }
        (0, 0)
    }

    pub fn cleanup(hwnd: HWND) {
        unsafe {
            Self::sync_per_app_watchers(hwnd, false);
            if HOOK_HANDLE != 0 {
                UnhookWindowsHookEx(HOOK_HANDLE);
                HOOK_HANDLE = 0;
            }
            if MOUSE_HOOK_HANDLE != 0 {
                UnhookWindowsHookEx(MOUSE_HOOK_HANDLE);
                MOUSE_HOOK_HANDLE = 0;
            }
            for id in 1..=11 {
                UnregisterHotKey(hwnd, id);
            }
        }
    }
}

unsafe fn resolve_external_app_exe(hwnd: HWND) -> (Option<String>, bool) {
    if hwnd == 0 {
        return (None, false);
    }
    let mut pid: u32 = 0;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if pid == 0 || pid == GetCurrentProcessId() {
        return (None, false);
    }
    let cls = get_window_class_name(hwnd);
    if matches!(
        cls.as_str(),
        "#32768"
            | "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "NotifyIconOverflowWindow"
            | "TopLevelWindowForOverflowXamlIsland"
            | "MultitaskingViewFrame"
            | "TaskSwitchingWnd"
            | "TaskListThumbnailWnd"
    ) {
        return (None, true);
    }
    let Some(exe) = get_hwnd_process_basename(hwnd) else {
        // Cache HWND even on elevated/protected OpenProcess failure so we don't spin every timer tick
        return (None, true);
    };
    if exe == "applicationframehost.exe" {
        // UWP child CoreWindow may finish attaching slightly after frame creation; re-check cleanly
        return (Some(exe), false);
    }
    if matches!(
        exe.as_str(),
        "bornomala.exe"
            | "searchhost.exe"
            | "startmenuexperiencehost.exe"
            | "shellexperiencehost.exe"
            | "lockapp.exe"
    ) {
        return (None, true);
    }
    (Some(exe), true)
}

unsafe extern "system" fn per_app_win_event_proc(
    _hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    _id_object: i32,
    _id_child: i32,
    _id_thread: u32,
    _time: u32,
) {
    if event != EVENT_SYSTEM_FOREGROUND {
        return;
    }
    let fg = GetForegroundWindow();
    let target = if fg != 0 { fg } else { hwnd };
    if KeyboardHook::on_per_app_focus_event(target, false) {
        super::sync_tray_tooltip();
    }
}

fn main_msg_hwnd_safe() -> HWND {
    unsafe { MAIN_MSG_HWND }
}

unsafe fn sync_candidate_popup(engine: &BornomalaEngine) {
    if engine.active_scheme() == InputScheme::Phonetic
        && engine.phonetic_engine().suggestions_enabled()
    {
        let candidates = engine.phonetic_engine().current_candidates();
        if !candidates.is_empty() {
            let roman = engine.phonetic_engine().roman_buffer();
            let sel_idx = engine.phonetic_engine().selected_candidate_index();
            let src_labels: Vec<String> = engine
                .phonetic_engine()
                .current_sources()
                .iter()
                .map(|s| s.label_bn().to_string())
                .collect();
            super::candidate_window::CandidateWindow::update_and_show_with_sources(
                roman,
                candidates,
                &src_labels,
                sel_idx,
            );
            return;
        }
    }
    super::candidate_window::CandidateWindow::hide();
}

unsafe extern "system" fn low_level_mouse_proc(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if code >= 0 {
        let msg = wparam as u32;
        if (msg == WM_LBUTTONDOWN || msg == WM_RBUTTONDOWN)
            && super::candidate_window::CandidateWindow::is_visible()
        {
            let mhs = &*(lparam as *const MSLLHOOKSTRUCT);
            if !super::candidate_window::CandidateWindow::contains_screen_point(mhs.pt)
                && MAIN_MSG_HWND != 0
            {
                PostMessageW(MAIN_MSG_HWND, WM_BORNOMALA_CANCEL_COMPOSITION, 0, 0);
            }
        }
    }
    CallNextHookEx(MOUSE_HOOK_HANDLE, code, wparam, lparam)
}

unsafe extern "system" fn low_level_keyboard_proc(
    code: i32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if code < 0 {
        return CallNextHookEx(HOOK_HANDLE, code, wparam, lparam);
    }

    let scheme = FloatingToolbar::get_scheme();
    let kbd = &*(lparam as *const KBDLLHOOKSTRUCT);
    let msg = wparam as u32;

    // Check if injected by ourselves (LLKHF_INJECTED = 0x00000010)
    if (kbd.flags & LLKHF_INJECTED) != 0 {
        return CallNextHookEx(HOOK_HANDLE, code, wparam, lparam);
    }

    // If native TSF COM text service owns an active foreground composition, yield hook typing
    if scheme != InputScheme::PassThrough && tsf_composition_active() {
        return CallNextHookEx(HOOK_HANDLE, code, wparam, lparam);
    }

    if msg == WM_KEYDOWN || msg == WM_SYSKEYDOWN {
        let vk = kbd.vkCode;

        // Always pass through pure modifier & lock keys without resetting composition
        if is_modifier_or_lock_vk(vk) {
            return CallNextHookEx(HOOK_HANDLE, code, wparam, lparam);
        }

        let ctrl_down = is_vk_down_async(VK_CONTROL)
            || is_vk_down_async(VK_LCONTROL)
            || is_vk_down_async(VK_RCONTROL);
        let alt_down = is_vk_down_async(VK_MENU)
            || is_vk_down_async(VK_LMENU)
            || is_vk_down_async(VK_RMENU);
        let win_down = is_vk_down_async(VK_LWIN) || is_vk_down_async(VK_RWIN);

        // Pass through shortcut chords like Ctrl+A/C/X/V/Z, Alt+Tab, Win+V
        // while silently finalizing any active composition and closing the popup.
        if ctrl_down || alt_down || win_down {
            if scheme != InputScheme::PassThrough || super::candidate_window::CandidateWindow::is_visible() {
                KeyboardHook::cancel_active_composition();
            }
            return CallNextHookEx(HOOK_HANDLE, code, wparam, lparam);
        }

        let shift_down = is_vk_down_async(VK_SHIFT)
            || is_vk_down_async(VK_LSHIFT)
            || is_vk_down_async(VK_RSHIFT);

        // Map VK to char
        let ch = match vk {
            0x41..=0x5A => {
                // A-Z (respect CapsLock for Phonetic case sensitivity if not Shift-modified)
                let caps_on = scheme == InputScheme::Phonetic
                    && (GetKeyState(VK_CAPITAL as i32) & 1) != 0;
                let upper = shift_down ^ caps_on;
                let base = if upper { b'A' } else { b'a' };
                let offset = (vk - 0x41) as u8;
                Some((base + offset) as char)
            }
            0x30..=0x39 => {
                // 0-9
                let c = if shift_down {
                    match vk {
                        0x31 => '!',
                        0x32 => '@',
                        0x33 => '#',
                        0x34 => '$',
                        0x35 => '%',
                        0x36 => '^',
                        0x37 => '&',
                        0x38 => '*',
                        0x39 => '(',
                        0x30 => ')',
                        _ => '0',
                    }
                } else {
                    let offset = (vk - 0x30) as u8;
                    (b'0' + offset) as char
                };
                Some(c)
            }
            // Numeric keypad digits & arithmetic operators (supports NumPad calculator input)
            0x60..=0x69 if !shift_down && (GetKeyState(VK_NUMLOCK as i32) & 1) != 0 => {
                Some((b'0' + (vk - 0x60) as u8) as char)
            }
            0x6A => Some('*'),
            0x6B => Some('+'),
            0x6D => Some('-'),
            0x6E => Some('.'),
            0x6F => Some('/'),
            VK_SPACE => Some(' '),
            VK_BACK => Some('\x08'),
            VK_RETURN => Some('\n'),
            0xBA => Some(if shift_down { ':' } else { ';' }),
            0xBB => Some(if shift_down { '+' } else { '=' }),
            0xBC => Some(if shift_down { '<' } else { ',' }),
            0xBD => Some(if shift_down { '_' } else { '-' }),
            0xBE => Some(if shift_down { '>' } else { '.' }),
            0xBF => Some(if shift_down { '?' } else { '/' }),
            0xC0 => Some(if shift_down { '~' } else { '`' }),
            0xDB => Some(if shift_down { '{' } else { '[' }),
            0xDC => Some(if shift_down { '|' } else { '\\' }),
            0xDD => Some(if shift_down { '}' } else { ']' }),
            0xDE => Some(if shift_down { '"' } else { '\'' }),
            _ => None,
        };

        if let Some(ref engine_mutex) = GLOBAL_ENGINE {
            if let Ok(mut engine) = engine_mutex.lock() {
                if engine.active_scheme() != scheme {
                    engine.set_scheme(scheme);
                }

                // Reset stale composition if user switched focus/control since last key
                let cur_focus = get_active_focus_hwnd();
                if LAST_TARGET_HWND != 0 && cur_focus != 0 && cur_focus != LAST_TARGET_HWND {
                    engine.interrupt_composition();
                    super::candidate_window::CandidateWindow::hide();
                }
                if cur_focus != 0 {
                    LAST_TARGET_HWND = cur_focus;
                }

                let maybe_pending_kothay_fallback =
                    vk == VK_RETURN && !ctrl_down && !alt_down && engine.host_tail_ends_with_inline_trigger();

                let event = KeyEvent::new_down(vk, ch, shift_down, ctrl_down, alt_down);
                let action = engine.process_key(&event);

                let handled_edits = apply_text_edits(&action.edits);

                if handled_edits || action.consumed {
                    sync_candidate_popup(&engine);
                    return 1; // Intercept and block original ASCII key
                } else if maybe_pending_kothay_fallback {
                    // Fallback when user typed `<expr>=` after pre-existing operands (e.g. cursor clicked after `125`)
                    spawn_inline_macro_line_fallback();
                    return 1;
                } else if engine.active_scheme() != InputScheme::Phonetic
                    || engine.phonetic_engine().roman_buffer().is_empty()
                {
                    super::candidate_window::CandidateWindow::hide();
                }
            }
        }
    }

    CallNextHookEx(HOOK_HANDLE, code, wparam, lparam)
}

unsafe fn apply_text_edits(edits: &[TextEdit]) -> bool {
    let mut handled = false;
    for edit in edits {
        match edit {
            TextEdit::Insert(text) => {
                send_replacement(0, text);
                handled = true;
            }
            TextEdit::ReplaceLast { count, text } => {
                send_replacement(*count, text);
                handled = true;
            }
            TextEdit::DeleteBack(count) => {
                send_replacement(*count, "");
                handled = true;
            }
            TextEdit::PassThrough => {}
        }
    }
    handled
}

unsafe fn send_replacement(backspace_count: usize, text: &str) {
    let wide: Vec<u16> = text.encode_utf16().collect();
    if backspace_count == 0 && wide.is_empty() {
        return;
    }

    let mut inputs: Vec<INPUT> = Vec::with_capacity((backspace_count + wide.len()) * 2);

    for _ in 0..backspace_count {
        let mut in_down: INPUT = std::mem::zeroed();
        in_down.input_type = INPUT_KEYBOARD;
        in_down.ki.wVk = VK_BACK as u16;
        inputs.push(in_down);

        let mut in_up: INPUT = std::mem::zeroed();
        in_up.input_type = INPUT_KEYBOARD;
        in_up.ki.wVk = VK_BACK as u16;
        in_up.ki.dwFlags = KEYEVENTF_KEYUP;
        inputs.push(in_up);
    }

    for &code_unit in &wide {
        if code_unit == b'\n' as u16 {
            let mut in_down: INPUT = std::mem::zeroed();
            in_down.input_type = INPUT_KEYBOARD;
            in_down.ki.wVk = VK_RETURN as u16;
            inputs.push(in_down);

            let mut in_up: INPUT = std::mem::zeroed();
            in_up.input_type = INPUT_KEYBOARD;
            in_up.ki.wVk = VK_RETURN as u16;
            in_up.ki.dwFlags = KEYEVENTF_KEYUP;
            inputs.push(in_up);
        } else {
            let mut in_down: INPUT = std::mem::zeroed();
            in_down.input_type = INPUT_KEYBOARD;
            in_down.ki.wScan = code_unit;
            in_down.ki.dwFlags = KEYEVENTF_UNICODE;
            inputs.push(in_down);

            let mut in_up: INPUT = std::mem::zeroed();
            in_up.input_type = INPUT_KEYBOARD;
            in_up.ki.wScan = code_unit;
            in_up.ki.dwFlags = KEYEVENTF_UNICODE | KEYEVENTF_KEYUP;
            inputs.push(in_up);
        }
    }

    if !inputs.is_empty() {
        SendInput(
            inputs.len() as u32,
            inputs.as_ptr(),
            std::mem::size_of::<INPUT>() as i32,
        );
    }
}

unsafe fn send_vk_chord(mods: &[u32], vk: u32) {
    let mut inputs: Vec<INPUT> = Vec::with_capacity((mods.len() + 1) * 2);
    for &m in mods {
        let mut down: INPUT = std::mem::zeroed();
        down.input_type = INPUT_KEYBOARD;
        down.ki.wVk = m as u16;
        inputs.push(down);
    }
    let mut k_down: INPUT = std::mem::zeroed();
    k_down.input_type = INPUT_KEYBOARD;
    k_down.ki.wVk = vk as u16;
    inputs.push(k_down);

    let mut k_up: INPUT = std::mem::zeroed();
    k_up.input_type = INPUT_KEYBOARD;
    k_up.ki.wVk = vk as u16;
    k_up.ki.dwFlags = KEYEVENTF_KEYUP;
    inputs.push(k_up);

    for &m in mods.iter().rev() {
        let mut up: INPUT = std::mem::zeroed();
        up.input_type = INPUT_KEYBOARD;
        up.ki.wVk = m as u16;
        up.ki.dwFlags = KEYEVENTF_KEYUP;
        inputs.push(up);
    }

    SendInput(
        inputs.len() as u32,
        inputs.as_ptr(),
        std::mem::size_of::<INPUT>() as i32,
    );
}

unsafe fn release_held_hotkey_modifiers() {
    let mod_vks = [
        VK_LMENU, VK_RMENU, VK_MENU, VK_LCONTROL, VK_RCONTROL, VK_CONTROL, VK_LSHIFT, VK_RSHIFT,
        VK_SHIFT,
    ];
    let mut inputs: Vec<INPUT> = Vec::new();
    for vk in mod_vks {
        if is_vk_down_async(vk) {
            let mut up: INPUT = std::mem::zeroed();
            up.input_type = INPUT_KEYBOARD;
            up.ki.wVk = vk as u16;
            up.ki.dwFlags = KEYEVENTF_KEYUP;
            inputs.push(up);
        }
    }
    if !inputs.is_empty() {
        SendInput(
            inputs.len() as u32,
            inputs.as_ptr(),
            std::mem::size_of::<INPUT>() as i32,
        );
    }
}

fn spawn_clipboard_transform_hotkey(
    fallback_select_left_word: bool,
    transform: fn(&str) -> Option<(String, &'static str)>,
) {
    if TRANSFORM_BUSY
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return;
    }
    std::thread::spawn(move || {
        struct BusyGuard;
        impl Drop for BusyGuard {
            fn drop(&mut self) {
                TRANSFORM_BUSY.store(false, Ordering::SeqCst);
            }
        }
        let _guard = BusyGuard;

        unsafe {
            std::thread::sleep(std::time::Duration::from_millis(45));
            release_held_hotkey_modifiers();
            let prev_clip = read_clipboard_text(0);

            if OpenClipboard(0) != 0 {
                EmptyClipboard();
                CloseClipboard();
            }

            send_vk_chord(&[VK_CONTROL], 'C' as u32);
            std::thread::sleep(std::time::Duration::from_millis(90));
            let mut captured = read_clipboard_text(0).unwrap_or_default();

            if captured.trim().is_empty() && fallback_select_left_word {
                send_vk_chord(&[VK_CONTROL, VK_SHIFT], VK_LEFT);
                std::thread::sleep(std::time::Duration::from_millis(35));
                send_vk_chord(&[VK_CONTROL], 'C' as u32);
                std::thread::sleep(std::time::Duration::from_millis(90));
                captured = read_clipboard_text(0).unwrap_or_default();
            }

            if !captured.is_empty() {
                if let Some((converted, _note)) = transform(&captured) {
                    if converted != captured && write_clipboard_text(0, &converted) {
                        std::thread::sleep(std::time::Duration::from_millis(25));
                        send_vk_chord(&[VK_CONTROL], 'V' as u32);
                        std::thread::sleep(std::time::Duration::from_millis(140));
                    }
                }
            }

            if let Some(old) = prev_clip {
                let _ = write_clipboard_text(0, &old);
            }
        }
    });
}

fn spawn_inline_selection_convert() {
    spawn_clipboard_transform_hotkey(false, |selected| {
        let conv = BanglaConverter::new();
        let trimmed = selected.trim();
        if trimmed.is_empty() {
            return None;
        }
        if BanglaConverter::is_ansi_bijoy_text(selected) {
            Some((conv.ansi_to_unicode(selected), "ANSI -> Unicode"))
        } else {
            let (ansi, _) = conv.unicode_to_ansi(selected);
            Some((ansi, "Unicode -> ANSI"))
        }
    });
}

fn spawn_inline_kothay_convert() {
    spawn_clipboard_transform_hotkey(true, |selected| {
        let (words, _) = number_to_words_auto(selected)?;
        Some((words, "Number -> Kothay"))
    });
}

fn spawn_inline_banglish_convert() {
    spawn_clipboard_transform_hotkey(true, |selected| {
        let trimmed = selected.trim();
        if trimmed.is_empty() {
            return None;
        }
        let cfg = AppConfig::load();
        let mut eng = BornomalaEngine::new(InputScheme::Phonetic);
        eng.apply_config(&cfg);
        let converted = eng.convert_banglish_to_bangla(selected);
        if converted == selected {
            None
        } else {
            Some((converted, "Banglish -> Bangla"))
        }
    });
}

fn spawn_inline_digit_convert() {
    spawn_clipboard_transform_hotkey(true, |selected| {
        let converted = convert_digits_smart(selected);
        if converted == selected {
            None
        } else {
            Some((converted, "Toggle Digits"))
        }
    });
}

fn spawn_inline_spellcheck() {
    spawn_clipboard_transform_hotkey(true, |selected| {
        let checker = BanglaSpellchecker::new();
        checker
            .fix_text_inline(selected)
            .filter(|(fixed, _)| fixed != selected)
            .map(|(fixed, _)| (fixed, "Spellcheck Fixed"))
    });
}

/// Handles `<expr>= + Enter` inline calculator macro when leading operands existed before focus/click
/// by grabbing the current line prefix via `Shift+Home` -> `Ctrl+C`, evaluating the expression,
/// replacing only the macro suffix cleanly, and falling back to a plain Enter if none matched.
fn spawn_inline_macro_line_fallback() {
    if TRANSFORM_BUSY
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return;
    }
    std::thread::spawn(|| {
        struct BusyGuard;
        impl Drop for BusyGuard {
            fn drop(&mut self) {
                TRANSFORM_BUSY.store(false, Ordering::SeqCst);
            }
        }
        let _guard = BusyGuard;

        unsafe {
            std::thread::sleep(std::time::Duration::from_millis(35));
            release_held_hotkey_modifiers();
            let prev_clip = read_clipboard_text(0);

            if OpenClipboard(0) != 0 {
                EmptyClipboard();
                CloseClipboard();
            }

            send_vk_chord(&[VK_SHIFT], VK_HOME);
            std::thread::sleep(std::time::Duration::from_millis(30));
            send_vk_chord(&[VK_CONTROL], 'C' as u32);
            std::thread::sleep(std::time::Duration::from_millis(80));
            let line_prefix = read_clipboard_text(0).unwrap_or_default();

            // Collapse non-empty selection right back to original caret position
            if !line_prefix.is_empty() {
                send_vk_chord(&[], VK_RIGHT);
                std::thread::sleep(std::time::Duration::from_millis(20));
            }

            let cfg = AppConfig::load();
            let mut eng = BornomalaEngine::new(InputScheme::PassThrough);
            eng.apply_config(&cfg);

            if let Some((replace_count, replacement, _)) =
                eng.resolve_inline_macro_in_text(&line_prefix)
            {
                send_replacement(replace_count, &replacement);
                std::thread::sleep(std::time::Duration::from_millis(60));
            } else {
                // Not a valid number/math macro: pass normal Enter key through
                send_vk_chord(&[], VK_RETURN);
            }

            if let Some(old) = prev_clip {
                let _ = write_clipboard_text(0, &old);
            }
        }
    });
}
