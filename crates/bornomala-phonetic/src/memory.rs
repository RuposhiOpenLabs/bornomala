use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const STORAGE_MAGIC_V1: &[u8; 8] = b"BORNOMEM";
const STORAGE_MAGIC_V2: &[u8; 8] = b"BORNMEM2";
const HALF_LIFE_SECS: f64 = 14.0 * 86_400.0;
const MAX_UNIGRAM_KEYS: usize = 5000;
const MAX_BIGRAM_KEYS: usize = 4000;
const MAX_STEM_KEYS: usize = 3000;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CandidateStats {
    pub score: f64,
    pub hits: u32,
    pub last_used_secs: u64,
}

impl CandidateStats {
    fn decayed_score(&self, now_secs: u64) -> f64 {
        if self.score <= 0.0 {
            return 0.0;
        }
        let age_secs = now_secs.saturating_sub(self.last_used_secs) as f64;
        let decay = (0.5_f64).powf(age_secs / HALF_LIFE_SECS);
        let recency_bonus = if age_secs < 3_600.0 {
            0.35
        } else if age_secs < 86_400.0 {
            0.15
        } else {
            0.0
        };
        (self.score * decay) + recency_bonus
    }

    fn reinforce(&mut self, weight: f64, now_secs: u64) {
        let base = self.decayed_score(now_secs);
        self.score = (base + weight).min(10_000.0);
        self.hits = self.hits.saturating_add(1);
        self.last_used_secs = now_secs;
    }

