use crate::events::{EngineAction, KeyEvent, Suggestion, TextEdit};
use bornomala_phonetic::{
    apply_digit_mode, PhoneticEngine as CorePhoneticEngine, PhoneticQueryOptions, SuggestionSource,
};

/// Avro-compatible Phonetic Transliteration Engine for Bornomala.
/// Wraps `bornomala_phonetic::PhoneticEngine` and manages live composition state,
/// candidate suggestions, and differential inline text replacement.
#[derive(Clone)]
pub struct PhoneticEngine {
    core: CorePhoneticEngine,
    last_preview_char_count: usize,
    selected_candidate_idx: usize,
    navigated_candidates: bool,
    auto_dari: bool,
    enable_suggestions: bool,
    bangla_digits: bool,
    enable_aliases: bool,
    current_suggestions: Vec<String>,
    current_sources: Vec<SuggestionSource>,
    last_commit_trace: Option<(String, String, usize)>,
    pending_rejected: Option<(String, String)>,
}

impl Default for PhoneticEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Debug for PhoneticEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PhoneticEngine")
            .field("buffer", &self.core.input_buffer())
            .field("last_preview_char_count", &self.last_preview_char_count)
            .field("selected_candidate_idx", &self.selected_candidate_idx)
            .field("navigated_candidates", &self.navigated_candidates)
            .field("bangla_digits", &self.bangla_digits)
            .finish()
    }
}

impl PhoneticEngine {
    pub fn new() -> Self {
        Self {
            core: CorePhoneticEngine::new(),
            last_preview_char_count: 0,
            selected_candidate_idx: 0,
            navigated_candidates: false,
            auto_dari: true,
            enable_suggestions: true,
            bangla_digits: true,
            enable_aliases: true,
            current_suggestions: Vec::new(),
            current_sources: Vec::new(),
            last_commit_trace: None,
            pending_rejected: None,
        }
    }

    pub fn new_in_memory() -> Self {
        Self {
            core: CorePhoneticEngine::new_in_memory(),
            last_preview_char_count: 0,
            selected_candidate_idx: 0,
            navigated_candidates: false,
            auto_dari: true,
            enable_suggestions: true,
            bangla_digits: true,
            enable_aliases: true,
            current_suggestions: Vec::new(),
            current_sources: Vec::new(),
            last_commit_trace: None,
            pending_rejected: None,
        }
    }

    pub fn set_options(&mut self, auto_dari: bool, enable_suggestions: bool) {
        self.auto_dari = auto_dari;
        self.enable_suggestions = enable_suggestions;
    }

    pub fn set_extended_options(
        &mut self,
        auto_dari: bool,
        enable_suggestions: bool,
        bangla_digits: bool,
        enable_aliases: bool,
    ) {
        self.auto_dari = auto_dari;
        self.enable_suggestions = enable_suggestions;
        self.bangla_digits = bangla_digits;
        self.enable_aliases = enable_aliases;
        self.core.set_enable_aliases(enable_aliases);
    }

    pub fn set_bangla_digits(&mut self, enabled: bool) {
        self.bangla_digits = enabled;
    }

    pub fn bangla_digits(&self) -> bool {
        self.bangla_digits
    }

    pub fn suggestions_enabled(&self) -> bool {
        self.enable_suggestions
    }

    pub fn reset_state(&mut self) {
        self.core.clear_buffer();
        self.last_preview_char_count = 0;
        self.selected_candidate_idx = 0;
        self.navigated_candidates = false;
        self.current_suggestions.clear();
        self.current_sources.clear();
    }

    /// Commit any active inline preview without modifying the target editor buffer.
    /// Used when an external shortcut, focus switch, navigation key, or mouse click
    /// interrupts an unfinished phonetic word.
    pub fn commit_active_silently(&mut self) {
        if !self.core.input_buffer().is_empty() && !self.current_suggestions.is_empty() {
            if self.navigated_candidates {
                let roman = self.core.input_buffer().to_string();
                let chosen = self.current_suggestions[self.selected_candidate_idx].clone();
                self.record_commit(&roman, &chosen, true, 0);
            } else {
                self.core
                    .set_last_committed_word(self.current_suggestions[0].clone());
                self.last_commit_trace = None;
            }
        }
        self.reset_state();
    }

