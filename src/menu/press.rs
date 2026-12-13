// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use ferogram::tl;
use ferogram::update::CallbackQuery;

use super::{Scope, change, heading, input, render};
use crate::app::{App, now};
use crate::cmd::gate::label;
use crate::core::limiter::Verdict;
use crate::core::roles::Need;
use crate::core::tg;
use crate::error::Res;
use crate::sched::quiet::reconcile;

pub async fn press(app: &App, q: &CallbackQuery) -> Res<()> {
    let (Some(data), Some(mid), Some(peer)) = (q.data(), q.message_id, &q.chat_peer) else { return Ok(()) };
    let toast = |t: &str, alert: bool| {
        let t = t.to_string();
        async move { app.cl.answer_callback_query(q.query_id, Some(&t), alert).await.ok() }
    };
    if !app.roles.is_sudo(q.user_id) && app.clicks.check(q.user_id) != Verdict::Ok {
        toast("Slow down.", false).await;
        return Ok(());
    }
    let (chat, target, scope) = match peer {
        tl::enums::Peer::User(_) => match app.db.link_get(q.user_id).await?.filter(|l| l.primary != 0) {
            Some(l) => (l.primary, tg::peer(l.primary), Scope::DmLinked),
            None => (0, peer.clone(), Scope::Dm),
        },
        _ => (tg::key(peer), peer.clone(), Scope::Group),
    };
    let mut view = data.to_string();
    let mut note = "";
    let acts = data.starts_with("s:");
    if acts || data.starts_with("m:s") {
        if !scope.settings() {
            toast("Connect a group first with /connect.", true).await;
            return Ok(());
        }
        let page = data.split(':').nth(if acts { 1 } else { 2 }).unwrap_or("");
        let right = if acts { change::need(page) } else { Need::Any };
        if !app.roles.can(&app.cl, &target, q.user_id, right).await {
            toast(&format!("You need the {} right.", label(right)), true).await;
            return Ok(());
        }
        if let Some(rest) = data.strip_prefix("s:") {
            let parts: Vec<&str> = rest.split(':').collect();
            let t = now();
            match app.chats.edit(chat, |c| change::apply(c, &parts, t)).await? {
                Err(e) => {
                    toast(e, true).await;
                }
                Ok(()) => {
                    note = "Saved.";
                    if page == "night" {
                        reconcile(app, chat).await.ok();
                    }
                }
            }
            view = format!("m:s:{page}");
        }
    }
    let cfg = app.chats.get(chat);
    if let Some(mut v) = render(&cfg, &view, scope, now()) {
        v.text = heading(scope, &cfg, &view, &v.text);
        if let Err(e) = app.cl.edit_message(peer.clone(), mid, input(&v)).await {
            if !e.is("MESSAGE_NOT_MODIFIED") {
                return Err(e.into());
            }
        }
    }
    toast(note, false).await;
    Ok(())
}