    fn penalize(&mut self, now_secs: u64) {
        let base = self.decayed_score(now_secs);
        self.score = (base * 0.2 - 2.0).max(0.0);
        self.last_used_secs = now_secs;
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct LegacyCandidateMemoryV1 {
    selections: HashMap<String, HashMap<String, u32>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct CandidateMemory {
    /// Legacy-compatible v1 frequency map (kept synced cleanly for hits introspection).
    pub selections: HashMap<String, HashMap<String, u32>>,
    /// Decayed unigram score map: Roman query -> (Candidate -> Stats).
    #[serde(default)]
    unigrams: HashMap<String, HashMap<String, CandidateStats>>,
    /// Personalized context bigram map: `"prev_word\u{1f}roman_lower"` -> (Candidate -> Stats).
    #[serde(default)]
    bigrams: HashMap<String, HashMap<String, CandidateStats>>,
    /// Normalized phonetic stem map: fuzzy stem -> (Candidate -> Stats).
    #[serde(default)]
    stems: HashMap<String, HashMap<String, CandidateStats>>,
    #[serde(skip)]
    file_path: Option<PathBuf>,
    #[serde(skip)]
    last_mtime: Option<SystemTime>,
    #[serde(skip)]
    enabled: bool,
}

fn current_epoch_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Normalizes minor Roman spelling variants (`valo`/`bhalo`, `oo`/`u`, repeated letters)
/// so learned preferences transfer across slight phonetic typos.
pub fn canonical_roman_stem(input: &str) -> String {
    let lower = input.trim().to_ascii_lowercase();
    if lower.is_empty() {
        return String::new();
    }
    let normalized = lower
        .replace("bh", "v")
        .replace("oo", "u")
        .replace("ee", "i")
        .replace("sh", "s");
    let mut out = String::with_capacity(normalized.len());
    let mut prev: Option<char> = None;
    for ch in normalized.chars() {
        if prev != Some(ch) {
            out.push(ch);
            prev = Some(ch);
        }
    }
    out
}

fn bigram_key(prev_word: &str, roman_lower: &str) -> Option<String> {
    let prev = prev_word.trim();
    if prev.is_empty() || roman_lower.is_empty() {
        return None;
    }
    Some(format!("{}\u{001f}{}", prev, roman_lower))
}

impl CandidateMemory {
    pub fn new() -> Self {
        Self {
            enabled: true,
            ..Self::default()
        }
    }

    pub fn with_file(path: PathBuf) -> Self {
        let mut mem = if path.exists() {
            Self::load_from_path(&path).unwrap_or_else(|_| Self::new())
        } else {
            Self::new()
        };
        mem.last_mtime = path.metadata().and_then(|m| m.modified()).ok();
        mem.file_path = Some(path);
        mem.enabled = true;
        mem
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn file_path(&self) -> Option<&PathBuf> {
        self.file_path.as_ref()
    }

    /// Returns `(unique_learned_entries, learned_bigram_pairs)` for display in Settings.
    pub fn stats_summary(&self) -> (usize, usize) {
        let uni: usize = self
            .unigrams
            .values()
            .map(|m| m.values().filter(|s| s.score > 0.1).count())
            .sum();
        let bi: usize = self
            .bigrams
            .values()
            .map(|m| m.values().filter(|s| s.score > 0.1).count())
            .sum();
        (uni, bi)
    }

    /// Reloads persisted memory if another Bornomala process (e.g. TSF DLL) updated it on disk.
    pub fn reload_if_modified(&mut self) {
        let Some(ref path) = self.file_path else {
            return;
        };
        if let Ok(meta) = path.metadata() {
            if let Ok(mt) = meta.modified() {
                if self.last_mtime != Some(mt) {
                    if let Ok(mut fresh) = Self::load_from_path(path) {
                        fresh.file_path = Some(path.clone());
                        fresh.last_mtime = Some(mt);
                        fresh.enabled = self.enabled;
                        *self = fresh;
                    }
                }
            }
        }
    }

    /// Clears all learned preferences and persists the empty store to disk.
    pub fn clear_all(&mut self) {
        self.selections.clear();
        self.unigrams.clear();
        self.bigrams.clear();
        self.stems.clear();
        if let Some(ref path) = self.file_path {
            let _ = self.save_to_path(path);
            self.last_mtime = path.metadata().and_then(|m| m.modified()).ok();
        }
    }

    /// Legacy uniform-weight selection API (kept for compatibility).
    pub fn record_selection(&mut self, roman: &str, candidate: &str) {
        self.record_smart_selection(None, roman, candidate, true);
    }

    /// Confidence-weighted & context-aware learning record (`explicit` picks carry higher weight).
    pub fn record_smart_selection(
        &mut self,
        prev_word: Option<&str>,
        roman: &str,
        candidate: &str,
        explicit: bool,
    ) {
        if !self.enabled {
            return;
        }
        let roman_clean = roman.trim();
        let cand_clean = candidate.trim();
        if roman_clean.is_empty() || cand_clean.is_empty() {
            return;
        }

        let now = current_epoch_secs();
        let lower = roman_clean.to_ascii_lowercase();
        let weight = if explicit { 3.0 } else { 0.75 };

        // Update v1 count map cleanly
        {
            let entry = self.selections.entry(lower.clone()).or_default();
            let count = entry.entry(cand_clean.to_string()).or_insert(0);
            *count = count.saturating_add(1);
        }

        // 1. Exact/lowercase unigram score
        {
            let map = self.unigrams.entry(lower.clone()).or_default();
            map.entry(cand_clean.to_string())
                .or_default()
                .reinforce(weight, now);
        }

        // 2. Contextual bigram score (prev_word + roman -> candidate)
        if let Some(prev) = prev_word {
            if let Some(bkey) = bigram_key(prev, &lower) {
                let map = self.bigrams.entry(bkey).or_default();
                map.entry(cand_clean.to_string())
                    .or_default()
                    .reinforce(weight * 1.5, now);
            }
        }

        // 3. Phonetic stem generalization score
        let stem = canonical_roman_stem(&lower);
        if stem.len() >= 2 {
            let map = self.stems.entry(stem).or_default();
            map.entry(cand_clean.to_string())
                .or_default()
                .reinforce(weight * 0.5, now);
        }

        Self::prune_if_needed(&mut self.unigrams, MAX_UNIGRAM_KEYS, now);
        Self::prune_if_needed(&mut self.bigrams, MAX_BIGRAM_KEYS, now);
        Self::prune_if_needed(&mut self.stems, MAX_STEM_KEYS, now);

        if let Some(ref path) = self.file_path {
            let _ = self.save_to_path(path);
            self.last_mtime = path.metadata().and_then(|m| m.modified()).ok();
        }
    }

    /// Down-weights a recently committed candidate that the user immediately backspaced away.
    pub fn record_correction(&mut self, prev_word: Option<&str>, roman: &str, mistaken: &str) {
        if !self.enabled {
            return;
        }
        let lower = roman.trim().to_ascii_lowercase();
        let bad = mistaken.trim();
        if lower.is_empty() || bad.is_empty() {
            return;
        }
        let now = current_epoch_secs();

        if let Some(map) = self.unigrams.get_mut(&lower) {
            if let Some(st) = map.get_mut(bad) {
                st.penalize(now);
            }
        }
        if let Some(prev) = prev_word {
            if let Some(bkey) = bigram_key(prev, &lower) {
                if let Some(map) = self.bigrams.get_mut(&bkey) {
                    if let Some(st) = map.get_mut(bad) {
                        st.penalize(now);
                    }
                }
            }
        }
        let stem = canonical_roman_stem(&lower);
        if let Some(map) = self.stems.get_mut(&stem) {
            if let Some(st) = map.get_mut(bad) {
                st.penalize(now);
            }
        }

        if let Some(ref path) = self.file_path {
            let _ = self.save_to_path(path);
            self.last_mtime = path.metadata().and_then(|m| m.modified()).ok();
        }
    }

    fn prune_if_needed(
        table: &mut HashMap<String, HashMap<String, CandidateStats>>,
        max_keys: usize,
        now_secs: u64,
    ) {
        if table.len() <= max_keys {
            return;
        }
        let mut keys_with_max: Vec<(String, f64)> = table
            .iter()
            .map(|(k, v)| {
                let best = v
                    .values()
                    .map(|s| s.decayed_score(now_secs))
                    .fold(0.0_f64, f64::max);
                (k.clone(), best)
            })
            .collect();
        keys_with_max.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        let drop_count = table.len().saturating_sub(max_keys);
        for (k, _) in keys_with_max.into_iter().take(drop_count) {
            table.remove(&k);
        }
    }

    /// Get user selection count for a candidate.
    pub fn get_count(&self, roman: &str, candidate: &str) -> u32 {
        if let Some(map) = self.selections.get(roman) {
            if let Some(&cnt) = map.get(candidate) {
                return cnt;
            }
        }
        self.selections
            .get(&roman.to_ascii_lowercase())
            .and_then(|map| map.get(candidate).copied())
            .unwrap_or(0)
    }

    /// Composite decayed learning score combining context bigram, unigram, and fuzzy stem.
    pub fn composite_score(&self, prev_word: Option<&str>, roman: &str, candidate: &str) -> f64 {
        if !self.enabled {
            return 0.0;
        }
        let lower = roman.trim().to_ascii_lowercase();
        if lower.is_empty() {
            return 0.0;
        }
        let now = current_epoch_secs();

        let uni = self
            .unigrams
            .get(&lower)
            .or_else(|| self.unigrams.get(roman))
            .and_then(|m| m.get(candidate))
            .map(|s| s.decayed_score(now))
            .unwrap_or(0.0);

        let bi = prev_word
            .and_then(|p| bigram_key(p, &lower))
            .and_then(|k| self.bigrams.get(&k))
            .and_then(|m| m.get(candidate))
            .map(|s| s.decayed_score(now))
            .unwrap_or(0.0);

        let stem_key = canonical_roman_stem(&lower);
        let st = self
            .stems
            .get(&stem_key)
            .and_then(|m| m.get(candidate))
            .map(|s| s.decayed_score(now))
            .unwrap_or(0.0);

        (bi * 2.0) + uni + (st * 0.45)
    }

    /// Legacy unigram reranking entry point.
    pub fn rerank(&self, roman: &str, candidates: &mut Vec<String>) {
        self.rerank_with_context(None, roman, candidates);
    }

    /// Context-aware & time-decayed reranking; also injects strongly learned personal forms if missing.
    pub fn rerank_with_context(
        &self,
        prev_word: Option<&str>,
        roman: &str,
        candidates: &mut Vec<String>,
    ) {
        if !self.enabled || candidates.is_empty() {
            return;
        }
        let lower = roman.trim().to_ascii_lowercase();
        let now = current_epoch_secs();

        // Surface any strongly memorized candidate for this exact Roman key if omitted
        if let Some(map) = self.unigrams.get(&lower) {
            for (cand, stats) in map {
                if stats.decayed_score(now) >= 1.5 && !candidates.contains(cand) {
                    candidates.push(cand.clone());
                }
            }
        }
        if let Some(prev) = prev_word {
            if let Some(bkey) = bigram_key(prev, &lower) {
                if let Some(map) = self.bigrams.get(&bkey) {
                    for (cand, stats) in map {
                        if stats.decayed_score(now) >= 1.5 && !candidates.contains(cand) {
                            candidates.push(cand.clone());
                        }
                    }
                }
            }
        }

        let indexed: Vec<(usize, String, f64)> = candidates
            .iter()
            .enumerate()
            .map(|(i, c)| (i, c.clone(), self.composite_score(prev_word, roman, c)))
            .collect();

        let mut sorted = indexed;
        sorted.sort_by(|a, b| {
            b.2.partial_cmp(&a.2)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.0.cmp(&b.0))
        });

        *candidates = sorted.into_iter().map(|(_, c, _)| c).collect();
    }

    /// Derive machine-local encryption key.
    fn derive_key() -> [u8; 32] {
        let mut hasher = Sha256::new();
        hasher.update(b"Bornomala::PhoneticMemory::LocalMachineKey");
        if let Ok(user) = std::env::var("USER").or_else(|_| std::env::var("USERNAME")) {
            hasher.update(user.as_bytes());
        }
        if let Ok(host) = std::env::var("HOSTNAME").or_else(|_| std::env::var("COMPUTERNAME")) {
            hasher.update(host.as_bytes());
        }
        let result = hasher.finalize();
        let mut key = [0u8; 32];
        key.copy_from_slice(&result);
        key
    }

    /// Salted SHA-256 CTR stream cipher for local encryption.
    fn transform_stream(data: &[u8], key: &[u8; 32], salt: &[u8; 16]) -> Vec<u8> {
        let mut out = Vec::with_capacity(data.len());
        let mut counter: u64 = 0;

        for chunk in data.chunks(32) {
            let mut hasher = Sha256::new();
            hasher.update(key);
            hasher.update(salt);
            hasher.update(&counter.to_le_bytes());
            let keystream_block = hasher.finalize();

            for (b, k) in chunk.iter().zip(keystream_block.iter()) {
                out.push(b ^ k);
            }
            counter += 1;
        }

        out
    }

    pub fn save_to_path(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }

        let json_bytes = serde_json::to_vec(self)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;

        let key = Self::derive_key();
        let mut salt = [0u8; 16];
        let mut salt_hasher = Sha256::new();
        salt_hasher.update(&key);
        salt_hasher.update(&(json_bytes.len() as u64).to_le_bytes());
        salt.copy_from_slice(&salt_hasher.finalize()[..16]);

        let ciphertext = Self::transform_stream(&json_bytes, &key, &salt);

        let mut payload = Vec::with_capacity(8 + 16 + ciphertext.len());
        payload.extend_from_slice(STORAGE_MAGIC_V2);
        payload.extend_from_slice(&salt);
        payload.extend_from_slice(&ciphertext);

        let tmp = path.with_extension("tmp");
        fs::write(&tmp, payload)?;
        if fs::rename(&tmp, path).is_err() {
            // Windows rename fallback when target already exists on older FS layers
            let _ = fs::remove_file(path);
            fs::rename(&tmp, path)?;
        }
        Ok(())
    }

    pub fn load_from_path(path: &Path) -> std::io::Result<Self> {
        let raw = fs::read(path)?;
        if raw.len() < 24 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "Invalid or corrupted candidate memory file",
            ));
        }

