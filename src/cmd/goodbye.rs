// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::body::read;
use super::gate::need;
use crate::core::roles::Need;
use crate::core::who;
use crate::ctx::Ctx;
use crate::error::{Res, user};
use crate::rich::{Vars, deliver};
use crate::util::args::head;

pub async fn set(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Info).await?;
    let rich = read(c, rest, 1).await?;
    c.app
        .chats
        .edit(c.chat, |x| {
            x.goodbye.rich = Some(rich);
            x.goodbye.on = true;
        })
        .await?;
    c.say("Goodbye message saved and enabled.").await?;
    Ok(())
}

pub async fn show(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Info).await?;
    match head(rest).0 {
        "on" | "off" => {
            let on = head(rest).0 == "on";
            if on && c.cfg.goodbye.rich.is_none() {
                return user("Set a message first with /setgoodbye.");
            }
            c.app.chats.edit(c.chat, |x| x.goodbye.on = on).await?;
            c.say(if on { "Goodbye enabled." } else { "Goodbye disabled." }).await?;
        }
        _ => {
            let Some(r) = &c.cfg.goodbye.rich else { return user("No goodbye message set.") };
            let w = who::lookup(&c.app.cl, c.uid).await;
            let link = c.cfg.public_link();
            let v = Vars { first: &w.first, last: &w.last, user: w.user.as_deref(), id: c.uid, group: &c.cfg.title, link: &link, count: None };
            c.say(format!("Goodbye is {}.", if c.cfg.goodbye.on { "on" } else { "off" })).await?;
            deliver(&c.app.cl, &c.home, r, &v, None).await?;
        }
    }
    Ok(())
}

pub async fn reset(c: &Ctx<'_>) -> Res<()> {
    need(c, Need::Info).await?;
    c.app.chats.edit(c.chat, |x| x.goodbye = Default::default()).await?;
    c.say("Goodbye cleared.").await?;
    Ok(())
}
