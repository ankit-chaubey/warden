// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use ferogram::{InputMessage, tl};

use super::gate::need;
use crate::conn::find::{Target, parse};
use crate::core::roles::Need;
use crate::core::tg;
use crate::ctx::Ctx;
use crate::error::{Error, Res, user};
use crate::util::text::esc;

pub async fn set(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Info).await?;
    let key = match parse(rest.trim()) {
        Ok(Target::Key(k)) => k,
        Ok(Target::User(n)) => {
            let p = c.app.cl.resolve(n.as_str()).await?;
            if !matches!(p, tl::enums::Peer::Channel(_)) {
                return user("That is not a channel or supergroup.");
            }
            tg::key(&p)
        }
        _ => return user("Usage: /setlog @channel or the -100... id. Add me there as admin first."),
    };
    let hello = format!("Log channel connected for <b>{}</b>.", esc(&c.cfg.title));
    let sent = c.app.cl.send_message(tg::peer(key), InputMessage::html(&hello)).await;
    sent.map_err(|_| Error::User("I cannot post there. Make me an admin of that chat, post once in it, then use its @username or -100 id.".into()))?;
    c.app.chats.edit(c.chat, |x| x.log = key).await?;
    c.say("Log channel saved.").await?;
    Ok(())
}

pub async fn unset(c: &Ctx<'_>) -> Res<()> {
    need(c, Need::Info).await?;
    c.app.chats.edit(c.chat, |x| x.log = 0).await?;
    c.say("Logging is off.").await?;
    Ok(())
}

pub async fn show(c: &Ctx<'_>) -> Res<()> {
    need(c, Need::Any).await?;
    let msg = if c.cfg.log == 0 { "No log channel. Set one with /setlog.".to_string() } else { format!("Logging to <code>{}</code>.", c.cfg.log) };
    c.say(msg).await?;
    Ok(())
}
