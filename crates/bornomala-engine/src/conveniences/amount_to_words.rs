/// Converts numerical values into formal Bangla and English words.

const BANGLA_ONES: &[&str] = &[
    "",
    "এক",
    "দুই",
    "তিন",
    "চার",
    "পাঁচ",
    "ছয়",
    "সাত",
    "আট",
    "নয়",
    "দশ",
    "এগারো",
    "বারো",
    "তেরো",
    "চৌদ্দ",
    "পনেরো",
    "ষোলো",
    "সতেরো",
    "আঠারো",
    "উনিশ",
    "বিশ",
    "একুশ",
    "বাইশ",
    "তেইশ",
    "চব্বিশ",
    "পঁচিশ",
    "ছাব্বিশ",
    "সাতাশ",
    "আটাশ",
    "ঊনত্রিশ",
    "ত্রিশ",
    "একত্রিশ",
    "বত্রিশ",
    "তেত্রিশ",
    "চৌত্রিশ",
    "পঁয়ত্রিশ",
    "ছত্রিশ",
    "সাঁইত্রিশ",
    "আটত্রিশ",
    "ঊনচল্লিশ",
    "চল্লিশ",
    "একচল্লিশ",
    "বিয়াল্লিশ",
    "তেতাল্লিশ",
    "চুয়াল্লিশ",
    "পঁয়তাল্লিশ",
    "ছেচল্লিশ",
    "সাতচল্লিশ",
    "আটচল্লিশ",
    "ঊনপঞ্চাশ",
    "পঞ্চাশ",
    "একান্ন",
    "বায়ান্ন",
    "তিপ্পান্ন",
    "চুয়ান্ন",
    "পঞ্চান্ন",
    "ছাপ্পান্ন",
    "সাতান্ন",
    "আটান্ন",
    "ঊনষাট",
    "ষাট",
    "একষট্টি",
    "বাষট্টি",
    "তেষট্টি",
    "চৌষট্টি",
    "পঁয়ষট্টি",
    "ছেষট্টি",
    "সাতষট্টি",
    "আটষট্টি",
    "ঊনসত্তর",
    "সত্তর",
    "একাত্তর",
    "বাহাত্তর",
    "তিয়াত্তর",
    "চুয়াত্তর",
    "পঁচাত্তর",
    "ছিয়াত্তর",
    "সাতাত্তর",
    "আটাত্তর",
    "ঊনআশি",
    "আশি",
    "একাশি",
    "বিরাশি",
    "তিরাশি",
    "চুরাশি",
    "পঁচাশি",
    "ছিয়াশি",
    "সাতাশি",
    "আটাশি",
    "ঊননব্বই",
    "নব্বই",
    "একানব্বই",
    "বানব্বই",
    "তিরানব্বই",
    "চুরানব্বই",
    "পঁচানব্বই",
    "ছিয়ানব্বই",
    "সাতানব্বই",
    "আটানব্বই",
    "নিরানব্বই",
];

const ENGLISH_ONES: &[&str] = &[
    "",
    "One",
    "Two",
    "Three",
    "Four",
    "Five",
    "Six",
    "Seven",
    "Eight",
    "Nine",
    "Ten",
    "Eleven",
    "Twelve",
    "Thirteen",
    "Fourteen",
    "Fifteen",
    "Sixteen",
    "Seventeen",
    "Eighteen",
    "Nineteen",
];

