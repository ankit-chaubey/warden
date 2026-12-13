// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

pub struct Cmd<'a> {
    pub name: String,
    pub rest: &'a str,
}

pub fn parse<'a>(text: &'a str, me: &str) -> Option<Cmd<'a>> {
    let body = text.strip_prefix('/')?;
    let (head, rest) = match body.find(char::is_whitespace) {
        Some(i) => (&body[..i], body[i..].trim_start()),
        None => (body, ""),
    };
    let (name, tag) = match head.split_once('@') {
        Some((n, t)) => (n, Some(t)),
        None => (head, None),
    };
    if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
        return None;
    }
    if tag.is_some_and(|t| !t.eq_ignore_ascii_case(me)) {
        return None;
    }
    Some(Cmd { name: name.to_ascii_lowercase(), rest })
}

pub fn head(s: &str) -> (&str, &str) {
    let s = s.trim_start();
    match s.find(char::is_whitespace) {
        Some(i) => (&s[..i], s[i..].trim_start()),
        None => (s, ""),
    }
}

pub fn words(s: &str) -> Vec<&str> {
    s.split_whitespace().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_basic() {
        let c = parse("/Ban 123 spam", "bot").unwrap();
        assert_eq!(c.name, "ban");
        assert_eq!(c.rest, "123 spam");
    }

    #[test]
    fn honors_bot_tag() {
        assert!(parse("/ping@other", "bot").is_none());
        assert!(parse("/ping@BOT", "bot").is_some());
    }

    #[test]
    fn rejects_non_commands() {
        assert!(parse("hello", "bot").is_none());
        assert!(parse("/", "bot").is_none());
        assert!(parse("/a-b", "bot").is_none());
    }

    #[test]
    fn head_splits() {
        assert_eq!(head("  a b c"), ("a", "b c"));
        assert_eq!(head("a"), ("a", ""));
    }
}
