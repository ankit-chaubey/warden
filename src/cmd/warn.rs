// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::gate::need;
use super::target::{find, protect};
use crate::core::roles::Need;
use crate::core::{act, tg, who};
use crate::ctx::Ctx;
use crate::error::{Res, user};
use crate::model::safety::Act;
use crate::util::args::words;
use crate::util::dur;
use crate::util::text::{cut, esc};

async fn tag(c: &Ctx<'_>, id: i64) -> String {
    tg::mention(id, &who::lookup(&c.app.cl, id).await.first)
}

pub fn tripped(count: i32, limit: u8) -> bool {
    count >= limit as i32
}

pub async fn warn(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Ban).await?;
    let (id, why) = find(c, rest).await?;
    protect(c, id).await?;
    let why = cut(why.trim(), 120);
    let w = &c.cfg.warn;
    let count = c.app.db.warn_add(c.chat, id, &why).await?;
    c.audit(id, "warn", &why, 0).await;
    let name = tag(c, id).await;
    if !tripped(count, w.limit) {
        let why = if why.is_empty() { String::new() } else { format!("\nReason: {}", esc(&why)) };
        c.say(format!("{name} warned ({count}/{}).{why}", w.limit)).await?;
        return Ok(());
    }
    act::apply(c.app, c.chat, id, w.act, w.secs).await?;
    c.app.db.warn_reset(c.chat, id).await?;
    c.audit(id, w.act.name(), "warn limit", w.secs).await;
    let span = if w.secs > 0 && w.act != Act::Kick { format!(" for {}", dur::fmt(w.secs)) } else { String::new() };
    c.say(format!("{name} reached {} warnings: {}{span}.", w.limit, w.act.name())).await?;
    Ok(())
}

pub async fn unwarn(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Ban).await?;
    let (id, _) = find(c, rest).await?;
    match c.app.db.warn_sub(c.chat, id).await? {
        Some(n) => c.say(format!("{} now has {n}/{} warnings.", tag(c, id).await, c.cfg.warn.limit)).await?,
        None => c.say("No warnings to remove.").await?,
    };
    Ok(())
}

pub async fn reset(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Ban).await?;
    let (id, _) = find(c, rest).await?;
    c.app.db.warn_reset(c.chat, id).await?;
    c.say(format!("Warnings cleared for {}.", tag(c, id).await)).await?;
    Ok(())
}

pub async fn show(c: &Ctx<'_>, rest: &str) -> Res<()> {
    let id = if rest.trim().is_empty() && c.msg.reply_to_message_id().is_none() { c.uid } else { find(c, rest).await?.0 };
    let w = c.app.db.warn_get(c.chat, id).await?;
    let (n, why) = w.map_or((0, vec![]), |w| (w.count, w.why));
    let list: Vec<String> = why.iter().filter(|s| !s.is_empty()).map(|s| format!("- {}", esc(s))).collect();
    let tail = if list.is_empty() { String::new() } else { format!("\n{}", list.join("\n")) };
    c.say(format!("{} has {n}/{} warnings.{tail}", tag(c, id).await, c.cfg.warn.limit)).await?;
    Ok(())
}

pub async fn limit(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Ban).await?;
    match words(rest).first().and_then(|w| w.parse::<u8>().ok()).filter(|n| (2..=20).contains(n)) {
        Some(n) => {
            c.app.chats.edit(c.chat, |x| x.warn.limit = n).await?;
            c.say(format!("Warning limit is {n}.")).await?;
            Ok(())
        }
        None => user("Usage: /warnlimit 3 (2 to 20)."),
    }
}

pub async fn action(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Ban).await?;
    let Some((a, secs)) = Act::parse(&words(rest)) else { return user("Usage: /warnaction ban|kick|mute [time]") };
    let secs = if a == Act::Kick { 0 } else { secs };
    c.app
        .chats
        .edit(c.chat, |x| {
            x.warn.act = a;
            x.warn.secs = secs;
        })
        .await?;
    c.say(format!("At the limit I will {}.", a.name())).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trip_boundary() {
        assert!(!tripped(2, 3));
        assert!(tripped(3, 3));
        assert!(tripped(4, 3));
    }
}
