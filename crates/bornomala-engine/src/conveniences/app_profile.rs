use crate::events::InputScheme;
use std::collections::HashMap;

/// Tracks and remembers last used typing scheme per application executable name or window title.
/// Disabled (`enabled = false`) by default until the user turns on Per-App Auto Switching in Settings.
#[derive(Debug, Clone)]
pub struct AppProfileManager {
    enabled: bool,
    profiles: HashMap<String, InputScheme>,
    default_scheme: InputScheme,
}

impl Default for AppProfileManager {
    fn default() -> Self {
        Self::new(InputScheme::ClassicUnicode)
    }
}

impl AppProfileManager {
    fn normalize_app_key(app_name: &str) -> String {
        let trimmed = app_name.trim();
        let base = trimmed
            .rsplit(['\\', '/'])
            .next()
            .unwrap_or(trimmed)
            .trim();
        base.to_ascii_lowercase()
    }

    fn default_profiles() -> HashMap<String, InputScheme> {
        let mut profiles = HashMap::new();
        // Standard defaults when enabled: modern apps default to Unicode/Phonetic; DTP apps to ANSI
        profiles.insert("notepad.exe".to_string(), InputScheme::Phonetic);
        profiles.insert("winword.exe".to_string(), InputScheme::ClassicAnsi);
        profiles.insert("excel.exe".to_string(), InputScheme::ClassicAnsi);
        profiles.insert("illustrator.exe".to_string(), InputScheme::ClassicAnsi);
        profiles.insert("photoshop.exe".to_string(), InputScheme::ClassicAnsi);
        profiles.insert("indesign.exe".to_string(), InputScheme::ClassicAnsi);
        profiles
    }

    pub fn new(default_scheme: InputScheme) -> Self {
        Self {
            enabled: false, // Explicitly OFF by default per user setting
            profiles: Self::default_profiles(),
            default_scheme,
        }
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    pub fn profiles(&self) -> &HashMap<String, InputScheme> {
        &self.profiles
    }

    pub fn set_default_scheme(&mut self, scheme: InputScheme) {
        self.default_scheme = scheme;
    }

    /// Rebuilds per-app profiles from built-in defaults plus serialized overrides
    /// (`"winword.exe" => "ansi"`, etc.), clearing any overrides removed by the user.
    pub fn apply_overrides(&mut self, overrides: &HashMap<String, String>) {
        self.profiles = Self::default_profiles();
        for (app, mode) in overrides {
            let key = Self::normalize_app_key(app);
            if key.is_empty() {
                continue;
            }
            if let Some(scheme) = Self::parse_scheme(mode) {
                self.profiles.insert(key, scheme);
            }
        }
    }

    fn lookup_explicit_profile(&self, app_name: &str) -> Option<InputScheme> {
        let key = Self::normalize_app_key(app_name);
        if key.is_empty() {
            return None;
        }
        if let Some(&explicit) = self.profiles.get(&key) {
            return Some(explicit);
        }
        if let Some(stem) = key.strip_suffix(".exe") {
            self.profiles.get(stem).copied()
        } else {
            let with_exe = format!("{key}.exe");
            self.profiles.get(&with_exe).copied()
        }
    }

    pub fn parse_scheme(mode: &str) -> Option<InputScheme> {
        match mode.trim().to_ascii_lowercase().as_str() {
            "phonetic" => Some(InputScheme::Phonetic),
            "unicode" | "classic_unicode" => Some(InputScheme::ClassicUnicode),
            "ansi" | "classic_ansi" => Some(InputScheme::ClassicAnsi),
            "english" | "passthrough" => Some(InputScheme::PassThrough),
            _ => None,
        }
    }

    /// Retrieve the preferred scheme for an application.
    pub fn get_scheme_for_app(&self, app_name: &str) -> InputScheme {
        self.lookup_explicit_profile(app_name)
            .unwrap_or(self.default_scheme)
    }

    /// Resolve automatic focus switch target only when Per-App Mode Switching is enabled.
    pub fn resolve_on_focus(&self, app_name: &str) -> Option<InputScheme> {
        if !self.enabled {
            return None;
        }
        Some(self.get_scheme_for_app(app_name))
    }

    /// Update preferred scheme for an application (used both for explicit rules and in-session remembering).
    pub fn set_scheme_for_app(&mut self, app_name: String, scheme: InputScheme) {
        let key = Self::normalize_app_key(&app_name);
        if !key.is_empty() {
            self.profiles.insert(key, scheme);
        }
    }
}
