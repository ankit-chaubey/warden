// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::gate::need;
use super::target::find;
use crate::core::roles::Need;
use crate::core::tg::mention;
use crate::core::who;
use crate::ctx::Ctx;
use crate::error::{Res, user};

const MAX: usize = 200;

pub async fn approve(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Ban).await?;
    let (id, _) = find(c, rest).await?;
    if id == c.app.me {
        return user("I do not need approval.");
    }
    let full = c.cfg.approved.len() >= MAX && !c.cfg.approved.contains(&id);
    if full {
        return user("The approved list is full.");
    }
    c.app
        .chats
        .edit(c.chat, |x| {
            if !x.approved.contains(&id) {
                x.approved.push(id);
            }
        })
        .await?;
    let w = who::lookup(&c.app.cl, id).await;
    c.audit(id, "approve", "", 0).await;
    c.say(format!("{} is approved. Locks, links, spam and flood checks skip them.", mention(id, &w.first))).await?;
    Ok(())
}

pub async fn unapprove(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Ban).await?;
    let (id, _) = find(c, rest).await?;
    let hit = c
        .app
        .chats
        .edit(c.chat, |x| {
            let n = x.approved.len();
            x.approved.retain(|u| *u != id);
            n != x.approved.len()
        })
        .await?;
    if hit {
        c.audit(id, "unapprove", "", 0).await;
    }
    c.say(if hit { "Approval removed." } else { "That user was not approved." }).await?;
    Ok(())
}

pub async fn list(c: &Ctx<'_>) -> Res<()> {
    need(c, Need::Ban).await?;
    if c.cfg.approved.is_empty() {
        c.say("Nobody is approved.").await?;
        return Ok(());
    }
    let l: Vec<String> = c.cfg.approved.iter().take(60).map(|u| mention(*u, &u.to_string())).collect();
    c.say(format!("Approved ({}): {}", c.cfg.approved.len(), l.join(", "))).await?;
    Ok(())
}
