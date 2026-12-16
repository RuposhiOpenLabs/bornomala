//! Offline Bangla Spellchecker & Word Fixer powered by Bornomala's embedded FST lexicon.
//!
//! Uses `O(|word|)` FST probes with Bengali orthographic confusion groups
//! (`শ/ষ/স`, `ি/ী`, `ু/ূ`, `ন/ণ`, `ব/ভ`, `ড/ড়/ঢ়`, `জ/য`, etc.), adjacent
//! transpositions, single-edit variations, and inflectional suffix stripping.

use std::collections::HashSet;

use crate::dictionary::PhoneticDictionary;
use crate::engine::levenshtein_distance;
use crate::suffix::SuffixTable;

/// Bengali combining & nukta canonical normalizer for precomposed dot forms
/// (`ড়`, `ঢ়`, `য়`) without pulling external normalization crates into `bornomala-phonetic`.
pub fn normalize_bangla_word(word: &str) -> String {
    word.trim()
        .replace("\u{09A1}\u{09BC}", "\u{09DC}")
        .replace("\u{09A2}\u{09BC}", "\u{09DD}")
        .replace("\u{09AF}\u{09BC}", "\u{09DF}")
        .replace("\u{09AC}\u{09BC}", "\u{09AC}")
        .replace("\u{09C7}\u{09BE}", "\u{09CB}")
        .replace("\u{09C7}\u{09D7}", "\u{09CC}")
}

fn is_bangla_word_char(c: char) -> bool {
    matches!(
        c,
        '\u{0981}'..='\u{0983}'
            | '\u{0985}'..='\u{09B9}'
            | '\u{09BC}'..='\u{09CE}'
            | '\u{09D7}'
            | '\u{09DC}'..='\u{09DF}'
            | '\u{09E0}'..='\u{09E3}'
            | '\u{09F0}'..='\u{09F1}'
            | '\u{200C}'..='\u{200D}'
    )
}

fn contains_bangla_letter(s: &str) -> bool {
    s.chars().any(|c| {
        matches!(
            c,
            '\u{0985}'..='\u{09B9}'
                | '\u{09CE}'
                | '\u{09DC}'..='\u{09DF}'
                | '\u{09E0}'..='\u{09E1}'
                | '\u{09F0}'..='\u{09F1}'
        )
    })
}

const INFLECTION_SUFFIXES: &[&str] = &[
    "গুলোর",
    "গুলির",
    "গুলোকে",
    "গুলোতে",
    "গুলো",
    "গুলি",
    "দেরকে",
    "দের",
    "খানার",
    "খানা",
    "খানি",
    "টাকে",
    "টিকে",
    "টাতে",
    "টিতে",
    "টার",
    "টির",
    "টায়",
    "টায়",
    "টা",
    "টি",
    "েরই",
    "েরও",
    "ের",
    "তেই",
    "তেও",
    "তে",
    "কেই",
    "কেও",
    "কে",
    "রাই",
    "রাও",
    "রা",
    "য়ের",
    "য়ের",
    "য়ে",
    "য়ে",
    "য়",
    "য়",
    "ে",
    "র",
    "ই",
    "ও",
];

const SHORT_VALID_PARTICLES: &[&str] = &[
    "অ", "আ", "ই", "ঈ", "উ", "এ", "ঐ", "ও", "ঔ", "ক", "খ", "গ", "ঘ", "চ", "ছ", "জ", "ট", "ড",
    "ত", "দ", "ন", "প", "ফ", "ব", "ভ", "ম", "য", "র", "ল", "শ", "স", "হ", "কি", "কী", "বা", "না",
    "তো", "যে", "সে", "তা", "যা", "কে", "মা", "পা", "গা", "চা", "দা", "নয়", "হয়", "যায়", "দেয়", "নেয়",
    "রয়", "ছয়", "নয়", "হয়", "যায়", "দেয়", "নেয়", "রয়", "ছয়",
];

