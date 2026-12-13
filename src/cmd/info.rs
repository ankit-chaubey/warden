// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::time::Instant;

use ferogram::tl;

use crate::app::Stats;
use crate::ctx::Ctx;
use crate::error::Res;
use crate::util::dur;

pub async fn ping(c: &Ctx<'_>) -> Res<()> {
    let t = Instant::now();
    c.app.cl.invoke(&tl::functions::Ping { ping_id: t.elapsed().as_nanos() as i64 ^ c.msg.id() as i64 }).await?;
    let ms = t.elapsed().as_secs_f64() * 1000.0;
    c.say(format!("MTProto ping: <b>{ms:.1} ms</b>")).await?;
    Ok(())
}

pub async fn status(c: &Ctx<'_>) -> Res<()> {
    let a = c.app;
    c.say(format!(
        "Up <b>{}</b>\nChats: {}\nMessages seen: {}\nCommands: {}\nDeleted: {}\nDropped: {}",
        dur::fmt(a.since.elapsed().as_secs() as i64),
        a.chats.len(),
        Stats::get(&a.stats.seen),
        Stats::get(&a.stats.cmds),
        Stats::get(&a.stats.wiped),
        Stats::get(&a.stats.dropped),
    ))
    .await?;
    Ok(())
}

pub fn lines(user: Option<i64>, msg: Option<i32>, group: Option<i64>) -> String {
    let mut out = Vec::new();
    if let Some(u) = user {
        out.push(format!("User: <code>{u}</code>"));
    }
    if let Some(m) = msg {
        out.push(format!("Message: <code>{m}</code>"));
    }
    if let Some(g) = group {
        out.push(format!("Group: <code>{g}</code>"));
    }
    out.join("\n")
}

pub async fn id(c: &Ctx<'_>) -> Res<()> {
    let group = (!c.dm).then_some(c.chat);
    let text = match c.msg.get_reply().await? {
        Some(r) => match r.sender_user_id() {
            Some(u) => lines(Some(u), Some(r.id()), group),
            None => format!("Sender: none\n{}", lines(None, Some(r.id()), group)),
        },
        None => lines(Some(c.uid), None, group),
    };
    c.say(text).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn private_has_no_group_line() {
        assert_eq!(lines(Some(5), None, None), "User: <code>5</code>");
    }

    #[test]
    fn reply_in_group_shows_all_three() {
        assert_eq!(lines(Some(5), Some(9), Some(-100)), "User: <code>5</code>\nMessage: <code>9</code>\nGroup: <code>-100</code>");
    }
}
