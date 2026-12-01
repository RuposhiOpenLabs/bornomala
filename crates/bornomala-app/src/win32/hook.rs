//! Global Keyboard Interception & Hotkeys for Bornomala.
//! Registers F12, Ctrl+Alt+V, Ctrl+Alt+B, Ctrl+Alt+E and installs a low-level
//! keyboard hook (WH_KEYBOARD_LL) to drive the Bornomala typing engine into any application.

use super::api::*;
use super::toolbar::FloatingToolbar;
use bornomala_engine::{BornomalaEngine, InputScheme, KeyEvent, TextEdit};
use std::sync::Mutex;

const ID_HOTKEY_F12: i32 = 1;
const ID_HOTKEY_UNICODE: i32 = 2;
const ID_HOTKEY_ANSI: i32 = 3;
const ID_HOTKEY_ENGLISH: i32 = 4;
const ID_HOTKEY_CTRL_SPACE: i32 = 5;
const ID_HOTKEY_CONVERTER: i32 = 6;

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
static mut MAIN_MSG_HWND: HWND = 0;
static mut LAST_TARGET_HWND: HWND = 0;
static mut GLOBAL_ENGINE: Option<Mutex<BornomalaEngine>> = None;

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
            GLOBAL_ENGINE = Some(Mutex::new(engine));

            Self::register_all_hotkeys(hwnd, &cfg);

            // Install low-level keyboard and mouse hooks
            HOOK_HANDLE = SetWindowsHookExW(WH_KEYBOARD_LL, low_level_keyboard_proc, hinstance, 0);
            MOUSE_HOOK_HANDLE = SetWindowsHookExW(WH_MOUSE_LL, low_level_mouse_proc, hinstance, 0);
        }
    }

    fn register_all_hotkeys(hwnd: HWND, cfg: &bornomala_engine::AppConfig) {
        unsafe {
            if let Some((mods, vk)) = parse_hotkey_str(&cfg.hotkey_phonetic) {
                RegisterHotKey(hwnd, ID_HOTKEY_F12, mods, vk);
            } else {
                RegisterHotKey(hwnd, ID_HOTKEY_F12, 0, VK_F12);
            }
            RegisterHotKey(hwnd, ID_HOTKEY_CTRL_SPACE, MOD_CONTROL, VK_SPACE);

            if let Some((mods, vk)) = parse_hotkey_str(&cfg.hotkey_unicode) {
                RegisterHotKey(hwnd, ID_HOTKEY_UNICODE, mods, vk);
            } else {
                RegisterHotKey(hwnd, ID_HOTKEY_UNICODE, MOD_CONTROL | MOD_ALT, 'V' as u32);
            }

            if let Some((mods, vk)) = parse_hotkey_str(&cfg.hotkey_ansi) {
                RegisterHotKey(hwnd, ID_HOTKEY_ANSI, mods, vk);
            } else {
                RegisterHotKey(hwnd, ID_HOTKEY_ANSI, MOD_CONTROL | MOD_ALT, 'B' as u32);
            }

            if let Some((mods, vk)) = parse_hotkey_str(&cfg.hotkey_english) {
                RegisterHotKey(hwnd, ID_HOTKEY_ENGLISH, mods, vk);
            } else {
                RegisterHotKey(hwnd, ID_HOTKEY_ENGLISH, MOD_CONTROL | MOD_ALT, 'E' as u32);
            }

            if let Some((mods, vk)) = parse_hotkey_str(&cfg.hotkey_converter) {
                RegisterHotKey(hwnd, ID_HOTKEY_CONVERTER, mods, vk);
            } else {
                RegisterHotKey(hwnd, ID_HOTKEY_CONVERTER, MOD_CONTROL | MOD_ALT, 'C' as u32);
            }
        }
    }

    pub fn reload_config(hwnd: HWND) {
        unsafe {
            UnregisterHotKey(hwnd, ID_HOTKEY_F12);
            UnregisterHotKey(hwnd, ID_HOTKEY_CTRL_SPACE);
            UnregisterHotKey(hwnd, ID_HOTKEY_UNICODE);
            UnregisterHotKey(hwnd, ID_HOTKEY_ANSI);
            UnregisterHotKey(hwnd, ID_HOTKEY_ENGLISH);
            UnregisterHotKey(hwnd, ID_HOTKEY_CONVERTER);

            let cfg = bornomala_engine::AppConfig::load();
            Self::register_all_hotkeys(hwnd, &cfg);

            if let Some(ref engine_mutex) = GLOBAL_ENGINE {
                if let Ok(mut engine) = engine_mutex.lock() {
                    engine.apply_config(&cfg);
                }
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
            _ => {}
        }
        Self::cancel_active_composition();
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

    pub fn cleanup(hwnd: HWND) {
        unsafe {
            if HOOK_HANDLE != 0 {
                UnhookWindowsHookEx(HOOK_HANDLE);
                HOOK_HANDLE = 0;
            }
            if MOUSE_HOOK_HANDLE != 0 {
                UnhookWindowsHookEx(MOUSE_HOOK_HANDLE);
                MOUSE_HOOK_HANDLE = 0;
            }
            UnregisterHotKey(hwnd, ID_HOTKEY_F12);
            UnregisterHotKey(hwnd, ID_HOTKEY_CTRL_SPACE);
            UnregisterHotKey(hwnd, ID_HOTKEY_UNICODE);
            UnregisterHotKey(hwnd, ID_HOTKEY_ANSI);
            UnregisterHotKey(hwnd, ID_HOTKEY_ENGLISH);
            UnregisterHotKey(hwnd, ID_HOTKEY_CONVERTER);
        }
    }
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
    if scheme == InputScheme::PassThrough {
        if super::candidate_window::CandidateWindow::is_visible() {
            KeyboardHook::cancel_active_composition();
        }
        return CallNextHookEx(HOOK_HANDLE, code, wparam, lparam);
    }

    let kbd = &*(lparam as *const KBDLLHOOKSTRUCT);
    let msg = wparam as u32;

    // Check if injected by ourselves (LLKHF_INJECTED = 0x00000010)
    if (kbd.flags & LLKHF_INJECTED) != 0 {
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
            KeyboardHook::cancel_active_composition();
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

                let event = KeyEvent::new_down(vk, ch, shift_down, ctrl_down, alt_down);
                let action = engine.process_key(&event);

                let handled_edits = apply_text_edits(&action.edits);

                if handled_edits || action.consumed {
                    // Update live candidate preview window for Phonetic mode
                    if engine.active_scheme() == InputScheme::Phonetic
                        && engine.phonetic_engine().suggestions_enabled()
                    {
                        let candidates = engine.phonetic_engine().current_candidates();
                        if !candidates.is_empty() {
                            let roman = engine.phonetic_engine().roman_buffer();
                            let sel_idx = engine.phonetic_engine().selected_candidate_index();
                            super::candidate_window::CandidateWindow::update_and_show(
                                roman, candidates, sel_idx,
                            );
                        } else {
                            super::candidate_window::CandidateWindow::hide();
                        }
                    } else {
                        super::candidate_window::CandidateWindow::hide();
                    }

                    return 1; // Intercept and block original ASCII key
                } else if engine.active_scheme() == InputScheme::Phonetic
                    && engine.phonetic_engine().roman_buffer().is_empty()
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
