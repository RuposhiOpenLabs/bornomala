pub mod ansi_engine;
pub mod config;
pub mod conveniences;
pub mod converter;
pub mod doc_converter;
pub mod events;
pub mod juktoborno;
pub mod layout;
pub mod phonetic;
pub mod unicode_engine;

pub use ansi_engine::AnsiClassicEngine;
pub use bornomala_phonetic::{
    normalize_bangla_word, BanglaSpellchecker, MisspelledWord, SpellcheckReport,
};
pub use config::{AppConfig, CustomRule};
pub use conveniences::{
    amount_to_bangla_words, amount_to_english_words, compute_text_stats, convert_digits,
    convert_digits_smart, detect_inline_calculator_trigger, detect_number_script,
    evaluate_arithmetic_expression, format_calculated_result, get_preloaded_fonts,
    gregorian_to_bangla, number_to_bangla_words, number_to_english_words, number_to_words_auto,
    parse_numeric_amount, AppProfileManager, AutostartManager, BanglaDate, FontConflictAction,
    FontInstallScope, NumberScript, PreloadedFont, SnippetEntry, StartupOptions, TextExpander,
    TextStats, DEFAULT_SPLASH_DURATION_MS, PRELOADED_FONTS, REGISTRY_RUN_KEY, REGISTRY_VALUE_NAME,
};
pub use converter::{BanglaConverter, TextEncodingSource, TextRepairReport};
pub use doc_converter::{
    convert_batch, convert_file, default_output_path, discover_convertible_files,
    ConversionDirection, ConversionReport, DocConvertError, DocumentFormat,
};
pub use events::{BackspaceMode, EngineAction, InputScheme, KeyEvent, Suggestion, TextEdit};
pub use juktoborno::{
    filter_juktobornos, filter_symbols, format_key_sequence_for_layout, juktoborno_catalog,
    symbol_palette, JuktobornoEntry, SymbolCategory, SymbolEntry,
};
pub use layout::{
    load_default_ansi_layout, load_default_unicode_layout, LayoutDefinition, LayoutRegistry,
};
pub use phonetic::PhoneticEngine;
pub use unicode_engine::UnicodeClassicEngine;

/// Unified Bornomala typing and text conversion engine.
#[derive(Debug, Clone)]
pub struct BornomalaEngine {
    scheme: InputScheme,
    unicode_engine: UnicodeClassicEngine,
    ansi_engine: AnsiClassicEngine,
    phonetic_engine: PhoneticEngine,
    converter: BanglaConverter,
    expander: TextExpander,
    app_profiles: AppProfileManager,
    buffer_history: String,
    host_tail_buffer: String,
    enable_inline_calculator: bool,
    calculator_inline_trigger: String,
    bangla_digits: bool,
}

impl Default for BornomalaEngine {
    fn default() -> Self {
        Self::new(InputScheme::ClassicUnicode)
    }
}

impl BornomalaEngine {
    pub fn new(default_scheme: InputScheme) -> Self {
        Self {
            scheme: default_scheme,
            unicode_engine: UnicodeClassicEngine::default(),
            ansi_engine: AnsiClassicEngine::default(),
            phonetic_engine: PhoneticEngine::default(),
            converter: BanglaConverter::new(),
            expander: TextExpander::default(),
            app_profiles: AppProfileManager::new(default_scheme),
            buffer_history: String::new(),
            host_tail_buffer: String::new(),
            enable_inline_calculator: true,
            calculator_inline_trigger: "=".to_string(),
            bangla_digits: true,
        }
    }

    /// Retrieve the currently active input scheme.
    pub fn active_scheme(&self) -> InputScheme {
        self.scheme
    }

    /// Switch the active input scheme.
    pub fn set_scheme(&mut self, scheme: InputScheme) {
        self.scheme = scheme;
        self.reset_all_states();
    }

    /// Access the bidirectional Unicode <-> ANSI converter.
    pub fn converter(&self) -> &BanglaConverter {
        &self.converter
    }

    /// Mutably access the bidirectional Unicode <-> ANSI converter.
    pub fn converter_mut(&mut self) -> &mut BanglaConverter {
        &mut self.converter
    }

    /// Access the text expander.
    pub fn expander(&self) -> &TextExpander {
        &self.expander
    }

