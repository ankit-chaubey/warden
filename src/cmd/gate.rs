// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::core::roles::Need;
use crate::ctx::Ctx;
use crate::error::{Res, user};

pub async fn need(c: &Ctx<'_>, n: Need) -> Res<()> {
    if c.app.roles.can(&c.app.cl, &c.peer, c.uid, n).await {
        return Ok(());
    }
    user(format!("You need the {} right for that.", label(n)))
}

pub fn label(n: Need) -> &'static str {
    match n {
        Need::Any => "admin",
        Need::Ban => "ban users",
        Need::Del => "delete messages",
        Need::Pin => "pin messages",
        Need::Invite => "invite users",
        Need::Promote => "add admins",
        Need::Info => "change group info",
    }
}

pub fn sudo(c: &Ctx<'_>) -> Res<()> {
    if c.app.roles.is_sudo(c.uid) { Ok(()) } else { user("Sudo only.") }
}

pub fn owner(c: &Ctx<'_>) -> Res<()> {
    if c.app.roles.is_owner(c.uid) { Ok(()) } else { user("Owner only.") }
}
