// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::core::tg;
use crate::ctx::Ctx;
use crate::error::Res;

pub async fn check(c: &Ctx<'_>) -> Res<bool> {
    if !c.app.gm.has(c.uid) || c.app.roles.is_sudo(c.uid) {
        return Ok(false);
    }
    if !c.app.gm.restricted(c.chat, c.uid) {
        match c.app.cl.restrict(c.peer.clone(), c.uid, tg::silence).await {
            Ok(()) => c.app.gm.mark(c.chat, c.uid),
            Err(e) => tracing::debug!(chat = c.chat, user = c.uid, "gmute restrict failed: {e}"),
        }
    }
    c.wipe().await.ok();
    Ok(true)
}