    /// Mutably access the text expander.
    pub fn expander_mut(&mut self) -> &mut TextExpander {
        &mut self.expander
    }

    /// Access the per-application profile manager.
    pub fn app_profiles(&self) -> &AppProfileManager {
        &self.app_profiles
    }

    /// Mutably access the per-application profile manager.
    pub fn app_profiles_mut(&mut self) -> &mut AppProfileManager {
        &mut self.app_profiles
    }

    /// Access the phonetic engine.
    pub fn phonetic_engine(&self) -> &PhoneticEngine {
        &self.phonetic_engine
    }

    /// Mutably access the phonetic engine.
    pub fn phonetic_engine_mut(&mut self) -> &mut PhoneticEngine {
        &mut self.phonetic_engine
    }

    /// Reset all internal composition states.
    pub fn reset_all_states(&mut self) {
        self.unicode_engine.reset_state();
        self.ansi_engine.reset_state();
        self.phonetic_engine.reset_state();
        self.buffer_history.clear();
        self.host_tail_buffer.clear();
    }

    /// Commit or discard transient composition silently when interrupted by an external
    /// shortcut, focus change, or mouse click outside the composition popup.
    pub fn interrupt_composition(&mut self) {
        self.phonetic_engine.commit_active_silently();
        self.unicode_engine.reset_state();
        self.ansi_engine.reset_state();
        self.buffer_history.clear();
        self.host_tail_buffer.clear();
    }

    pub fn unicode_engine(&self) -> &UnicodeClassicEngine {
        &self.unicode_engine
    }

    pub fn unicode_engine_mut(&mut self) -> &mut UnicodeClassicEngine {
        &mut self.unicode_engine
    }

    pub fn ansi_engine(&self) -> &AnsiClassicEngine {
        &self.ansi_engine
    }

    pub fn bangla_digits(&self) -> bool {
        self.bangla_digits
    }

    pub fn set_bangla_digits(&mut self, enabled: bool) {
        self.bangla_digits = enabled;
        self.unicode_engine.set_bangla_digits(enabled);
        self.phonetic_engine.set_bangla_digits(enabled);
    }

    /// Apply persistent configuration options, layout selection, per-app profiles, and custom rules.
    pub fn apply_config(&mut self, cfg: &AppConfig) {
        self.bangla_digits = cfg.bangla_digits;
        self.enable_inline_calculator = cfg.enable_inline_calculator;
        self.calculator_inline_trigger = cfg.calculator_inline_trigger.trim().to_string();

        self.unicode_engine.set_bangla_digits(cfg.bangla_digits);
        self.unicode_engine.set_backspace_mode(if cfg.atomic_backspace {
            BackspaceMode::Atomic
        } else {
            BackspaceMode::Component
        });
        let target_layout = LayoutRegistry::load_unicode_layout_by_id(&cfg.active_unicode_layout);
        if self.unicode_engine.layout().metadata.id != target_layout.metadata.id {
            self.unicode_engine.set_layout(target_layout);
        }

        self.phonetic_engine.set_extended_options(
            cfg.auto_dari,
            cfg.enable_suggestions,
            cfg.bangla_digits,
            cfg.enable_aliases,
        );
        self.phonetic_engine
            .set_smart_learning_enabled(cfg.enable_smart_learning);
        self.phonetic_engine.reload_memory_if_modified();
        {
            let core_cfg = self.phonetic_engine.core_mut().config_mut();
            core_cfg.enable_aliases = cfg.enable_aliases;
            core_cfg.custom_rules.clear();
            for rule in &cfg.custom_rules {
                if rule.enabled {
                    core_cfg
                        .custom_rules
                        .insert(rule.trigger.clone(), rule.replacement.clone());
                }
            }
        }

        self.expander = TextExpander::default();
        for rule in &cfg.custom_rules {
            if rule.enabled {
                self.expander
                    .insert_snippet(rule.trigger.clone(), rule.replacement.clone());
            }
        }
        for (trig, val) in &cfg.custom_snippets {
            if !trig.trim().is_empty() && !val.is_empty() {
                self.expander.insert_snippet(trig.clone(), val.clone());
            }
        }

        // Per-App Automatic Mode Switching (strictly defaults to OFF / false)
        self.app_profiles.set_enabled(cfg.per_app_mode_switching);
        if let Some(def_scheme) = AppProfileManager::parse_scheme(&cfg.default_mode) {
            self.app_profiles.set_default_scheme(def_scheme);
        }
        self.app_profiles
            .apply_overrides(&cfg.app_profile_overrides);
    }

