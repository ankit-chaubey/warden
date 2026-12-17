// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use ferogram::InputMessage;

use super::{captcha, welcome};
use crate::app::{App, now};
use crate::core::{act, tg};
use crate::error::Res;
use crate::util::dur;

pub async fn arrive(app: &App, chat: i64, uid: i64, by: i64) -> Res<()> {
    if uid == app.me || !app.cool.ready(chat, &format!("j{uid}"), 30) {
        return Ok(());
    }
    let cfg = app.chats.get(chat);
    let peer = tg::peer(chat);
    if by != uid && app.roles.exempt(&app.cl, &peer, by).await {
        return welcome::greet(app, chat, uid).await;
    }
    let t = now();
    let r = &cfg.raid;
    if r.until > t {
        act::apply(app, chat, uid, r.act, r.hold).await.ok();
        return Ok(());
    }
    if r.on {
        if let Some(batch) = app.raid.feed(chat, uid, r.limit as usize, r.secs as u64) {
            app.chats.edit(chat, |c| c.raid.until = t + r.hold).await?;
            let n = batch.len();
            for id in batch {
                act::apply(app, chat, id, r.act, r.hold).await.ok();
            }
            crate::core::audit::record(app, chat, 0, 0, "raid", &format!("{n} joins"), r.hold).await;
            let note = format!("Raid protection on for {}. New joins are blocked until then.", dur::fmt(r.hold));
            app.cl.send_message(peer, InputMessage::html(&note)).await.ok();
            return Ok(());
        }
    }
    if cfg.captcha.on && captcha::challenge(app, chat, uid).await? {
        return Ok(());
    }
    welcome::greet(app, chat, uid).await
}
