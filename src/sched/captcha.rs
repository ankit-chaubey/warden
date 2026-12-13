// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::sync::Arc;
use std::time::Duration;

use crate::app::{App, now};
use crate::event::captcha::expire;

pub async fn run(app: Arc<App>) {
    let mut t = tokio::time::interval(Duration::from_secs(5));
    t.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
    loop {
        t.tick().await;
        for _ in 0..20 {
            match app.db.pend_due(now()).await {
                Ok(Some(p)) => {
                    expire(&app, p).await;
                    tokio::time::sleep(Duration::from_millis(300)).await;
                }
                Ok(None) => break,
                Err(e) => {
                    tracing::warn!("captcha sweep failed: {e}");
                    break;
                }
            }
        }
    }
}