    /// Set backspace handling mode (Atomic vs Component).
    pub fn set_backspace_mode(&mut self, mode: BackspaceMode) {
        self.unicode_engine.set_backspace_mode(mode);
    }

    /// Check if a key event matches standard Bornomala shortcuts:
    /// - Ctrl + Alt + V -> Classic Unicode
    /// - Ctrl + Alt + B -> Classic ANSI
    /// - F12 -> Toggle Phonetic / PassThrough
    pub fn check_shortcut_toggle(&mut self, event: &KeyEvent) -> Option<EngineAction> {
        if !event.is_down {
            return None;
        }

        // Ctrl + Space toggle for Phonetic
        if event.ctrl && !event.alt && event.key_code == 0x20 {
            let next_scheme = if self.scheme == InputScheme::Phonetic {
                InputScheme::PassThrough
            } else {
                InputScheme::Phonetic
            };
            self.set_scheme(next_scheme);
            let msg = match next_scheme {
                InputScheme::Phonetic => "ধ্বনিভিত্তিক (Phonetic) মোড সক্রিয়",
                InputScheme::PassThrough => "ইংরেজি (English) মোড সক্রিয়",
                _ => "",
            };
            return Some(EngineAction {
                edits: Vec::new(),
                composition: None,
                suggestions: Vec::new(),
                status_message: Some(msg.to_string()),
                consumed: true,
            });
        }

        // F12 toggle for Phonetic
        if event.key_code == 0x7B {
            let next_scheme = if self.scheme == InputScheme::Phonetic {
                InputScheme::PassThrough
            } else {
                InputScheme::Phonetic
            };
            self.set_scheme(next_scheme);
            let msg = match next_scheme {
                InputScheme::Phonetic => "ধ্বনিভিত্তিক (Phonetic) মোড সক্রিয়",
                InputScheme::PassThrough => "ইংরেজি (English) মোড সক্রিয়",
                _ => "",
            };
            return Some(EngineAction {
                edits: Vec::new(),
                composition: None,
                suggestions: Vec::new(),
                status_message: Some(msg.to_string()),
                consumed: true,
            });
        }

        // Ctrl + Alt combinations
        if event.ctrl && event.alt {
            // Key 'V' (ASCII 86 / 118)
            if event.key_code == 86 || event.key_code == 118 {
                let next_scheme = if self.scheme == InputScheme::ClassicUnicode {
                    InputScheme::PassThrough
                } else {
                    InputScheme::ClassicUnicode
                };
                self.set_scheme(next_scheme);
                let msg = match next_scheme {
                    InputScheme::ClassicUnicode => "ইউনিকোড (Unicode) মোড সক্রিয়",
                    _ => "ইংরেজি (English) মোড সক্রিয়",
                };
                return Some(EngineAction {
                    edits: Vec::new(),
                    composition: None,
                    suggestions: Vec::new(),
                    status_message: Some(msg.to_string()),
                    consumed: true,
                });
            }

            // Key 'B' (ASCII 66 / 98)
            if event.key_code == 66 || event.key_code == 98 {
                let next_scheme = if self.scheme == InputScheme::ClassicAnsi {
                    InputScheme::PassThrough
                } else {
                    InputScheme::ClassicAnsi
                };
                self.set_scheme(next_scheme);
                let msg = match next_scheme {
                    InputScheme::ClassicAnsi => "ক্লাসিক এএনএসআই (Classic ANSI) মোড সক্রিয়",
                    _ => "ইংরেজি (English) মোড সক্রিয়",
                };
                return Some(EngineAction {
                    edits: Vec::new(),
                    composition: None,
                    suggestions: Vec::new(),
                    status_message: Some(msg.to_string()),
                    consumed: true,
                });
            }
        }

        None
    }