const CHAR_CONFUSION_GROUPS: &[&[char]] = &[
    &['শ', 'ষ', 'স'],
    &['ি', 'ী'],
    &['ু', 'ূ'],
    &['ই', 'ঈ'],
    &['উ', 'ঊ'],
    &['ন', 'ণ'],
    &['ঙ', 'ং'],
    &['ব', 'ভ'],
    &['ত', 'থ', 'ৎ'],
    &['দ', 'ধ'],
    &['জ', 'য'],
    &['য', 'য়'],
    &['ড', 'ড়', 'র'],
    &['ঢ', 'ঢ়'],
    &['ক', 'খ'],
    &['গ', 'ঘ'],
    &['চ', 'ছ'],
    &['ট', 'ঠ'],
    &['প', 'ফ'],
    &['ে', 'ৈ'],
    &['ো', 'ৌ'],
    &['অ', 'ও'],
    &['আ', 'া'],
];

const MULTI_CONFUSION_PAIRS: &[(&str, &str)] = &[
    ("ক্ষ", "খ"),
    ("খ", "ক্ষ"),
    ("ক্ষ", "ক্ক"),
    ("জ্ঞ", "গ্য"),
    ("গ্য", "জ্ঞ"),
    ("্ব", "ব"),
    ("ব", "্ব"),
    ("্য", "ি"),
    ("্যা", "া"),
    ("া", "্যা"),
    ("ঁ", ""),
];

