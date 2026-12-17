// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::sync::Arc;
use std::time::Duration;

use super::{captcha, repeat};
use crate::app::{App, now};

const IDLE: i64 = 3600;
const RETRY: i64 = 30;

pub fn wait_for(next: Option<i64>, now: i64) -> i64 {
    match next {
        Some(t) => (t - now).clamp(1, IDLE),
        None => IDLE,
    }
}

pub async fn run(app: Arc<App>) {
    loop {
        let ok = captcha::tick(&app).await & repeat::tick(&app).await;
        let secs = match (ok, app.db.next_due().await) {
            (true, Ok(next)) => wait_for(next, now()),
            _ => RETRY,
        };
        tokio::select! {
            _ = tokio::time::sleep(Duration::from_secs(secs as u64)) => {}
            _ = app.wake.notified() => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sleeps_until_next_deadline() {
        assert_eq!(wait_for(Some(1030), 1000), 30);
    }

    #[test]
    fn never_sleeps_zero_or_forever() {
        assert_eq!(wait_for(Some(900), 1000), 1);
        assert_eq!(wait_for(Some(1_000_000), 1000), IDLE);
        assert_eq!(wait_for(None, 1000), IDLE);
    }
}
