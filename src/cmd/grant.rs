// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::core::roles::Rights;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Grant {
    pub info: bool,
    pub del: bool,
    pub ban: bool,
    pub invite: bool,
    pub pin: bool,
    pub promote: bool,
}

impl Grant {
    pub fn starter() -> Grant {
        Grant { del: true, ban: true, invite: true, pin: true, ..Default::default() }
    }

    pub fn of(r: &Rights) -> Grant {
        Grant { info: r.info, del: r.del, ban: r.ban, invite: r.invite, pin: r.pin, promote: r.promote }
    }

    fn set(&mut self, name: &str, v: bool) -> bool {
        match name {
            "info" => self.info = v,
            "delete" | "del" => self.del = v,
            "ban" => self.ban = v,
            "invite" => self.invite = v,
            "pin" => self.pin = v,
            "promote" => self.promote = v,
            "full" => *self = Grant { info: v, del: v, ban: v, invite: v, pin: v, promote: v },
            "none" => *self = Grant::default(),
            _ => return false,
        }
        true
    }

    pub fn apply(&mut self, tokens: &[&str]) -> Result<(), String> {
        for t in tokens {
            let (v, name) = match t.strip_prefix('-') {
                Some(n) => (false, n),
                None => (true, t.trim_start_matches('+')),
            };
            if !self.set(&name.to_lowercase(), v) {
                return Err(format!("Unknown right: {t}"));
            }
        }
        Ok(())
    }

    pub fn within(&self, r: &Rights) -> bool {
        r.creator
            || (!self.info || r.info)
                && (!self.del || r.del)
                && (!self.ban || r.ban)
                && (!self.invite || r.invite)
                && (!self.pin || r.pin)
                && (!self.promote || r.promote)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_and_remove_tokens() {
        let mut g = Grant::starter();
        g.apply(&["+info", "-ban"]).unwrap();
        assert!(g.info && !g.ban && g.del);
    }

    #[test]
    fn full_and_none() {
        let mut g = Grant::default();
        g.apply(&["full"]).unwrap();
        assert!(g.promote && g.pin);
        g.apply(&["none", "pin"]).unwrap();
        assert!(g.pin && !g.del);
    }

    #[test]
    fn unknown_token_errors() {
        assert!(Grant::default().apply(&["fly"]).is_err());
    }

    #[test]
    fn subset_check() {
        let mine = Rights { admin: true, member: true, ban: true, ..Default::default() };
        assert!(Grant { ban: true, ..Default::default() }.within(&mine));
        assert!(!Grant { pin: true, ..Default::default() }.within(&mine));
        assert!(Grant::starter().within(&Rights::owner()));
    }
}
