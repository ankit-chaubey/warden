// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::gate::need;
use super::locks::kinds;
use crate::core::roles::Need;
use crate::ctx::Ctx;
use crate::error::{Error, Res, user};
use crate::model::kind::list;

pub async fn lock(c: &Ctx<'_>, rest: &str, on: bool) -> Res<()> {
    need(c, Need::Del).await?;
    let Some(id) = c.topic() else { return user("Send this inside a forum topic. Use /lock for the whole group.") };
    let m = kinds(rest)?;
    c.app
        .chats
        .edit(c.chat, |x| {
            let r = x.topic_mut(id).map(|t| if on { t.locks |= m } else { t.locks &= !m });
            x.tidy_topics();
            r
        })
        .await?
        .map_err(|e| Error::User(e.into()))?;
    c.say(if on { "Locked in this topic." } else { "Unlocked in this topic." }).await?;
    Ok(())
}

pub async fn show(c: &Ctx<'_>) -> Res<()> {
    need(c, Need::Any).await?;
    let Some(id) = c.topic() else { return user("Send this inside a forum topic.") };
    let own = c.cfg.topics.iter().find(|t| t.id == id).map_or(0, |t| t.locks);
    let (here, all) = (list(own), list(c.cfg.locks));
    let f = |v: Vec<&str>| if v.is_empty() { "nothing".to_string() } else { v.join(", ") };
    c.say(format!("This topic locks: {}\nWhole group locks: {}", f(here), f(all))).await?;
    Ok(())
}
