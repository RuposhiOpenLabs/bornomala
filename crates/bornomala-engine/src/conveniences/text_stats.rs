/// Computes word, character, line, and sentence statistics for Bengali and English text.

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TextStats {
    pub words: usize,
    pub chars_with_spaces: usize,
    pub chars_no_spaces: usize,
    pub sentences: usize,
    pub lines: usize,
}

pub fn compute_text_stats(text: &str) -> TextStats {
    if text.is_empty() {
        return TextStats::default();
    }

    let chars_with_spaces = text.chars().count();
    let chars_no_spaces = text.chars().filter(|c| !c.is_whitespace()).count();
    let words = text.split_whitespace().count();
    let lines = text.lines().count().max(usize::from(!text.is_empty()));

    let mut sentences = 0usize;
    let mut has_segment_content = false;
    for ch in text.chars() {
        if matches!(ch, '।' | '.' | '!' | '?') {
            if has_segment_content {
                sentences += 1;
                has_segment_content = false;
            }
        } else if !ch.is_whitespace() {
            has_segment_content = true;
        }
    }
    if has_segment_content {
        sentences += 1;
    }

    TextStats {
        words,
        chars_with_spaces,
        chars_no_spaces,
        sentences,
        lines,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_text_stats_bangla_and_english() {
        let s = compute_text_stats("আমি বাংলায় গান গাই। তুমি কেমন আছ?");
        assert_eq!(s.words, 7);
        assert_eq!(s.sentences, 2);
        assert_eq!(s.lines, 1);
        assert!(s.chars_with_spaces > s.chars_no_spaces);
        assert_eq!(compute_text_stats(""), TextStats::default());
    }
}
