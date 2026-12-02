use crate::host_adapter::HostAdapter;
use bornomala_engine::{
    config::AppConfig, BornomalaEngine, EngineAction, InputScheme, KeyEvent, TextEdit,
};
use std::sync::atomic::{AtomicUsize, Ordering};

/// Watchdog threshold: after 5 consecutive unhandled engine errors in a host,
/// Bornomala automatically enters fail-safe pass-through to protect the host process.
const WATCHDOG_MAX_FAILURES: usize = 5;

pub struct BornomalaTextService {
    engine: BornomalaEngine,
    failure_counter: AtomicUsize,
    is_disabled_by_watchdog: bool,
}

impl Default for BornomalaTextService {
    fn default() -> Self {
        Self::new()
    }
}

impl BornomalaTextService {
    pub fn new() -> Self {
        Self {
            engine: BornomalaEngine::new(InputScheme::ClassicUnicode),
            failure_counter: AtomicUsize::new(0),
            is_disabled_by_watchdog: false,
        }
    }

    pub fn set_scheme(&mut self, scheme: InputScheme) {
        self.engine.set_scheme(scheme);
    }

    pub fn active_scheme(&self) -> InputScheme {
        self.engine.active_scheme()
    }

    pub fn is_watchdog_tripped(&self) -> bool {
        self.is_disabled_by_watchdog
    }

    /// Synchronize layout, digit mode, backspace mode, aliases, snippets, and active scheme
    /// from persisted `AppConfig`, applying any per-app rule for `host_process` if enabled.
    pub fn sync_from_config(&mut self, cfg: &AppConfig) {
        self.sync_from_config_for_process(cfg, None);
    }

    pub fn sync_from_config_for_process(&mut self, cfg: &AppConfig, host_process: Option<&str>) {
        if let Some(scheme) = bornomala_engine::conveniences::app_profile::AppProfileManager::parse_scheme(&cfg.default_mode) {
            self.engine.set_scheme(scheme);
        }
        self.engine.apply_config(cfg);
        if cfg.per_app_mode_switching {
            if let Some(exe) = host_process {
                self.engine.on_application_focus(exe);
            }
        }
    }

    /// Non-mutating check for `ITfKeyEventSink::OnTestKeyDown`.
    pub fn should_eat_key(&self, event: &KeyEvent) -> bool {
        if self.is_disabled_by_watchdog {
            return false;
        }
        self.engine.should_consume_key_preview(event)
    }

    /// Clear layout/chaining buffers when navigation/cursor-movement keys are passed through.
    pub fn notify_host_navigation(&mut self) {
        self.engine.notify_host_navigation();
    }

    /// Records a PassThrough character into `host_tail_buffer` so inline Kothay/Calculator
    /// triggers still detect sequences typed while TSF passes keys through directly.
    pub fn record_passthrough_char(&mut self, ch: char) {
        self.engine.record_host_tail_char(ch);
    }

    /// Clear any active phonetic or chaining composition (e.g. focus loss or TSF termination).
    pub fn interrupt_composition(&mut self) {
        self.engine.interrupt_composition();
    }

    /// Current phonetic roman buffer length check.
    pub fn has_phonetic_composition(&self) -> bool {
        !self.engine.phonetic_engine().roman_buffer().is_empty()
    }

    /// Process a key event and return the raw `EngineAction` for direct TSF composition/range edits.
    pub fn process_key_raw(&mut self, event: KeyEvent) -> Option<EngineAction> {
        if self.is_disabled_by_watchdog {
            return None;
        }
        let action = self.engine.process_key(&event);
        self.failure_counter.store(0, Ordering::Relaxed);
        Some(action)
    }

    /// Process a physical key event and apply edits to the provided host adapter.
    /// Returns true if the key event was consumed by the text service.
    pub fn handle_key<H: HostAdapter>(&mut self, event: KeyEvent, host: &mut H) -> bool {
        // If watchdog tripped, fail-safe to pass-through
        if self.is_disabled_by_watchdog {
            return false;
        }

        let action = self.engine.process_key(&event);
        self.apply_action(action, host)
    }

    fn apply_action<H: HostAdapter>(&mut self, action: EngineAction, host: &mut H) -> bool {
        let mut consumed = action.consumed;

        for edit in action.edits {
            match edit {
                TextEdit::Insert(text) => {
                    host.insert_text(&text);
                    consumed = true;
                }
                TextEdit::ReplaceLast { count, text } => {
                    host.replace_last(count, &text);
                    consumed = true;
                }
                TextEdit::DeleteBack(count) => {
                    host.delete_back(count);
                    consumed = true;
                }
                TextEdit::PassThrough => {
                    // Do nothing on host; pass key down to application
                }
            }
        }

        if let Some(comp) = action.composition {
            host.set_composition(&comp);
            consumed = true;
        } else {
            host.clear_composition();
        }

        // Reset failure counter on successful key handling
        self.failure_counter.store(0, Ordering::Relaxed);
        consumed
    }

    /// Record an error into the watchdog; automatically disables engine if threshold exceeded.
    pub fn record_failure(&mut self, error_code: u32) {
        let failures = self.failure_counter.fetch_add(1, Ordering::SeqCst) + 1;
        // Bounded, content-free diagnostic logging (only error code and timestamp)
        eprintln!(
            "[Bornomala Diagnostic] Host event failure count: {} (error code: 0x{:X})",
            failures, error_code
        );

        if failures >= WATCHDOG_MAX_FAILURES {
            self.is_disabled_by_watchdog = true;
            eprintln!("[Bornomala Watchdog] Repeated failure threshold reached. Engine disabled for this host process.");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tsf_sync_respects_per_app_switching_for_process() {
        let mut svc = BornomalaTextService::new();
        let mut cfg = AppConfig::default();

        // When OFF, winword.exe stays on default_mode (PassThrough)
        cfg.per_app_mode_switching = false;
        svc.sync_from_config_for_process(&cfg, Some("winword.exe"));
        assert_eq!(svc.active_scheme(), InputScheme::PassThrough);

        // When ON, host process profile takes effect immediately
        cfg.per_app_mode_switching = true;
        svc.sync_from_config_for_process(&cfg, Some("winword.exe"));
        assert_eq!(svc.active_scheme(), InputScheme::ClassicAnsi);

        svc.sync_from_config_for_process(&cfg, Some("notepad.exe"));
        assert_eq!(svc.active_scheme(), InputScheme::Phonetic);

        svc.sync_from_config_for_process(&cfg, Some("chrome.exe"));
        assert_eq!(svc.active_scheme(), InputScheme::PassThrough);
    }
}
