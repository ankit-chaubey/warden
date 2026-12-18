// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::gate::need;
use crate::core::roles::Need;
use crate::ctx::Ctx;
use crate::error::{Res, user};
use crate::guard::url::host;
use crate::model::Kind;
use crate::model::kind::{list, mask};
use crate::util::args::words;

pub(super) fn kinds(rest: &str) -> Res<u32> {
    let mut all = Vec::new();
    for w in words(rest) {
        match Kind::parse(w) {
            Some(k) => all.extend(k),
            None => return user(format!("Unknown type: {w}. See /locks for the list.")),
        }
    }
    if all.is_empty() {
        return user("Name at least one type.");
    }
    Ok(mask(&all))
}

pub async fn lock(c: &Ctx<'_>, rest: &str, on: bool) -> Res<()> {
    need(c, Need::Del).await?;
    let m = kinds(rest)?;
    c.app.chats.edit(c.chat, |x| if on { x.locks |= m } else { x.locks &= !m }).await?;
    c.say(if on { "Locked. Matching messages from non-admins are deleted." } else { "Unlocked." }).await?;
    Ok(())
}

pub async fn show(c: &Ctx<'_>) -> Res<()> {
    need(c, Need::Any).await?;
    let all: Vec<&str> = Kind::all().map(Kind::name).collect();
    let on = list(c.cfg.locks);
    let allow = if c.cfg.links.allow.is_empty() { "none".into() } else { c.cfg.links.allow.join(", ") };
    c.say(format!(
        "Locked: {}\nAllowed link domains: {}\nTypes: {}, media, all",
        if on.is_empty() { "nothing".into() } else { on.join(", ") },
        allow,
        all.join(", ")
    ))
    .await?;
    Ok(())
}

pub async fn allow(c: &Ctx<'_>, rest: &str, add: bool) -> Res<()> {
    need(c, Need::Del).await?;
    let hosts: Vec<String> = words(rest).into_iter().map(host).filter(|h| h.contains('.') && h.len() < 100).collect();
    if hosts.is_empty() {
        return user("Usage: /allow example.com");
    }
    c.app
        .chats
        .edit(c.chat, |x| {
            for h in hosts {
                if add {
                    if x.links.allow.len() < 100 && !x.links.allow.contains(&h) {
                        x.links.allow.push(h);
                    }
                } else {
                    x.links.allow.retain(|a| *a != h);
                }
            }
        })
        .await?;
    c.say("Allowlist updated.").await?;
    Ok(())
}