    fn record_commit(&mut self, roman: &str, chosen: &str, explicit: bool, trailing_len: usize) {
        if let Some((rej_roman, rej_word)) = self.pending_rejected.take() {
            if rej_word != chosen {
                self.core.record_correction(&rej_roman, &rej_word);
            }
        }
        self.core.record_smart_selection(roman, chosen, explicit);
        let word_len = chosen.chars().count();
        if word_len > 0 {
            self.last_commit_trace = Some((
                roman.to_string(),
                chosen.to_string(),
                word_len + trailing_len,
            ));
        }
    }

    pub fn set_smart_learning_enabled(&mut self, enabled: bool) {
        self.core.set_smart_learning_enabled(enabled);
    }

    pub fn reload_memory_if_modified(&mut self) {
        self.core.reload_memory_if_modified();
    }

    pub fn clear_learned_memory(&mut self) {
        self.core.clear_learned_memory();
        self.last_commit_trace = None;
        self.pending_rejected = None;
    }

    pub fn learned_memory_stats(&self) -> (usize, usize) {
        self.core.learned_memory_stats()
    }

    pub fn roman_buffer(&self) -> &str {
        self.core.input_buffer()
    }

    pub fn last_preview_char_count(&self) -> usize {
        self.last_preview_char_count
    }

    pub fn selected_candidate_index(&self) -> usize {
        self.selected_candidate_idx
    }

    pub fn current_candidates(&self) -> &[String] {
        &self.current_suggestions
    }

    pub fn current_sources(&self) -> &[SuggestionSource] {
        &self.current_sources
    }

    pub fn transliterate(&self, input: &str) -> String {
        apply_digit_mode(&self.core.transliterate_classic(input), self.bangla_digits)
    }

    pub fn core(&self) -> &CorePhoneticEngine {
        &self.core
    }

    pub fn core_mut(&mut self) -> &mut CorePhoneticEngine {
        &mut self.core
    }

    pub fn record_word_selection(&mut self, roman: &str, bangla: &str) {
        self.core.record_selection(roman, bangla);
    }

    /// Flip to next (`delta > 0`) or previous (`delta < 0`) page of 9 candidates while
    /// updating the active inline preview cleanly.
    pub fn switch_candidate_page(&mut self, delta: isize) -> EngineAction {
        let len = self.current_suggestions.len();
        if len <= 9 {
            return EngineAction::pass_through();
        }
        let total_pages = (len + 8) / 9;
        let cur_page = self.selected_candidate_idx / 9;
        let next_page = ((cur_page as isize + delta).rem_euclid(total_pages as isize)) as usize;
        self.selected_candidate_idx = (next_page * 9).min(len - 1);
        self.navigated_candidates = true;
        let new_preview = self.current_suggestions[self.selected_candidate_idx].clone();
        let edit = TextEdit::ReplaceLast {
            count: self.last_preview_char_count,
            text: new_preview.clone(),
        };
        self.last_preview_char_count = new_preview.chars().count();
        EngineAction {
            edits: vec![edit],
            composition: Some(new_preview),
            suggestions: self.build_suggestion_list(),
            status_message: None,
            consumed: true,
        }
    }

    /// Select candidate at specific index (0-based) and commit it.
    pub fn select_candidate_and_commit(&mut self, idx: usize) -> Option<EngineAction> {
        if self.current_suggestions.is_empty() || idx >= self.current_suggestions.len() {
            return None;
        }

        let chosen = self.current_suggestions[idx].clone();

        let roman = self.core.input_buffer().to_string();
        self.record_commit(&roman, &chosen, true, 0);

        let edit = TextEdit::ReplaceLast {
            count: self.last_preview_char_count,
            text: chosen,
        };

        self.reset_state();

        Some(EngineAction {
            edits: vec![edit],
            composition: None,
            suggestions: Vec::new(),
            status_message: None,
            consumed: true,
        })
    }

    fn is_non_typing_pass_through_vk(vk: u32) -> bool {
        matches!(
            vk,
            0x10..=0x14 // Shift, Ctrl, Alt, Pause, CapsLock
                | 0x2C // PrintScreen
                | 0x5B..=0x5D // LWin, RWin, Apps
                | 0x70..=0x87 // F1..F24
                | 0x90..=0x91 // NumLock, ScrollLock
                | 0xA0..=0xB7 // L/R Shift/Ctrl/Alt + browser/media keys
        )
    }

