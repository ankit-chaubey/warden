// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::gate::need;
use crate::core::roles::Need;
use crate::ctx::Ctx;
use crate::error::{Res, user};
use crate::util::args::words;
use crate::util::dur;

pub async fn flood(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Ban).await?;
    let w = words(rest);
    match w.as_slice() {
        [] => {
            let f = &c.cfg.flood;
            c.say(format!("Anti-flood is {}: {} messages in {}s, mute {}.", if f.on { "on" } else { "off" }, f.limit, f.secs, dur::fmt(f.mute))).await?;
        }
        ["on"] | ["off"] => {
            let on = w[0] == "on";
            c.app.chats.edit(c.chat, |x| x.flood.on = on).await?;
            c.say(if on { "Anti-flood on." } else { "Anti-flood off." }).await?;
        }
        ["mute", d] => match dur::parse(d).filter(|s| (30..=604_800).contains(s)) {
            Some(s) => {
                c.app.chats.edit(c.chat, |x| x.flood.mute = s).await?;
                c.say(format!("Flooders are muted for {}.", dur::fmt(s))).await?;
            }
            None => return user("Mute time must be between 30s and 7d."),
        },
        [l, s] => match (l.parse::<u8>(), s.parse::<u8>()) {
            (Ok(l), Ok(s)) if (2..=30).contains(&l) && (1..=60).contains(&s) => {
                c.app
                    .chats
                    .edit(c.chat, |x| {
                        x.flood.limit = l;
                        x.flood.secs = s;
                        x.flood.on = true;
                    })
                    .await?;
                c.say(format!("More than {l} messages in {s}s counts as flooding.")).await?;
            }
            _ => return user("Limit 2 to 30, seconds 1 to 60."),
        },
        _ => return user("Usage: /antiflood on|off|<limit> <secs>|mute <time>"),
    }
    Ok(())
}
