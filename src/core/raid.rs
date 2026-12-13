// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use dashmap::DashMap;

#[derive(Default)]
pub struct Raid {
    map: DashMap<i64, VecDeque<(Instant, i64)>>,
}

impl Raid {
    pub fn feed(&self, chat: i64, uid: i64, limit: usize, secs: u64) -> Option<Vec<i64>> {
        self.feed_at(chat, uid, limit, secs, Instant::now())
    }

    pub fn feed_at(&self, chat: i64, uid: i64, limit: usize, secs: u64, now: Instant) -> Option<Vec<i64>> {
        let mut q = self.map.entry(chat).or_default();
        let span = Duration::from_secs(secs);
        while q.front().is_some_and(|(at, _)| now.saturating_duration_since(*at) > span) {
            q.pop_front();
        }
        if !q.iter().any(|(_, u)| *u == uid) {
            q.push_back((now, uid));
        }
        if q.len() >= limit {
            return Some(q.drain(..).map(|(_, u)| u).collect());
        }
        None
    }

    pub fn sweep(&self) {
        let now = Instant::now();
        self.map.retain(|_, q| q.back().is_some_and(|(at, _)| now.saturating_duration_since(*at) < Duration::from_secs(300)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trips_at_limit_with_all_joiners() {
        let r = Raid::default();
        let t = Instant::now();
        assert!(r.feed_at(1, 10, 3, 30, t).is_none());
        assert!(r.feed_at(1, 11, 3, 30, t).is_none());
        assert_eq!(r.feed_at(1, 12, 3, 30, t), Some(vec![10, 11, 12]));
        assert!(r.feed_at(1, 13, 3, 30, t).is_none());
    }

    #[test]
    fn old_joins_expire() {
        let r = Raid::default();
        let t = Instant::now();
        r.feed_at(1, 10, 3, 30, t);
        r.feed_at(1, 11, 3, 30, t);
        assert!(r.feed_at(1, 12, 3, 30, t + Duration::from_secs(40)).is_none());
    }

    #[test]
    fn same_user_counts_once() {
        let r = Raid::default();
        let t = Instant::now();
        for _ in 0..5 {
            assert!(r.feed_at(1, 10, 3, 30, t).is_none());
        }
    }

    #[test]
    fn chats_are_isolated() {
        let r = Raid::default();
        let t = Instant::now();
        r.feed_at(1, 10, 2, 30, t);
        assert!(r.feed_at(2, 11, 2, 30, t).is_none());
    }
}
