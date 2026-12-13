// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::time::Duration;

use ferogram::tl;

use super::arrive::arrive;
use crate::app::App;
use crate::core::{meta, tg, who};
use crate::ctx::Ctx;
use crate::error::Res;
use crate::rich::{Vars, deliver};

pub async fn greet(app: &App, chat: i64, uid: i64) -> Res<()> {
    let cfg = app.chats.get(chat);
    let Some(rich) = cfg.welcome.rich.as_ref().filter(|_| cfg.welcome.on) else { return Ok(()) };
    if !app.cool.ready(chat, &format!("w{uid}"), 30) {
        return Ok(());
    }
    let w = who::lookup(&app.cl, uid).await;
    if w.bot {
        return Ok(());
    }
    let cfg = meta::ensure(app, chat).await;
    let count = if rich.text.contains("{count}") { meta::fetch(app, chat).await.and_then(|m| m.count) } else { None };
    let link = cfg.public_link();
    let v = Vars { first: &w.first, last: &w.last, user: w.user.as_deref(), id: uid, group: &cfg.title, link: &link, count: count.map(i64::from) };
    let sent = deliver(&app.cl, &tg::peer(chat), rich, &v, None).await?;
    if cfg.welcome.wipe > 0 {
        let cl = app.cl.clone();
        let secs = cfg.welcome.wipe as u64;
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_secs(secs)).await;
            sent.delete_with(&cl).await.ok();
        });
    }
    Ok(())
}

pub async fn on_action(c: &Ctx<'_>) -> Res<bool> {
    use tl::enums::MessageAction as A;
    match c.msg.action() {
        Some(A::ChatAddUser(a)) => {
            for u in a.users.iter().take(5) {
                arrive(c.app, c.chat, *u, c.uid).await?;
            }
            Ok(true)
        }
        Some(A::ChatJoinedByLink(_) | A::ChatJoinedByRequest) => {
            arrive(c.app, c.chat, c.uid, c.uid).await?;
            Ok(true)
        }
        Some(_) => Ok(true),
        None => Ok(false),
    }
}
