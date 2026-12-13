// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

pub fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            _ => o.push(c),
        }
    }
    o
}

pub fn unesc(s: &str) -> String {
    s.replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&amp;", "&")
}

pub fn plain(s: &str) -> String {
    s.chars()
        .filter(|c| !matches!(c, '[' | ']' | '(' | ')' | '`' | '*' | '_' | '~' | '\\' | '<' | '>'))
        .collect()
}

pub fn cut(s: &str, max: usize) -> String {
    s.chars().take(max).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_roundtrip() {
        let raw = "a<b>&\"c\"";
        assert_eq!(unesc(&esc(raw)), raw);
    }

    #[test]
    fn plain_strips_markup() {
        assert_eq!(plain("a[b](c)*_`"), "abc");
    }

    #[test]
    fn cut_is_char_safe() {
        assert_eq!(cut("héllo", 2), "hé");
    }
}

pub fn utf16_slice(s: &str, off: usize, len: usize) -> String {
    let units: Vec<u16> = s.encode_utf16().collect();
    let end = (off + len).min(units.len());
    if off >= end {
        return String::new();
    }
    String::from_utf16_lossy(&units[off..end])
}

#[cfg(test)]
mod utf16_tests {
    use super::*;

    #[test]
    fn slices_by_utf16_units() {
        let s = "😀 t.me/x";
        assert_eq!(utf16_slice(s, 3, 6), "t.me/x");
    }

    #[test]
    fn out_of_range_is_empty() {
        assert_eq!(utf16_slice("abc", 5, 2), "");
    }
}
