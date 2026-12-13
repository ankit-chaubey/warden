// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::sync::LazyLock;

use regex::{Captures, Regex};

use crate::model::rich::Fmt;
use crate::util::text::{esc, plain};

static HOLE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{([a-z]{2,10})\}").unwrap());

pub struct Vars<'a> {
    pub first: &'a str,
    pub last: &'a str,
    pub user: Option<&'a str>,
    pub id: i64,
    pub group: &'a str,
    pub link: &'a str,
    pub count: Option<i64>,
}

impl Vars<'_> {
    fn val(&self, key: &str, fmt: Fmt) -> Option<String> {
        let safe = |s: &str| match fmt {
            Fmt::Html => esc(s),
            Fmt::Md => plain(s),
        };
        let mention = || match fmt {
            Fmt::Html => format!("<a href=\"tg://user?id={}\">{}</a>", self.id, esc(self.first)),
            Fmt::Md => format!("[{}](tg://user?id={})", plain(self.first), self.id),
        };
        Some(match key {
            "first" => safe(self.first),
            "last" => safe(self.last),
            "full" => safe(format!("{} {}", self.first, self.last).trim()),
            "username" => self.user.map_or_else(mention, |u| safe(&format!("@{u}"))),
            "mention" => mention(),
            "id" => self.id.to_string(),
            "group" => safe(self.group),
            "link" => self.link.to_string(),
            "count" => self.count.map_or_else(String::new, |c| c.to_string()),
            "date" => chrono::Utc::now().format("%Y-%m-%d").to_string(),
            _ => return None,
        })
    }
}

pub fn fill(text: &str, v: &Vars, fmt: Fmt) -> String {
    HOLE.replace_all(text, |c: &Captures| v.val(&c[1], fmt).unwrap_or_else(|| c[0].to_string())).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vars() -> Vars<'static> {
        Vars { first: "Ann<", last: "Lee", user: Some("ann"), id: 42, group: "Rust & Co", link: "https://t.me/rc", count: Some(10) }
    }

    #[test]
    fn html_escapes_values() {
        let out = fill("Hi {first} in {group}", &vars(), Fmt::Html);
        assert_eq!(out, "Hi Ann&lt; in Rust &amp; Co");
    }

    #[test]
    fn mention_and_username() {
        let out = fill("{mention} {username}", &vars(), Fmt::Html);
        assert_eq!(out, "<a href=\"tg://user?id=42\">Ann&lt;</a> @ann");
    }

    #[test]
    fn username_falls_back_to_mention() {
        let mut v = vars();
        v.user = None;
        assert!(fill("{username}", &v, Fmt::Html).contains("tg://user?id=42"));
    }

    #[test]
    fn markdown_strips_specials() {
        let out = fill("{mention}", &vars(), Fmt::Md);
        assert_eq!(out, "[Ann](tg://user?id=42)");
    }

    #[test]
    fn unknown_keys_stay() {
        assert_eq!(fill("{nope} {id} {count}", &vars(), Fmt::Html), "{nope} 42 10");
    }

    #[test]
    fn full_trims() {
        let mut v = vars();
        v.last = "";
        assert_eq!(fill("{full}", &v, Fmt::Html), "Ann&lt;");
    }
}
