// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::body::read;
use super::gate::need;
use crate::core::roles::Need;
use crate::ctx::Ctx;
use crate::error::{Res, user};
use crate::model::chat::Reply;
use crate::util::args::{head, words};
use crate::util::text::esc;

const MAX_REPLIES: usize = 100;
const MAX_WORDS: usize = 300;

pub fn split_key(rest: &str) -> (String, &str, usize) {
    let r = rest.trim_start();
    if let Some(body) = r.strip_prefix('"') {
        if let Some(end) = body.find('"') {
            let raw = &r[..end + 2];
            return (body[..end].trim().to_lowercase(), r[end + 2..].trim_start(), raw.split_whitespace().count());
        }
    }
    let (k, t) = head(r);
    (k.to_lowercase(), t, 1)
}

pub async fn add(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Del).await?;
    let (key, tail, used) = split_key(rest);
    if key.is_empty() || key.chars().count() > 64 {
        return user("Usage: /filter text reply, /filter \"two words\" reply, or reply to any message with /filter text.");
    }
    let rich = read(c, tail, 1 + used).await?;
    let full = c.cfg.replies.len() >= MAX_REPLIES && !c.cfg.replies.iter().any(|r| r.key == key);
    if full {
        return user("Too many filters.");
    }
    c.app
        .chats
        .edit(c.chat, |x| {
            x.replies.retain(|r| r.key != key);
            x.replies.push(Reply { key: key.clone(), rich });
        })
        .await?;
    c.say(format!("Filter <code>{}</code> saved.", esc(&key))).await?;
    Ok(())
}

pub async fn stop(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Del).await?;
    let key = split_key(rest).0;
    let hit = c
        .app
        .chats
        .edit(c.chat, |x| {
            let n = x.replies.len();
            x.replies.retain(|r| r.key != key);
            n != x.replies.len()
        })
        .await?;
    c.say(if hit { "Filter removed." } else { "No such filter." }).await?;
    Ok(())
}

pub async fn list(c: &Ctx<'_>) -> Res<()> {
    need(c, Need::Any).await?;
    let keys: Vec<String> = c.cfg.replies.iter().map(|r| format!("<code>{}</code>", esc(&r.key))).collect();
    c.say(if keys.is_empty() { "No filters.".into() } else { format!("Filters: {}", keys.join(", ")) }).await?;
    Ok(())
}

pub async fn black(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Del).await?;
    let new: Vec<String> = words(rest).into_iter().map(str::to_lowercase).filter(|w| w.chars().count() <= 40).collect();
    if new.is_empty() {
        return user("Usage: /blacklist word other*word *part*");
    }
    let total = c
        .app
        .chats
        .edit(c.chat, |x| {
            for w in new {
                if x.words.len() < MAX_WORDS && !x.words.contains(&w) {
                    x.words.push(w);
                }
            }
            x.words.len()
        })
        .await?;
    c.say(format!("Blacklist has {total} entries.")).await?;
    Ok(())
}

pub async fn unblack(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Del).await?;
    let gone: Vec<String> = words(rest).into_iter().map(str::to_lowercase).collect();
    c.app.chats.edit(c.chat, |x| x.words.retain(|w| !gone.contains(w))).await?;
    c.say("Updated.").await?;
    Ok(())
}

pub async fn blacklists(c: &Ctx<'_>) -> Res<()> {
    need(c, Need::Any).await?;
    let l: Vec<String> = c.cfg.words.iter().map(|w| format!("<code>{}</code>", esc(w))).collect();
    c.say(if l.is_empty() { "Blacklist is empty.".into() } else { l.join(" ") }).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_key() {
        assert_eq!(split_key("Hello there friend"), ("hello".into(), "there friend", 1));
        assert_eq!(split_key("hello"), ("hello".into(), "", 1));
    }

    #[test]
    fn quoted_key() {
        assert_eq!(split_key("\"Good Morning\" hi all"), ("good morning".into(), "hi all", 2));
        assert_eq!(split_key("\"x\""), ("x".into(), "", 1));
    }

    #[test]
    fn unclosed_quote_falls_back() {
        assert_eq!(split_key("\"abc def").0, "\"abc");
    }
}