    fn truncate_tail(buf: &mut String, max_chars: usize, keep_chars: usize) {
        let count = buf.chars().count();
        if count > max_chars {
            let drop_count = count - keep_chars;
            if let Some((byte_idx, _)) = buf.char_indices().nth(drop_count) {
                buf.drain(..byte_idx);
            }
        }
    }

    fn update_host_tail(&mut self, event: &KeyEvent, action: &EngineAction) {
        if !event.is_down {
            return;
        }
        if action.edits.is_empty() {
            if matches!(
                event.key_code,
                0x10..=0x14 | 0x5B..=0x5D | 0x90..=0x91 | 0xA0..=0xA5
            ) {
                return;
            }
            return;
        }
        for edit in &action.edits {
            match edit {
                TextEdit::Insert(text) => self.host_tail_buffer.push_str(text),
                TextEdit::ReplaceLast { count, text } => {
                    for _ in 0..*count {
                        self.host_tail_buffer.pop();
                    }
                    self.host_tail_buffer.push_str(text);
                }
                TextEdit::DeleteBack(count) => {
                    for _ in 0..*count {
                        self.host_tail_buffer.pop();
                    }
                }
                TextEdit::PassThrough => {
                    if event.key_code == 0x08 {
                        self.host_tail_buffer.pop();
                    } else if matches!(
                        event.key_code,
                        0x10..=0x14 | 0x5B..=0x5D | 0x90..=0x91 | 0xA0..=0xA5
                    ) {
                        // Ignore bare modifier keys
                    } else if event.ctrl
                        || event.alt
                        || event.key_code == 0x1B
                        || event.key_code == 0x09
                        || event.key_code == 0x0D
                        || event.ch.map_or(true, |c| c.is_control())
                    {
                        self.host_tail_buffer.clear();
                    } else if let Some(ch) = event.ch {
                        self.host_tail_buffer.push(ch);
                    }
                }
            }
        }
        Self::truncate_tail(&mut self.host_tail_buffer, 64, 48);
    }

    /// Process a physical key event through the active scheme.
    pub fn process_key(&mut self, event: &KeyEvent) -> EngineAction {
        // 1. Check for global shortcut mode switching first
        if let Some(action) = self.check_shortcut_toggle(event) {
            self.host_tail_buffer.clear();
            return action;
        }

        // 1b. Inline Quick Calculator macro (`<expr>=` + Enter, e.g. `125*8=` + Enter) across all modes
        if event.is_down
            && event.key_code == 0x0D
            && !event.ctrl
            && !event.alt
            && self.enable_inline_calculator
            && !self.calculator_inline_trigger.is_empty()
        {
            if let Some((replace_count, result)) = detect_inline_calculator_trigger(
                &self.host_tail_buffer,
                &self.calculator_inline_trigger,
            ) {
                self.reset_all_states();
                return EngineAction {
                    edits: vec![TextEdit::ReplaceLast {
                        count: replace_count,
                        text: result,
                    }],
                    composition: None,
                    suggestions: Vec::new(),
                    status_message: Some("গণনা সম্পন্ন হয়েছে".to_string()),
                    consumed: true,
                };
            }
        }

        let prev_roman_len = self.phonetic_engine.roman_buffer().chars().count();
        let prev_preview_count = self.phonetic_engine.last_preview_char_count();

        // 2. Delegate to the active scheme
        let action = match self.scheme {
            InputScheme::ClassicUnicode => self.unicode_engine.process_key(event),
            InputScheme::ClassicAnsi => self.ansi_engine.process_key(event),
            InputScheme::Phonetic => self.phonetic_engine.process_key(event),
            InputScheme::PassThrough => EngineAction::pass_through(),
        };

        if !event.is_down {
            return action;
        }

        self.update_host_tail(event, &action);

        if event.ctrl || event.alt || self.scheme == InputScheme::PassThrough {
            self.buffer_history.clear();
            return action;
        }

        if event.key_code == 0x08 {
            self.buffer_history.pop();
            return action;
        }

        // Navigation, Escape, Enter, Tab, or non-character control keys clear pending expansion
        if event.key_code == 0x1B
            || event.key_code == 0x0D
            || event.key_code == 0x09
            || event.ch.map_or(true, |c| c.is_control())
        {
            if !matches!(
                event.key_code,
                0x10..=0x14 | 0x5B..=0x5D | 0x90..=0x91 | 0xA0..=0xA5
            ) {
                self.buffer_history.clear();
            }
            return action;
        }

        // 3. Track printable characters for text expander triggers (`;date`, `;sub`, custom)
        if let Some(ch) = event.ch {
            self.buffer_history.push(ch);
            Self::truncate_tail(&mut self.buffer_history, 30, 20);

            if let Some((trigger, replacement)) = self.expander.check_buffer(&self.buffer_history) {
                let trigger_len = trigger.chars().count();
                let replace_count = if self.scheme == InputScheme::Phonetic
                    && (prev_roman_len > 0 || prev_preview_count > 0)
                {
                    let outside_chars = trigger_len.saturating_sub(1 + prev_roman_len);
                    outside_chars + prev_preview_count
                } else {
                    trigger_len
                };
                self.phonetic_engine.reset_state();
                self.buffer_history.clear();
                self.host_tail_buffer.clear();
                return EngineAction {
                    edits: vec![TextEdit::ReplaceLast {
                        count: replace_count,
                        text: replacement,
                    }],
                    composition: None,
                    suggestions: Vec::new(),
                    status_message: Some(format!("Expanded {}", trigger)),
                    consumed: true,
                };
            }
        }

        action
    }

