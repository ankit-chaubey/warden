// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::gate::need;
use crate::core::roles::Need;
use crate::ctx::Ctx;
use crate::error::{Res, user};

pub async fn pin(c: &Ctx<'_>) -> Res<()> {
    need(c, Need::Pin).await?;
    let Some(id) = c.msg.reply_to_message_id() else { return user("Reply to the message to pin.") };
    c.app.cl.pin_message(c.peer.clone(), id, true).await?;
    c.say("Pinned.").await?;
    Ok(())
}

pub async fn unpin(c: &Ctx<'_>) -> Res<()> {
    need(c, Need::Pin).await?;
    let id = match c.msg.reply_to_message_id() {
        Some(id) => id,
        None => match c.app.cl.get_pinned_message(c.peer.clone()).await? {
            Some(m) => m.id(),
            None => return user("Nothing is pinned."),
        },
    };
    c.app.cl.pin_message(c.peer.clone(), id, false).await?;
    c.say("Unpinned.").await?;
    Ok(())
}

pub async fn unpin_all(c: &Ctx<'_>) -> Res<()> {
    need(c, Need::Pin).await?;
    c.app.cl.unpin_all_messages(c.peer.clone()).await?;
    c.say("All messages unpinned.").await?;
    Ok(())
}
