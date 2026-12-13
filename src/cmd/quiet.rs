// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::gate::need;
use crate::app::now;
use crate::core::roles::Need;
use crate::ctx::Ctx;
use crate::error::{Res, user};
use crate::model::quiet::{Mode, Win};
use crate::sched::quiet::reconcile;
use crate::util::args::words;
use crate::util::dur;

fn clock(m: u16) -> String {
    format!("{:02}:{:02}", m / 60, m % 60)
}

pub async fn night(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Info).await?;
    let w = words(rest);
    match w.as_slice() {
        [] => {
            let q = &c.cfg.quiet;
            let win = q.win.map_or("not set".into(), |w| format!("{} to {} (UTC{:+})", clock(w.from), clock(w.to), w.off as f32 / 60.0));
            c.say(format!("Night window: {win}\nMode: {}", if q.mode == Mode::Lock { "lock group" } else { "delete messages" })).await?;
            return Ok(());
        }
        ["off"] => c.app.chats.edit(c.chat, |x| x.quiet.win = None).await?,
        ["mode", m] => {
            let mode = match *m {
                "lock" => Mode::Lock,
                "delete" => Mode::Delete,
                _ => return user("Mode is delete or lock."),
            };
            c.app.chats.edit(c.chat, |x| x.quiet.mode = mode).await?
        }
        [a, b, rest @ ..] => {
            let (Some(from), Some(to)) = (dur::clock(a), dur::clock(b)) else { return user("Use 24h times like 23:00 06:00.") };
            let off = match rest.first() {
                Some(o) => dur::offset(o).ok_or(crate::error::Error::User("Offset looks like +5:30 or -8.".into()))?,
                None => 0,
            };
            c.app.chats.edit(c.chat, |x| x.quiet.win = Some(Win { from, to, off })).await?
        }
        _ => return user("Usage: /night 23:00 06:00 [+5:30], /night off, /night mode delete|lock"),
    }
    reconcile(c.app, c.chat).await.ok();
    c.say("Night mode updated.").await?;
    Ok(())
}

pub async fn silence(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Info).await?;
    let arg = words(rest).first().copied().unwrap_or("");
    let (until, msg) = match arg {
        "off" => (0, "Silence lifted.".to_string()),
        "" => (i64::MAX, "Silence on until you send /silence off.".to_string()),
        d => match dur::parse(d) {
            Some(s) => (now() + s, format!("Silence on for {}.", dur::fmt(s))),
            None => return user("Usage: /silence [time|off]"),
        },
    };
    c.app.chats.edit(c.chat, |x| x.quiet.until = until).await?;
    reconcile(c.app, c.chat).await.ok();
    c.say(msg).await?;
    Ok(())
}
