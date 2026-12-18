// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::{Vars, deliver};
use crate::core::who;
use crate::ctx::Ctx;
use crate::error::Res;
use crate::model::Rich;

pub async fn answer(c: &Ctx<'_>, r: &Rich) -> Res<()> {
    let w = who::lookup(&c.app.cl, c.uid).await;
    let link = c.cfg.public_link();
    let v = Vars { first: &w.first, last: &w.last, user: w.user.as_deref(), id: c.uid, group: &c.cfg.title, link: &link, count: None };
    deliver(&c.app.cl, &c.home, r, &v, Some(c.msg.id())).await?;
    Ok(())
}
