// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::body::read;
use super::gate::need;
use crate::core::roles::Need;
use crate::core::{meta, who};
use crate::ctx::Ctx;
use crate::error::{Res, user};
use crate::rich::{Vars, deliver};
use crate::util::args::head;
use crate::util::dur;

pub async fn set(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Info).await?;
    let rich = read(c, rest, 1).await?;
    meta::ensure(c.app, c.chat).await;
    c.app
        .chats
        .edit(c.chat, |x| {
            x.welcome.rich = Some(rich);
            x.welcome.on = true;
        })
        .await?;
    c.say("Welcome message saved and enabled. Use /welcome to preview.").await?;
    Ok(())
}

pub async fn show(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Info).await?;
    match head(rest).0 {
        "on" | "off" => {
            let on = head(rest).0 == "on";
            if on && c.cfg.welcome.rich.is_none() {
                return user("Set a message first with /setwelcome.");
            }
            c.app.chats.edit(c.chat, |x| x.welcome.on = on).await?;
            c.say(if on { "Welcome enabled." } else { "Welcome disabled." }).await?;
        }
        _ => {
            let cfg = meta::ensure(c.app, c.chat).await;
            let Some(r) = &cfg.welcome.rich else { return user("No welcome message set.") };
            let w = who::lookup(&c.app.cl, c.uid).await;
            let link = cfg.public_link();
            let v = Vars { first: &w.first, last: &w.last, user: w.user.as_deref(), id: c.uid, group: &cfg.title, link: &link, count: None };
            c.say(format!("Welcome is {}.", if cfg.welcome.on { "on" } else { "off" })).await?;
            deliver(&c.app.cl, &c.home, r, &v, None).await?;
        }
    }
    Ok(())
}

pub async fn reset(c: &Ctx<'_>) -> Res<()> {
    need(c, Need::Info).await?;
    c.app.chats.edit(c.chat, |x| x.welcome = Default::default()).await?;
    c.say("Welcome cleared.").await?;
    Ok(())
}

pub async fn wipe(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Info).await?;
    let arg = head(rest).0;
    let secs = if arg == "off" { 0 } else { dur::parse(arg).filter(|s| (5..=86_400).contains(s)).map_or(-1, |s| s) };
    if secs < 0 {
        return user("Usage: /wipewelcome 30s (5s to 24h) or off.");
    }
    c.app.chats.edit(c.chat, |x| x.welcome.wipe = secs as u32).await?;
    c.say(if secs == 0 { "Welcome stays.".to_string() } else { format!("Welcome deletes itself after {}.", dur::fmt(secs)) }).await?;
    Ok(())
}

pub async fn link(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Info).await?;
    let url = head(rest).0;
    let ok = url.is_empty() || url.starts_with("https://") || url.starts_with("http://");
    if !ok || url.len() > 256 {
        return user("Send a full https link, or nothing to clear it.");
    }
    c.app.chats.edit(c.chat, |x| x.link = url.to_string()).await?;
    c.say("Group link saved. Use {link} in messages.").await?;
    Ok(())
}
