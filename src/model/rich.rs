// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::sync::LazyLock;

use regex::Regex;
use serde::{Deserialize, Serialize};

use super::media::Media;
use crate::util::text::unesc;

static TOKEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{btn:([^|{}]{1,64})\|(\{link\}|[^{}]{1,512})\}").unwrap());
static ANY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\{btn:(?:[^{}]|\{link\})*\}").unwrap());

pub const MAX_TEXT: usize = 3500;
pub const MAX_CAPTION: usize = 1000;
pub const MAX_BTNS: usize = 8;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Fmt {
    #[default]
    Html,
    Md,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Btn {
    pub t: String,
    pub u: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Rich {
    pub fmt: Fmt,
    pub text: String,
    #[serde(default)]
    pub rows: Vec<Vec<Btn>>,
    #[serde(default)]
    pub media: Option<Media>,
}

fn url_ok(u: &str) -> bool {
    let u = u.trim();
    u == "{link}" || u.starts_with("https://") || u.starts_with("http://") || u.starts_with("tg://") || u.starts_with("t.me/")
}

pub fn rows(plain: &str) -> Vec<Vec<Btn>> {
    let mut out = Vec::new();
    let mut n = 0;
    for line in plain.lines() {
        let mut row = Vec::new();
        for c in TOKEN.captures_iter(line) {
            let (t, u) = (unesc(c[1].trim()), unesc(c[2].trim()));
            if t.is_empty() || !url_ok(&u) || n >= MAX_BTNS {
                continue;
            }
            n += 1;
            row.push(Btn { t, u });
        }
        if !row.is_empty() {
            out.push(row);
        }
    }
    out
}

pub fn strip(s: &str) -> String {
    ANY.replace_all(s, "").lines().map(str::trim_end).collect::<Vec<_>>().join("\n").trim().to_string()
}

impl Rich {
    pub fn parse(fmt: Fmt, plain: &str, body: &str, media: Option<Media>) -> Option<Rich> {
        let text = strip(body);
        let r = Rich { fmt, text, rows: rows(plain), media };
        r.valid().then_some(r)
    }

    pub fn valid(&self) -> bool {
        let cap = if self.media.is_some() { MAX_CAPTION } else { MAX_TEXT };
        (!self.text.is_empty() || self.media.is_some())
            && self.text.chars().count() <= cap
            && self.rows.iter().map(Vec::len).sum::<usize>() <= MAX_BTNS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_group_by_line() {
        let p = "Hi\n{btn:Rules|https://a.b}{btn:Chat|https://c.d}\n{btn:Site|https://e.f}";
        let r = rows(p);
        assert_eq!(r.len(), 2);
        assert_eq!(r[0].len(), 2);
        assert_eq!(r[1][0].t, "Site");
    }

    #[test]
    fn rejects_bad_urls() {
        assert!(rows("{btn:x|javascript:alert(1)}").is_empty());
        assert!(rows("{btn:x|ftp://a}").is_empty());
    }

    #[test]
    fn allows_link_placeholder() {
        assert_eq!(rows("{btn:Join|{link}}").len(), 1);
        assert_eq!(strip("a {btn:Join|{link}}"), "a");
    }

    #[test]
    fn strip_removes_tokens_even_in_html() {
        let h = "<b>Hi</b>\n{btn:Rules|<a href=\"https://a.b\">https://a.b</a>}\nbye";
        assert_eq!(strip(h), "<b>Hi</b>\n\nbye");
    }

    #[test]
    fn parse_enforces_limits() {
        assert!(Rich::parse(Fmt::Html, "", "   ", None).is_none());
        assert!(Rich::parse(Fmt::Html, "", &"x".repeat(4000), None).is_none());
        let r = Rich::parse(Fmt::Html, "a\n{btn:A|https://x.y}", "a\n{btn:A|https://x.y}", None).unwrap();
        assert_eq!(r.text, "a");
        assert_eq!(r.rows.len(), 1);
    }

    fn photo() -> Media {
        Media { doc: false, id: 1, hash: 2, fref: String::new(), src: None }
    }

    #[test]
    fn media_allows_empty_text_but_short_caption() {
        assert!(Rich::parse(Fmt::Html, "", "", Some(photo())).is_some());
        assert!(Rich::parse(Fmt::Html, "", &"x".repeat(1001), Some(photo())).is_none());
        assert!(Rich::parse(Fmt::Html, "", &"x".repeat(1000), Some(photo())).is_some());
    }
}
