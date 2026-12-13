// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

mod flood;
mod gmute;
mod kind;
mod locks;
mod quiet;
mod reply;
pub mod url;
mod words;

use crate::ctx::Ctx;
use crate::error::Res;

pub async fn run(c: &Ctx<'_>) -> Res<bool> {
    if gmute::check(c).await? || quiet::check(c).await? {
        return Ok(true);
    }
    if locks::check(c).await? || words::check(c).await? || flood::check(c).await? {
        return Ok(true);
    }
    reply::check(c).await?;
    Ok(false)
}
