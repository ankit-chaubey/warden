// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::ctx::Ctx;
use crate::error::Res;
use crate::rich::answer;

pub fn hash_key(text: &str) -> Option<String> {
    let rest = text.trim_start().strip_prefix('#')?;
    let key: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
    let after = rest[key.len()..].chars().next();
    (!key.is_empty() && key.chars().count() <= 32 && after.is_none_or(char::is_whitespace)).then(|| key.to_lowercase())
}

pub async fn check(c: &Ctx<'_>) -> Res<()> {
    if c.cfg.notes.is_empty() {
        return Ok(());
    }
    let Some(key) = c.msg.text().and_then(hash_key) else { return Ok(()) };
    let Some(n) = c.cfg.notes.iter().find(|n| n.key == key) else { return Ok(()) };
    if !c.app.fx_user.take(c.uid) || !c.app.fx_chat.take(c.chat) {
        return Ok(());
    }
    answer(c, &n.rich).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_hash_notes() {
        assert_eq!(hash_key("#Rules"), Some("rules".into()));
        assert_eq!(hash_key("  #faq please"), Some("faq".into()));
        assert_eq!(hash_key("#my_note\nmore"), Some("my_note".into()));
    }

    #[test]
    fn ignores_non_notes() {
        assert_eq!(hash_key("hello #faq"), None);
        assert_eq!(hash_key("#"), None);
        assert_eq!(hash_key("#faq!"), None);
        assert_eq!(hash_key(&format!("#{}", "a".repeat(40))), None);
    }
}
