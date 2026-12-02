use serde::{Deserialize, Serialize};
use std::collections::HashMap;

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BeyondAvroConfig {
    /// Enable context-aware suggestion ranking based on previous word
    pub enable_context_ranking: bool,
    /// Enable custom user abbreviations / snippets
    pub enable_abbreviations: bool,
    /// Enable smart misspelling / phonetic alias suggestions
    #[serde(default = "default_true")]
    pub enable_aliases: bool,
    /// User custom phonetic replacements (checked before default rules)
    pub custom_rules: HashMap<String, String>,
    /// User custom abbreviations (e.g. "bd" -> "বাংলাদেশ")
    pub abbreviations: HashMap<String, String>,
}

impl Default for BeyondAvroConfig {
    fn default() -> Self {
        let mut abbreviations = HashMap::new();
        abbreviations.insert("bd".to_string(), "বাংলাদেশ".to_string());
        abbreviations.insert("gm".to_string(), "শুভ সকাল".to_string());
        abbreviations.insert("gn".to_string(), "শুভ রাত্রি".to_string());
        abbreviations.insert("thx".to_string(), "ধন্যবাদ".to_string());

        Self {
            enable_context_ranking: true,
            enable_abbreviations: true,
            enable_aliases: true,
            custom_rules: HashMap::new(),
            abbreviations,
        }
    }
}

/// Curated phonetic aliases & common Roman misspelling normalizations.
const COMMON_ALIAS_TABLE: &[(&str, &[&str])] = &[
    ("gyan", &["জ্ঞান"]),
    ("ggan", &["জ্ঞান"]),
    ("biggyan", &["বিজ্ঞান"]),
    ("biggan", &["বিজ্ঞান"]),
    ("vigyan", &["বিজ্ঞান"]),
    ("oggyan", &["অজ্ঞান"]),
    ("bhalo", &["ভালো", "ভাল"]),
    ("valo", &["ভালো", "ভাল"]),
    ("bangladesh", &["বাংলাদেশ"]),
    ("bangla", &["বাংলা"]),
    ("dhonnobad", &["ধন্যবাদ"]),
    ("dhonyobad", &["ধন্যবাদ"]),
    ("dhonnobaad", &["ধন্যবাদ"]),
    ("kotha", &["কথা"]),
    ("shuddho", &["শুদ্ধ"]),
    ("suddho", &["শুদ্ধ"]),
    ("proshno", &["প্রশ্ন"]),
    ("prosno", &["প্রশ্ন"]),
    ("protidin", &["প্রতিদিন"]),
    ("sokol", &["সকল"]),
    ("shokol", &["সকল"]),
    ("manush", &["মানুষ"]),
    ("manus", &["মানুষ"]),
    ("shomoy", &["সময়", "সময়"]),
    ("somoy", &["সময়", "সময়"]),
    ("shomoi", &["সময়", "সময়"]),
    ("biswas", &["বিশ্বাস"]),
    ("bishwas", &["বিশ্বাস"]),
    ("sotto", &["সত্য"]),
    ("shotto", &["সত্য"]),
    ("onurodh", &["অনুরোধ"]),
    ("shuvechcha", &["শুভেচ্ছা"]),
    ("shubhechha", &["শুভেচ্ছা"]),
    ("suvechcha", &["শুভেচ্ছা"]),
    ("oboshsho", &["অবশ্য"]),
    ("obossho", &["অবশ্য"]),
    ("swadhinota", &["স্বাধীনতা"]),
    ("shadhinota", &["স্বাধীনতা"]),
    ("bornomala", &["বর্ণমালা"]),
    ("borno", &["বর্ণ"]),
    ("porikkha", &["পরীক্ষা"]),
    ("shikkha", &["শিক্ষা"]),
    ("shikkhok", &["শিক্ষক"]),
    ("kormokorta", &["কর্মকর্তা"]),
    ("proyojon", &["প্রয়োজন"]),
    ("projonmo", &["প্রজন্ম"]),
    ("shongbad", &["সংবাদ"]),
    ("songbad", &["সংবাদ"]),
    ("shompadok", &["সম্পাদক"]),
    ("chithi", &["চিঠি"]),
    ("ofis", &["অফিস"]),
    ("office", &["অফিস"]),
];

