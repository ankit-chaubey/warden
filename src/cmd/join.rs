// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use ferogram::tl;

use super::gate::need;
use crate::core::roles::Need;
use crate::ctx::Ctx;
use crate::error::{Res, user};
use crate::util::args::head;
use crate::util::text::cut;

pub async fn link(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Invite).await?;
    let title = (!rest.is_empty()).then(|| cut(rest, 32));
    let inv = c.app.cl.export_invite_link(c.peer.clone(), None, None, true, title).await?;
    let tl::enums::ExportedChatInvite::ChatInviteExported(i) = inv else { return user("Telegram returned no link.") };
    c.app.chats.edit(c.chat, |x| x.approve = true).await?;
    c.say(format!("Join link (requests are approved automatically):\n{}", i.link)).await?;
    Ok(())
}

pub async fn approve(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Invite).await?;
    match head(rest).0 {
        "on" | "off" => {
            let on = head(rest).0 == "on";
            c.app.chats.edit(c.chat, |x| x.approve = on).await?;
            c.say(if on { "Join requests are approved automatically." } else { "Auto approval is off." }).await?;
            Ok(())
        }
        _ => user(format!("Auto approval is {}. Use /autoapprove on|off.", if c.cfg.approve { "on" } else { "off" })),
    }
}
