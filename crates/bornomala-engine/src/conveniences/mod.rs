pub mod amount_to_words;
pub mod app_profile;
pub mod autostart;
pub mod bangla_date;
pub mod calculator;
pub mod digit_converter;
pub mod fonts;
pub mod text_expander;
pub mod text_stats;

pub use amount_to_words::{
    amount_to_bangla_words, amount_to_english_words, detect_inline_kothay_trigger,
    detect_number_script, number_to_bangla_words, number_to_english_words, number_to_words_auto,
    parse_numeric_amount, NumberScript,
};
pub use app_profile::AppProfileManager;
pub use autostart::{
    AutostartManager, StartupOptions, DEFAULT_SPLASH_DURATION_MS, REGISTRY_RUN_KEY,
    REGISTRY_VALUE_NAME,
};
pub use bangla_date::{gregorian_to_bangla, BanglaDate};
pub use calculator::{
    detect_inline_calculator_trigger, evaluate_arithmetic_expression, format_calculated_result,
};
pub use digit_converter::{convert_digits, convert_digits_smart};
pub use fonts::{
    get_preloaded_fonts, FontConflictAction, FontInstallScope, PreloadedFont, PRELOADED_FONTS,
};
pub use text_expander::{SnippetEntry, TextExpander};
pub use text_stats::{compute_text_stats, TextStats};
