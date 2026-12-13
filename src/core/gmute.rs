// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::time::{Duration, Instant};

use dashmap::{DashMap, DashSet};

const TTL: Duration = Duration::from_secs(600);

#[derive(Default)]
pub struct Gmute {
    set: DashSet<i64>,
    done: DashMap<(i64, i64), Instant>,
}

impl Gmute {
    pub fn fill(&self, ids: Vec<i64>) {
        ids.into_iter().for_each(|i| {
            self.set.insert(i);
        });
    }

    pub fn has(&self, uid: i64) -> bool {
        self.set.contains(&uid)
    }

    pub fn add(&self, uid: i64) -> bool {
        self.set.insert(uid)
    }

    pub fn remove(&self, uid: i64) -> bool {
        self.done.retain(|(_, u), _| *u != uid);
        self.set.remove(&uid).is_some()
    }

    pub fn list(&self) -> Vec<i64> {
        let mut v: Vec<i64> = self.set.iter().map(|i| *i).collect();
        v.sort_unstable();
        v
    }

    pub fn restricted(&self, chat: i64, uid: i64) -> bool {
        self.done.get(&(chat, uid)).is_some_and(|t| t.elapsed() < TTL)
    }

    pub fn mark(&self, chat: i64, uid: i64) {
        self.done.insert((chat, uid), Instant::now());
    }

    pub fn sweep(&self) {
        self.done.retain(|_, t| t.elapsed() < TTL);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_remove() {
        let g = Gmute::default();
        assert!(g.add(5));
        assert!(!g.add(5));
        assert!(g.has(5));
        assert!(g.remove(5));
        assert!(!g.has(5));
    }

    #[test]
    fn remove_clears_restrict_marks() {
        let g = Gmute::default();
        g.add(5);
        g.mark(1, 5);
        assert!(g.restricted(1, 5));
        g.remove(5);
        assert!(!g.restricted(1, 5));
    }
}
