// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::body::read;
use super::filters::split_key;
use super::gate::need;
use crate::core::roles::Need;
use crate::ctx::Ctx;
use crate::error::{Res, user};
use crate::model::chat::Reply;
use crate::rich::answer;
use crate::util::args::head;
use crate::util::text::esc;

const MAX: usize = 100;

pub fn valid_key(k: &str) -> bool {
    !k.is_empty() && k.chars().count() <= 32 && k.chars().all(|c| c.is_alphanumeric() || c == '_')
}

pub async fn save(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Info).await?;
    let (key, tail, used) = split_key(rest);
    let key = key.trim_start_matches('#').to_string();
    if !valid_key(&key) {
        return user("Usage: /save name text, or reply to any message with /save name. Names use letters, digits and _.");
    }
    let rich = read(c, tail, 1 + used).await?;
    if c.cfg.notes.len() >= MAX && !c.cfg.notes.iter().any(|n| n.key == key) {
        return user("Too many notes.");
    }
    c.app
        .chats
        .edit(c.chat, |x| {
            x.notes.retain(|n| n.key != key);
            x.notes.push(Reply { key: key.clone(), rich });
        })
        .await?;
    c.say(format!("Saved. Get it with /get {0} or #{0}.", esc(&key))).await?;
    Ok(())
}

pub async fn get(c: &Ctx<'_>, rest: &str) -> Res<()> {
    let key = head(rest).0.trim_start_matches('#').to_lowercase();
    match c.cfg.notes.iter().find(|n| n.key == key) {
        Some(n) => answer(c, &n.rich).await,
        None if key.is_empty() => user("Usage: /get name"),
        None => user("No such note."),
    }
}

pub async fn list(c: &Ctx<'_>) -> Res<()> {
    let keys: Vec<String> = c.cfg.notes.iter().map(|n| format!("#{}", esc(&n.key))).collect();
    c.say(if keys.is_empty() { "No notes yet.".into() } else { format!("Notes: {}", keys.join(" ")) }).await?;
    Ok(())
}

pub async fn clear(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Info).await?;
    let key = head(rest).0.trim_start_matches('#').to_lowercase();
    let hit = c
        .app
        .chats
        .edit(c.chat, |x| {
            let n = x.notes.len();
            x.notes.retain(|k| k.key != key);
            n != x.notes.len()
        })
        .await?;
    c.say(if hit { "Note removed." } else { "No such note." }).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_rules() {
        assert!(valid_key("faq"));
        assert!(valid_key("my_note2"));
        assert!(!valid_key(""));
        assert!(!valid_key("a b"));
        assert!(!valid_key("a-b"));
        assert!(!valid_key(&"x".repeat(33)));
    }
}
