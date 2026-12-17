// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use ferogram::keyboard::{Button, InlineKeyboard};
use ferogram::update::CallbackQuery;
use ferogram::{InputMessage, tl};

use super::welcome::greet;
use crate::app::{App, now};
use crate::core::{quiz, tg, who};
use crate::store::Pending;
use crate::error::Res;

async fn drop_msg(app: &App, chat: i64, id: i32) {
    let peer = tg::peer(chat);
    for m in app.cl.get_messages(peer, &[id]).await.unwrap_or_default() {
        m.delete_with(&app.cl).await.ok();
    }
}

pub async fn challenge(app: &App, chat: i64, uid: i64) -> Res<bool> {
    let peer = tg::peer(chat);
    if app.cl.restrict(peer.clone(), uid, tg::silence).await.is_err() {
        return Ok(false);
    }
    let cfg = app.chats.get(chat);
    let w = who::lookup(&app.cl, uid).await;
    let (text, ans, row) = if cfg.captcha.math {
        let q = quiz::math();
        let row: Vec<Button> = q.opts.iter().map(|o| Button::callback(o.to_string(), format!("cap:{uid}:{o}"))).collect();
        (format!("{}, what is <b>{}</b>?", tg::mention(uid, &w.first), q.text), q.ans, row)
    } else {
        let row = vec![Button::callback("I am human", format!("cap:{uid}:0"))];
        (format!("{}, press the button to chat.", tg::mention(uid, &w.first)), 0, row)
    };
    let kb = InlineKeyboard::new().row(row).into_markup();
    let sent = app.cl.send_message(peer, InputMessage::html(&text).reply_markup(kb)).await?;
    app.db.pend_put(&Pending::new(chat, uid, sent.id(), ans, now() + cfg.captcha.secs)).await?;
    app.wake.notify_one();
    Ok(true)
}

pub fn parse(data: &str) -> Option<(i64, i32)> {
    let mut p = data.strip_prefix("cap:")?.split(':');
    let uid = p.next()?.parse().ok()?;
    let val = p.next()?.parse().ok()?;
    p.next().is_none().then_some((uid, val))
}

pub async fn press(app: &App, q: &CallbackQuery) -> Res<()> {
    let Some((uid, val)) = q.data().and_then(parse) else { return Ok(()) };
    let Some(peer) = &q.chat_peer else { return Ok(()) };
    let chat = tg::key(peer);
    let reply = |t: &'static str, alert: bool| async move { app.cl.answer_callback_query(q.query_id, Some(t), alert).await.ok() };
    if q.user_id != uid {
        reply("This check is not for you.", true).await;
        return Ok(());
    }
    let Some(p) = app.db.pend_take(chat, uid).await? else {
        reply("This check expired.", false).await;
        return Ok(());
    };
    drop_msg(app, chat, p.msg).await;
    if val == p.ans {
        app.cl.restrict(peer.clone(), uid, |b| b).await.ok();
        reply("Welcome!", false).await;
        greet(app, chat, uid).await?;
    } else {
        reply("Wrong answer.", true).await;
        if let tl::enums::Peer::Channel(_) = peer {
            app.cl.kick(peer.clone(), uid, false).await.ok();
        }
    }
    Ok(())
}

pub async fn expire(app: &App, p: Pending) {
    drop_msg(app, p.chat, p.msg).await;
    crate::core::act::hush(app, p.chat, p.uid);
    if let Err(e) = app.cl.kick(tg::peer(p.chat), p.uid, false).await {
        tracing::debug!(chat = p.chat, user = p.uid, "captcha kick failed: {e}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_callback_data() {
        assert_eq!(parse("cap:42:17"), Some((42, 17)));
        assert_eq!(parse("cap:42:0"), Some((42, 0)));
        assert_eq!(parse("cap:42"), None);
        assert_eq!(parse("cap:42:1:2"), None);
        assert_eq!(parse("other:1:1"), None);
        assert_eq!(parse("cap:x:1"), None);
    }
}
