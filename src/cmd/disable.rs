// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::gate::need;
use crate::core::roles::Need;
use crate::ctx::Ctx;
use crate::error::{Res, user};
use crate::util::args::words;

const KEEP: [&str; 7] = ["disable", "enable", "disabled", "help", "start", "settings", "connect"];
const MAX: usize = 50;

pub fn names(rest: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for w in words(rest) {
        let n = w.trim_start_matches('/').to_lowercase();
        let ok = !n.is_empty() && n.len() <= 32 && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
        if ok && !out.contains(&n) {
            out.push(n);
        }
    }
    out
}

pub async fn disable(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Info).await?;
    let list: Vec<String> = names(rest).into_iter().filter(|n| !KEEP.contains(&n.as_str())).collect();
    if list.is_empty() {
        return user("Usage: /disable report id staff. These stay on: disable, enable, help, settings.");
    }
    let total = c
        .app
        .chats
        .edit(c.chat, |x| {
            for n in list {
                if x.disabled.len() < MAX && !x.disabled.contains(&n) {
                    x.disabled.push(n);
                }
            }
            x.disabled.len()
        })
        .await?;
    c.say(format!("Disabled for non-admins. {total} commands off.")).await?;
    Ok(())
}

pub async fn enable(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Info).await?;
    let list = names(rest);
    c.app.chats.edit(c.chat, |x| x.disabled.retain(|d| !list.contains(d))).await?;
    c.say("Enabled.").await?;
    Ok(())
}

pub async fn list(c: &Ctx<'_>) -> Res<()> {
    need(c, Need::Any).await?;
    let l: Vec<String> = c.cfg.disabled.iter().map(|d| format!("/{d}")).collect();
    c.say(if l.is_empty() { "No commands are disabled.".into() } else { format!("Disabled for non-admins: {}", l.join(" ")) }).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_and_dedupes() {
        assert_eq!(names("/Report id  /report staff"), vec!["report", "id", "staff"]);
    }

    #[test]
    fn rejects_junk() {
        assert!(names("a-b ../x").is_empty());
        assert!(names(&"x".repeat(40)).is_empty());
    }
}
