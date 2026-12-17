// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::hash::{BuildHasher, Hash, Hasher, RandomState};
use std::time::{Duration, Instant};

use dashmap::DashMap;

const WINDOW: Duration = Duration::from_secs(60);
const MIN_LEN: usize = 4;

pub struct Dup {
    map: DashMap<(i64, i64), (u64, u8, Instant)>,
    seed: RandomState,
}

impl Default for Dup {
    fn default() -> Self {
        Dup { map: DashMap::new(), seed: RandomState::new() }
    }
}

impl Dup {
    fn hash(&self, s: &str) -> u64 {
        let mut h = self.seed.build_hasher();
        s.trim().to_lowercase().hash(&mut h);
        h.finish()
    }

    pub fn feed(&self, chat: i64, uid: i64, text: &str) -> u8 {
        self.feed_at(chat, uid, text, Instant::now())
    }

    pub fn feed_at(&self, chat: i64, uid: i64, text: &str, now: Instant) -> u8 {
        if text.trim().chars().count() < MIN_LEN {
            self.map.remove(&(chat, uid));
            return 0;
        }
        let h = self.hash(text);
        let mut e = self.map.entry((chat, uid)).or_insert((h, 0, now));
        let fresh = now.saturating_duration_since(e.2) <= WINDOW;
        if e.0 == h && fresh {
            e.1 = e.1.saturating_add(1);
        } else {
            *e = (h, 1, now);
        }
        e.2 = now;
        e.1
    }

    pub fn sweep(&self) {
        self.map.retain(|_, (_, _, at)| at.elapsed() < WINDOW);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_consecutive_identical() {
        let d = Dup::default();
        let t = Instant::now();
        assert_eq!(d.feed_at(1, 2, "buy now!!", t), 1);
        assert_eq!(d.feed_at(1, 2, "  BUY now!! ", t), 2);
        assert_eq!(d.feed_at(1, 2, "buy now!!", t), 3);
    }

    #[test]
    fn different_text_resets() {
        let d = Dup::default();
        let t = Instant::now();
        d.feed_at(1, 2, "same text", t);
        d.feed_at(1, 2, "same text", t);
        assert_eq!(d.feed_at(1, 2, "other text", t), 1);
        assert_eq!(d.feed_at(1, 2, "same text", t), 1);
    }

    #[test]
    fn window_and_short_text() {
        let d = Dup::default();
        let t = Instant::now();
        d.feed_at(1, 2, "same text", t);
        assert_eq!(d.feed_at(1, 2, "same text", t + Duration::from_secs(90)), 1);
        assert_eq!(d.feed_at(1, 2, "ok", t), 0);
    }

    #[test]
    fn users_and_chats_are_isolated() {
        let d = Dup::default();
        let t = Instant::now();
        d.feed_at(1, 2, "same text", t);
        assert_eq!(d.feed_at(1, 3, "same text", t), 1);
        assert_eq!(d.feed_at(9, 2, "same text", t), 1);
    }
}