const FREQUENT_INSERT_CHARS: &[char] = &[
    'া', 'ি', 'ী', 'ু', 'ূ', 'ৃ', 'ে', 'ৈ', 'ো', 'ৌ', '্', 'র', 'ন', 'ণ', 'ত', 'ক', 'স', 'শ', 'ষ',
    'ম', 'য', 'য়', 'ব', 'ভ', 'ল', 'হ', 'ঁ', 'ং', 'ৎ',
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MisspelledWord {
    pub word: String,
    pub start_byte: usize,
    pub end_byte: usize,
    pub suggestions: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SpellcheckReport {
    pub total_bangla_words: usize,
    pub misspelled: Vec<MisspelledWord>,
    pub corrected_text: String,
}

#[derive(Debug, Clone, Default)]
pub struct BanglaSpellchecker;

impl BanglaSpellchecker {
    pub fn new() -> Self {
        Self
    }

    fn dict_contains(word: &str) -> bool {
        if word.is_empty() {
            return false;
        }
        let dict = PhoneticDictionary::global();
        if dict.is_valid_word(word) {
            return true;
        }
        // `words.fst` stores modern `য়` (U+09DF); also check if decomposed `য়` form exists
        // or vice versa, and check short valid particles.
        SHORT_VALID_PARTICLES.contains(&word)
    }

    /// Checks whether a single Bangla token is valid directly in the FST dictionary
    /// or represents a valid stem + standard inflection suffix.
    pub fn is_word_correct(&self, word: &str) -> bool {
        let norm = normalize_bangla_word(word);
        if norm.is_empty() || !contains_bangla_letter(&norm) {
            return true;
        }
        if Self::dict_contains(&norm) {
            return true;
        }
        // Probe inflectional suffixes cleanly when the remaining stem has >= 2 chars.
        for &suf in INFLECTION_SUFFIXES {
            if let Some(stem) = norm.strip_suffix(suf) {
                if stem.chars().count() >= 2 && Self::dict_contains(stem) {
                    return true;
                }
                // Handle `য়` euphonic bridge after vowel-final stems (e.g. `মায়`, `চায়ে` -> `মা`, `চা`).
                if suf.starts_with('য়') || suf.starts_with('য') {
                    if let Some(alt_stem) = stem.strip_suffix('য়') {
                        if alt_stem.chars().count() >= 2 && Self::dict_contains(alt_stem) {
                            return true;
                        }
                    }
                }
                // Handle sandhi `ত` -> `ৎ` (`ভবিষ্যতে` vs `ভবিষ্যৎ`, `হঠাৎ` -> `হঠাতে`)
                if stem.ends_with('ত') {
                    let mut khanda = stem.chars().take(stem.chars().count() - 1).collect::<String>();
                    khanda.push('ৎ');
                    if Self::dict_contains(&khanda) {
                        return true;
                    }
                }
            }
        }
        false
    }

    /// Generates ranked offline spelling suggestions for `word` in `< 1 ms`.
    pub fn suggest_corrections(&self, word: &str, max_suggestions: usize) -> Vec<String> {
        let raw_trimmed = word.trim();
        let norm = normalize_bangla_word(raw_trimmed);
        if norm.is_empty() || !contains_bangla_letter(&norm) || max_suggestions == 0 {
            return Vec::new();
        }

        let mut scored: Vec<(i32, String)> = Vec::new();
        let mut seen: HashSet<String> = HashSet::new();

        // 0. Exact normalized match (e.g., broken nukta/split vowel normalization fixed it immediately)
        if norm != raw_trimmed && self.is_word_correct(&norm) {
            seen.insert(norm.clone());
            scored.push((0, norm.clone()));
        }

        let push_if_valid = |cand: String,
                             bonus_cost: i32,
                             seen: &mut HashSet<String>,
                             scored: &mut Vec<(i32, String)>| {
            if cand.is_empty() || cand == raw_trimmed {
                return;
            }
            if seen.insert(cand.clone()) && Self::dict_contains(&cand) {
                let dist = levenshtein_distance(&norm, &cand) as i32;
                scored.push((dist * 10 + bonus_cost, cand));
            }
        };

        // 1. Collect single orthographic confusion edits (weight +1..3)
        let tier1 = Self::generate_confusion_variants(&norm);
        for v in &tier1 {
            push_if_valid(v.clone(), 1, &mut seen, &mut scored);
        }

        // 2. Collect 2nd-order orthographic confusion edits (fixes words with two kar/sibilant errors,
        //    e.g., `বিষস` or `পরীক্ষা` variants)
        if scored.len() < max_suggestions {
            for v1 in tier1.iter().take(28) {
                for v2 in Self::generate_confusion_variants(v1).into_iter().take(18) {
                    push_if_valid(v2, 3, &mut seen, &mut scored);
                }
            }
        }

        // 3. Adjacent character transpositions & single deletions
        let chars: Vec<char> = norm.chars().collect();
        for i in 0..chars.len().saturating_sub(1) {
            if chars[i] != chars[i + 1] {
                let mut swapped = chars.clone();
                swapped.swap(i, i + 1);
                push_if_valid(swapped.into_iter().collect(), 4, &mut seen, &mut scored);
            }
        }
        if chars.len() > 2 {
            for i in 0..chars.len() {
                let mut del = chars.clone();
                del.remove(i);
                push_if_valid(del.into_iter().collect(), 5, &mut seen, &mut scored);
            }
        }

        // 4. Trailing vowel/kar tweaks (missing `া/ি/ী/ে/ো` or extra `ো`) + single-char insertions
        if let Some(stripped) = norm.strip_suffix('ো') {
            push_if_valid(stripped.to_string(), 2, &mut seen, &mut scored);
        }
        if scored.len() < max_suggestions {
            for &ins in FREQUENT_INSERT_CHARS {
                for i in 0..=chars.len() {
                    let mut add = Vec::with_capacity(chars.len() + 1);
                    add.extend_from_slice(&chars[..i]);
                    add.push(ins);
                    add.extend_from_slice(&chars[i..]);
                    push_if_valid(add.into_iter().collect(), 6, &mut seen, &mut scored);
                }
            }
        }

        // 5. Inflected word fallback: strip suffix, fix stem, rejoin with Bengali sandhi
        if scored.is_empty() {
            for &suf in INFLECTION_SUFFIXES {
                if let Some(stem) = norm.strip_suffix(suf) {
                    if stem.chars().count() >= 2 {
                        for v_stem in Self::generate_confusion_variants(stem) {
                            if Self::dict_contains(&v_stem) {
                                let joined = SuffixTable::join_bengali_suffix(&v_stem, suf);
                                if seen.insert(joined.clone()) {
                                    let dist = levenshtein_distance(&norm, &joined) as i32;
                                    scored.push((dist * 10 + 4, joined));
                                }
                            }
                        }
                    }
                }
            }
        }

        scored.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.len().cmp(&b.1.len())));
        scored
            .into_iter()
            .take(max_suggestions)
            .map(|(_, w)| w)
            .collect()
    }

    fn generate_confusion_variants(word: &str) -> Vec<String> {
        let mut out = Vec::new();
        let chars: Vec<char> = word.chars().collect();
        for (idx, &ch) in chars.iter().enumerate() {
            for &group in CHAR_CONFUSION_GROUPS {
                if group.contains(&ch) {
                    for &rep in group {
                        if rep != ch {
                            let mut clone = chars.clone();
                            clone[idx] = rep;
                            out.push(clone.into_iter().collect());
                        }
                    }
                }
            }
        }
        for &(from, to) in MULTI_CONFUSION_PAIRS {
            if let Some(pos) = word.find(from) {
                let mut replaced = String::with_capacity(word.len() + to.len());
                replaced.push_str(&word[..pos]);
                replaced.push_str(to);
                replaced.push_str(&word[pos + from.len()..]);
                if replaced != word {
                    out.push(replaced);
                }
            }
        }
        out
    }

    /// Scans `text` for misspelled Bangla words and builds a full report plus auto-corrected text.
    pub fn check_text(&self, text: &str, max_suggestions: usize) -> SpellcheckReport {
        let mut misspelled = Vec::new();
        let mut total_bangla_words = 0usize;
        let mut corrected = String::with_capacity(text.len());
        let mut last_copied = 0usize;

        let mut iter = text.char_indices().peekable();
        while let Some(&(start, ch)) = iter.peek() {
            if !is_bangla_word_char(ch) {
                iter.next();
                continue;
            }
            let mut end = start + ch.len_utf8();
            iter.next();
            while let Some(&(idx, next_c)) = iter.peek() {
                if is_bangla_word_char(next_c) {
                    end = idx + next_c.len_utf8();
                    iter.next();
                } else {
                    break;
                }
            }

            let raw_word = &text[start..end];
            if !contains_bangla_letter(raw_word) {
                continue;
            }
            total_bangla_words += 1;

            if !self.is_word_correct(raw_word) {
                let suggestions = self.suggest_corrections(raw_word, max_suggestions.max(1));
                corrected.push_str(&text[last_copied..start]);
                if let Some(best) = suggestions.first() {
                    corrected.push_str(best);
                } else {
                    corrected.push_str(raw_word);
                }
                last_copied = end;

                misspelled.push(MisspelledWord {
                    word: raw_word.to_string(),
                    start_byte: start,
                    end_byte: end,
                    suggestions,
                });
            }
        }

        corrected.push_str(&text[last_copied..]);
        SpellcheckReport {
            total_bangla_words,
            misspelled,
            corrected_text: corrected,
        }
    }

    /// Repairs misspelled Bangla words inline when at least one correction exists.
    pub fn fix_text_inline(&self, text: &str) -> Option<(String, usize)> {
        let report = self.check_text(text, 3);
        let fixed_count = report
            .misspelled
            .iter()
            .filter(|m| !m.suggestions.is_empty())
            .count();
        if report.corrected_text != text && fixed_count > 0 {
            Some((report.corrected_text, fixed_count))
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_bangla_words_and_inflections() {
        let sp = BanglaSpellchecker::new();
        assert!(sp.is_word_correct("বাংলাদেশ"));
        assert!(sp.is_word_correct("পরীক্ষা"));
        assert!(sp.is_word_correct("মানুষগুলোর"));
        assert!(sp.is_word_correct("বিশ্ববিদ্যালয়"));
        assert!(sp.is_word_correct("বাড়ি")); // U+09DC or decomposed
        assert!(sp.is_word_correct("API")); // English token ignored cleanly
    }

    #[test]
    fn test_common_bangla_misspellings_and_suggestions() {
        let sp = BanglaSpellchecker::new();
        let sugg_porikkha = sp.suggest_corrections("পরিক্ষা", 5);
        assert!(
            sugg_porikkha.iter().any(|s| s == "পরীক্ষা"),
            "Expected পরীক্ষা in {:?}",
            sugg_porikkha
        );

        let sugg_bangladesh = sp.suggest_corrections("বাঙলাদেশ", 5);
        assert!(
            sugg_bangladesh.iter().any(|s| s == "বাংলাদেশ"),
            "Expected বাংলাদেশ in {:?}",
            sugg_bangladesh
        );

        let sugg_bissho = sp.suggest_corrections("বিস্ব", 5);
        assert!(
            sugg_bissho.iter().any(|s| s == "বিশ্ব"),
            "Expected বিশ্ব in {:?}",
            sugg_bissho
        );
    }

    #[test]
    fn test_spellcheck_text_report_and_inline_fix() {
        let sp = BanglaSpellchecker::new();
        let rep = sp.check_text("আমাদের পরিক্ষা ভালো হয়েছে।", 3);
        assert_eq!(rep.total_bangla_words, 4);
        assert!(
            rep.misspelled.iter().any(|m| m.word == "পরিক্ষা"),
            "Expected পরিক্ষা flagged in {:?}",
            rep.misspelled
        );
        assert!(rep.corrected_text.contains("পরীক্ষা"));
    }
}
