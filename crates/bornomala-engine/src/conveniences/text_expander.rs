use crate::conveniences::bangla_date::gregorian_to_bangla;
use crate::conveniences::digit_converter::convert_digits;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SnippetEntry {
    pub trigger: String,
    pub replacement: String,
    pub is_custom: bool,
}

/// Text Expander for frequently used government office snippets & live Bangla dates.
#[derive(Debug, Clone)]
pub struct TextExpander {
    snippets: HashMap<String, String>,
    custom_triggers: HashMap<String, String>,
}

impl Default for TextExpander {
    fn default() -> Self {
        let mut snippets = HashMap::new();
        snippets.insert(";sub".to_string(), "বিষয়: ".to_string());
        snippets.insert(
            ";sal".to_string(),
            "মহোদয়,\nসবিনয় নিবেদন এই যে, ".to_string(),
        );
        snippets.insert(";closing".to_string(), "বিনীত নিবেদক,\n".to_string());
        snippets.insert(";gov".to_string(), "গণপ্রজাতন্ত্রী বাংলাদেশ সরকার".to_string());
        snippets.insert(";memo".to_string(), "স্মারক নং: ".to_string());
        snippets.insert(";cc".to_string(), "সদয় অবগতি ও প্রয়োজনীয় ব্যবস্থা গ্রহণের জন্য অনুলিপি প্রেরিত হলো:".to_string());
        snippets.insert(";sign".to_string(), "স্বাক্ষর ও সিল".to_string());
        Self {
            snippets,
            custom_triggers: HashMap::new(),
        }
    }
}

impl TextExpander {
    pub fn new() -> Self {
        Self::default()
    }

    /// Formats today's Bangla calendar date (`১৮ অগ্রহায়ণ, ১৪৩৩ বঙ্গাব্দ`).
    pub fn current_bangla_date_string() -> String {
        #[cfg(feature = "chrono")]
        {
            use chrono::Datelike;
            let now = chrono::Local::now();
            gregorian_to_bangla(now.year(), now.month(), now.day()).format_bangla()
        }
        #[cfg(not(feature = "chrono"))]
        {
            gregorian_to_bangla(2026, 4, 14).format_bangla()
        }
    }

    /// Formats today's Gregorian date in Bangla numerals (`০২/১২/২০২৬`).
    pub fn current_bangla_gregorian_date_string() -> String {
        #[cfg(feature = "chrono")]
        {
            use chrono::Datelike;
            let now = chrono::Local::now();
            let raw = format!("{:02}/{:02}/{:04}", now.day(), now.month(), now.year());
            convert_digits(&raw, true)
        }
        #[cfg(not(feature = "chrono"))]
        {
            convert_digits("14/04/2026", true)
        }
    }

    pub fn insert_snippet(&mut self, trigger: String, replacement: String) {
        self.custom_triggers
            .insert(trigger.clone(), replacement.clone());
        self.snippets.insert(trigger, replacement);
    }

    pub fn expand(&self, trigger: &str) -> Option<String> {
        match trigger {
            ";date" | ";today" | ";tarikh" => Some(Self::current_bangla_date_string()),
            ";edate" => Some(Self::current_bangla_gregorian_date_string()),
            _ => self.snippets.get(trigger).cloned(),
        }
    }

    /// Checks dynamic built-in date triggers (`;date`, `;today`, `;tarikh`, `;edate`) as well
    /// as all static and custom user snippets.
    pub fn check_buffer(&self, buffer: &str) -> Option<(String, String)> {
        for dyn_trig in [";date", ";today", ";tarikh", ";edate"] {
            if buffer.ends_with(dyn_trig) {
                if let Some(val) = self.expand(dyn_trig) {
                    return Some((dyn_trig.to_string(), val));
                }
            }
        }
        for (trigger, replacement) in &self.snippets {
            if buffer.ends_with(trigger) {
                return Some((trigger.clone(), replacement.clone()));
            }
        }
        None
    }

    pub fn check_buffer_any(&self, buffer: &str) -> Option<(String, String)> {
        self.check_buffer(buffer)
    }

    /// Returns sorted snippet list for UI pickers and settings editors.
    pub fn list_all_snippets(&self) -> Vec<SnippetEntry> {
        let mut items = vec![
            SnippetEntry {
                trigger: ";date".to_string(),
                replacement: Self::current_bangla_date_string(),
                is_custom: false,
            },
            SnippetEntry {
                trigger: ";edate".to_string(),
                replacement: Self::current_bangla_gregorian_date_string(),
                is_custom: false,
            },
        ];
        for (trigger, replacement) in &self.snippets {
            items.push(SnippetEntry {
                trigger: trigger.clone(),
                replacement: replacement.clone(),
                is_custom: self.custom_triggers.contains_key(trigger),
            });
        }
        items.sort_by(|a, b| a.trigger.cmp(&b.trigger));
        items
    }
}
