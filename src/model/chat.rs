// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use serde::{Deserialize, Serialize};

use super::quiet::Quiet;
use super::rich::Rich;
use super::safety::{Captcha, Raid, Spam, WarnCfg};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Welcome {
    #[serde(default)]
    pub on: bool,
    #[serde(default)]
    pub rich: Option<Rich>,
    #[serde(default)]
    pub wipe: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Reply {
    pub key: String,
    pub rich: Rich,
}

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

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Chat {
    #[serde(rename = "_id")]
    pub id: i64,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub user: Option<String>,
    #[serde(default)]
    pub link: String,
    #[serde(default)]
    pub welcome: Welcome,
    #[serde(default)]
    pub locks: u32,
    #[serde(default)]
    pub words: Vec<String>,
    #[serde(default)]
    pub replies: Vec<Reply>,
    #[serde(default)]
    pub links: Links,
    #[serde(default)]
    pub flood: Flood,
    #[serde(default)]
    pub quiet: Quiet,
    #[serde(default)]
    pub approve: bool,
    #[serde(default)]
    pub captcha: Captcha,
    #[serde(default)]
    pub warn: WarnCfg,
    #[serde(default)]
    pub raid: Raid,
    #[serde(default)]
    pub goodbye: Welcome,
    #[serde(default)]
    pub disabled: Vec<String>,
    #[serde(default)]
    pub spam: Spam,
    #[serde(default)]
    pub log: i64,
}

impl Chat {
    pub fn named(id: i64) -> Chat {
        Chat { id, ..Default::default() }
    }

    pub fn public_link(&self) -> String {
        match (&self.user, self.link.is_empty()) {
            (_, false) => self.link.clone(),
            (Some(u), _) => format!("https://t.me/{u}"),
            _ => String::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn link_prefers_manual() {
        let mut c = Chat::named(1);
        c.user = Some("grp".into());
        assert_eq!(c.public_link(), "https://t.me/grp");
        c.link = "https://t.me/+abc".into();
        assert_eq!(c.public_link(), "https://t.me/+abc");
    }

    #[test]
    fn empty_link() {
        assert_eq!(Chat::named(1).public_link(), "");
    }

    #[test]
    fn bson_defaults_fill_missing() {
        let c: Chat = serde_json::from_str(r#"{"_id": 5}"#).unwrap();
        assert_eq!(c.flood.limit, 6);
        assert!(!c.welcome.on);
    }
}