    fn is_navigation_or_edit_break_vk(vk: u32) -> bool {
        matches!(
            vk,
            0x21..=0x25 // PgUp, PgDn, End, Home, Left
                | 0x27 // Right
                | 0x2D..=0x2E // Insert, Delete
        )
    }

    /// Process incoming key event for Phonetic typing.
    pub fn process_key(&mut self, event: &KeyEvent) -> EngineAction {
        if !event.is_down {
            return EngineAction::pass_through();
        }

        // Pure modifier/lock/function/media keys (always have ch == None) should never commit or be swallowed
        if event.ch.is_none() && Self::is_non_typing_pass_through_vk(event.key_code) {
            return EngineAction::pass_through();
        }

        // Ctrl or Alt chords (Ctrl+A, Ctrl+C, Ctrl+X, Ctrl+V, Ctrl+Z, Alt+...):
        // finalize active inline word silently and pass the shortcut to the host app.
        if event.ctrl || event.alt {
            self.commit_active_silently();
            return EngineAction::pass_through();
        }

        // Cursor navigation (except PgUp/PgDn when multi-page candidates are active) or Delete/Insert exits word cleanly
        if event.ch.is_none() && Self::is_navigation_or_edit_break_vk(event.key_code) {
            if !((event.key_code == 0x21 || event.key_code == 0x22)
                && self.current_suggestions.len() > 9)
            {
                self.commit_active_silently();
                return EngineAction::pass_through();
            }
        }

        // 1. Escape: Cancel composition and clear preview
        if event.key_code == 0x1B {
            if !self.core.input_buffer().is_empty() || self.last_preview_char_count > 0 {
                let count = self.last_preview_char_count;
                self.reset_state();
                return EngineAction {
                    edits: if count > 0 {
                        vec![TextEdit::DeleteBack(count)]
                    } else {
                        Vec::new()
                    },
                    composition: None,
                    suggestions: Vec::new(),
                    status_message: None,
                    consumed: true,
                };
            }
            return EngineAction::pass_through();
        }

        // 2. Tab or Down Arrow: Cycle to next suggestion
        if (event.key_code == 0x09 || event.key_code == 0x28)
            && !self.current_suggestions.is_empty()
        {
            self.selected_candidate_idx =
                (self.selected_candidate_idx + 1) % self.current_suggestions.len();
            self.navigated_candidates = true;
            let new_preview = self.current_suggestions[self.selected_candidate_idx].clone();
            let edit = TextEdit::ReplaceLast {
                count: self.last_preview_char_count,
                text: new_preview.clone(),
            };
            self.last_preview_char_count = new_preview.chars().count();
            return EngineAction {
                edits: vec![edit],
                composition: Some(new_preview),
                suggestions: self.build_suggestion_list(),
                status_message: None,
                consumed: true,
            };
        }

        // 3. Up Arrow: Cycle to previous suggestion
        if event.key_code == 0x26 && !self.current_suggestions.is_empty() {
            if self.selected_candidate_idx == 0 {
                self.selected_candidate_idx = self.current_suggestions.len() - 1;
            } else {
                self.selected_candidate_idx -= 1;
            }
            self.navigated_candidates = true;
            let new_preview = self.current_suggestions[self.selected_candidate_idx].clone();
            let edit = TextEdit::ReplaceLast {
                count: self.last_preview_char_count,
                text: new_preview.clone(),
            };
            self.last_preview_char_count = new_preview.chars().count();
            return EngineAction {
                edits: vec![edit],
                composition: Some(new_preview),
                suggestions: self.build_suggestion_list(),
                status_message: None,
                consumed: true,
            };
        }

        // 3b. PageUp / PageDown: Flip pages when candidate list exceeds 9 items
        if (event.key_code == 0x21 || event.key_code == 0x22) && self.current_suggestions.len() > 9
        {
            let delta = if event.key_code == 0x22 { 1 } else { -1 };
            return self.switch_candidate_page(delta);
        }

        // 4. Backspace: Edit active composition
        if event.key_code == 0x08 {
            if !self.core.input_buffer().is_empty() {
                self.core.pop_char();
                if self.core.input_buffer().is_empty() {
                    let count = self.last_preview_char_count;
                    self.reset_state();
                    return EngineAction {
                        edits: if count > 0 {
                            vec![TextEdit::DeleteBack(count)]
                        } else {
                            Vec::new()
                        },
                        composition: None,
                        suggestions: Vec::new(),
                        status_message: None,
                        consumed: true,
                    };
                }

                self.update_suggestions();
                let top_preview = self.current_suggestions[0].clone();
                let edit = TextEdit::ReplaceLast {
                    count: self.last_preview_char_count,
                    text: top_preview.clone(),
                };
                self.last_preview_char_count = top_preview.chars().count();
                self.selected_candidate_idx = 0;
                self.navigated_candidates = false;

                return EngineAction {
                    edits: vec![edit],
                    composition: Some(top_preview),
                    suggestions: self.build_suggestion_list(),
                    status_message: None,
                    consumed: true,
                };
            } else {
                if let Some((roman, chosen, remaining)) = self.last_commit_trace.take() {
                    if remaining > 1 {
                        self.last_commit_trace = Some((roman, chosen, remaining - 1));
                    } else {
                        self.pending_rejected = Some((roman, chosen));
                    }
                }
                return EngineAction::pass_through();
            }
        }

        // 5. Space or Enter: Commit current composition (+ trailing space, or newline if not navigating candidates)
        if event.key_code == 0x20 || event.key_code == 0x0D {
            if !self.core.input_buffer().is_empty() {
                let chosen = if !self.current_suggestions.is_empty() {
                    self.current_suggestions[self.selected_candidate_idx].clone()
                } else {
                    self.core.transliterate_classic(self.core.input_buffer())
                };

                let roman = self.core.input_buffer().to_string();
                let explicit = self.navigated_candidates;

                let trailing = if event.key_code == 0x20 {
                    " "
                } else if self.navigated_candidates {
                    ""
                } else {
                    "\n"
                };
                self.record_commit(&roman, &chosen, explicit, trailing.chars().count());

                let edit = TextEdit::ReplaceLast {
                    count: self.last_preview_char_count,
                    text: format!("{}{}", chosen, trailing),
                };

                self.reset_state();

                return EngineAction {
                    edits: vec![edit],
                    composition: None,
                    suggestions: Vec::new(),
                    status_message: None,
                    consumed: true,
                };
            } else {
                return EngineAction::pass_through();
            }
        }

        // 6. Alphanumeric / backtick / dollar / period: Active Roman buffer expansion
        if let Some(c) = event.ch {
            if c.is_ascii_alphanumeric()
                || c == '`'
                || c == '$'
                || (c == '.' && (self.auto_dari || !self.core.input_buffer().is_empty()))
            {
                self.core.push_char(c);
                self.update_suggestions();

                let top_preview = self.current_suggestions[0].clone();
                let edit = TextEdit::ReplaceLast {
                    count: self.last_preview_char_count,
                    text: top_preview.clone(),
                };
                self.last_preview_char_count = top_preview.chars().count();
                self.selected_candidate_idx = 0;
                self.navigated_candidates = false;

                return EngineAction {
                    edits: vec![edit],
                    composition: Some(top_preview),
                    suggestions: self.build_suggestion_list(),
                    status_message: None,
                    consumed: true,
                };
            }
        }

        // 7. Other printable punctuation / symbols: Commit current word and pass/insert punctuation.
        // Non-character keys (event.ch == None) commit silently and pass through.
        if !self.core.input_buffer().is_empty() {
            if let Some(c) = event.ch {
                if !c.is_control() {
                    let chosen = if !self.current_suggestions.is_empty() {
                        self.current_suggestions[self.selected_candidate_idx].clone()
                    } else {
                        self.core.transliterate_classic(self.core.input_buffer())
                    };

                    let roman = self.core.input_buffer().to_string();
                    let explicit = self.navigated_candidates;

                    let punct_str = if c == '.' && !self.auto_dari {
                        ".".to_string()
                    } else {
                        self.transliterate(&c.to_string())
                    };
                    self.record_commit(&roman, &chosen, explicit, punct_str.chars().count());

                    let edit = TextEdit::ReplaceLast {
                        count: self.last_preview_char_count,
                        text: format!("{}{}", chosen, punct_str),
                    };

                    self.reset_state();

                    return EngineAction {
                        edits: vec![edit],
                        composition: None,
                        suggestions: Vec::new(),
                        status_message: None,
                        consumed: true,
                    };
                }
            }

            self.commit_active_silently();
            return EngineAction::pass_through();
        }

        // Default pass-through if buffer is empty
        if let Some(c) = event.ch {
            // Check if punctuation like '.' or '$' should convert even with empty buffer
            if (c == '.' && self.auto_dari) || c == '$' {
                let converted = self.transliterate(&c.to_string());
                if converted != c.to_string() {
                    return EngineAction::insert(converted);
                }
            }
        }

        EngineAction::pass_through()
    }

