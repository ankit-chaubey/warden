// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::time::Duration;

use crate::app::{App, now};
use crate::event::captcha::expire;

pub async fn tick(app: &App) -> bool {
    for _ in 0..20 {
        match app.db.pend_due(now()).await {
            Ok(Some(p)) => {
                expire(app, p).await;
                tokio::time::sleep(Duration::from_millis(300)).await;
            }
            Ok(None) => return true,
            Err(e) => {
                tracing::warn!("captcha sweep failed: {e}");
                return false;
            }
        }
    }
    true
}
