//! Bornomala Application Configuration & User Preferences
//!
//! Handles persistent user settings, startup preferences, custom keyboard shortcuts,
//! and phonetic typing rules.
//!
//! Stored in `%APPDATA%\Bornomala\settings.json`.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub const DEFAULT_CONFIG_FILE: &str = "settings.json";

fn default_true() -> bool {
    true
}

fn default_false() -> bool {
    false
}

fn default_unicode_layout() -> String {
    "classic_unicode".to_string()
}

fn default_theme_mode() -> String {
    "light".to_string()
}

fn default_kothay_trigger() -> String {
    "===".to_string()
}

fn default_calc_trigger() -> String {
    "=".to_string()
}

fn default_hotkey_inline_convert() -> String {
    "Ctrl+Alt+R".to_string()
}

fn default_hotkey_kothay_inline() -> String {
    "Ctrl+Alt+W".to_string()
}

fn default_hotkey_snippet_picker() -> String {
    "Ctrl+;".to_string()
}

fn default_hotkey_banglish_convert() -> String {
    "Ctrl+Alt+P".to_string()
}

fn default_hotkey_digit_convert() -> String {
    "Ctrl+Alt+D".to_string()
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct CustomRule {
    pub trigger: String,
    pub replacement: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AppConfig {
    // ------------------------------------------------------------------------
    // 1. General & Startup
    // ------------------------------------------------------------------------
    /// If true, the app starts minimized in the Windows system tray without showing the top toolbar.
    pub toolbar_minimized: bool,

    /// Whether Bornomala should automatically run on Windows logon.
    pub launch_on_startup: bool,

    /// Whether to display the authentic startup splash screen on launch.
    pub show_splash_screen: bool,

    /// Default typing mode when Bornomala launches:
    /// "english" (default), "unicode", "ansi", "phonetic"
    pub default_mode: String,

    /// Per-application automatic mode switching (default: false / OFF)
    #[serde(default = "default_false")]
    pub per_app_mode_switching: bool,

    /// Optional per-application mode overrides (`"winword.exe" -> "ansi"`)
    #[serde(default)]
    pub app_profile_overrides: HashMap<String, String>,

    // ------------------------------------------------------------------------
    // 2. Hotkeys & Shortcuts
    // ------------------------------------------------------------------------
    pub hotkey_phonetic: String,
    pub hotkey_unicode: String,
    pub hotkey_ansi: String,
    pub hotkey_english: String,
    pub hotkey_converter: String,

    #[serde(default = "default_hotkey_inline_convert")]
    pub hotkey_inline_convert: String,

    #[serde(default = "default_hotkey_kothay_inline")]
    pub hotkey_kothay_inline: String,

    #[serde(default = "default_hotkey_snippet_picker")]
    pub hotkey_snippet_picker: String,

    #[serde(default = "default_hotkey_banglish_convert")]
    pub hotkey_banglish_convert: String,

    #[serde(default = "default_hotkey_digit_convert")]
    pub hotkey_digit_convert: String,

    // ------------------------------------------------------------------------
    // 3. Typing Rules & Features
    // ------------------------------------------------------------------------
    /// Automatically convert period `.` to Bangla Dari `।` in Bangla modes
    pub auto_dari: bool,

    /// Smart consonant conjunct handling (auto-juktoborno)
    pub smart_juktoborno: bool,

    /// Word suggestions
    pub enable_suggestions: bool,

    /// Smart Beyond-Avro misspelling & alias suggestions (e.g. "gyan" -> "জ্ঞান")
    #[serde(default = "default_true")]
    pub enable_aliases: bool,

    /// Use Bangla numerals (০-৯) in Bangla typing modes (true by default; false keeps 0-9)
    #[serde(default = "default_true")]
    pub bangla_digits: bool,

    /// Delete entire conjunct cluster on single Backspace in fixed Unicode layouts
    #[serde(default = "default_false")]
    pub atomic_backspace: bool,

    /// Active Unicode keyboard layout ID (`classic_unicode`, `unijoy`, `national_jatiya`, `probhat`, or custom)
    #[serde(default = "default_unicode_layout")]
    pub active_unicode_layout: String,

    /// Inline Number-to-Kothay suffix trigger followed by Enter (e.g. `1250===` + Enter)
    #[serde(default = "default_kothay_trigger")]
    pub kothay_inline_trigger: String,

    /// Enable inline quick calculator macro (`<expr>=` + Enter, e.g. `125*8=` + Enter)
    #[serde(default = "default_true")]
    pub enable_inline_calculator: bool,

    /// Inline calculator trigger character/sequence (default `"="`)
    #[serde(default = "default_calc_trigger")]
    pub calculator_inline_trigger: String,

    /// Enable adaptive Smart Phonetic Word Learning across sessions
    #[serde(default = "default_true")]
    pub enable_smart_learning: bool,

    /// Display brief floating OSD toast when switching input modes via shortcut
    #[serde(default = "default_true")]
    pub show_mode_switch_osd: bool,

    /// User-defined abbreviation expansion rules
    pub custom_rules: Vec<CustomRule>,

    /// User-defined Office/Government snippet triggers (`;mytag` -> `"..."`)
    #[serde(default)]
    pub custom_snippets: HashMap<String, String>,

    // ------------------------------------------------------------------------
    // 4. Appearance & Updates
    // ------------------------------------------------------------------------
    /// UI theme mode: "light" (default Desi parchment), "dark", or "high_contrast"
    #[serde(default = "default_theme_mode")]
    pub theme_mode: String,

    pub auto_check_updates: bool,

    /// Last version whose post-update Changelog screen was shown to the user
    #[serde(default)]
    pub last_seen_version: Option<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            toolbar_minimized: false,
            launch_on_startup: true,
            show_splash_screen: true,
            default_mode: "english".to_string(),
            per_app_mode_switching: false,
            app_profile_overrides: HashMap::new(),

            hotkey_phonetic: "F12".to_string(),
            hotkey_unicode: "Ctrl+Alt+V".to_string(),
            hotkey_ansi: "Ctrl+Alt+B".to_string(),
            hotkey_english: "Ctrl+Alt+E".to_string(),
            hotkey_converter: "Ctrl+Alt+C".to_string(),
            hotkey_inline_convert: default_hotkey_inline_convert(),
            hotkey_kothay_inline: default_hotkey_kothay_inline(),
            hotkey_snippet_picker: default_hotkey_snippet_picker(),
            hotkey_banglish_convert: default_hotkey_banglish_convert(),
            hotkey_digit_convert: default_hotkey_digit_convert(),

            auto_dari: true,
            smart_juktoborno: true,
            enable_suggestions: true,
            enable_aliases: true,
            bangla_digits: true,
            atomic_backspace: false,
            active_unicode_layout: default_unicode_layout(),
            kothay_inline_trigger: default_kothay_trigger(),
            enable_inline_calculator: true,
            calculator_inline_trigger: default_calc_trigger(),
            enable_smart_learning: true,
            show_mode_switch_osd: true,
            custom_rules: vec![
                CustomRule {
                    trigger: "bng".to_string(),
                    replacement: "বাংলাদেশ".to_string(),
                    enabled: true,
                },
                CustomRule {
                    trigger: "dhaka".to_string(),
                    replacement: "ঢাকা".to_string(),
                    enabled: true,
                },
            ],
            custom_snippets: HashMap::new(),

            theme_mode: default_theme_mode(),
            auto_check_updates: true,
            last_seen_version: None,
        }
    }
}

