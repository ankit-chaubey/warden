// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::words::hit;
use crate::ctx::Ctx;
use crate::error::Res;
use crate::rich::answer;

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
    answer(c, &r.rich).await
}
