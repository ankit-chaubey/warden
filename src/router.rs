// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::sync::Arc;

use ferogram::update::{IncomingMessage, Update};

use crate::app::{App, Stats, now};
use crate::cmd;
use crate::conn;
use crate::core::limiter::Verdict;
use crate::ctx::Ctx;
use crate::error::Res;
use crate::event::{captcha, join, welcome};
use crate::guard;
use crate::menu;
use crate::util::args;

pub async fn handle(app: &Arc<App>, u: Update) {
    let res = match u {
        Update::NewMessage(m) => message(app, &m).await,
        Update::JoinRequest(j) => join::request(app, &j).await,
        Update::CallbackQuery(q) if q.data().is_some_and(|d| d.starts_with("cap:")) => captcha::press(app, &q).await,
        Update::CallbackQuery(q) if q.data().is_some_and(|d| d.starts_with("c:")) => conn::view::press(app, &q).await,
        Update::CallbackQuery(q) => menu::press(app, &q).await,
        Update::ParticipantUpdate(p) => join::participant(app, &p).await,
        _ => Ok(()),
    };
    if let Err(e) = res {
        if !e.quiet() {
            tracing::warn!("update failed: {e}");
        }
    }
}

async fn message(app: &Arc<App>, m: &IncomingMessage) -> Res<()> {
    if m.outgoing() || m.post() || (m.date() as i64) < app.boot - 5 {
        return Ok(());
    }
    Stats::bump(&app.stats.seen);
    let Some(mut c) = Ctx::new(app, m) else { return Ok(()) };
    if m.is_private() {
        return command(&mut c, true).await;
    }
    if m.is_group() {
        if m.text().is_some_and(|t| t.starts_with('/')) && app.cool.ready(c.chat, "basic", 300) {
            c.say("Please upgrade this group to a supergroup so I can moderate it.").await.ok();
        }
        return Ok(());
    }
    if !m.is_channel() {
        return Ok(());
    }
    if welcome::on_action(&c).await? || guard::run(&c).await? {
        return Ok(());
    }
    if c.cfg.title.is_empty() && c.app.cool.ready(c.chat, "meta", 600) {
        crate::core::meta::ensure(app, c.chat).await;
    }
    command(&mut c, false).await
}

async fn command(c: &mut Ctx<'_>, dm: bool) -> Res<()> {
    let Some(text) = c.msg.text() else { return Ok(()) };
    let Some(cmd) = args::parse(text, &c.app.name) else { return Ok(()) };
    if !dm && c.cfg.disabled.contains(&cmd.name) && !c.exempt().await {
        return Ok(());
    }
    if !c.app.roles.is_sudo(c.uid) {
        match c.app.lim.check(c.uid) {
            Verdict::Ok => {}
            Verdict::Drop => return Ok(()),
            Verdict::Warn => {
                let n = c.note("Slow down.").await?;
                c.later(n, 5);
                return Ok(());
            }
            Verdict::Banned(secs) => {
                c.app.db.save_ignored(c.uid, now() + secs as i64).await.ok();
                let n = c.note(format!("Too many requests. I will ignore you for {}.", crate::util::dur::fmt(secs as i64))).await?;
                c.later(n, 10);
                return Ok(());
            }
        }
    }
    Stats::bump(&c.app.stats.cmds);
    let res = if dm { conn::route(c, &cmd.name, cmd.rest).await } else { cmd::run(c, &cmd.name, cmd.rest).await };
    if let Err(e) = res {
        match e.say() {
            Some(s) => {
                let n = c.say(crate::util::text::esc(&s)).await?;
                c.later(n, 12);
            }
            None if !e.quiet() => tracing::warn!(cmd = %cmd.name, chat = c.chat, "command failed: {e}"),
            None => {}
        }
    }
    Ok(())
}

