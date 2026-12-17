// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0


use ferogram::tl;
use ferogram::update::IncomingMessage;
use futures::future::join_all;

use crate::core::audit::record;
use crate::core::act;
use crate::core::flood::Hit;
use crate::core::tg::mention;
use crate::ctx::Ctx;
use crate::error::Res;
use crate::model::safety::SpamAct;
use crate::util::emoji;

const REPEATS: u8 = 3;

pub fn mentions(m: &IncomingMessage) -> usize {
    m.entities().into_iter().flatten().filter(|e| matches!(e, tl::enums::MessageEntity::Mention(_) | tl::enums::MessageEntity::MentionName(_))).count()
}

async fn punish(c: &Ctx<'_>, why: &str, batch: Vec<IncomingMessage>) -> Res<bool> {
    if c.exempt().await {
        return Ok(false);
    }
    if batch.is_empty() {
        c.wipe().await.ok();
    } else {
        join_all(batch.iter().map(|m| m.delete_with(&c.app.cl))).await;
    }
    let s = &c.cfg.spam;
    let reason = format!("spam:{why}");
    let acted = match s.act {
        SpamAct::Delete => false,
        SpamAct::Warn => {
            let n = c.app.db.warn_add(c.chat, c.uid, &reason).await?;
            if n >= c.cfg.warn.limit as i32 {
                act::apply(c.app, c.chat, c.uid, c.cfg.warn.act, c.cfg.warn.secs).await.ok();
                c.app.db.warn_reset(c.chat, c.uid).await?;
            }
            true
        }
        SpamAct::Mute => act::apply(c.app, c.chat, c.uid, crate::model::safety::Act::Mute, s.secs).await.is_ok(),
        SpamAct::Ban => act::apply(c.app, c.chat, c.uid, crate::model::safety::Act::Ban, s.secs).await.is_ok(),
    };
    let secs = if matches!(s.act, SpamAct::Mute | SpamAct::Ban) { s.secs } else { 0 };
    record(c.app, c.chat, c.uid, 0, &reason, s.act.name(), secs).await;
    if acted && c.app.cool.ready(c.chat, "spamnote", 20) {
        let note = c.note(format!("{}: {} ({why}).", mention(c.uid, "User"), s.act.name())).await?;
        c.later(note, 8);
    }
    Ok(true)
}

pub async fn check(c: &Ctx<'_>) -> Res<bool> {
    let s = &c.cfg.spam;
    if !s.any() {
        return Ok(false);
    }
    let text = c.msg.text().unwrap_or_default();
    if s.repeat && c.app.dup.feed(c.chat, c.uid, text) >= REPEATS {
        return punish(c, "repeat", Vec::new()).await;
    }
    if s.emoji > 0 && emoji::count(text) > s.emoji as usize {
        return punish(c, "emoji", Vec::new()).await;
    }
    if s.mentions > 0 && mentions(c.msg) > s.mentions as usize {
        return punish(c, "mentions", Vec::new()).await;
    }
    if s.fwd && c.msg.forward_header().is_some() {
        match c.app.fwd.feed(c.chat, c.uid, c.msg, REPEATS as usize, 20) {
            Hit::Trip(batch) => return punish(c, "forward", batch).await,
            Hit::Cooling if !c.exempt().await => {
                c.wipe().await.ok();
                return Ok(true);
            }
            _ => {}
        }
    }
    Ok(false)
}
