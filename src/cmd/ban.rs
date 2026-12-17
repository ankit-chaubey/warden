// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::gate::need;
use super::target::{find, protect, split_dur};
use crate::app::now;
use crate::core::act;
use crate::core::roles::Need;
use crate::core::{tg, who};
use crate::ctx::Ctx;
use crate::error::Res;
use crate::util::{dur, text::esc};

async fn name(c: &Ctx<'_>, id: i64) -> String {
    let w = who::lookup(&c.app.cl, id).await;
    tg::mention(id, &w.first)
}

fn tail(what: &str, secs: Option<i64>, why: &str) -> String {
    let span = secs.map_or(String::new(), |s| format!(" for {}", dur::fmt(s)));
    let why = if why.is_empty() { String::new() } else { format!("\nReason: {}", esc(why)) };
    format!("{what}{span}.{why}")
}

pub async fn ban(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Ban).await?;
    let (id, rest) = find(c, rest).await?;
    protect(c, id).await?;
    let (secs, why) = split_dur(rest)?;
    act::hush(c.app, c.chat, id);
    c.app.cl.ban(c.peer.clone(), id, secs.map(|s| (now() + s) as i32)).await?;
    c.audit(id, "ban", why, secs.unwrap_or(0)).await;
    c.say(format!("{} {}", name(c, id).await, tail("banned", secs, why))).await?;
    Ok(())
}

pub async fn unban(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Ban).await?;
    let (id, _) = find(c, rest).await?;
    c.app.cl.restrict(c.peer.clone(), id, |b| b).await?;
    c.audit(id, "unban", "", 0).await;
    c.say(format!("{} unbanned.", name(c, id).await)).await?;
    Ok(())
}

pub async fn kick(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Ban).await?;
    let (id, why) = find(c, rest).await?;
    protect(c, id).await?;
    act::hush(c.app, c.chat, id);
    c.app.cl.kick(c.peer.clone(), id, false).await?;
    c.audit(id, "kick", why, 0).await;
    c.say(format!("{} {}", name(c, id).await, tail("kicked", None, why))).await?;
    Ok(())
}

pub async fn mute(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Ban).await?;
    let (id, rest) = find(c, rest).await?;
    protect(c, id).await?;
    let (secs, why) = split_dur(rest)?;
    let until = secs.map_or(0, |s| (now() + s) as i32);
    c.app.cl.restrict(c.peer.clone(), id, |b| tg::silence(b).until_date(until)).await?;
    c.audit(id, "mute", why, secs.unwrap_or(0)).await;
    c.say(format!("{} {}", name(c, id).await, tail("muted", secs, why))).await?;
    Ok(())
}

pub async fn unmute(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Ban).await?;
    let (id, _) = find(c, rest).await?;
    c.app.cl.restrict(c.peer.clone(), id, |b| b).await?;
    c.audit(id, "unmute", "", 0).await;
    c.say(format!("{} unmuted.", name(c, id).await)).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tail_formats() {
        assert_eq!(tail("banned", Some(3600), ""), "banned for 1h.");
        assert_eq!(tail("kicked", None, "a<b"), "kicked.\nReason: a&lt;b");
    }
}
