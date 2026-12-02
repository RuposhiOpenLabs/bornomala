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
    pub fn new(default_scheme: InputScheme) -> Self {
        let mut profiles = HashMap::new();
        // Standard defaults when enabled: modern apps default to Unicode/Phonetic; DTP apps to ANSI
        profiles.insert("notepad.exe".to_string(), InputScheme::Phonetic);
        profiles.insert("winword.exe".to_string(), InputScheme::ClassicAnsi);
        profiles.insert("excel.exe".to_string(), InputScheme::ClassicAnsi);
        profiles.insert("illustrator.exe".to_string(), InputScheme::ClassicAnsi);
        profiles.insert("photoshop.exe".to_string(), InputScheme::ClassicAnsi);
        profiles.insert("indesign.exe".to_string(), InputScheme::ClassicAnsi);

        Self {
            enabled: false, // Explicitly OFF by default per user setting
            profiles,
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

    /// Apply serialized per-app overrides (`"winword.exe" => "ansi"`, etc.).
    pub fn apply_overrides(&mut self, overrides: &HashMap<String, String>) {
        for (app, mode) in overrides {
            if let Some(scheme) = Self::parse_scheme(mode) {
                self.profiles.insert(app.trim().to_ascii_lowercase(), scheme);
            }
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
        let key = app_name.trim().to_ascii_lowercase();
        self.profiles
            .get(&key)
            .copied()
            .unwrap_or(self.default_scheme)
    }

    /// Resolve automatic focus switch target only when Per-App Mode Switching is enabled.
    pub fn resolve_on_focus(&self, app_name: &str) -> Option<InputScheme> {
        if !self.enabled {
            return None;
        }
        let key = app_name.trim().to_ascii_lowercase();
        if let Some(&explicit) = self.profiles.get(&key) {
            Some(explicit)
        } else {
            Some(self.default_scheme)
        }
    }

    /// Update preferred scheme for an application.
    pub fn set_scheme_for_app(&mut self, app_name: String, scheme: InputScheme) {
        let key = app_name.trim().to_ascii_lowercase();
        self.profiles.insert(key, scheme);
    }
}
