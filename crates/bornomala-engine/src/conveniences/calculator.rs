//! Safe inline arithmetic evaluator supporting English (`0-9`) and Bengali (`০-৯`) numerals.

use super::digit_converter::convert_digits;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Token {
    Number(f64),
    Plus,
    Minus,
    Mul,
    Div,
    Mod,
    Pow,
    LParen,
    RParen,
}

fn normalize_bangla_digit(c: char) -> char {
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
        _ => c,
    }
}

fn tokenize(expr: &str) -> Option<(Vec<Token>, bool)> {
    let mut tokens = Vec::new();
    let mut has_bangla_digit = false;
    let chars: Vec<char> = expr.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        let ch = chars[i];
        if ch.is_whitespace() || ch == ',' {
            i += 1;
            continue;
        }
        if matches!(ch, '০'..='৯') || ch.is_ascii_digit() || ch == '.' {
            let start = i;
            let mut dot_seen = false;
            let mut buf = String::new();
            while i < chars.len() {
                let c = chars[i];
                if matches!(c, '০'..='৯') {
                    has_bangla_digit = true;
                    buf.push(normalize_bangla_digit(c));
                } else if c.is_ascii_digit() {
                    buf.push(c);
                } else if c == '.' {
                    if dot_seen {
                        return None;
                    }
                    dot_seen = true;
                    buf.push('.');
                } else if c == ',' {
                    // Thousand separator inside number
                } else {
                    break;
                }
                i += 1;
            }
            if i == start || buf == "." {
                return None;
            }
            let val: f64 = buf.parse().ok()?;
            if !val.is_finite() {
                return None;
            }
            tokens.push(Token::Number(val));
            continue;
        }

        let tok = match ch {
            '+' => Token::Plus,
            '-' | '−' => Token::Minus,
            '*' | '×' => Token::Mul,
            '/' | '÷' => Token::Div,
            '%' => Token::Mod,
            '^' => Token::Pow,
            '(' => Token::LParen,
            ')' => Token::RParen,
            _ => return None,
        };
        tokens.push(tok);
        i += 1;
    }

    if tokens.is_empty() {
        return None;
    }
    Some((tokens, has_bangla_digit))
}

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
    binary_ops: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<Token> {
        self.tokens.get(self.pos).copied()
    }

    fn parse_expr(&mut self) -> Option<f64> {
        let mut lhs = self.parse_term()?;
        while let Some(tok) = self.peek() {
            match tok {
                Token::Plus => {
                    self.pos += 1;
                    self.binary_ops += 1;
                    lhs += self.parse_term()?;
                }
                Token::Minus => {
                    self.pos += 1;
                    self.binary_ops += 1;
                    lhs -= self.parse_term()?;
                }
                _ => break,
            }
            if !lhs.is_finite() {
                return None;
            }
        }
        Some(lhs)
    }

    fn parse_term(&mut self) -> Option<f64> {
        let mut lhs = self.parse_power()?;
        while let Some(tok) = self.peek() {
            match tok {
                Token::Mul => {
                    self.pos += 1;
                    self.binary_ops += 1;
                    lhs *= self.parse_power()?;
                }
                Token::Div => {
                    self.pos += 1;
                    self.binary_ops += 1;
                    let rhs = self.parse_power()?;
                    if rhs == 0.0 {
                        return None;
                    }
                    lhs /= rhs;
                }
                Token::Mod => {
                    self.pos += 1;
                    self.binary_ops += 1;
                    let rhs = self.parse_power()?;
                    if rhs == 0.0 {
                        return None;
                    }
                    lhs %= rhs;
                }
                _ => break,
            }
            if !lhs.is_finite() {
                return None;
            }
        }
        Some(lhs)
    }

    fn parse_power(&mut self) -> Option<f64> {
        let base = self.parse_unary()?;
        if self.peek() == Some(Token::Pow) {
            self.pos += 1;
            self.binary_ops += 1;
            let exp = self.parse_power()?;
            let res = base.powf(exp);
            if res.is_finite() {
                Some(res)
            } else {
                None
            }
        } else {
            Some(base)
        }
    }

    fn parse_unary(&mut self) -> Option<f64> {
        match self.peek() {
            Some(Token::Plus) => {
                self.pos += 1;
                self.parse_unary()
            }
            Some(Token::Minus) => {
                self.pos += 1;
                Some(-self.parse_unary()?)
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_primary(&mut self) -> Option<f64> {
        match self.peek() {
            Some(Token::Number(n)) => {
                self.pos += 1;
                Some(n)
            }
            Some(Token::LParen) => {
                self.pos += 1;
                let inner = self.parse_expr()?;
                if self.peek() != Some(Token::RParen) {
                    return None;
                }
                self.pos += 1;
                Some(inner)
            }
            _ => None,
        }
    }
}

/// Evaluates an arithmetic expression if it contains at least one operator (`+ - * / % ^`).
/// Plain standalone numbers (e.g. `452`) return `None` so single `=` does not unexpectedly rewrite IDs or codes.
pub fn evaluate_arithmetic_expression(expr: &str) -> Option<(f64, bool)> {
    let (tokens, used_bangla) = tokenize(expr)?;
    let mut parser = Parser {
        tokens: &tokens,
        pos: 0,
        binary_ops: 0,
    };
    let val = parser.parse_expr()?;
    if parser.pos != tokens.len() || parser.binary_ops == 0 || !val.is_finite() {
        return None;
    }
    Some((val, used_bangla))
}

/// Formats a numeric calculation result cleanly without scientific noise or trailing `.0`.
pub fn format_calculated_result(val: f64, bangla_digits: bool) -> String {
    let clean = if val.abs() < 1e-12 { 0.0 } else { val };
    let formatted = if (clean - clean.round()).abs() < 1e-9 && clean.abs() < 1e15 {
        format!("{}", clean.round() as i64)
    } else {
        let s = format!("{:.6}", clean);
        let trimmed = s.trim_end_matches('0').trim_end_matches('.');
        if trimmed == "-0" {
            "0".to_string()
        } else {
            trimmed.to_string()
        }
    };

    if bangla_digits {
        convert_digits(&formatted, true)
    } else {
        formatted
    }
}

fn is_calc_expr_char(c: char) -> bool {
    c.is_ascii_digit()
        || matches!(c, '০'..='৯')
        || matches!(
            c,
            '.' | ',' | '+' | '-' | '−' | '*' | '×' | '/' | '÷' | '%' | '^' | '(' | ')' | ' '
        )
}

/// Detects a trailing `<math_expr><trigger>` (default `<expr>=`) immediately before pressing Enter,
/// ignoring repeated `==` / `===` comparisons or plain numbers without arithmetic operators.
pub fn detect_inline_calculator_trigger(buffer: &str, trigger: &str) -> Option<(usize, String)> {
    let trig = trigger.trim();
    if trig.is_empty() || !buffer.ends_with(trig) {
        return None;
    }

    let before_trig = &buffer[..buffer.len() - trig.len()];
    if before_trig.is_empty() {
        return None;
    }

    // Do not intercept repeated '=' sequences such as `==` or `===` used in code/prose.
    if trig == "=" && before_trig.ends_with('=') {
        return None;
    }

    let chars: Vec<(usize, char)> = before_trig.char_indices().collect();
    let mut start_idx = chars.len();
    for i in (0..chars.len()).rev() {
        if is_calc_expr_char(chars[i].1) {
            start_idx = i;
        } else {
            break;
        }
    }

    while start_idx < chars.len() && chars[start_idx].1 == ' ' {
        start_idx += 1;
    }
    if start_idx >= chars.len() {
        return None;
    }

    let byte_start = chars[start_idx].0;
    let raw_expr = &before_trig[byte_start..];
    let (val, used_bangla) = evaluate_arithmetic_expression(raw_expr)?;
    let replace_chars = raw_expr.chars().count() + trig.chars().count();
    let out = format_calculated_result(val, used_bangla);
    Some((replace_chars, out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_calculator_expressions_english_and_bangla() {
        assert_eq!(
            detect_inline_calculator_trigger("125*8=", "="),
            Some((6, "1000".to_string()))
        );
        assert_eq!(
            detect_inline_calculator_trigger("Total is 420+80=", "="),
            Some((7, "500".to_string()))
        );
        assert_eq!(
            detect_inline_calculator_trigger("৪২০+৮০=", "="),
            Some((7, "৫০০".to_string()))
        );
        assert_eq!(
            detect_inline_calculator_trigger("(10+5)*2/3=", "="),
            Some((11, "10".to_string()))
        );
        // Must not trigger on plain numbers or '==='
        assert!(detect_inline_calculator_trigger("452=", "=").is_none());
        assert!(detect_inline_calculator_trigger("452===", "=").is_none());
        assert!(detect_inline_calculator_trigger("10/0=", "=").is_none());
    }
}
