// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::app::{App, now};
use crate::core::tg;
use crate::error::Res;
use crate::model::safety::Act;

pub async fn apply(app: &App, chat: i64, uid: i64, act: Act, secs: i64) -> Res<()> {
    hush(app, chat, uid);
    let peer = tg::peer(chat);
    let until = (secs > 0).then(|| (now() + secs) as i32);
    match act {
        Act::Ban => app.cl.ban(peer, uid, until).await?,
        Act::Kick => app.cl.kick(peer, uid, false).await?,
        Act::Mute => {
            let u = until.unwrap_or(0);
            app.cl.restrict(peer, uid, |b| tg::silence(b).until_date(u)).await?
        }
    }
    Ok(())
}

pub fn hush(app: &App, chat: i64, uid: i64) {
    app.cool.ready(chat, &format!("g{uid}"), 60);
}
