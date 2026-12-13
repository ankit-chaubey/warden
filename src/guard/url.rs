// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::sync::LazyLock;

use ferogram::tl;
use ferogram::update::IncomingMessage;
use regex::Regex;

use crate::util::text::utf16_slice;

static RAW: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)(?:https?://|www\.|t\.me/|telegram\.me/)[^\s<>]+").unwrap());
static INVITE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)(?:t|telegram)\.me/(?:\+|joinchat/)").unwrap());

pub fn urls(msg: &IncomingMessage) -> Vec<String> {
    let text = msg.text().unwrap_or_default();
    let mut out = Vec::new();
    for e in msg.entities().into_iter().flatten() {
        match e {
            tl::enums::MessageEntity::Url(u) => out.push(utf16_slice(text, u.offset as usize, u.length as usize)),
            tl::enums::MessageEntity::TextUrl(u) => out.push(u.url.clone()),
            _ => {}
        }
    }
    out.extend(RAW.find_iter(text).map(|m| m.as_str().to_string()));
    out
}

pub fn host(url: &str) -> String {
    let u = url.trim().to_lowercase();
    let u = u.split_once("://").map_or(u.as_str(), |(_, r)| r);
    let u = u.split(['/', '?', '#']).next().unwrap_or("");
    let u = u.rsplit('@').next().unwrap_or("");
    let u = u.split(':').next().unwrap_or("");
    u.strip_prefix("www.").unwrap_or(u).to_string()
}

pub fn is_invite(url: &str) -> bool {
    INVITE.is_match(url)
}

pub fn allowed(url: &str, allow: &[String]) -> bool {
    let h = host(url);
    allow.iter().any(|a| h == *a || h.ends_with(&format!(".{a}")))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn host_extraction() {
        assert_eq!(host("https://www.Example.com/a?b=1"), "example.com");
        assert_eq!(host("http://user:pw@host.io:8080/x"), "host.io");
        assert_eq!(host("t.me/+abc"), "t.me");
    }

    #[test]
    fn allow_matches_subdomains_only() {
        let a = vec!["github.com".to_string()];
        assert!(allowed("https://github.com/x", &a));
        assert!(allowed("https://gist.github.com/x", &a));
        assert!(!allowed("https://evilgithub.com/x", &a));
        assert!(!allowed("https://github.com.evil.io", &a));
    }

    #[test]
    fn invite_detection() {
        assert!(is_invite("https://t.me/+AbCd"));
        assert!(is_invite("t.me/joinchat/xyz"));
        assert!(!is_invite("https://t.me/rustlang"));
    }

    #[test]
    fn raw_regex_finds_bare_links() {
        let hits: Vec<_> = RAW.find_iter("see www.a.com and t.me/x ok").map(|m| m.as_str()).collect();
        assert_eq!(hits, vec!["www.a.com", "t.me/x"]);
    }
}