    /// Bidirectional Converter access.
    pub fn convert_unicode_to_ansi(&self, text: &str) -> (String, Vec<char>) {
        self.converter.unicode_to_ansi(text)
    }

    pub fn convert_ansi_to_unicode(&self, text: &str) -> String {
        self.converter.ansi_to_unicode(text)
    }

    /// Converts Romanized Banglish prose (e.g. `"ami banglay likhchi."`) to Bangla Unicode
    /// word-by-word while preserving whitespace, URLs/emails, and punctuation.
    pub fn convert_banglish_to_bangla(&self, text: &str) -> String {
        if text.is_empty() {
            return String::new();
        }
        let core = self.phonetic_engine.core();
        let mut out = String::with_capacity(text.len() * 2);
        let mut word_buf = String::new();

        let flush_word = |buf: &mut String, dest: &mut String| {
            if buf.is_empty() {
                return;
            }
            let lower = buf.to_ascii_lowercase();
            let skip = lower.contains("://")
                || lower.starts_with("www.")
                || buf.contains('@')
                || !buf.chars().any(|c| c.is_ascii_alphabetic());
            if skip {
                dest.push_str(buf);
            } else {
                let cands = core.get_candidates_with_options(buf, true, true);
                if let Some(best) = cands.into_iter().next() {
                    dest.push_str(&best);
                } else {
                    dest.push_str(&self.phonetic_engine.transliterate(buf));
                }
            }
            buf.clear();
        };

        for ch in text.chars() {
            if ch.is_whitespace() {
                flush_word(&mut word_buf, &mut out);
                out.push(ch);
            } else {
                word_buf.push(ch);
            }
        }
        flush_word(&mut word_buf, &mut out);
        out
    }

    /// Returns true if the trailing host buffer ends with the inline Calculator trigger
    /// (allowing Win32 fallback line inspection when leading operands came from NumPad or prior edits).
    pub fn host_tail_ends_with_inline_trigger(&self) -> bool {
        self.enable_inline_calculator
            && !self.calculator_inline_trigger.is_empty()
            && self
                .host_tail_buffer
                .ends_with(&self.calculator_inline_trigger)
    }

    /// Resolves an inline Calculator macro (`<expr><calc_trigger>`) against arbitrary text.
    pub fn resolve_inline_macro_in_text(&self, text: &str) -> Option<(usize, String, &'static str)> {
        if self.enable_inline_calculator && !self.calculator_inline_trigger.is_empty() {
            if let Some((count, res)) =
                detect_inline_calculator_trigger(text, &self.calculator_inline_trigger)
            {
                return Some((count, res, "Calculator"));
            }
        }
        None
    }

    /// Feeds a PassThrough character into `host_tail_buffer` (used when TSF leaves keys unhandled).
    pub fn record_host_tail_char(&mut self, ch: char) {
        if ch == '\x08' {
            self.host_tail_buffer.pop();
        } else if ch.is_control() {
            self.host_tail_buffer.clear();
        } else {
            self.host_tail_buffer.push(ch);
            Self::truncate_tail(&mut self.host_tail_buffer, 64, 48);
        }
    }

