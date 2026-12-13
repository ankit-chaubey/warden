// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::time::{Duration, Instant};

use dashmap::DashMap;

#[derive(Default)]
pub struct Cool {
    map: DashMap<(i64, String), Instant>,
}

impl Cool {
    pub fn ready(&self, chat: i64, key: &str, secs: u64) -> bool {
        let now = Instant::now();
        let mut e = self.map.entry((chat, key.to_string())).or_insert(now - Duration::from_secs(secs + 1));
        if now.saturating_duration_since(*e) >= Duration::from_secs(secs) {
            *e = now;
            return true;
        }
        false
    }

    pub fn sweep(&self) {
        self.map.retain(|_, t| t.elapsed() < Duration::from_secs(600));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_ready_then_blocked() {
        let c = Cool::default();
        assert!(c.ready(1, "a", 30));
        assert!(!c.ready(1, "a", 30));
        assert!(c.ready(1, "b", 30));
        assert!(c.ready(2, "a", 30));
    }
}
