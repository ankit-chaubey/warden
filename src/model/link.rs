// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use serde::{Deserialize, Serialize};

pub const MAX: usize = 20;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Link {
    #[serde(rename = "_id")]
    pub id: i64,
    #[serde(default)]
    pub conns: Vec<i64>,
    #[serde(default)]
    pub primary: i64,
}

impl Link {
    pub fn add(&mut self, key: i64) -> Result<(), &'static str> {
        if !self.conns.contains(&key) {
            if self.conns.len() >= MAX {
                return Err("You can keep at most 20 connections. Disconnect one first.");
            }
            self.conns.push(key);
        }
        self.primary = key;
        Ok(())
    }

    pub fn pick(&mut self, key: i64) -> bool {
        let known = self.conns.contains(&key);
        if known {
            self.primary = key;
        }
        known
    }

    pub fn remove(&mut self, key: i64) -> bool {
        let n = self.conns.len();
        self.conns.retain(|k| *k != key);
        if self.primary == key {
            self.primary = self.conns.first().copied().unwrap_or(0);
        }
        n != self.conns.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_makes_primary_without_duplicates() {
        let mut l = Link::default();
        l.add(-1).unwrap();
        l.add(-2).unwrap();
        l.add(-1).unwrap();
        assert_eq!(l.conns, vec![-1, -2]);
        assert_eq!(l.primary, -1);
    }

    #[test]
    fn pick_only_known() {
        let mut l = Link::default();
        l.add(-1).unwrap();
        assert!(!l.pick(-9));
        l.add(-2).unwrap();
        assert!(l.pick(-1));
        assert_eq!(l.primary, -1);
    }

    #[test]
    fn removing_primary_falls_back() {
        let mut l = Link::default();
        l.add(-1).unwrap();
        l.add(-2).unwrap();
        assert!(l.remove(-2));
        assert_eq!(l.primary, -1);
        assert!(l.remove(-1));
        assert_eq!(l.primary, 0);
        assert!(!l.remove(-1));
    }

    #[test]
    fn cap_is_enforced() {
        let mut l = Link::default();
        for i in 0..MAX as i64 {
            l.add(-i - 1).unwrap();
        }
        assert!(l.add(-999).is_err());
        assert!(l.add(-1).is_ok());
    }
}
