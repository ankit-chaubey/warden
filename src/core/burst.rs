// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::time::Instant;

use dashmap::DashMap;

pub struct Burst {
    map: DashMap<i64, (f64, Instant)>,
    cap: f64,
    refill: f64,
}

impl Burst {
    pub fn new(cap: f64, refill: f64) -> Burst {
        Burst { map: DashMap::new(), cap, refill }
    }

    pub fn take(&self, key: i64) -> bool {
        self.take_at(key, Instant::now())
    }

    pub fn take_at(&self, key: i64, now: Instant) -> bool {
        let mut e = self.map.entry(key).or_insert((self.cap, now));
        let gained = now.saturating_duration_since(e.1).as_secs_f64() * self.refill;
        e.0 = (e.0 + gained).min(self.cap);
        e.1 = now;
        if e.0 >= 1.0 {
            e.0 -= 1.0;
            return true;
        }
        false
    }

    pub fn sweep(&self) {
        let now = Instant::now();
        self.map.retain(|_, (_, at)| now.saturating_duration_since(*at).as_secs() < 300);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn normal_use_is_never_blocked() {
        let b = Burst::new(4.0, 0.5);
        let t = Instant::now();
        for i in 0..10 {
            assert!(b.take_at(1, t + Duration::from_secs(i * 3)));
        }
    }

    #[test]
    fn burst_is_capped_then_recovers() {
        let b = Burst::new(4.0, 0.5);
        let t = Instant::now();
        let ok = (0..10).filter(|_| b.take_at(1, t)).count();
        assert_eq!(ok, 4);
        assert!(b.take_at(1, t + Duration::from_secs(2)));
    }

    #[test]
    fn keys_are_independent() {
        let b = Burst::new(1.0, 0.1);
        let t = Instant::now();
        assert!(b.take_at(1, t));
        assert!(!b.take_at(1, t));
        assert!(b.take_at(2, t));
    }
}
