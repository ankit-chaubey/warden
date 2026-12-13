// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::time::{Duration, Instant};

use dashmap::DashMap;

const TTL: Duration = Duration::from_secs(900);

#[derive(Default)]
pub struct Marks {
    map: DashMap<(i64, i64), (i32, Instant)>,
}

impl Marks {
    pub fn set(&self, chat: i64, user: i64, id: i32) {
        self.map.insert((chat, user), (id, Instant::now()));
    }

    pub fn take(&self, chat: i64, user: i64) -> Option<i32> {
        let (_, (id, at)) = self.map.remove(&(chat, user))?;
        (at.elapsed() < TTL).then_some(id)
    }

    pub fn sweep(&self) {
        self.map.retain(|_, (_, at)| at.elapsed() < TTL);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn take_consumes() {
        let m = Marks::default();
        m.set(1, 2, 50);
        assert_eq!(m.take(1, 2), Some(50));
        assert_eq!(m.take(1, 2), None);
    }

    #[test]
    fn scoped_by_chat_and_user() {
        let m = Marks::default();
        m.set(1, 2, 50);
        assert_eq!(m.take(1, 3), None);
        assert_eq!(m.take(9, 2), None);
    }
}