impl AppConfig {
    /// Returns the default path `%APPDATA%\Bornomala\settings.json` on Windows.
    pub fn default_path() -> PathBuf {
        if let Ok(appdata) = std::env::var("APPDATA") {
            PathBuf::from(appdata)
                .join("Bornomala")
                .join(DEFAULT_CONFIG_FILE)
        } else {
            PathBuf::from(DEFAULT_CONFIG_FILE)
        }
    }

    /// Loads configuration from default file, or creates defaults if not found.
    pub fn load() -> Self {
        Self::load_from(&Self::default_path())
    }

    /// Loads configuration from a specified path.
    pub fn load_from(path: &Path) -> Self {
        if let Ok(content) = fs::read_to_string(path) {
            if let Ok(cfg) = serde_json::from_str::<AppConfig>(&content) {
                return cfg;
            }
        }
        Self::default()
    }

    /// Saves configuration to the default path.
    pub fn save(&self) -> Result<(), io::Error> {
        Self::save_to(self, &Self::default_path())
    }

    /// Saves configuration to a specified path.
    pub fn save_to(&self, path: &Path) -> Result<(), io::Error> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string_pretty(self)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        fs::write(path, json)
    }

    /// Determines whether the one-time Post-Update Changelog window should open.
    pub fn should_show_post_update_changelog(
        &self,
        current_version: &str,
        config_existed: bool,
        post_update_flag: bool,
    ) -> bool {
        if self.last_seen_version.as_deref() == Some(current_version) {
            return false;
        }
        post_update_flag || config_existed
    }

    /// Marks the given version's changelog as seen so it is never shown again for this release.
    pub fn mark_changelog_seen(&mut self, current_version: &str) {
        self.last_seen_version = Some(current_version.to_string());
    }

    /// Updates Windows Registry run key for auto-start.
    pub fn apply_autostart_registry(&self) {
        #[cfg(target_os = "windows")]
        {
            let exe_path = if let Ok(cur) = std::env::current_exe() {
                cur.to_string_lossy().to_string()
            } else {
                r"C:\Program Files\Bornomala\bornomala.exe".to_string()
            };

            if self.launch_on_startup {
                let cmd_arg = if self.toolbar_minimized {
                    format!("\"{}\" --startup --tray", exe_path)
                } else {
                    format!("\"{}\" --startup", exe_path)
                };
                let _ = std::process::Command::new("reg")
                    .args([
                        "add",
                        r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                        "/v",
                        "Bornomala",
                        "/t",
                        "REG_SZ",
                        "/d",
                        &cmd_arg,
                        "/f",
                    ])
                    .status();
            } else {
                let _ = std::process::Command::new("reg")
                    .args([
                        "delete",
                        r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run",
                        "/v",
                        "Bornomala",
                        "/f",
                    ])
                    .status();
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn test_app_config_defaults_and_roundtrip() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("test_settings.json");

        let mut config = AppConfig::default();
        assert_eq!(config.default_mode, "english");
        assert!(!config.toolbar_minimized);
        assert!(config.launch_on_startup);
        assert!(config.show_splash_screen);

        config.toolbar_minimized = true;
        config.default_mode = "phonetic".to_string();
        config.custom_rules.push(CustomRule {
            trigger: "joy".to_string(),
            replacement: "জয় বাংলা".to_string(),
            enabled: true,
        });

        config.save_to(&path).unwrap();

        let loaded = AppConfig::load_from(&path);
        assert!(loaded.toolbar_minimized);
        assert!(!loaded.per_app_mode_switching);
        assert!(loaded.bangla_digits);
        assert!(!loaded.atomic_backspace);
        assert_eq!(loaded.default_mode, "phonetic");
        assert_eq!(loaded.active_unicode_layout, "classic_unicode");
        assert_eq!(loaded.theme_mode, "light");
        assert_eq!(loaded.kothay_inline_trigger, "===");
        assert_eq!(loaded.custom_rules.len(), 3);
        assert_eq!(loaded.custom_rules[2].replacement, "জয় বাংলা");
    }

    #[test]
    fn test_legacy_config_compatibility_and_changelog_once() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("legacy_v101.json");
        let legacy_json = r#"{
            "toolbar_minimized": false,
            "launch_on_startup": true,
            "show_splash_screen": true,
            "default_mode": "english",
            "hotkey_phonetic": "F12",
            "hotkey_unicode": "Ctrl+Alt+V",
            "hotkey_ansi": "Ctrl+Alt+B",
            "hotkey_english": "Ctrl+Alt+E",
            "hotkey_converter": "Ctrl+Alt+C",
            "auto_dari": true,
            "smart_juktoborno": true,
            "enable_suggestions": true,
            "custom_rules": [],
            "auto_check_updates": true
        }"#;
        fs::write(&path, legacy_json).unwrap();

        let mut loaded = AppConfig::load_from(&path);
        // Must preserve Per-App Switching as OFF by default
        assert!(!loaded.per_app_mode_switching);
        assert!(loaded.bangla_digits);
        assert!(!loaded.atomic_backspace);
        assert!(loaded.last_seen_version.is_none());

        // Existing install upgrading from v1.0.1 -> v1.1.0 shows changelog ONCE
        assert!(loaded.should_show_post_update_changelog("1.1.0", true, false));
        loaded.mark_changelog_seen("1.1.0");
        assert!(!loaded.should_show_post_update_changelog("1.1.0", true, true));

        // Fresh install without upgrade flag does NOT nag
        let fresh = AppConfig::default();
        assert!(!fresh.should_show_post_update_changelog("1.1.0", false, false));
        assert!(fresh.should_show_post_update_changelog("1.1.0", false, true));
    }
}
