use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum LayoutError {
    #[error("Failed to parse layout JSON: {0}")]
    JsonError(#[from] serde_json::Error),
    #[error("Invalid layout metadata: missing or empty '{0}'")]
    InvalidMetadata(&'static str),
    #[error("Empty key mappings in layout")]
    EmptyKeys,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutMetadata {
    pub id: String,
    pub name: String,
    pub name_bn: String,
    pub output_mode: String,
    /// When true (e.g. National/Jatiya, Probhat), pre-base kars (ি, ে, ৈ) are inserted in
    /// logical Unicode order (Consonant -> Kar) instead of visual Bijoy reordering.
    #[serde(default)]
    pub logical_vowel_order: bool,
    #[serde(default)]
    pub provenance: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShortcutDefinition {
    #[serde(alias = "Alt", default)]
    pub alt: bool,
    #[serde(alias = "Ctrl", default)]
    pub ctrl: bool,
    #[serde(alias = "Shift", default)]
    pub shift: bool,
    #[serde(alias = "KeyCode")]
    pub key_code: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KeyMapEntry {
    #[serde(alias = "Normal", default)]
    pub normal: String,
    #[serde(alias = "Shift", default)]
    pub shift: String,
    #[serde(alias = "AltGr", default)]
    pub altgr: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JukEntry {
    #[serde(alias = "Seq")]
    pub seq: String,
    #[serde(alias = "Out")]
    pub out: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LayoutDefinition {
    pub metadata: LayoutMetadata,
    #[serde(default)]
    pub shortcut: Option<ShortcutDefinition>,
    pub keys: HashMap<String, KeyMapEntry>,
    #[serde(default)]
    pub juks: Vec<JukEntry>,
}

impl LayoutDefinition {
    /// Strict validation of the layout definition.
    pub fn validate(&self) -> Result<(), LayoutError> {
        if self.metadata.id.trim().is_empty() {
            return Err(LayoutError::InvalidMetadata("id"));
        }
        if self.metadata.name.trim().is_empty() {
            return Err(LayoutError::InvalidMetadata("name"));
        }
        if self.keys.is_empty() {
            return Err(LayoutError::EmptyKeys);
        }
        Ok(())
    }

    /// Load layout definition from a JSON string.
    pub fn from_json_str(json_str: &str) -> Result<Self, LayoutError> {
        let layout: Self = serde_json::from_str(json_str)?;
        layout.validate()?;
        Ok(layout)
    }

    /// Lookup character for a key code and modifier state.
    pub fn lookup(&self, key_code: u32, shift: bool, altgr: bool) -> Option<String> {
        let key_str = key_code.to_string();
        let entry = self.keys.get(&key_str)?;
        if altgr {
            if let Some(ref a) = entry.altgr {
                if !a.is_empty() {
                    return Some(a.clone());
                }
            }
        }
        if shift {
            if !entry.shift.is_empty() {
                Some(entry.shift.clone())
            } else {
                None
            }
        } else if !entry.normal.is_empty() {
            Some(entry.normal.clone())
        } else {
            None
        }
    }
}

/// Embedded default layouts.
pub static EMBEDDED_CLASSIC_UNICODE: &str =
    include_str!("../../../data/layouts/classic_unicode.json");
pub static EMBEDDED_CLASSIC_ANSI: &str = include_str!("../../../data/layouts/classic_ansi.json");
pub static EMBEDDED_UNIJOY: &str = include_str!("../../../data/layouts/unijoy.json");
pub static EMBEDDED_NATIONAL_JATIYA: &str =
    include_str!("../../../data/layouts/national_jatiya.json");
pub static EMBEDDED_PROBHAT: &str = include_str!("../../../data/layouts/probhat.json");

/// Load the default Classic Unicode layout.
pub fn load_default_unicode_layout() -> LayoutDefinition {
    LayoutDefinition::from_json_str(EMBEDDED_CLASSIC_UNICODE)
        .expect("Embedded classic_unicode.json must be valid")
}

/// Load the default Classic ANSI layout.
pub fn load_default_ansi_layout() -> LayoutDefinition {
    LayoutDefinition::from_json_str(EMBEDDED_CLASSIC_ANSI)
        .expect("Embedded classic_ansi.json must be valid")
}

/// Registry managing built-in Unicode layouts plus user-imported `.json` layouts.
pub struct LayoutRegistry;

impl LayoutRegistry {
    /// Returns `%APPDATA%\Bornomala\layouts` (or local `layouts` fallback).
    pub fn user_layouts_dir() -> PathBuf {
        if let Ok(appdata) = std::env::var("APPDATA") {
            PathBuf::from(appdata).join("Bornomala").join("layouts")
        } else {
            PathBuf::from("layouts")
        }
    }

    /// Returns all built-in Unicode layouts plus validated custom layouts in user storage.
    pub fn available_unicode_layouts() -> Vec<LayoutDefinition> {
        let mut layouts = Self::builtin_unicode_layouts();
        let dir = Self::user_layouts_dir();
        if let Ok(entries) = fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.extension().and_then(|s| s.to_str()) == Some("json") {
                    if let Ok(raw) = fs::read_to_string(&p) {
                        if let Ok(def) = LayoutDefinition::from_json_str(&raw) {
                            if def.metadata.output_mode.eq_ignore_ascii_case("unicode")
                                && !layouts.iter().any(|l| l.metadata.id == def.metadata.id)
                            {
                                layouts.push(def);
                            }
                        }
                    }
                }
            }
        }
        layouts
    }

    /// Built-in embedded Unicode layouts.
    pub fn builtin_unicode_layouts() -> Vec<LayoutDefinition> {
        let mut list = Vec::with_capacity(4);
        for raw in [
            EMBEDDED_CLASSIC_UNICODE,
            EMBEDDED_UNIJOY,
            EMBEDDED_NATIONAL_JATIYA,
            EMBEDDED_PROBHAT,
        ] {
            if let Ok(def) = LayoutDefinition::from_json_str(raw) {
                list.push(def);
            }
        }
        list
    }

    /// Resolves a Unicode layout by ID, falling back to `classic_unicode`.
    pub fn load_unicode_layout_by_id(id: &str) -> LayoutDefinition {
        let clean = id.trim();
        for def in Self::available_unicode_layouts() {
            if def.metadata.id.eq_ignore_ascii_case(clean) {
                return def;
            }
        }
        load_default_unicode_layout()
    }

    /// Validates a `.json` layout file and imports it into the user layouts directory.
    pub fn import_custom_layout(source_path: &Path) -> Result<LayoutDefinition, String> {
        let raw = fs::read_to_string(source_path)
            .map_err(|e| format!("ফাইল পড়া যায়নি: {}", e))?;
        let def = LayoutDefinition::from_json_str(&raw)
            .map_err(|e| format!("অবৈধ লেআউট JSON: {}", e))?;
        let dir = Self::user_layouts_dir();
        fs::create_dir_all(&dir)
            .map_err(|e| format!("ফোল্ডার তৈরি করা যায়নি: {}", e))?;
        let safe_id: String = def
            .metadata
            .id
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() || c == '_' || c == '-' { c } else { '_' })
            .collect();
        let dest = dir.join(format!("{}.json", safe_id));
        fs::write(&dest, raw).map_err(|e| format!("সংরক্ষণ করা যায়নি: {}", e))?;
        Ok(def)
    }
}
