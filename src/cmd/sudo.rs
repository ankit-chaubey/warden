// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::gate::{owner, sudo};
use super::target::{find, protect};
use crate::app::now;
use crate::core::{tg, who};
use crate::ctx::Ctx;
use crate::error::Res;

async fn tag(c: &Ctx<'_>, id: i64) -> String {
    tg::mention(id, &who::lookup(&c.app.cl, id).await.first)
}

pub async fn gmute(c: &Ctx<'_>, rest: &str) -> Res<()> {
    sudo(c)?;
    let (id, _) = find(c, rest).await?;
    protect(c, id).await?;
    if c.app.gm.add(id) {
        c.app.db.put(&c.app.db.gmutes, id, c.uid, now()).await?;
    }
    c.say(format!("{} is muted everywhere I can act.", tag(c, id).await)).await?;
    Ok(())
}

pub async fn ungmute(c: &Ctx<'_>, rest: &str) -> Res<()> {
    sudo(c)?;
    let (id, _) = find(c, rest).await?;
    c.app.gm.remove(id);
    c.app.db.del(&c.app.db.gmutes, id).await?;
    c.app.cl.restrict(c.peer.clone(), id, |b| b).await.ok();
    c.say(format!("{} is free again.", tag(c, id).await)).await?;
    Ok(())
}

pub async fn gmuted(c: &Ctx<'_>) -> Res<()> {
    sudo(c)?;
    let list = c.app.gm.list();
    if list.is_empty() {
        c.say("Nobody is globally muted.").await?;
        return Ok(());
    }
    let lines: Vec<String> = list.iter().take(50).map(|i| format!("<code>{i}</code>")).collect();
    c.say(format!("Globally muted ({}):\n{}", list.len(), lines.join("\n"))).await?;
    Ok(())
}

pub async fn add(c: &Ctx<'_>, rest: &str) -> Res<()> {
    owner(c)?;
    let (id, _) = find(c, rest).await?;
    if c.app.roles.add_sudo(id) {
        c.app.db.put(&c.app.db.sudos, id, c.uid, now()).await?;
    }
    c.say(format!("{} is sudo now.", tag(c, id).await)).await?;
    Ok(())
}

pub async fn rm(c: &Ctx<'_>, rest: &str) -> Res<()> {
    owner(c)?;
    let (id, _) = find(c, rest).await?;
    c.app.roles.rm_sudo(id);
    c.app.db.del(&c.app.db.sudos, id).await?;
    c.say(format!("{} is no longer sudo.", tag(c, id).await)).await?;
    Ok(())
}

pub async fn list(c: &Ctx<'_>) -> Res<()> {
    sudo(c)?;
    let l: Vec<String> = c.app.roles.sudos().iter().map(|i| format!("<code>{i}</code>")).collect();
    c.say(format!("Owner: <code>{}</code>\nSudo: {}", c.app.cfg.owner, if l.is_empty() { "none".into() } else { l.join(" ") })).await?;
    Ok(())
}
