// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::words::hit;
use crate::core::{tg, who};
use crate::ctx::Ctx;
use crate::error::Res;
use crate::rich::{Vars, deliver};

pub async fn check(c: &Ctx<'_>) -> Res<()> {
    if c.cfg.replies.is_empty() {
        return Ok(());
    }
    let Some(text) = c.msg.text() else { return Ok(()) };
    let t = text.to_lowercase();
    let Some(r) = c.cfg.replies.iter().find(|r| hit(&t, &r.key)) else { return Ok(()) };
    if !c.app.fx_user.take(c.uid) || !c.app.fx_chat.take(c.chat) {
        return Ok(());
    }
    let w = who::lookup(&c.app.cl, c.uid).await;
    let link = c.cfg.public_link();
    let v = Vars { first: &w.first, last: &w.last, user: w.user.as_deref(), id: c.uid, group: &c.cfg.title, link: &link, count: None };
    deliver(&c.app.cl, &tg::peer(c.chat), &r.rich, &v, Some(c.msg.id())).await?;
    Ok(())
}