impl BeyondAvroConfig {
    /// Returns exact custom-rule or curated phonetic alias matches for `input`.
    pub fn alias_matches(&self, input: &str) -> Vec<String> {
        let mut out = Vec::new();
        if let Some(custom) = self.custom_rules.get(input) {
            out.push(custom.clone());
        }
        let lower = input.to_ascii_lowercase();
        if let Some(custom) = self.custom_rules.get(&lower) {
            if !out.contains(custom) {
                out.push(custom.clone());
            }
        }
        if !self.enable_aliases {
            return out;
        }
        for (key, words) in COMMON_ALIAS_TABLE {
            if *key == lower {
                for &w in *words {
                    let s = w.to_string();
                    if !out.contains(&s) {
                        out.push(s);
                    }
                }
            }
        }
        out
    }

    /// Generates common Roman misspelling normalizations to probe the FST dictionary
    /// when a user enters non-standard spelling (e.g., `bh` <-> `v`, `sh` -> `s`).
    pub fn roman_fallback_queries(&self, input: &str) -> Vec<String> {
        if !self.enable_aliases || input.len() < 3 {
            return Vec::new();
        }
        let lower = input.to_ascii_lowercase();
        let mut variants = Vec::new();
        let mut push_variant = |v: String| {
            if v != lower && !variants.contains(&v) {
                variants.push(v);
            }
        };

        if lower.contains("v") {
            push_variant(lower.replace('v', "bh"));
        }
        if lower.contains("bh") {
            push_variant(lower.replace("bh", "v"));
        }
        if lower.contains("oo") {
            push_variant(lower.replace("oo", "u"));
        }
        if lower.contains("ee") {
            push_variant(lower.replace("ee", "i"));
        }
        if lower.starts_with("sh") {
            push_variant(format!("s{}", &lower[2..]));
        } else if lower.starts_with('s') && !lower.starts_with("sh") {
            push_variant(format!("sh{}", &lower[1..]));
        }
        variants
    }
}

/// N-gram / Bigram Context Ranker.
/// Improves candidate ranking when the previous word provides semantic context.
#[derive(Debug, Clone)]
pub struct ContextRanker {
    bigrams: HashMap<&'static str, &'static [&'static str]>,
}

impl ContextRanker {
    pub fn new() -> Self {
        let mut bigrams = HashMap::new();
        bigrams.insert("আমার", &["সোনার", "দেশ", "বাংলা", "নাম", "ভাই", "মা", "বাবা"][..]);
        bigrams.insert("সোনার", &["বাংলা", "হরিণ", "মেয়ে", "ছেলে"][..]);
        bigrams.insert("গণপ্রজাতন্ত্রী", &["বাংলাদেশ"][..]);
        bigrams.insert("বাংলাদেশ", &["সরকার", "রেলওয়ে", "ব্যাংক", "জাতীয়", "দল"][..]);
        bigrams.insert("ঢাকা", &["বিশ্ববিদ্যালয়", "মহানগর", "শহর", "মেডিকেল"][..]);
        bigrams.insert("প্রধান", &["মন্ত্রী", "বিচারপতি", "শিক্ষক", "কার্যালয়"][..]);
        bigrams.insert("কর্ম", &["কর্তা", "চারী", "ফল", "ক্ষেত্র", "শালা"][..]);
        bigrams.insert("শিক্ষা", &["প্রতিষ্ঠান", "বোর্ড", "ব্যবস্থা", "মন্ত্রক"][..]);

        Self { bigrams }
    }

    /// Rerank candidates based on semantic compatibility with `prev_word`.
    pub fn rerank(&self, prev_word: &str, candidates: &mut Vec<String>) {
        if prev_word.is_empty() || candidates.len() <= 1 {
            return;
        }

        let clean_prev = prev_word.trim();
        if let Some(expected_followers) = self.bigrams.get(clean_prev) {
            // Find if any candidate matches an expected follower
            if let Some(pos) = candidates
                .iter()
                .position(|c| expected_followers.contains(&c.as_str()))
            {
                if pos > 0 {
                    let matched = candidates.remove(pos);
                    candidates.insert(0, matched);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_context_ranker() {
        let ranker = ContextRanker::new();
        let mut candidates = vec!["বাংলাদেশ".to_string(), "সোনার".to_string(), "দেশ".to_string()];

        // When preceded by "আমার", "সোনার" should rise to top
        ranker.rerank("আমার", &mut candidates);
        assert_eq!(candidates[0], "সোনার");
    }

    #[test]
    fn test_abbreviation_expansion() {
        let cfg = BeyondAvroConfig::default();
        assert_eq!(cfg.abbreviations.get("bd"), Some(&"বাংলাদেশ".to_string()));
    }
}
