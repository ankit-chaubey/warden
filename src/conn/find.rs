// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

const CHAN: i64 = 1_000_000_000_000;

#[derive(Debug, PartialEq)]
pub enum Target {
    Key(i64),
    User(String),
    Name(String),
}

pub fn parse(arg: &str) -> Result<Target, &'static str> {
    let a = arg.trim();
    for pre in ["https://t.me/", "http://t.me/", "t.me/"] {
        if let Some(rest) = a.strip_prefix(pre) {
            if rest.starts_with('+') || rest.starts_with("joinchat") {
                return Err("Invite links cannot be resolved. Send the group id or @username.");
            }
            if let Some(c) = rest.strip_prefix("c/") {
                let id = c.split('/').next().and_then(|s| s.parse::<i64>().ok()).ok_or("Bad link.")?;
                return Ok(Target::Key(-CHAN - id));
            }
            let name = rest.split(['/', '?']).next().unwrap_or("");
            return if name.is_empty() { Err("Bad link.") } else { Ok(Target::User(name.to_string())) };
        }
    }
    if let Some(n) = a.strip_prefix('@') {
        return if n.is_empty() { Err("Bad username.") } else { Ok(Target::User(n.to_string())) };
    }
    match a.parse::<i64>() {
        Ok(v) if v <= -CHAN => Ok(Target::Key(v)),
        Ok(v) if v > 0 => Ok(Target::Key(-CHAN - v)),
        Ok(_) => Err("Only supergroups can be connected."),
        Err(_) if a.is_empty() => Err("Bad input."),
        Err(_) => Ok(Target::Name(a.to_string())),
    }
}

pub fn rank(titles: &[(i64, String)], q: &str) -> Vec<(i64, String)> {
    let q = q.to_lowercase();
    let mut hits: Vec<(bool, (i64, String))> = titles
        .iter()
        .filter(|(_, t)| t.to_lowercase().contains(&q))
        .map(|(k, t)| (t.to_lowercase() == q, (*k, t.clone())))
        .collect();
    hits.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.1.cmp(&b.1.1)));
    hits.into_iter().map(|(_, x)| x).take(20).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ids() {
        assert_eq!(parse("-1001234567890"), Ok(Target::Key(-1_001_234_567_890)));
        assert_eq!(parse("1234567890"), Ok(Target::Key(-1_001_234_567_890)));
        assert!(parse("-12345").is_err());
        assert!(parse("0").is_err());
    }

    #[test]
    fn parses_usernames_and_links() {
        assert_eq!(parse("@rustlang"), Ok(Target::User("rustlang".into())));
        assert_eq!(parse("https://t.me/rustlang"), Ok(Target::User("rustlang".into())));
        assert_eq!(parse("t.me/c/1234/56"), Ok(Target::Key(-1_000_000_001_234)));
        assert!(parse("https://t.me/+abc").is_err());
        assert!(parse("@").is_err());
    }

    #[test]
    fn names_fall_through() {
        assert_eq!(parse("Rust Devs"), Ok(Target::Name("Rust Devs".into())));
        assert!(parse("  ").is_err());
    }

    #[test]
    fn ranking_prefers_exact_then_alpha() {
        let t = vec![(1, "Rust Chat".to_string()), (2, "rust".to_string()), (3, "Learn Rust".to_string()), (4, "Go".to_string())];
        let r = rank(&t, "RUST");
        assert_eq!(r.iter().map(|x| x.0).collect::<Vec<_>>(), vec![2, 3, 1]);
    }
}