const ENGLISH_TENS: &[&str] = &[
    "", "", "Twenty", "Thirty", "Forty", "Fifty", "Sixty", "Seventy", "Eighty", "Ninety",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumberScript {
    Bangla,
    English,
}

/// Detects whether numeric input uses Bengali numerals (`০-৯`) or English ASCII digits (`0-9`).
pub fn detect_number_script(input: &str) -> NumberScript {
    if input.chars().any(|c| matches!(c, '০'..='৯')) {
        NumberScript::Bangla
    } else {
        NumberScript::English
    }
}

fn format_bangla_words_internal(amount: f64, include_currency: bool) -> String {
    if amount < 0.0 {
        return format!(
            "ঋণাত্মক {}",
            format_bangla_words_internal(-amount, include_currency)
        );
    }

    let mut integer_part = amount.floor() as u64;
    let mut paisa = ((amount - integer_part as f64) * 100.0).round() as u64;
    if paisa >= 100 {
        integer_part = integer_part.saturating_add(1);
        paisa = 0;
    }

    let base = integer_to_bangla_words(integer_part);
    let mut parts = Vec::new();
    if include_currency {
        parts.push(format!("{} টাকা", base));
    } else {
        parts.push(base);
    }

    if paisa > 0 && paisa < 100 {
        let paisa_words = BANGLA_ONES[paisa as usize];
        if include_currency {
            parts.push(format!("{} পয়সা", paisa_words));
        } else {
            parts.push(format!("এবং {} পয়সা", paisa_words));
        }
    }

    if include_currency {
        format!("{} মাত্র", parts.join(" "))
    } else {
        parts.join(" ")
    }
}

fn format_english_words_internal(amount: f64, include_currency: bool) -> String {
    if amount < 0.0 {
        return format!(
            "Minus {}",
            format_english_words_internal(-amount, include_currency)
        );
    }

    let mut integer_part = amount.floor() as u64;
    let mut paisa = ((amount - integer_part as f64) * 100.0).round() as u64;
    if paisa >= 100 {
        integer_part = integer_part.saturating_add(1);
        paisa = 0;
    }

    let base = integer_to_english_words(integer_part);
    let mut parts = Vec::new();
    if include_currency {
        parts.push(format!("{} Taka", base));
    } else {
        parts.push(base);
    }

    if paisa > 0 && paisa < 100 {
        let paisa_words = number_under_100_to_english(paisa);
        parts.push(format!("and {} Paisa", paisa_words));
    }

    if include_currency {
        format!("{} Only", parts.join(" "))
    } else {
        parts.join(" ")
    }
}

/// Converts a plain number into formal Bangla words (no "টাকা মাত্র"; uses পয়সা for decimals).
pub fn number_to_bangla_words(amount: f64) -> String {
    format_bangla_words_internal(amount, false)
}

/// Converts a plain number into formal English words (no "Taka Only"; uses Paisa for decimals).
pub fn number_to_english_words(amount: f64) -> String {
    format_english_words_internal(amount, false)
}

/// Converts an amount string into words matching its input digit script (Bangla for `০-৯`, English for `0-9`)
/// without adding currency suffixes ("Taka Only" / "টাকা মাত্র").
pub fn number_to_words_auto(input: &str) -> Option<(String, NumberScript)> {
    let amount = parse_numeric_amount(input)?;
    let script = detect_number_script(input);
    let words = match script {
        NumberScript::Bangla => number_to_bangla_words(amount),
        NumberScript::English => number_to_english_words(amount),
    };
    Some((words, script))
}

/// Converts an amount to official Bangla words with Taka, Paisa, and "মাত্র" (cheque/currency format).
pub fn amount_to_bangla_words(amount: f64) -> String {
    format_bangla_words_internal(amount, true)
}

/// Converts an amount to English words with Taka, Paisa, and "Only" (cheque/currency format).
pub fn amount_to_english_words(amount: f64) -> String {
    format_english_words_internal(amount, true)
}

fn integer_to_bangla_words(n: u64) -> String {
    if n == 0 {
        return "শূন্য".to_string();
    }

    let mut result = Vec::new();

    let crore = n / 10_000_000;
    let rem_crore = n % 10_000_000;

    let lakh = rem_crore / 100_000;
    let rem_lakh = rem_crore % 100_000;

    let thousand = rem_lakh / 1_000;
    let rem_thousand = rem_lakh % 1_000;

    let hundred = rem_thousand / 100;
    let rest = rem_thousand % 100;

    if crore > 0 {
        result.push(format!("{} কোটি", integer_to_bangla_words(crore)));
    }
    if lakh > 0 {
        result.push(format!("{} লাখ", BANGLA_ONES[lakh as usize]));
    }
    if thousand > 0 {
        result.push(format!("{} হাজার", BANGLA_ONES[thousand as usize]));
    }
    if hundred > 0 {
        result.push(format!("{}শত", BANGLA_ONES[hundred as usize]));
    }
    if rest > 0 {
        result.push(BANGLA_ONES[rest as usize].to_string());
    }

    result.join(" ")
}

fn integer_to_english_words(n: u64) -> String {
    if n == 0 {
        return "Zero".to_string();
    }

    let mut parts = Vec::new();

    let crore = n / 10_000_000;
    let rem_crore = n % 10_000_000;

    let lakh = rem_crore / 100_000;
    let rem_lakh = rem_crore % 100_000;

    let thousand = rem_lakh / 1_000;
    let rem_thousand = rem_lakh % 1_000;

    let hundred = rem_thousand / 100;
    let rest = rem_thousand % 100;

    if crore > 0 {
        parts.push(format!("{} Crore", integer_to_english_words(crore)));
    }
    if lakh > 0 {
        parts.push(format!("{} Lakh", number_under_100_to_english(lakh)));
    }
    if thousand > 0 {
        parts.push(format!(
            "{} Thousand",
            number_under_100_to_english(thousand)
        ));
    }
    if hundred > 0 {
        parts.push(format!("{} Hundred", ENGLISH_ONES[hundred as usize]));
    }
    if rest > 0 {
        parts.push(number_under_100_to_english(rest));
    }

    parts.join(" ")
}

fn number_under_100_to_english(n: u64) -> String {
    if n < 20 {
        ENGLISH_ONES[n as usize].to_string()
    } else {
        let tens = n / 10;
        let units = n % 10;
        if units == 0 {
            ENGLISH_TENS[tens as usize].to_string()
        } else {
            format!(
                "{}-{}",
                ENGLISH_TENS[tens as usize], ENGLISH_ONES[units as usize]
            )
        }
    }
}

/// Parses an amount string supporting ASCII (`0-9`) or Bangla (`০-৯`) numerals and commas.
pub fn parse_numeric_amount(input: &str) -> Option<f64> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return None;
    }

    let mut ascii = String::with_capacity(trimmed.len());
    for c in trimmed.chars() {
        match c {
            '০' => ascii.push('0'),
            '১' => ascii.push('1'),
            '২' => ascii.push('2'),
            '৩' => ascii.push('3'),
            '৪' => ascii.push('4'),
            '৫' => ascii.push('5'),
            '৬' => ascii.push('6'),
            '৭' => ascii.push('7'),
            '৮' => ascii.push('8'),
            '৯' => ascii.push('9'),
            ',' | ' ' | '৳' | '।' => {}
            '0'..='9' | '.' | '-' | '+' => ascii.push(c),
            _ => return None,
        }
    }

    if ascii.is_empty() || ascii == "-" || ascii == "+" || ascii == "." {
        return None;
    }

    ascii.parse::<f64>().ok().filter(|v| v.is_finite())
}

