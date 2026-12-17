// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

pub mod find;
pub mod view;

use ferogram::tl;
use ferogram::{InputMessage, keyboard::Button, keyboard::InlineKeyboard};

use crate::app::App;
use crate::cmd;
use crate::core::meta;
use crate::core::roles::Need;
use crate::core::tg;
use crate::ctx::Ctx;
use crate::error::{Res, user};
use crate::model::link::Link;
use crate::util::text::{cut, esc};
use find::Target;

const SETTINGS: &[&str] = &[
    "setwelcome", "welcome", "resetwelcome", "wipewelcome", "setlink", "filter", "stop", "remove", "filters", "blacklist", "unblacklist", "blacklists", "lock", "unlock", "locks",
    "allow", "disallow", "antiflood", "night", "silence", "repeat", "repeats", "unrepeat", "export", "import", "joinlink", "autoapprove", "captcha", "raid", "warnlimit",
    "warnaction", "setlog", "unsetlog", "log", "setgoodbye", "goodbye", "resetgoodbye", "disable", "enable", "disabled", "spam", "settitle", "setdescription",
];

fn is_setting(n: &str) -> bool {
    SETTINGS.contains(&n)
}

pub async fn connect_key(app: &App, uid: i64, key: i64) -> Res<String> {
    let peer = tg::peer(key);
    app.roles.forget(key, uid);
    app.roles.forget(key, app.me);
    if !app.roles.rights(&app.cl, &peer, app.me).await.member {
        return user("I am not in that group, or I cannot see it yet. Add me and send any command there first.");
    }
    if !app.roles.can(&app.cl, &peer, uid, Need::Any).await {
        return user("You must be an admin of that group.");
    }
    let cfg = meta::ensure(app, key).await;
    let mut l = app.db.link_get(uid).await?.unwrap_or_default();
    l.id = uid;
    l.add(key).map_err(|e| crate::error::Error::User(e.into()))?;
    app.db.link_put(&l).await?;
    Ok(if cfg.title.is_empty() { key.to_string() } else { cfg.title.clone() })
}

async fn admin_of(c: &Ctx<'_>, key: i64) -> bool {
    c.app.roles.forget(key, c.uid);
    c.app.roles.can(&c.app.cl, &tg::peer(key), c.uid, Need::Any).await
}

async fn candidates(c: &Ctx<'_>, arg: &str) -> Res<Vec<i64>> {
    let t = find::parse(arg).map_err(|e| crate::error::Error::User(e.into()))?;
    match t {
        Target::Key(k) => Ok(vec![k]),
        Target::User(name) => {
            let p = c.app.cl.resolve(name.as_str()).await?;
            match p {
                tl::enums::Peer::Channel(_) => Ok(vec![tg::key(&p)]),
                _ => user("That is not a group."),
            }
        }
        Target::Name(n) => {
            let mut out = Vec::new();
            for (k, _) in find::rank(&c.app.chats.titles(), &n).into_iter().take(8) {
                if admin_of(c, k).await {
                    out.push(k);
                }
            }
            Ok(out)
        }
    }
}

pub async fn connect(c: &Ctx<'_>, rest: &str) -> Res<()> {
    let arg = rest.trim();
    let keys = if arg.is_empty() {
        if c.dm {
            return user("Usage: /connect group id, @username or name. Or send /connect inside the group.");
        }
        vec![c.chat]
    } else {
        candidates(c, arg).await?
    };
    match keys.as_slice() {
        [] => user("No group of yours matches. I only know groups where I was used; try the group id or @username."),
        [k] => {
            let t = connect_key(c.app, c.uid, *k).await?;
            c.say(format!("Connected to <b>{}</b>. It is your primary group. Manage it in a private chat with me.", esc(&t))).await?;
            Ok(())
        }
        many => {
            let mut kb = InlineKeyboard::new();
            for k in many.iter().take(5) {
                let t = cut(&view::title(c.app, *k), 28);
                kb = kb.row(vec![Button::callback(format!("{t} ({k})"), format!("c:add:{k}"))]);
            }
            let m = InputMessage::html("Which group?").reply_markup(kb.into_markup());
            c.app.cl.send_message(c.home.clone(), m).await?;
            Ok(())
        }
    }
}

pub async fn list(c: &Ctx<'_>) -> Res<()> {
    if !c.dm {
        return user("Use this in a private chat with me.");
    }
    let v = view::load(c.app, c.uid, 0).await?;
    c.app.cl.send_message(c.home.clone(), crate::menu::input(&v)).await?;
    Ok(())
}

pub async fn disconnect(c: &Ctx<'_>, rest: &str) -> Res<()> {
    if !c.dm {
        return user("Use this in a private chat with me.");
    }
    let mut l = c.app.db.link_get(c.uid).await?.unwrap_or_default();
    l.id = c.uid;
    let key = match find::parse(rest) {
        Ok(Target::Key(k)) => k,
        _ => l.primary,
    };
    if !l.remove(key) {
        return user("Nothing to disconnect.");
    }
    c.app.db.link_put(&l).await?;
    c.say(format!("Disconnected <b>{}</b>.", esc(&view::title(c.app, key)))).await?;
    Ok(())
}

pub async fn retarget(c: &mut Ctx<'_>) -> Res<bool> {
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
