// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::body::read;
use super::gate::need;
use crate::app::now;
use crate::core::roles::Need;
use crate::ctx::Ctx;
use crate::error::{Res, user};
use crate::store::Repeat;
use crate::util::args::head;
use crate::util::dur;
use crate::util::text::{cut, esc};

const MAX: u64 = 5;
const MIN_SECS: i64 = 300;

pub fn short(id: &str) -> String {
    id[id.len().saturating_sub(6)..].to_string()
}

pub async fn add(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Info).await?;
    let (first, tail) = head(rest);
    let Some(every) = dur::parse(first).filter(|s| *s >= MIN_SECS) else { return user("Usage: /repeat 6h [wipe] text. Minimum interval is 5m.") };
    let (wipe, tail, skip) = match head(tail) {
        ("wipe", t) => (true, t, 3),
        _ => (false, tail, 2),
    };
    if c.app.db.count_repeats(c.chat).await? >= MAX {
        return user(format!("At most {MAX} repeating messages per group."));
    }
    let rich = read(c, tail, skip).await?;
    let r = Repeat { id: Repeat::new_id(), chat: c.chat, every, next: now() + every, rich, wipe, last: 0, fails: 0, by: c.uid };
    c.app.db.add_repeat(&r).await?;
    c.app.wake.notify_one();
    c.say(format!("Repeating every {}. Id <code>{}</code>.", dur::fmt(every), short(&r.id))).await?;
    Ok(())
}

pub async fn list(c: &Ctx<'_>) -> Res<()> {
    need(c, Need::Any).await?;
    let all = c.app.db.list_repeats(c.chat).await?;
    if all.is_empty() {
        c.say("No repeating messages.").await?;
        return Ok(());
    }
    let lines: Vec<String> = all
        .iter()
        .map(|r| {
            format!(
                "<code>{}</code> every {} : {}",
                short(&r.id),
                dur::fmt(r.every),
                if r.rich.text.is_empty() { "[media]".into() } else { esc(&cut(&r.rich.text, 40)) }
            )
        })
        .collect();
    c.say(lines.join("\n")).await?;
    Ok(())
}

pub async fn remove(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Info).await?;
    let key = head(rest).0.to_lowercase();
    if key.len() < 4 {
        return user("Usage: /unrepeat id (see /repeats).");
    }
    let all = c.app.db.list_repeats(c.chat).await?;
    let hits: Vec<&Repeat> = all.iter().filter(|r| short(&r.id).ends_with(&key)).collect();
    match hits.as_slice() {
        [r] => {
            c.app.db.rm_repeat(c.chat, &r.id).await?;
            c.say("Removed.").await?;
            Ok(())
        }
        [] => user("No such id."),
        _ => user("Id is ambiguous, send more characters."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_is_six_hex() {
        let s = short(&Repeat::new_id());
        assert_eq!(s.len(), 6);
        assert!(s.chars().all(|c| c.is_ascii_hexdigit()));
    }
}