    fn update_suggestions(&mut self) {
        let buf = self.core.input_buffer();
        if buf.is_empty() {
            self.current_suggestions.clear();
            self.current_sources.clear();
            return;
        }
        let detailed = self.core.get_detailed_candidates(
            buf,
            PhoneticQueryOptions {
                auto_dari: self.auto_dari,
                enable_suggestions: self.enable_suggestions,
                bangla_digits: self.bangla_digits,
                enable_aliases: self.enable_aliases,
                max_candidates: 36,
            },
        );
        self.current_suggestions.clear();
        self.current_sources.clear();
        for item in detailed {
            self.current_suggestions.push(item.text);
            self.current_sources.push(item.source);
        }
        if self.current_suggestions.is_empty() {
            self.current_suggestions.push(self.transliterate(buf));
            self.current_sources.push(SuggestionSource::ClassicRule);
        }
    }

    fn build_suggestion_list(&self) -> Vec<Suggestion> {
        let roman = self.core.input_buffer();
        self.current_suggestions
            .iter()
            .enumerate()
            .map(|(i, w)| {
                let src_label = self
                    .current_sources
                    .get(i)
                    .map(|s| s.label_bn().to_string());
                Suggestion {
                    word: w.clone(),
                    hint: if i == 0 && !roman.is_empty() {
                        Some(roman.to_string())
                    } else {
                        src_label
                    },
                    score: (100usize.saturating_sub(i * 2)) as u32,
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_phonetic_live_composition_keystrokes() {
        let mut engine = PhoneticEngine::new();

        // 1. Type 'a'
        let act1 = engine.process_key(&KeyEvent::new_down(65, Some('a'), false, false, false));
        assert_eq!(
            act1.edits,
            vec![TextEdit::ReplaceLast {
                count: 0,
                text: "আ".to_string()
            }]
        );
        assert_eq!(act1.composition, Some("আ".to_string()));

        // 2. Type 'm'
        let act2 = engine.process_key(&KeyEvent::new_down(77, Some('m'), false, false, false));
        assert_eq!(
            act2.edits,
            vec![TextEdit::ReplaceLast {
                count: 1,
                text: "আম".to_string()
            }]
        );

        // 3. Type 'i'
        let act3 = engine.process_key(&KeyEvent::new_down(73, Some('i'), false, false, false));
        assert_eq!(
            act3.edits,
            vec![TextEdit::ReplaceLast {
                count: 2,
                text: "আমি".to_string()
            }]
        );

        // 4. Press Space
        let act4 = engine.process_key(&KeyEvent::new_down(32, Some(' '), false, false, false));
        assert_eq!(
            act4.edits,
            vec![TextEdit::ReplaceLast {
                count: 3,
                text: "আমি ".to_string()
            }]
        );
        assert_eq!(engine.roman_buffer(), "");
        assert_eq!(engine.last_preview_char_count(), 0);
    }

    #[test]
    fn test_phonetic_backspace_editing() {
        let mut engine = PhoneticEngine::new();

        // Type 'a', 'm'
        engine.process_key(&KeyEvent::new_down(65, Some('a'), false, false, false));
        engine.process_key(&KeyEvent::new_down(77, Some('m'), false, false, false));

        // Backspace 'm'
        let bs1 = engine.process_key(&KeyEvent::new_down(8, None, false, false, false));
        assert_eq!(
            bs1.edits,
            vec![TextEdit::ReplaceLast {
                count: 2,
                text: "আ".to_string()
            }]
        );
        assert_eq!(engine.roman_buffer(), "a");

        // Backspace 'a'
        let bs2 = engine.process_key(&KeyEvent::new_down(8, None, false, false, false));
        assert_eq!(bs2.edits, vec![TextEdit::DeleteBack(1)]);
        assert_eq!(engine.roman_buffer(), "");
    }

    #[test]
    fn test_phonetic_escape_cancellation() {
        let mut engine = PhoneticEngine::new();

        engine.process_key(&KeyEvent::new_down(65, Some('a'), false, false, false));
        engine.process_key(&KeyEvent::new_down(77, Some('m'), false, false, false));

        // Escape cancels composition
        let esc = engine.process_key(&KeyEvent::new_down(27, None, false, false, false));
        assert_eq!(esc.edits, vec![TextEdit::DeleteBack(2)]);
        assert_eq!(engine.roman_buffer(), "");
    }

    #[test]
    fn test_phonetic_shortcuts_and_modifiers_while_composing() {
        let mut engine = PhoneticEngine::new_in_memory();

        // Type "ami" -> live preview "আমি", suggestion box active
        engine.process_key(&KeyEvent::new_down(0x41, Some('a'), false, false, false));
        engine.process_key(&KeyEvent::new_down(0x4D, Some('m'), false, false, false));
        engine.process_key(&KeyEvent::new_down(0x49, Some('i'), false, false, false));
        assert_eq!(engine.roman_buffer(), "ami");
        assert!(!engine.current_candidates().is_empty());

        // Pressing LShift (0xA0) mid-word must NOT reset buffer or swallow Shift
        let lshift = engine.process_key(&KeyEvent::new_down(0xA0, None, true, false, false));
        assert!(!lshift.consumed);
        assert_eq!(lshift.edits, vec![TextEdit::PassThrough]);
        assert_eq!(engine.roman_buffer(), "ami");

        // Pressing LCtrl (0xA2) must NOT reset/swallow Ctrl
        let lctrl = engine.process_key(&KeyEvent::new_down(0xA2, None, false, true, false));
        assert!(!lctrl.consumed);
        assert_eq!(lctrl.edits, vec![TextEdit::PassThrough]);

        // Pressing Ctrl+A (Select All) clears active composition cleanly and passes through
        let ctrl_a = engine.process_key(&KeyEvent::new_down(0x41, Some('a'), false, true, false));
        assert!(!ctrl_a.consumed);
        assert_eq!(ctrl_a.edits, vec![TextEdit::PassThrough]);
        assert_eq!(engine.roman_buffer(), "");
        assert_eq!(engine.last_preview_char_count(), 0);
        assert!(engine.current_candidates().is_empty());
    }

    #[test]
    fn test_phonetic_navigation_and_enter_candidate_commit() {
        let mut engine = PhoneticEngine::new_in_memory();

        // Type "ami", then press Left Arrow (0x25) -> commits silently & passes through
        for ch in "ami".chars() {
            engine.process_key(&KeyEvent::new_down(
                ch as u32,
                Some(ch),
                false,
                false,
                false,
            ));
        }
        let left = engine.process_key(&KeyEvent::new_down(0x25, None, false, false, false));
        assert!(!left.consumed);
        assert_eq!(left.edits, vec![TextEdit::PassThrough]);
        assert_eq!(engine.roman_buffer(), "");

        // Type "ami", navigate candidate with Down Arrow (0x28), then press Enter (0x0D):
        // commits candidate without inserting extra newline
        for ch in "ami".chars() {
            engine.process_key(&KeyEvent::new_down(
                ch as u32,
                Some(ch),
                false,
                false,
                false,
            ));
        }
        let down = engine.process_key(&KeyEvent::new_down(0x28, None, false, false, false));
        assert!(down.consumed);
        let enter_picked = engine.process_key(&KeyEvent::new_down(0x0D, Some('\n'), false, false, false));
        assert!(enter_picked.consumed);
        if let Some(TextEdit::ReplaceLast { text, .. }) = enter_picked.edits.first() {
            assert!(!text.ends_with('\n'));
        } else {
            panic!("Expected ReplaceLast edit");
        }
    }
}
