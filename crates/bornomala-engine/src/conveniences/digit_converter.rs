/// Converts between English (ASCII) digits and Bangla numerals.

pub fn convert_digits(text: &str, to_bangla: bool) -> String {
    text.chars()
        .map(|c| {
            if to_bangla {
                match c {
                    '0' => '০',
                    '1' => '১',
                    '2' => '২',
                    '3' => '৩',
                    '4' => '৪',
                    '5' => '৫',
                    '6' => '৬',
                    '7' => '৭',
                    '8' => '৮',
                    '9' => '৯',
                    other => other,
                }
            } else {
                match c {
                    '০' => '0',
                    '১' => '1',
                    '২' => '2',
                    '৩' => '3',
                    '৪' => '4',
                    '৫' => '5',
                    '৬' => '6',
                    '৭' => '7',
                    '৮' => '8',
                    '৯' => '9',
                    other => other,
                }
            }
        })
        .collect()
}

/// Automatically detects whether `text` contains Bangla numerals (`০-৯`) and toggles script:
/// - Contains Bangla digits (`০-৯`) -> converts to ASCII (`0-9`)
/// - Otherwise -> converts ASCII digits (`0-9`) to Bangla (`০-৯`)
pub fn convert_digits_smart(text: &str) -> String {
    let has_bangla = text.chars().any(|c| matches!(c, '০'..='৯'));
    convert_digits(text, !has_bangla)
}
