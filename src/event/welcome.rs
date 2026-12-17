// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::time::Duration;

use ferogram::tl;

use super::arrive::arrive;
use crate::app::App;
use crate::core::{meta, tg, who};
use crate::ctx::Ctx;
use crate::error::Res;
use crate::rich::{Vars, deliver};

async fn post(app: &App, chat: i64, uid: i64, leaving: bool) -> Res<()> {
    let cfg = app.chats.get(chat);
    let msg = if leaving { &cfg.goodbye } else { &cfg.welcome };
    let Some(rich) = msg.rich.as_ref().filter(|_| msg.on) else { return Ok(()) };
    if !app.cool.ready(chat, &format!("{}{uid}", if leaving { "g" } else { "w" }), 30) {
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
    if msg.wipe > 0 {
        let cl = app.cl.clone();
        let secs = msg.wipe as u64;
        tokio::spawn(async move {
            tokio::time::sleep(Duration::from_secs(secs)).await;
            sent.delete_with(&cl).await.ok();
        });
    }
    Ok(())
}

pub async fn greet(app: &App, chat: i64, uid: i64) -> Res<()> {
    post(app, chat, uid, false).await
}

pub async fn farewell(app: &App, chat: i64, uid: i64) -> Res<()> {
    post(app, chat, uid, true).await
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
        Some(A::ChatDeleteUser(a)) => {
            farewell(c.app, c.chat, a.user_id).await?;
            Ok(true)
        }
        Some(_) => Ok(true),
        None => Ok(false),
    }
}
