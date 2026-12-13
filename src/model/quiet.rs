// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Win {
    pub from: u16,
    pub to: u16,
    pub off: i16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Mode {
    #[default]
    Delete,
    Lock,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Quiet {
    #[serde(default)]
    pub win: Option<Win>,
    #[serde(default)]
    pub until: i64,
    #[serde(default)]
    pub mode: Mode,
    #[serde(default)]
    pub on: bool,
    #[serde(default)]
    pub flip: u32,
}

impl Win {
    pub fn has(&self, now: i64) -> bool {
        let m = ((now.div_euclid(60) + self.off as i64).rem_euclid(1440)) as u16;
        if self.from <= self.to {
            m >= self.from && m < self.to
        } else {
            m >= self.from || m < self.to
        }
    }
}

impl Quiet {
    pub fn active(&self, now: i64) -> bool {
        self.until > now || self.win.is_some_and(|w| w.has(now))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(h: i64, m: i64) -> i64 {
        h * 3600 + m * 60
    }

    #[test]
    fn same_day_window() {
        let w = Win { from: 9 * 60, to: 17 * 60, off: 0 };
        assert!(w.has(at(9, 0)));
        assert!(w.has(at(16, 59)));
        assert!(!w.has(at(17, 0)));
        assert!(!w.has(at(8, 59)));
    }

    #[test]
    fn overnight_window() {
        let w = Win { from: 23 * 60, to: 6 * 60, off: 0 };
        assert!(w.has(at(23, 0)));
        assert!(w.has(at(2, 30)));
        assert!(!w.has(at(6, 0)));
        assert!(!w.has(at(12, 0)));
    }

    #[test]
    fn offset_shifts_clock() {
        let w = Win { from: 23 * 60, to: 6 * 60, off: 330 };
        assert!(w.has(at(18, 0)));
        assert!(!w.has(at(12, 0)));
    }

    #[test]
    fn manual_until() {
        let q = Quiet { until: 1000, ..Default::default() };
        assert!(q.active(999));
        assert!(!q.active(1000));
    }

    #[test]
    fn negative_offset_wraps() {
        let w = Win { from: 22 * 60, to: 23 * 60, off: -300 };
        assert!(w.has(at(3, 30)));
    }
}
