// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use dashmap::DashMap;
use ferogram::update::IncomingMessage;

pub enum Hit {
    Ok,
    Trip(Vec<IncomingMessage>),
    Cooling,
}

struct Track {
    hits: VecDeque<(Instant, IncomingMessage)>,
    cool: Option<Instant>,
}

#[derive(Default)]
pub struct Flood {
    map: DashMap<(i64, i64), Track>,
}

impl Flood {
    pub fn feed(&self, chat: i64, uid: i64, msg: &IncomingMessage, limit: usize, secs: u64) -> Hit {
        self.feed_at(chat, uid, msg, limit, secs, Instant::now())
    }

    pub fn feed_at(&self, chat: i64, uid: i64, msg: &IncomingMessage, limit: usize, secs: u64, now: Instant) -> Hit {
        let mut t = self.map.entry((chat, uid)).or_insert_with(|| Track { hits: VecDeque::new(), cool: None });
        if t.cool.is_some_and(|c| now < c) {
            return Hit::Cooling;
        }
        let span = Duration::from_secs(secs);
        while t.hits.front().is_some_and(|(at, _)| now.saturating_duration_since(*at) > span) {
            t.hits.pop_front();
        }
        t.hits.push_back((now, msg.clone()));
        if t.hits.len() > limit {
            t.cool = Some(now + Duration::from_secs(10));
            return Hit::Trip(t.hits.drain(..).map(|(_, m)| m).collect());
        }
        Hit::Ok
    }

    pub fn sweep(&self) {
        let now = Instant::now();
        self.map.retain(|_, t| {
            t.cool.is_some_and(|c| c > now) || t.hits.back().is_some_and(|(at, _)| now.saturating_duration_since(*at) < Duration::from_secs(300))
        });
    }
}