    /// Notify application switch. Only changes the active scheme when
    /// Per-App Automatic Mode Switching (`cfg.per_app_mode_switching`) is turned ON.
    pub fn on_application_focus(&mut self, app_name: &str) -> bool {
        if let Some(preferred) = self.app_profiles.resolve_on_focus(app_name) {
            if preferred != self.scheme {
                self.set_scheme(preferred);
                return true;
            }
        }
        false
    }

    /// Remembers a user-initiated scheme change for `app_name` during the active session
    /// whenever Per-App Mode Switching is enabled.
    pub fn record_scheme_for_app_if_enabled(&mut self, app_name: &str, scheme: InputScheme) {
        if self.app_profiles.is_enabled() && !app_name.trim().is_empty() {
            self.app_profiles
                .set_scheme_for_app(app_name.to_string(), scheme);
        }
    }

    /// Lightweight non-mutating check for whether `event` should be intercepted
    /// (used by TSF `ITfKeyEventSink::OnTestKeyDown`).
    pub fn should_consume_key_preview(&self, event: &KeyEvent) -> bool {
        if !event.is_down || event.ctrl || event.alt {
            return false;
        }

        // Inline Number-to-Kothay or Calculator macro works on Enter across all modes (including PassThrough).
        if event.key_code == 0x0D && self.resolve_inline_macro_in_text(&self.host_tail_buffer).is_some() {
            return true;
        }

        match self.scheme {
            InputScheme::PassThrough => false,
            InputScheme::Phonetic => {
                let composing = !self.phonetic_engine.roman_buffer().is_empty();
                match event.key_code {
                    0x08 | 0x20 | 0x0D | 0x1B => composing,
                    0x30..=0x39 | 0x41..=0x5A | 0xBA..=0xC0 | 0xDB..=0xDE => true,
                    _ => event.ch.is_some_and(|c| !c.is_control()),
                }
            }
            InputScheme::ClassicUnicode => match event.key_code {
                0x08 => self.unicode_engine.should_consume_backspace(),
                0x20 => true,
                0x0D | 0x1B | 0x09 => false,
                0x30..=0x39 | 0x41..=0x5A | 0xBA..=0xC0 | 0xDB..=0xDE => true,
                _ => event.ch.is_some_and(|c| !c.is_control()),
            },
            InputScheme::ClassicAnsi => match event.key_code {
                0x08 | 0x0D | 0x1B | 0x09 => false,
                0x20 | 0x30..=0x39 | 0x41..=0x5A | 0xBA..=0xC0 | 0xDB..=0xDE => true,
                _ => event.ch.is_some_and(|c| !c.is_control()),
            },
        }
    }

    /// Clear transient composition/layout chaining state after unhandled host
    /// navigation keys (arrows, Home/End, Tab, Esc, Enter).
    pub fn notify_host_navigation(&mut self) {
        self.unicode_engine.reset_state();
        self.ansi_engine.reset_state();
        self.buffer_history.clear();
        self.host_tail_buffer.clear();
    }
}

#[cfg(test)]
mod phase1_tests {
    use super::*;

    #[test]
    fn test_per_app_switching_default_off_and_opt_in() {
        let mut engine = BornomalaEngine::new(InputScheme::Phonetic);
        let mut cfg = AppConfig::default();
        assert!(!cfg.per_app_mode_switching);

        engine.apply_config(&cfg);
        assert!(!engine.on_application_focus("winword.exe"));
        assert_eq!(engine.active_scheme(), InputScheme::Phonetic);

        // Explicitly opt in -> switches winword.exe to ClassicAnsi
        cfg.per_app_mode_switching = true;
        engine.apply_config(&cfg);
        assert!(engine.on_application_focus("winword.exe"));
        assert_eq!(engine.active_scheme(), InputScheme::ClassicAnsi);

        // Switching to unconfigured chrome.exe restores default_mode (PassThrough)
        assert!(engine.on_application_focus("chrome.exe"));
        assert_eq!(engine.active_scheme(), InputScheme::PassThrough);

        // Manual switch inside Chrome is remembered across app switches
        engine.set_scheme(InputScheme::Phonetic);
        engine.record_scheme_for_app_if_enabled("chrome.exe", InputScheme::Phonetic);
        assert!(engine.on_application_focus("code.exe"));
        assert_eq!(engine.active_scheme(), InputScheme::PassThrough);
        assert!(engine.on_application_focus("chrome.exe"));
        assert_eq!(engine.active_scheme(), InputScheme::Phonetic);

        // Saving Settings without an old override removes that override cleanly
        cfg.app_profile_overrides
            .insert("slack".to_string(), "unicode".to_string());
        engine.apply_config(&cfg);
        assert!(engine.on_application_focus("slack.exe"));
        assert_eq!(engine.active_scheme(), InputScheme::ClassicUnicode);

        cfg.app_profile_overrides.remove("slack");
        engine.apply_config(&cfg);
        assert!(engine.on_application_focus("slack.exe"));
        assert_eq!(engine.active_scheme(), InputScheme::PassThrough);
    }

