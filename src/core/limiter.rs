// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::time::{Duration, Instant};

use dashmap::DashMap;

const STRIKES: u8 = 3;
const WINDOW: Duration = Duration::from_secs(60);
const PENALTY: [u64; 5] = [30, 120, 600, 3600, 21_600];

#[derive(Debug, PartialEq, Eq)]
pub enum Verdict {
    Ok,
    Warn,
    Drop,
    Banned(u64),
}

struct Bucket {
    tokens: f64,
    at: Instant,
    strikes: u8,
    struck: Instant,
    level: usize,
    until: Option<Instant>,
}

pub struct Limiter {
    users: DashMap<i64, Bucket>,
    cap: f64,
    refill: f64,
}

impl Default for Limiter {
    fn default() -> Self {
        Limiter::new(5.0, 0.5)
    }
}

impl Limiter {
    pub fn new(cap: f64, refill: f64) -> Limiter {
        Limiter { users: DashMap::new(), cap, refill }
    }

    pub fn check(&self, uid: i64) -> Verdict {
        self.check_at(uid, Instant::now())
    }

    pub fn check_at(&self, uid: i64, now: Instant) -> Verdict {
        let mut b = self.users.entry(uid).or_insert_with(|| Bucket {
            tokens: self.cap,
            at: now,
            strikes: 0,
            struck: now,
            level: 0,
            until: None,
        });
        if let Some(u) = b.until {
            if now < u {
                return Verdict::Drop;
            }
            b.until = None;
        }
        let gained = now.saturating_duration_since(b.at).as_secs_f64() * self.refill;
        b.tokens = (b.tokens + gained).min(self.cap);
        b.at = now;
        if b.tokens >= 1.0 {
            b.tokens -= 1.0;
            return Verdict::Ok;
        }
        if now.saturating_duration_since(b.struck) > WINDOW {
            b.strikes = 0;
        }
        b.struck = now;
        b.strikes += 1;
        if b.strikes >= STRIKES {
            let secs = PENALTY[b.level.min(PENALTY.len() - 1)];
            b.level += 1;
            b.strikes = 0;
            b.until = Some(now + Duration::from_secs(secs));
            return Verdict::Banned(secs);
        }
        if b.strikes == 1 { Verdict::Warn } else { Verdict::Drop }
    }

    pub fn restore(&self, uid: i64, secs: u64) {
        let now = Instant::now();
        self.users.insert(
            uid,
            Bucket {
                tokens: 0.0,
                at: now,
                strikes: 0,
                struck: now,
                level: 1,
                until: Some(now + Duration::from_secs(secs)),
            },
        );
    }

    pub fn sweep(&self) {
        let now = Instant::now();
        self.users.retain(|_, b| {
            b.until.is_some_and(|u| u > now) || now.saturating_duration_since(b.at) < Duration::from_secs(900)
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_burst_then_warns_once() {
        let l = Limiter::default();
        let t = Instant::now();
        for _ in 0..5 {
            assert_eq!(l.check_at(1, t), Verdict::Ok);
        }
        assert_eq!(l.check_at(1, t), Verdict::Warn);
        assert_eq!(l.check_at(1, t), Verdict::Drop);
    }

    #[test]
    fn escalates_to_ban_then_longer() {
        let l = Limiter::default();
        let t = Instant::now();
        for _ in 0..5 {
            l.check_at(1, t);
        }
        l.check_at(1, t);
        l.check_at(1, t);
        assert_eq!(l.check_at(1, t), Verdict::Banned(30));
        assert_eq!(l.check_at(1, t + Duration::from_secs(10)), Verdict::Drop);
        let later = t + Duration::from_secs(40);
        for _ in 0..5 {
            l.check_at(1, later);
        }
        l.check_at(1, later);
        l.check_at(1, later);
        assert_eq!(l.check_at(1, later), Verdict::Banned(120));
    }

    #[test]
    fn refills_over_time() {
        let l = Limiter::default();
        let t = Instant::now();
        for _ in 0..5 {
            l.check_at(1, t);
        }
        assert_eq!(l.check_at(1, t + Duration::from_secs(4)), Verdict::Ok);
    }

    #[test]
    fn users_are_isolated() {
        let l = Limiter::default();
        let t = Instant::now();
        for _ in 0..8 {
            l.check_at(1, t);
        }
        assert_eq!(l.check_at(2, t), Verdict::Ok);
    }

    #[test]
    fn restore_drops() {
        let l = Limiter::default();
        l.restore(7, 60);
        assert_eq!(l.check(7), Verdict::Drop);
    }
}