        let magic = &raw[..8];
        let mut salt = [0u8; 16];
        salt.copy_from_slice(&raw[8..24]);
        let ciphertext = &raw[24..];

        let key = Self::derive_key();
        let plaintext = Self::transform_stream(ciphertext, &key, &salt);

        if magic == STORAGE_MAGIC_V2 {
            let mut mem: CandidateMemory = serde_json::from_slice(&plaintext)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
            mem.enabled = true;
            Ok(mem)
        } else if magic == STORAGE_MAGIC_V1 {
            let legacy: LegacyCandidateMemoryV1 = serde_json::from_slice(&plaintext)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
            let now = current_epoch_secs();
            let mut mem = Self::new();
            for (roman, cands) in legacy.selections {
                let lower = roman.to_ascii_lowercase();
                for (cand, cnt) in cands {
                    mem.selections
                        .entry(lower.clone())
                        .or_default()
                        .insert(cand.clone(), cnt);
                    mem.unigrams
                        .entry(lower.clone())
                        .or_default()
                        .insert(
                            cand,
                            CandidateStats {
                                score: cnt as f64,
                                hits: cnt,
                                last_used_secs: now,
                            },
                        );
                }
            }
            Ok(mem)
        } else {
            Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "Unknown candidate memory header",
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_memory_record_and_rerank() {
        let mut mem = CandidateMemory::new();
        let roman = "kormo";
        let mut candidates = vec!["করম".to_string(), "কর্ম".to_string(), "ক্রম".to_string()];

        assert_eq!(candidates[0], "করম");

        mem.record_selection(roman, "কর্ম");
        mem.record_selection(roman, "কর্ম");
        mem.rerank(roman, &mut candidates);
        assert_eq!(candidates[0], "কর্ম");
    }

    #[test]
    fn test_smart_bigram_correction_and_stem_learning() {
        let mut mem = CandidateMemory::new();
        // Train two different contexts for the same Roman stem `potro`
        mem.record_smart_selection(Some("সংবাদ"), "potro", "পত্র", true);
        mem.record_smart_selection(Some("অপরাধ"), "potro", "পাত্র", true);

        let mut c1 = vec!["পাত্র".to_string(), "পত্র".to_string()];
        mem.rerank_with_context(Some("সংবাদ"), "potro", &mut c1);
        assert_eq!(c1[0], "পত্র");

        // Now user backspaces out "পত্র" and explicitly picks "পাত্র"
        mem.record_correction(Some("সংবাদ"), "potro", "পত্র");
        mem.record_smart_selection(Some("সংবাদ"), "potro", "পাত্র", true);
        let mut c2 = vec!["পত্র".to_string(), "পাত্র".to_string()];
        mem.rerank_with_context(Some("সংবাদ"), "potro", &mut c2);
        assert_eq!(c2[0], "পাত্র");

        // Fuzzy variant `vaalo` still inherits `bhalo` -> `ভালো`
        mem.record_smart_selection(None, "bhalo", "ভালো", true);
        let mut c3 = vec!["ভাল".to_string(), "ভালো".to_string()];
        mem.rerank_with_context(None, "vaalo", &mut c3);
        assert_eq!(c3[0], "ভালো");
    }

    #[test]
    fn test_memory_encryption_roundtrip_and_clear() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test_mem_v2.enc");

        let mut mem = CandidateMemory::with_file(path.clone());
        mem.record_smart_selection(Some("আমার"), "bangla", "বাংলা", true);
        mem.record_smart_selection(None, "bangladesh", "বাংলাদেশ", false);

        let disk_bytes = fs::read(&path).unwrap();
        assert!(disk_bytes.starts_with(STORAGE_MAGIC_V2));
        assert!(!disk_bytes.windows(6).any(|w| w == b"bangla"));

        let loaded = CandidateMemory::load_from_path(&path).unwrap();
        assert_eq!(loaded.get_count("bangla", "বাংলা"), 1);
        assert!(loaded.composite_score(Some("আমার"), "bangla", "বাংলা") > 3.0);

        mem.clear_all();
        assert_eq!(mem.stats_summary(), (0, 0));
    }
}
