// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::cmd;
use crate::ctx::Ctx;
use crate::error::{Res, user};
use crate::model::link::Link;

const SETTINGS: &[&str] = &[
    "setwelcome",
    "welcome",
    "resetwelcome",
    "wipewelcome",
    "setlink",
    "filter",
    "stop",
    "remove",
    "filters",
    "blacklist",
    "unblacklist",
    "blacklists",
    "lock",
    "unlock",
    "locks",
    "allow",
    "disallow",
    "antiflood",
    "night",
    "silence",
    "repeat",
    "repeats",
    "unrepeat",
    "export",
    "import",
    "joinlink",
    "autoapprove",
    "captcha",
    "raid",
    "warnlimit",
    "warnaction",
    "setlog",
    "unsetlog",
    "log",
    "setgoodbye",
    "goodbye",
    "resetgoodbye",
    "disable",
    "enable",
    "disabled",
    "spam",
    "settitle",
    "setdescription",
    "save",
    "clear",
    "notes",
    "setrules",
    "clearrules",
];

fn is_setting(n: &str) -> bool {
    SETTINGS.contains(&n)
}

async fn retarget(c: &mut Ctx<'_>) -> Res<bool> {
    let l = c.app.db.link_get(c.uid).await?.unwrap_or_else(|| Link { id: c.uid, ..Default::default() });
    if l.primary == 0 {
        return Ok(false);
    }
    c.retarget(l.primary);
    Ok(true)
}

pub async fn route(c: &mut Ctx<'_>, name: &str, rest: &str) -> Res<()> {
    let open = matches!(name, "start" | "help" | "settings");
    if open || is_setting(name) {
        let linked = retarget(c).await?;
        if !linked && is_setting(name) {
            return user("Connect a group first with /connect.");
        }
    } else if !matches!(name, "ping" | "status" | "id" | "connect" | "connections" | "switch_connection" | "disconnect") {
        return Ok(());
    }
    cmd::run(c, name, rest).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_whitelist_excludes_moderation() {
        for n in ["ban", "kick", "purge", "gmute", "promote", "pin", "warn", "report"] {
            assert!(!is_setting(n), "{n}");
        }
        for n in ["setwelcome", "captcha", "raid", "warnaction", "export", "night"] {
            assert!(is_setting(n), "{n}");
        }
    }
}
