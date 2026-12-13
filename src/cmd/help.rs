// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::ctx::Ctx;
use crate::error::Res;
use crate::menu;

pub async fn show(c: &Ctx<'_>) -> Res<()> {
    menu::open(c, "m:h").await
}

pub async fn settings(c: &Ctx<'_>) -> Res<()> {
    menu::open(c, "m:s").await
}