    #[test]
    fn test_inline_kothay_macro_and_english_digits() {
        let mut engine = BornomalaEngine::new(InputScheme::PassThrough);
        let cfg = AppConfig::default();
        engine.apply_config(&cfg);

        // `=== + Enter` inline macro is removed; Enter should pass through normally
        for c in "420===".chars() {
            engine.process_key(&KeyEvent::new_down(c as u32, Some(c), false, false, false));
        }
        let enter_triple_eq =
            engine.process_key(&KeyEvent::new_down(0x0D, Some('\r'), false, false, false));
        assert!(!enter_triple_eq.consumed);
        assert_eq!(enter_triple_eq.edits, vec![TextEdit::PassThrough]);

        // Script-aware Kothay conversion (used by Ctrl+Alt+W shortcut & Converter GUI)
        assert_eq!(
            number_to_words_auto("420"),
            Some(("Four Hundred Twenty".to_string(), NumberScript::English))
        );
        assert_eq!(
            number_to_words_auto("৪২০"),
            Some(("চারশত বিশ".to_string(), NumberScript::Bangla))
        );

        // Inline calculator macro (English & Bangla digits)
        for c in "125*8=".chars() {
            engine.process_key(&KeyEvent::new_down(c as u32, Some(c), false, false, false));
        }
        let enter_calc_en =
            engine.process_key(&KeyEvent::new_down(0x0D, Some('\r'), false, false, false));
        assert!(enter_calc_en.consumed);
        assert_eq!(
            enter_calc_en.edits,
            vec![TextEdit::ReplaceLast {
                count: 6,
                text: "1000".to_string()
            }]
        );

        for c in "৪২০+৮০=".chars() {
            engine.process_key(&KeyEvent::new_down(c as u32, Some(c), false, false, false));
        }
        let enter_calc_bn =
            engine.process_key(&KeyEvent::new_down(0x0D, Some('\r'), false, false, false));
        assert!(enter_calc_bn.consumed);
        assert_eq!(
            enter_calc_bn.edits,
            vec![TextEdit::ReplaceLast {
                count: 7,
                text: "৫০০".to_string()
            }]
        );

        // Banglish -> Bangla prose conversion
        let bangla = engine.convert_banglish_to_bangla("ami banglay likhi.");
        assert!(bangla.contains("আমি"), "got: {bangla}");

        // Check Probhat + English digit toggle
        let mut cfg2 = AppConfig::default();
        cfg2.active_unicode_layout = "probhat".to_string();
        cfg2.bangla_digits = false;
        engine.apply_config(&cfg2);
        engine.set_scheme(InputScheme::ClassicUnicode);

        // Probhat logical order: k -> ক, i -> ি, '4' -> '4'
        let k = engine.process_key(&KeyEvent::new_down(75, Some('k'), false, false, false));
        let i = engine.process_key(&KeyEvent::new_down(73, Some('i'), false, false, false));
        let d4 = engine.process_key(&KeyEvent::new_down(52, Some('4'), false, false, false));
        assert_eq!(k.edits, vec![TextEdit::Insert("ক".to_string())]);
        assert_eq!(i.edits, vec![TextEdit::Insert("ি".to_string())]);
        assert_eq!(d4.edits, vec![TextEdit::Insert("4".to_string())]);
    }
}
