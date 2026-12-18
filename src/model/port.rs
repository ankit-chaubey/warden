// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use serde::{Deserialize, Serialize};

use super::chat::{Chat, Flood, Links, Reply, Topic, Welcome};
use super::quiet::{Mode, Win};
use super::rich::Rich;
use super::safety::{Captcha, Raid, Spam, WarnCfg};

const VERSION: u8 = 1;
const MAX_WORDS: usize = 300;
const MAX_REPLIES: usize = 100;
const MAX_ALLOW: usize = 100;
const MAX_KEY: usize = 64;

#[derive(Serialize, Deserialize)]
pub struct Portable {
    pub v: u8,
    pub welcome: Welcome,
    pub locks: u32,
    pub words: Vec<String>,
    pub replies: Vec<Reply>,
    pub links: Links,
    pub flood: Flood,
    pub win: Option<Win>,
    pub mode: Mode,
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
    pub notes: Vec<Reply>,
    #[serde(default)]
    pub rules: Option<Rich>,
    #[serde(default)]
    pub topics: Vec<Topic>,
}

impl Chat {
    pub fn export(&self) -> Portable {
        Portable {
            v: VERSION,
            welcome: self.welcome.clone(),
            locks: self.locks,
            words: self.words.clone(),
            replies: self.replies.clone(),
            links: self.links.clone(),
            flood: self.flood.clone(),
            win: self.quiet.win,
            mode: self.quiet.mode,
            approve: self.approve,
            captcha: self.captcha.clone(),
            warn: self.warn.clone(),
            raid: Raid { until: 0, ..self.raid.clone() },
            goodbye: self.goodbye.clone(),
            disabled: self.disabled.clone(),
            spam: self.spam.clone(),
            notes: self.notes.clone(),
            rules: self.rules.clone(),
            topics: self.topics.clone(),
        }
    }

    pub fn import(&mut self, p: Portable) -> Result<(), &'static str> {
        if p.v != VERSION {
            return Err("unsupported export version");
        }
        if p.words.len() > MAX_WORDS || p.replies.len() > MAX_REPLIES || p.links.allow.len() > MAX_ALLOW {
            return Err("export has too many entries");
        }
        if p.replies.iter().any(|r| r.key.is_empty() || r.key.len() > MAX_KEY || !r.rich.valid()) {
            return Err("export has an invalid filter");
        }
        if p.welcome.rich.as_ref().is_some_and(|r| !r.valid()) {
            return Err("export has an invalid welcome");
        }
        if p.flood.limit == 0 || p.flood.secs == 0 || p.flood.mute < 0 {
            return Err("export has invalid flood values");
        }
        if p.win.is_some_and(|w| w.from >= 1440 || w.to >= 1440 || w.off.abs() > 840) {
            return Err("export has an invalid night window");
        }
        if !(30..=3600).contains(&p.captcha.secs) || !(2..=20).contains(&p.warn.limit) || p.warn.secs < 0 {
            return Err("export has invalid captcha or warn values");
        }
        if p.raid.limit < 2 || p.raid.secs == 0 || !(60..=86_400).contains(&p.raid.hold) || p.raid.act == super::safety::Act::Mute {
            return Err("export has invalid raid values");
        }
        if p.disabled.len() > 50 || p.spam.emoji > 50 || p.spam.mentions > 30 || p.spam.secs < 0 || p.goodbye.rich.as_ref().is_some_and(|r| !r.valid()) {
            return Err("export has invalid spam, goodbye or disabled values");
        }
        let bad_note = |r: &Reply| r.key.is_empty() || r.key.len() > MAX_KEY || !r.rich.valid();
        if p.notes.len() > MAX_REPLIES || p.notes.iter().any(bad_note) || p.rules.as_ref().is_some_and(|r| !r.valid()) {
            return Err("export has invalid notes or rules");
        }
        if p.topics.len() > super::chat::MAX_TOPICS || p.topics.iter().any(|t| t.locks >> 16 != 0 || t.rules.as_ref().is_some_and(|r| !r.valid())) {
            return Err("export has invalid topics");
        }
        self.notes = p.notes;
        self.rules = p.rules;
        self.topics = p.topics;
        self.goodbye = p.goodbye;
        self.disabled = p.disabled;
        self.spam = p.spam;
        self.captcha = p.captcha;
        self.warn = p.warn;
        self.raid = Raid { until: self.raid.until, ..p.raid };
        self.welcome = p.welcome;
        self.locks = p.locks & ((1 << 16) - 1);
        self.words = p.words.into_iter().map(|w| w.to_lowercase()).collect();
        self.replies = p.replies;
        self.links = p.links;
        self.flood = p.flood;
        self.quiet.win = p.win;
        self.quiet.mode = p.mode;
        self.approve = p.approve;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::rich::{Fmt, Rich};

    fn sample() -> Chat {
        let mut c = Chat::named(9);
        c.locks = 0b101;
        c.words = vec!["spam".into()];
        c.replies.push(Reply { key: "hi".into(), rich: Rich { fmt: Fmt::Html, text: "hello".into(), ..Default::default() } });
        c
    }

    #[test]
    fn roundtrip_between_chats() {
        let src = sample();
        let json = serde_json::to_string(&src.export()).unwrap();
        let mut dst = Chat::named(10);
        dst.import(serde_json::from_str(&json).unwrap()).unwrap();
        assert_eq!(dst.locks, 0b101);
        assert_eq!(dst.words, vec!["spam"]);
        assert_eq!(dst.replies.len(), 1);
        assert_eq!(dst.id, 10);
    }

    #[test]
    fn rejects_bad_version_and_sizes() {
        let mut p = sample().export();
        p.v = 9;
        assert!(Chat::named(1).import(p).is_err());
        let mut p = sample().export();
        p.words = vec!["x".into(); MAX_WORDS + 1];
        assert!(Chat::named(1).import(p).is_err());
    }

    #[test]
    fn rejects_invalid_window() {
        let mut p = sample().export();
        p.win = Some(Win { from: 2000, to: 1, off: 0 });
        assert!(Chat::named(1).import(p).is_err());
    }

    #[test]
    fn import_masks_unknown_lock_bits() {
        let mut p = sample().export();
        p.locks = u32::MAX;
        let mut c = Chat::named(1);
        c.import(p).unwrap();
        assert_eq!(c.locks, 0xFFFF);
    }
}
