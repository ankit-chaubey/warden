// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::time::Duration;

use super::gate::need;
use crate::core::roles::Need;
use crate::core::{act, tg, zombies};
use crate::ctx::Ctx;
use crate::error::{Res, user};
use crate::util::args::head;

const LIMIT: usize = 200;

pub async fn zombies(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Ban).await?;
    if c.dm {
        return user("Use this in the group.");
    }
    let channel = tg::input_channel(&c.app.cl, &c.peer).await?;
    let (seen, dead) = zombies::scan(&c.app.cl, &channel).await?;
    if head(rest).0 != "clean" {
        let tail = if dead.is_empty() { String::new() } else { "\nSend /zombies clean to remove them.".into() };
        c.say(format!("Scanned {seen} members, found {} deleted accounts.{tail}", dead.len())).await?;
        return Ok(());
    }
    let mut gone = 0;
    for (id, hash) in dead.iter().take(LIMIT) {
        act::hush(c.app, c.chat, *id);
        if zombies::remove(&c.app.cl, &channel, *id, *hash).await.is_ok() {
            gone += 1;
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    c.audit(0, "zombies", &format!("removed {gone} of {}", dead.len()), 0).await;
    c.say(format!("Removed {gone} deleted accounts out of {}.", dead.len())).await?;
    Ok(())
}
