// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::body::read;
use super::gate::need;
use crate::core::roles::Need;
use crate::ctx::Ctx;
use crate::error::{Res, user};
use crate::rich::answer;

pub async fn show(c: &Ctx<'_>) -> Res<()> {
    match c.cfg.rules_for(c.topic()) {
        Some(r) => answer(c, r).await,
        None => user("No rules have been set."),
    }
}

pub async fn set(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Info).await?;
    let rich = read(c, rest, 1).await?;
    c.app.chats.edit(c.chat, |x| x.rules = Some(rich)).await?;
    c.say("Rules saved. Members can send /rules.").await?;
    Ok(())
}

pub async fn clear(c: &Ctx<'_>) -> Res<()> {
    need(c, Need::Info).await?;
    c.app.chats.edit(c.chat, |x| x.rules = None).await?;
    c.say("Rules cleared.").await?;
    Ok(())
}

pub async fn set_topic(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Info).await?;
    let Some(id) = c.topic() else { return user("Send this inside a forum topic.") };
    let rich = read(c, rest, 1).await?;
    c.app.chats.edit(c.chat, |x| x.topic_mut(id).map(|t| t.rules = Some(rich))).await?.map_err(|e| crate::error::Error::User(e.into()))?;
    c.say("Rules for this topic saved. /rules here shows them.").await?;
    Ok(())
}

pub async fn clear_topic(c: &Ctx<'_>) -> Res<()> {
    need(c, Need::Info).await?;
    let Some(id) = c.topic() else { return user("Send this inside a forum topic.") };
    c.app
        .chats
        .edit(c.chat, |x| {
            if let Ok(t) = x.topic_mut(id) {
                t.rules = None;
            }
            x.tidy_topics();
        })
        .await?;
    c.say("Topic rules cleared. The group rules apply again.").await?;
    Ok(())
}
