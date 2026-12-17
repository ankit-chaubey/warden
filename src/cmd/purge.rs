// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::time::Duration;

use futures::future::join_all;

use super::gate::need;
use crate::core::roles::Need;
use crate::ctx::Ctx;
use crate::error::{Res, user};
use crate::util::args::{head, words};

const MAX: i32 = 1000;

pub fn span(a: i32, b: i32) -> Option<(i32, i32)> {
    let (lo, hi) = (a.min(b), a.max(b));
    (lo > 0 && hi - lo < MAX).then_some((lo, hi))
}

async fn exec(c: &Ctx<'_>, a: i32, b: i32) -> Res<()> {
    let Some((lo, hi)) = span(a, b) else { return user(format!("Range must be positive and under {MAX} messages.")) };
    let ids: Vec<i32> = (lo..=hi).collect();
    let mut gone = 0usize;
    for chunk in ids.chunks(100) {
        let msgs = c.app.cl.get_messages(c.peer.clone(), chunk).await?;
        for part in msgs.chunks(10) {
            let res = join_all(part.iter().map(|m| m.delete_with(&c.app.cl))).await;
            gone += res.iter().filter(|r| r.is_ok()).count();
            tokio::time::sleep(Duration::from_millis(150)).await;
        }
    }
    c.audit(0, "purge", &format!("{gone} messages"), 0).await;
    let note = c.note(format!("Purged {gone} messages.")).await?;
    c.later(note, 5);
    Ok(())
}

pub async fn purge(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Del).await?;
    let me = c.msg.id();
    let reply = c.msg.reply_to_message_id();
    match head(rest) {
        ("from", _) => {
            let Some(id) = reply else { return user("Reply to the first message to delete.") };
            c.app.marks.set(c.chat, c.uid, id);
            let note = c.note("Start marked. Reply with /purge to on the last message, or send /purge to.").await?;
            c.later(note, 8);
            Ok(())
        }
        ("to", _) => {
            let Some(start) = c.app.marks.take(c.chat, c.uid) else { return user("Set a start first with /purge from.") };
            exec(c, start, reply.unwrap_or(me)).await
        }
        ("", _) => match reply {
            Some(id) => exec(c, id, me).await,
            None => user("Reply to the first message to delete, or pass two message ids."),
        },
        _ => match words(rest).as_slice() {
            [a, b] => match (a.parse::<i32>(), b.parse::<i32>()) {
                (Ok(a), Ok(b)) => exec(c, a, b).await,
                _ => user("Ids must be numbers."),
            },
            _ => user("Usage: /purge, /purge from, /purge to, or /purge <from_id> <to_id>."),
        },
    }
}

pub async fn del(c: &Ctx<'_>) -> Res<()> {
    need(c, Need::Del).await?;
    let Some(id) = c.msg.reply_to_message_id() else { return user("Reply to the message to delete.") };
    for m in c.app.cl.get_messages(c.peer.clone(), &[id]).await? {
        m.delete_with(&c.app.cl).await?;
    }
    c.wipe().await.ok();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn orders_and_caps() {
        assert_eq!(span(10, 5), Some((5, 10)));
        assert_eq!(span(1, 1000), Some((1, 1000)));
        assert_eq!(span(1, 1001), None);
        assert_eq!(span(0, 5), None);
    }
}
