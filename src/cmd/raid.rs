// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::gate::need;
use crate::app::now;
use crate::core::roles::Need;
use crate::ctx::Ctx;
use crate::error::{Res, user};
use crate::model::safety::Act;
use crate::util::args::words;
use crate::util::dur;

pub async fn raid(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Ban).await?;
    let w = words(rest);
    let r = &c.cfg.raid;
    let msg = match w.as_slice() {
        [] => {
            let live = if r.until > now() { format!(" Active for {} more.", dur::fmt(r.until - now())) } else { String::new() };
            format!(
                "Raid protection is {}: {} joins in {}s, then {} for {}.{live}",
                if r.on { "on" } else { "off" },
                r.limit,
                r.secs,
                r.act.name(),
                dur::fmt(r.hold)
            )
        }
        ["on"] | ["off"] => {
            let on = w[0] == "on";
            c.app.chats.edit(c.chat, |x| x.raid.on = on).await?;
            if on { "Raid protection on.".into() } else { "Raid protection off.".into() }
        }
        ["limit", n, s] => match (n.parse::<u8>(), s.parse::<u8>()) {
            (Ok(n), Ok(s)) if (2..=50).contains(&n) && (5..=120).contains(&s) => {
                c.app
                    .chats
                    .edit(c.chat, |x| {
                        x.raid.limit = n;
                        x.raid.secs = s;
                    })
                    .await?;
                format!("Trips at {n} joins within {s}s.")
            }
            _ => return user("Limit 2 to 50, seconds 5 to 120."),
        },
        ["hold", d] => match dur::parse(d).filter(|s| (60..=86_400).contains(s)) {
            Some(s) => {
                c.app.chats.edit(c.chat, |x| x.raid.hold = s).await?;
                format!("Raid mode lasts {}.", dur::fmt(s))
            }
            None => return user("Hold time must be between 1m and 24h."),
        },
        ["act", a @ ("ban" | "kick")] => {
            let act = if *a == "ban" { Act::Ban } else { Act::Kick };
            c.app.chats.edit(c.chat, |x| x.raid.act = act).await?;
            format!("Raiders get a {a}.")
        }
        ["start"] | ["stop"] => {
            let until = if w[0] == "start" { now() + r.hold } else { 0 };
            c.app.chats.edit(c.chat, |x| x.raid.until = until).await?;
            if until > 0 { format!("Raid mode on for {}.", dur::fmt(r.hold)) } else { "Raid mode off.".into() }
        }
        _ => return user("Usage: /raid on|off|start|stop, /raid limit 8 30, /raid hold 10m, /raid act kick|ban"),
    };
    c.say(msg).await?;
    Ok(())
}
