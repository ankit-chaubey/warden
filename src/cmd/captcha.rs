// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::gate::need;
use crate::core::roles::Need;
use crate::ctx::Ctx;
use crate::error::{Res, user};
use crate::util::args::words;
use crate::util::dur;

pub async fn captcha(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Ban).await?;
    let w = words(rest);
    match w.as_slice() {
        [] => {
            let x = &c.cfg.captcha;
            c.say(format!("Captcha is {}. Mode: {}. Time: {}.", if x.on { "on" } else { "off" }, if x.math { "math" } else { "button" }, dur::fmt(x.secs))).await?;
        }
        ["on"] | ["off"] => {
            let on = w[0] == "on";
            c.app.chats.edit(c.chat, |x| x.captcha.on = on).await?;
            c.say(if on { "Captcha on. I need the ban users right to restrict newcomers." } else { "Captcha off." }).await?;
        }
        ["mode", m @ ("button" | "math")] => {
            let math = *m == "math";
            c.app.chats.edit(c.chat, |x| x.captcha.math = math).await?;
            c.say(format!("Captcha mode: {m}.")).await?;
        }
        ["time", t] => match dur::parse(t).filter(|s| (30..=3600).contains(s)) {
            Some(s) => {
                c.app.chats.edit(c.chat, |x| x.captcha.secs = s).await?;
                c.say(format!("Newcomers have {} to answer.", dur::fmt(s))).await?;
            }
            None => return user("Time must be between 30s and 1h."),
        },
        _ => return user("Usage: /captcha on|off, /captcha mode button|math, /captcha time 2m"),
    }
    Ok(())
}
