// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::kind::classify;
use super::url::allowed;
use crate::ctx::Ctx;
use crate::error::Res;
use crate::model::Kind;

pub async fn check(c: &Ctx<'_>) -> Res<bool> {
    let locks = c.cfg.locks;
    if locks == 0 {
        return Ok(false);
    }
    let found = classify(c.msg);
    let hit = found.kinds.iter().any(|k| {
        locks & k.bit() != 0 && (*k != Kind::Link || found.urls.iter().any(|u| !allowed(u, &c.cfg.links.allow)))
    });
    if !hit || c.exempt().await {
        return Ok(false);
    }
    c.wipe().await.ok();
    Ok(true)
}
