// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::app::{App, now};
use crate::core::lockdown;
use crate::error::Res;
use crate::model::quiet::Mode;

pub async fn reconcile(app: &App, chat: i64) -> Res<()> {
    let cfg = app.chats.get(chat);
    let q = &cfg.quiet;
    let want = q.mode == Mode::Lock && q.active(now());
    if want == q.on {
        return Ok(());
    }
    let flip = lockdown::apply(app, chat, want, q.flip).await?;
    app.chats
        .edit(chat, |c| {
            c.quiet.on = want;
            c.quiet.flip = flip;
        })
        .await
}

pub async fn run(app: Arc<App>) {
    let mut failed: HashMap<i64, Instant> = HashMap::new();
    let mut t = tokio::time::interval(Duration::from_secs(20));
    loop {
        t.tick().await;
        failed.retain(|_, at| at.elapsed() < Duration::from_secs(300));
        for id in app.chats.ids() {
            let q = &app.chats.get(id).quiet;
            if (q.win.is_none() && q.until == 0 && !q.on) || failed.contains_key(&id) {
                continue;
            }
            if let Err(e) = reconcile(&app, id).await {
                tracing::warn!(chat = id, "quiet reconcile failed: {e}");
                failed.insert(id, Instant::now());
            }
        }
    }
}
