// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::sync::Arc;
use std::time::Duration;

use crate::app::{App, now};

pub fn cutoff(now: i64, days: i64) -> Option<i64> {
    (days > 0).then(|| now - days * 86_400)
}

pub async fn run(app: Arc<App>) {
    tokio::time::sleep(Duration::from_secs(600)).await;
    loop {
        if let Some(before) = cutoff(now(), app.cfg.keep_days) {
            match app.db.hist_prune(before).await {
                Ok(n) if n > 0 => tracing::info!("pruned {n} history rows"),
                Ok(_) => {}
                Err(e) => tracing::warn!("history prune failed: {e}"),
            }
        }
        tokio::time::sleep(Duration::from_secs(86_400)).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cutoff_math() {
        assert_eq!(cutoff(1_000_000, 1), Some(1_000_000 - 86_400));
        assert_eq!(cutoff(1_000_000, 0), None);
        assert_eq!(cutoff(1_000_000, -5), None);
    }
}