/// Detects a trailing `<number><trigger>` sequence (e.g. `420===` or `৪২০===`) typed immediately before
/// pressing Enter, returning `(chars_to_replace, converted_words)` matching the digit script without currency words.
pub fn detect_inline_kothay_trigger(
    buffer: &str,
    trigger: &str,
    force_english: Option<bool>,
) -> Option<(usize, String)> {
    let trig = trigger.trim();
    if trig.is_empty() || !buffer.ends_with(trig) {
        return None;
    }
    let before_trig = &buffer[..buffer.len() - trig.len()];
    if before_trig.is_empty() {
        return None;
    }

    // Walk backward across valid numeric chars (ASCII/Bangla digits, '.', ',')
    let chars: Vec<(usize, char)> = before_trig.char_indices().collect();
    let mut start_idx = chars.len();
    for i in (0..chars.len()).rev() {
        let ch = chars[i].1;
        if ch.is_ascii_digit()
            || matches!(ch, '০'..='৯' | '.' | ',')
            || (ch == '-' && i + 1 < chars.len())
        {
            start_idx = i;
        } else {
            break;
        }
    }

    if start_idx == chars.len() {
        return None;
    }

    let byte_start = chars[start_idx].0;
    let num_slice = &before_trig[byte_start..];
    let amount = parse_numeric_amount(num_slice)?;

    let replace_chars = num_slice.chars().count() + trig.chars().count();
    let is_english = match force_english {
        Some(flag) => flag,
        None => detect_number_script(num_slice) == NumberScript::English,
    };
    let words = if is_english {
        number_to_english_words(amount)
    } else {
        number_to_bangla_words(amount)
    };
    Some((replace_chars, words))
}
