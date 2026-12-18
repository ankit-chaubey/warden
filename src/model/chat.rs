// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use serde::{Deserialize, Serialize};

pub use super::parts::{Flood, Links, MAX_TOPICS, Topic};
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
    #[serde(default)]
    pub notes: Vec<Reply>,
    #[serde(default)]
    pub rules: Option<Rich>,
    #[serde(default)]
    pub approved: Vec<i64>,
    #[serde(default)]
    pub topics: Vec<Topic>,
}

impl Chat {
    pub fn named(id: i64) -> Chat {
        Chat { id, ..Default::default() }
    }

    pub fn locks_for(&self, topic: Option<i32>) -> u32 {
        let extra = topic.and_then(|t| self.topics.iter().find(|x| x.id == t)).map_or(0, |t| t.locks);
        self.locks | extra
    }

    pub fn rules_for(&self, topic: Option<i32>) -> Option<&Rich> {
        topic.and_then(|t| self.topics.iter().find(|x| x.id == t)).and_then(|t| t.rules.as_ref()).or(self.rules.as_ref())
    }

    pub fn topic_mut(&mut self, id: i32) -> Result<&mut Topic, &'static str> {
        if !self.topics.iter().any(|t| t.id == id) {
            if self.topics.len() >= MAX_TOPICS {
                return Err("Too many topics have custom settings.");
            }
            self.topics.push(Topic { id, locks: 0, rules: None });
        }
        Ok(self.topics.iter_mut().find(|t| t.id == id).expect("topic just inserted"))
    }

    pub fn tidy_topics(&mut self) {
        self.topics.retain(|t| t.locks != 0 || t.rules.is_some());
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
    fn topic_locks_add_to_group_locks() {
        let mut c = Chat::named(1);
        c.locks = 0b01;
        c.topic_mut(7).unwrap().locks = 0b10;
        assert_eq!(c.locks_for(None), 0b01);
        assert_eq!(c.locks_for(Some(7)), 0b11);
        assert_eq!(c.locks_for(Some(8)), 0b01);
    }

    #[test]
    fn topic_rules_override_group_rules() {
        let mut c = Chat::named(1);
        let rich = |t: &str| Rich { text: t.into(), ..Default::default() };
        c.rules = Some(rich("group"));
        assert_eq!(c.rules_for(Some(7)).unwrap().text, "group");
        c.topic_mut(7).unwrap().rules = Some(rich("topic"));
        assert_eq!(c.rules_for(Some(7)).unwrap().text, "topic");
        assert_eq!(c.rules_for(None).unwrap().text, "group");
    }

    #[test]
    fn empty_topics_are_dropped_and_capped() {
        let mut c = Chat::named(1);
        c.topic_mut(7).unwrap();
        c.tidy_topics();
        assert!(c.topics.is_empty());
        for i in 0..MAX_TOPICS as i32 {
            c.topic_mut(i).unwrap().locks = 1;
        }
        assert!(c.topic_mut(999).is_err());
        assert!(c.topic_mut(3).is_ok());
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
