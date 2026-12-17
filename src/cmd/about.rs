// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use ferogram::tl;

use super::gate::need;
use crate::core::roles::Need;
use crate::core::tg;
use crate::ctx::Ctx;
use crate::error::{Res, user};

async fn text(c: &Ctx<'_>, rest: &str) -> Res<String> {
    let t = rest.trim();
    if !t.is_empty() {
        return Ok(t.to_string());
    }
    Ok(c.msg.get_reply().await?.and_then(|r| r.text().map(str::to_string)).unwrap_or_default().trim().to_string())
}

pub async fn title(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Info).await?;
    let t = text(c, rest).await?;
    if t.is_empty() || t.chars().count() > 128 {
        return user("Usage: /settitle New title (up to 128 characters).");
    }
    let channel = tg::input_channel(&c.app.cl, &c.peer).await?;
    c.app.cl.invoke(&tl::functions::channels::EditTitle { channel, title: t.clone() }).await?;
    c.app.chats.edit(c.chat, |x| x.title = t).await?;
    c.say("Title changed.").await?;
    Ok(())
}

pub async fn description(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Info).await?;
    let about = text(c, rest).await?;
    if about.chars().count() > 255 {
        return user("Descriptions are limited to 255 characters.");
    }
    let peer = c.app.cl.resolve_to_input_peer(&c.peer).await?;
    c.app.cl.invoke(&tl::functions::messages::EditChatAbout { peer, about }).await?;
    c.say("Description changed.").await?;
    Ok(())
}
