// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::time::Duration;

use futures::future::join_all;

use crate::app::now;
use crate::core::flood::Hit;
use crate::core::tg;
use crate::ctx::Ctx;
use crate::error::Res;

pub async fn check(c: &Ctx<'_>) -> Res<bool> {
    let f = &c.cfg.flood;
    if !f.on {
        return Ok(false);
    }
    match c.app.flood.feed(c.chat, c.uid, c.msg, f.limit as usize, f.secs as u64) {
        Hit::Ok => Ok(false),
        Hit::Cooling => {
            if c.exempt().await {
                return Ok(false);
            }
            c.wipe().await.ok();
            Ok(true)
        }
        Hit::Trip(burst) => {
            if c.exempt().await {
                return Ok(false);
            }
            join_all(burst.iter().map(|m| m.delete_with(&c.app.cl))).await;
            let until = (now() + f.mute) as i32;
            let res = c.app.cl.restrict(c.peer.clone(), c.uid, |b| tg::silence(b).until_date(until)).await;
            if res.is_ok() {
                crate::core::audit::record(c.app, c.chat, c.uid, 0, "flood-mute", "", f.mute).await;
                let note = c.say(format!("{} muted for flooding.", tg::mention(c.uid, "User"))).await?;
                tokio::time::sleep(Duration::from_secs(8)).await;
                note.delete_with(&c.app.cl).await.ok();
            }
            Ok(true)
        }
    }
}
