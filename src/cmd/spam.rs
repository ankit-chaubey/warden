// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::gate::need;
use crate::core::roles::Need;
use crate::ctx::Ctx;
use crate::error::{Res, user};
use crate::model::safety::SpamAct;
use crate::util::args::words;
use crate::util::dur;

fn onoff(b: bool) -> &'static str {
    if b { "on" } else { "off" }
}

fn limit(s: &str, max: u8, min: u8) -> Option<u8> {
    if s == "off" {
        return Some(0);
    }
    s.parse::<u8>().ok().filter(|n| (min..=max).contains(n))
}

pub async fn spam(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Ban).await?;
    let w = words(rest);
    let msg = match w.as_slice() {
        [] => {
            let s = &c.cfg.spam;
            let span = if s.secs > 0 && matches!(s.act, SpamAct::Mute | SpamAct::Ban) { format!(" for {}", dur::fmt(s.secs)) } else { String::new() };
            format!(
                "<b>Anti-spam</b>\nRepeats: {}\nEmoji limit: {}\nMention limit: {}\nForward bursts: {}\nAction: {}{span}",
                onoff(s.repeat),
                if s.emoji == 0 { "off".into() } else { s.emoji.to_string() },
                if s.mentions == 0 { "off".into() } else { s.mentions.to_string() },
                onoff(s.fwd),
                s.act.name()
            )
        }
        ["repeat", v @ ("on" | "off")] => {
            let on = *v == "on";
            c.app.chats.edit(c.chat, |x| x.spam.repeat = on).await?;
            format!("Repeat detection {v}.")
        }
        ["forward", v @ ("on" | "off")] => {
            let on = *v == "on";
            c.app.chats.edit(c.chat, |x| x.spam.fwd = on).await?;
            format!("Forward burst detection {v}.")
        }
        ["emoji", v] => match limit(v, 50, 3) {
            Some(n) => {
                c.app.chats.edit(c.chat, |x| x.spam.emoji = n).await?;
                format!("Emoji limit: {v}.")
            }
            None => return user("Emoji limit is 3 to 50, or off."),
        },
        ["mentions", v] => match limit(v, 30, 2) {
            Some(n) => {
                c.app.chats.edit(c.chat, |x| x.spam.mentions = n).await?;
                format!("Mention limit: {v}.")
            }
            None => return user("Mention limit is 2 to 30, or off."),
        },
        ["action", rest @ ..] => match SpamAct::parse(rest) {
            Some((a, secs)) => {
                c.app
                    .chats
                    .edit(c.chat, |x| {
                        x.spam.act = a;
                        x.spam.secs = if secs > 0 { secs } else { x.spam.secs };
                    })
                    .await?;
                format!("Spam action: {}.", a.name())
            }
            None => return user("Usage: /spam action delete|warn|mute [time]|ban [time]"),
        },
        _ => {
            return user(
                "Usage: /spam, /spam repeat on|off, /spam emoji 10|off, /spam mentions 5|off, /spam forward on|off, /spam action delete|warn|mute 1h|ban",
            );
        }
    };
    c.say(msg).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limit_bounds() {
        assert_eq!(limit("off", 50, 3), Some(0));
        assert_eq!(limit("10", 50, 3), Some(10));
        assert_eq!(limit("2", 50, 3), None);
        assert_eq!(limit("51", 50, 3), None);
        assert_eq!(limit("x", 50, 3), None);
    }
}
