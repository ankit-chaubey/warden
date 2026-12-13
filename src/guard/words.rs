// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::ctx::Ctx;
use crate::error::Res;

fn word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

pub fn hit(text: &str, entry: &str) -> bool {
    let lead = entry.starts_with('*');
    let tail = entry.ends_with('*');
    let core = entry.trim_matches('*');
    if core.is_empty() {
        return false;
    }
    let mut from = 0;
    while let Some(i) = text[from..].find(core) {
        let s = from + i;
        let e = s + core.len();
        let left = lead || text[..s].chars().next_back().is_none_or(|c| !word(c));
        let right = tail || text[e..].chars().next().is_none_or(|c| !word(c));
        if left && right {
            return true;
        }
        from = s + text[s..].chars().next().map_or(1, char::len_utf8);
    }
    false
}

pub fn any(text: &str, entries: &[String]) -> bool {
    let t = text.to_lowercase();
    entries.iter().any(|w| hit(&t, w))
}

pub async fn check(c: &Ctx<'_>) -> Res<bool> {
    if c.cfg.words.is_empty() {
        return Ok(false);
    }
    let Some(text) = c.msg.text() else { return Ok(false) };
    if !any(text, &c.cfg.words) || c.exempt().await {
        return Ok(false);
    }
    c.wipe().await.ok();
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_word_only() {
        assert!(hit("buy now", "buy"));
        assert!(!hit("buyer beware", "buy"));
        assert!(!hit("rebuy", "buy"));
    }

    #[test]
    fn wildcards() {
        assert!(hit("buyer beware", "buy*"));
        assert!(hit("rebuy", "*buy"));
        assert!(hit("rebuyer", "*buy*"));
    }

    #[test]
    fn punctuation_is_boundary() {
        assert!(hit("spam, spam!", "spam"));
        assert!(hit("(spam)", "spam"));
    }

    #[test]
    fn unicode_words() {
        assert!(hit("це спам тут", "спам"));
        assert!(!hit("спамер", "спам"));
    }

    #[test]
    fn finds_later_occurrence() {
        assert!(hit("rebuy buy", "buy"));
    }

    #[test]
    fn empty_entry_never_hits() {
        assert!(!hit("anything", "**"));
    }

    #[test]
    fn case_insensitive_any() {
        assert!(any("FREE Money", &["money".to_string()]));
    }
}
