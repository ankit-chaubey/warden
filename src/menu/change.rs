// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::core::roles::Need;
use crate::model::Chat;
use crate::model::Kind;
use crate::model::kind::mask;
use crate::model::quiet::Mode;
use crate::model::safety::{Act, SpamAct};

pub const UNKNOWN: &str = "Unknown action.";

pub fn need(page: &str) -> Need {
    match page {
        "lock" => Need::Del,
        "flood" | "cap" | "raid" | "warn" | "spam" => Need::Ban,
        "join" => Need::Invite,
        _ => Need::Info,
    }
}

fn num<T: std::str::FromStr + PartialEq>(s: Option<&&str>, ok: &[T]) -> Option<T> {
    let v: T = s?.parse().ok()?;
    ok.contains(&v).then_some(v)
}

pub fn apply(c: &mut Chat, p: &[&str], now: i64) -> Result<(), &'static str> {
    let (page, op, args) = match p {
        [page, op, args @ ..] => (*page, *op, args),
        _ => return Err(UNKNOWN),
    };
    match (page, op) {
        ("wel", "tog") => {
            if !c.welcome.on && c.welcome.rich.is_none() {
                return Err("Set a message first with /setwelcome.");
            }
            c.welcome.on = !c.welcome.on;
        }
        ("wel", "wipe") => c.welcome.wipe = num(args.first(), &[0u32, 30, 60, 300]).ok_or(UNKNOWN)?,
        ("lock", "media") => {
            let m = mask(&Kind::parse("media").unwrap_or_default());
            if c.locks & m == m { c.locks &= !m } else { c.locks |= m }
        }
        ("lock", name) => {
            let kinds = Kind::parse(name).ok_or(UNKNOWN)?;
            c.locks ^= mask(&kinds);
        }
        ("flood", "tog") => c.flood.on = !c.flood.on,
        ("flood", "preset") => {
            let l = num(args.first(), &[4u8, 6, 10]).ok_or(UNKNOWN)?;
            c.flood.limit = l;
            c.flood.secs = if l == 10 { 10 } else { 5 };
            c.flood.on = true;
        }
        ("flood", "mute") => c.flood.mute = num(args.first(), &[300i64, 3600, 86_400]).ok_or(UNKNOWN)?,
        ("cap", "tog") => c.captcha.on = !c.captcha.on,
        ("cap", "mode") => c.captcha.math = *args.first().ok_or(UNKNOWN)? == "math",
        ("cap", "time") => c.captcha.secs = num(args.first(), &[60i64, 120, 300]).ok_or(UNKNOWN)?,
        ("raid", "tog") => c.raid.on = !c.raid.on,
        ("raid", "preset") => {
            let (l, s) = match num(args.first(), &[5u8, 8, 15]).ok_or(UNKNOWN)? {
                5 => (5, 30),
                8 => (8, 30),
                _ => (15, 60),
            };
            c.raid.limit = l;
            c.raid.secs = s;
            c.raid.on = true;
        }
        ("raid", "act") => c.raid.act = if *args.first().ok_or(UNKNOWN)? == "ban" { Act::Ban } else { Act::Kick },
        ("raid", "hold") => c.raid.hold = num(args.first(), &[600i64, 3600, 21_600]).ok_or(UNKNOWN)?,
        ("raid", "start") => c.raid.until = now + c.raid.hold,
        ("raid", "stop") => c.raid.until = 0,
        ("warn", "limit") => c.warn.limit = num(args.first(), &[2u8, 3, 5, 10]).ok_or(UNKNOWN)?,
        ("warn", "act") => {
            let (a, s) = match *args.first().ok_or(UNKNOWN)? {
                "ban" => (Act::Ban, 0),
                "kick" => (Act::Kick, 0),
                "mute" => (Act::Mute, 86_400),
                _ => return Err(UNKNOWN),
            };
            c.warn.act = a;
            c.warn.secs = s;
        }
        ("night", "mode") => c.quiet.mode = if *args.first().ok_or(UNKNOWN)? == "lock" { Mode::Lock } else { Mode::Delete },
        ("night", "sil") => {
            let s = num(args.first(), &[0i64, 3600, 28_800]).ok_or(UNKNOWN)?;
            c.quiet.until = if s == 0 { 0 } else { now + s };
        }
        ("night", "off") => c.quiet.win = None,
        ("join", "tog") => c.approve = !c.approve,
        ("spam", "repeat") => c.spam.repeat = !c.spam.repeat,
        ("spam", "fwd") => c.spam.fwd = !c.spam.fwd,
        ("spam", "emoji") => c.spam.emoji = num(args.first(), &[0u8, 5, 10, 20]).ok_or(UNKNOWN)?,
        ("spam", "mentions") => c.spam.mentions = num(args.first(), &[0u8, 3, 5, 10]).ok_or(UNKNOWN)?,
        ("spam", "act") => {
            c.spam.act = match *args.first().ok_or(UNKNOWN)? {
                "delete" => SpamAct::Delete,
                "warn" => SpamAct::Warn,
                "mute" => SpamAct::Mute,
                "ban" => SpamAct::Ban,
                _ => return Err(UNKNOWN),
            }
        }
        _ => return Err(UNKNOWN),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(c: &mut Chat, s: &str) -> Result<(), &'static str> {
        apply(c, &s.split(':').collect::<Vec<_>>(), 1000)
    }

    #[test]
    fn welcome_needs_message_first() {
        let mut c = Chat::named(1);
        assert!(run(&mut c, "wel:tog").is_err());
        c.welcome.rich = Some(Default::default());
        run(&mut c, "wel:tog").unwrap();
        assert!(c.welcome.on);
    }

    #[test]
    fn lock_toggles_one_kind_and_media_group() {
        let mut c = Chat::named(1);
        run(&mut c, "lock:photo").unwrap();
        assert_eq!(c.locks, Kind::Photo.bit());
        run(&mut c, "lock:photo").unwrap();
        assert_eq!(c.locks, 0);
        run(&mut c, "lock:media").unwrap();
        assert_eq!(c.locks.count_ones(), 8);
        run(&mut c, "lock:media").unwrap();
        assert_eq!(c.locks, 0);
    }

    #[test]
    fn values_are_whitelisted() {
        let mut c = Chat::named(1);
        assert!(run(&mut c, "flood:mute:99999").is_err());
        assert!(run(&mut c, "warn:limit:1").is_err());
        assert!(run(&mut c, "cap:time:abc").is_err());
        assert!(run(&mut c, "nope:x").is_err());
        assert!(run(&mut c, "flood").is_err());
    }

    #[test]
    fn presets_and_acts() {
        let mut c = Chat::named(1);
        run(&mut c, "flood:preset:10").unwrap();
        assert_eq!((c.flood.limit, c.flood.secs, c.flood.on), (10, 10, true));
        run(&mut c, "raid:preset:15").unwrap();
        assert_eq!((c.raid.limit, c.raid.secs), (15, 60));
        run(&mut c, "warn:act:ban").unwrap();
        assert_eq!((c.warn.act, c.warn.secs), (Act::Ban, 0));
    }

    #[test]
    fn raid_start_stop_and_silence() {
        let mut c = Chat::named(1);
        run(&mut c, "raid:start").unwrap();
        assert_eq!(c.raid.until, 1000 + c.raid.hold);
        run(&mut c, "raid:stop").unwrap();
        assert_eq!(c.raid.until, 0);
        run(&mut c, "night:sil:3600").unwrap();
        assert_eq!(c.quiet.until, 4600);
        run(&mut c, "night:sil:0").unwrap();
        assert_eq!(c.quiet.until, 0);
    }

    #[test]
    fn spam_toggles_and_presets() {
        let mut c = Chat::named(1);
        run(&mut c, "spam:repeat").unwrap();
        run(&mut c, "spam:emoji:10").unwrap();
        run(&mut c, "spam:mentions:5").unwrap();
        run(&mut c, "spam:act:warn").unwrap();
        assert!(c.spam.repeat && c.spam.any());
        assert_eq!((c.spam.emoji, c.spam.mentions, c.spam.act), (10, 5, SpamAct::Warn));
        assert!(run(&mut c, "spam:emoji:7").is_err());
        assert!(run(&mut c, "spam:act:nuke").is_err());
        assert_eq!(need("spam"), Need::Ban);
    }

    #[test]
    fn rights_per_page() {
        assert_eq!(need("lock"), Need::Del);
        assert_eq!(need("raid"), Need::Ban);
        assert_eq!(need("wel"), Need::Info);
        assert_eq!(need("join"), Need::Invite);
    }
}
