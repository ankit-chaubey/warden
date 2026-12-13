// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::app::now;
use crate::ctx::Ctx;
use crate::error::Res;

pub async fn check(c: &Ctx<'_>) -> Res<bool> {
    if !c.cfg.quiet.active(now()) || c.exempt().await {
        return Ok(false);
    }
    c.wipe().await.ok();
    Ok(true)
}
