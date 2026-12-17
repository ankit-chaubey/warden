// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

fn is_emoji(c: char) -> bool {
    matches!(c as u32,
        0x1F300..=0x1FAFF | 0x1F1E6..=0x1F1FF | 0x2600..=0x27BF | 0x2B50 | 0x2B55 | 0x2B1B | 0x2B1C | 0x231A..=0x231B | 0x23E9..=0x23F3 | 0x3030 | 0x303D | 0x00A9 | 0x00AE | 0x203C | 0x2049 | 0x2122)
}

pub fn count(s: &str) -> usize {
    s.chars().filter(|c| is_emoji(*c)).count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_common_emoji() {
        assert_eq!(count("hi 😀😀🔥 there"), 3);
        assert_eq!(count("❤ ⭐ ✅"), 3);
    }

    #[test]
    fn plain_text_has_none() {
        assert_eq!(count("hello, world 123 @user #tag"), 0);
        assert_eq!(count("привіт 你好"), 0);
    }

    #[test]
    fn flags_count_per_regional_indicator() {
        assert_eq!(count("🇮🇳"), 2);
    }
}
