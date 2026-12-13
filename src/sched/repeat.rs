// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::sync::Arc;
use std::time::Duration;

use crate::app::{App, now};
use crate::core::{meta, tg};
use crate::db::Repeat;
use crate::rich::{Vars, deliver};

const PER_TICK: usize = 20;
const MAX_FAILS: u8 = 5;

async fn fire(app: &App, r: &Repeat) -> Result<i32, crate::error::Error> {
    let peer = tg::peer(r.chat);
    if r.wipe && r.last != 0 {
        for m in app.cl.get_messages(peer.clone(), &[r.last]).await.unwrap_or_default() {
            m.delete_with(&app.cl).await.ok();
        }
    }
    let cfg = meta::ensure(app, r.chat).await;
    let link = cfg.public_link();
    let v = Vars { first: "", last: "", user: None, id: 0, group: &cfg.title, link: &link, count: None };
    Ok(deliver(&app.cl, &peer, &r.rich, &v, None).await?.id())
}

pub async fn run(app: Arc<App>) {
    let mut t = tokio::time::interval(Duration::from_secs(10));
    t.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        t.tick().await;
        for _ in 0..PER_TICK {
            let r = match app.db.claim(now()).await {
                Ok(Some(r)) => r,
                Ok(None) => break,
                Err(e) => {
                    tracing::warn!("repeat claim failed: {e}");
                    break;
                }
            };
            match fire(&app, &r).await {
                Ok(id) => {
                    app.db.sent(r.id, id).await.ok();
                }
                Err(e) => {
                    tracing::warn!(chat = r.chat, "repeat send failed: {e}");
                    if app.db.failed(r.id).await.unwrap_or(0) >= MAX_FAILS {
                        app.db.rm_repeat(r.chat, r.id).await.ok();
                    }
                }
            }
            tokio::time::sleep(Duration::from_millis(300)).await;
        }
    }
}
