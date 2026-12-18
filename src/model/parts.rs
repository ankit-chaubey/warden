// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use serde::{Deserialize, Serialize};

use super::rich::Rich;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Topic {
    pub id: i32,
    #[serde(default)]
    pub locks: u32,
    #[serde(default)]
    pub rules: Option<Rich>,
}

pub const MAX_TOPICS: usize = 50;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Links {
    #[serde(default)]
    pub allow: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Flood {
    #[serde(default)]
    pub on: bool,
    pub limit: u8,
    pub secs: u8,
    pub mute: i64,
}

impl Default for Flood {
    fn default() -> Self {
        Flood { on: false, limit: 6, secs: 5, mute: 300 }
    }
}
