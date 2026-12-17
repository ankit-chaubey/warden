// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Act {
    Ban,
    #[default]
    Kick,
    Mute,
}

impl Act {
    pub fn parse(t: &[&str]) -> Option<(Act, i64)> {
        let act = match t.first()?.to_lowercase().as_str() {
            "ban" => Act::Ban,
            "kick" => Act::Kick,
            "mute" => Act::Mute,
            _ => return None,
        };
        match t.get(1) {
            None => Some((act, 0)),
            Some(d) => crate::util::dur::parse(d).filter(|s| *s >= 30).map(|s| (act, s)),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Act::Ban => "ban",
            Act::Kick => "kick",
            Act::Mute => "mute",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Captcha {
    pub on: bool,
    pub math: bool,
    pub secs: i64,
}

impl Default for Captcha {
    fn default() -> Self {
        Captcha { on: false, math: false, secs: 120 }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct WarnCfg {
    pub limit: u8,
    pub act: Act,
    pub secs: i64,
}

impl Default for WarnCfg {
    fn default() -> Self {
        WarnCfg { limit: 3, act: Act::Mute, secs: 86_400 }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Raid {
    pub on: bool,
    pub limit: u8,
    pub secs: u8,
    pub hold: i64,
    pub act: Act,
    pub until: i64,
}

impl Default for Raid {
    fn default() -> Self {
        Raid { on: false, limit: 8, secs: 30, hold: 600, act: Act::Kick, until: 0 }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum SpamAct {
    #[default]
    Delete,
    Warn,
    Mute,
    Ban,
}

impl SpamAct {
    pub fn parse(t: &[&str]) -> Option<(SpamAct, i64)> {
        let act = match t.first()?.to_lowercase().as_str() {
            "delete" => return t.get(1).is_none().then_some((SpamAct::Delete, 0)),
            "warn" => return t.get(1).is_none().then_some((SpamAct::Warn, 0)),
            "mute" => SpamAct::Mute,
            "ban" => SpamAct::Ban,
            _ => return None,
        };
        match t.get(1) {
            None => Some((act, 0)),
            Some(d) => crate::util::dur::parse(d).filter(|s| *s >= 30).map(|s| (act, s)),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            SpamAct::Delete => "delete",
            SpamAct::Warn => "warn",
            SpamAct::Mute => "mute",
            SpamAct::Ban => "ban",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Spam {
    pub repeat: bool,
    pub emoji: u8,
    pub mentions: u8,
    pub fwd: bool,
    pub act: SpamAct,
    pub secs: i64,
}

impl Default for Spam {
    fn default() -> Self {
        Spam { repeat: false, emoji: 0, mentions: 0, fwd: false, act: SpamAct::Delete, secs: 3600 }
    }
}

impl Spam {
    pub fn any(&self) -> bool {
        self.repeat || self.emoji > 0 || self.mentions > 0 || self.fwd
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_acts() {
        assert_eq!(Act::parse(&["ban"]), Some((Act::Ban, 0)));
        assert_eq!(Act::parse(&["MUTE", "2h"]), Some((Act::Mute, 7200)));
        assert_eq!(Act::parse(&["mute", "5s"]), None);
        assert_eq!(Act::parse(&["fly"]), None);
        assert_eq!(Act::parse(&[]), None);
    }

    #[test]
    fn parses_spam_actions() {
        assert_eq!(SpamAct::parse(&["delete"]), Some((SpamAct::Delete, 0)));
        assert_eq!(SpamAct::parse(&["warn"]), Some((SpamAct::Warn, 0)));
        assert_eq!(SpamAct::parse(&["mute", "1h"]), Some((SpamAct::Mute, 3600)));
        assert_eq!(SpamAct::parse(&["ban"]), Some((SpamAct::Ban, 0)));
        assert_eq!(SpamAct::parse(&["warn", "1h"]), None);
        assert_eq!(SpamAct::parse(&["mute", "5s"]), None);
        assert_eq!(SpamAct::parse(&["x"]), None);
    }

    #[test]
    fn spam_any_flag() {
        assert!(!Spam::default().any());
        assert!(Spam { emoji: 5, ..Default::default() }.any());
    }

    #[test]
    fn missing_fields_use_defaults() {
        let r: Raid = serde_json::from_str(r#"{"on": true}"#).unwrap();
        assert_eq!((r.limit, r.secs, r.hold), (8, 30, 600));
        let w: WarnCfg = serde_json::from_str("{}").unwrap();
        assert_eq!(w.limit, 3);
    }
}
