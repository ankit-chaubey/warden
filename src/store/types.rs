// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use serde::{Deserialize, Serialize};

use crate::model::Rich;
use crate::util::rng::below;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Set {
    Gmute,
    Sudo,
}

impl Set {
    pub fn name(self) -> &'static str {
        match self {
            Set::Gmute => "gmute",
            Set::Sudo => "sudo",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Warn {
    #[serde(rename = "_id")]
    pub id: String,
    pub chat: i64,
    pub uid: i64,
    pub count: i32,
    #[serde(default)]
    pub why: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Pending {
    #[serde(rename = "_id")]
    pub id: String,
    pub chat: i64,
    pub uid: i64,
    pub msg: i32,
    pub ans: i32,
    pub due: i64,
}

impl Pending {
    pub fn new(chat: i64, uid: i64, msg: i32, ans: i32, due: i64) -> Pending {
        Pending { id: format!("{chat}:{uid}"), chat, uid, msg, ans, due }
    }
}

#[derive(Clone, Debug)]
pub struct Repeat {
    pub id: String,
    pub chat: i64,
    pub every: i64,
    pub next: i64,
    pub rich: Rich,
    pub wipe: bool,
    pub last: i32,
    pub fails: u8,
    pub by: i64,
}

impl Repeat {
    pub fn new_id() -> String {
        let ms = chrono::Utc::now().timestamp_millis() as u64;
        format!("{:012x}{:012x}", ms & 0xFFFF_FFFF_FFFF, below(1 << 48))
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Hist {
    pub chat: i64,
    pub uid: i64,
    pub admin: i64,
    pub act: String,
    pub reason: String,
    pub secs: i64,
    pub at: i64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeat_ids_are_24_hex_and_distinct() {
        let a = Repeat::new_id();
        let b = Repeat::new_id();
        assert_eq!(a.len(), 24);
        assert!(a.chars().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(a, b);
    }

    #[test]
    fn pending_key() {
        assert_eq!(Pending::new(-5, 7, 1, 0, 9).id, "-5:7");
    }
}
