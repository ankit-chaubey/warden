// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::sync::Arc;

use ferogram::tl;

use crate::app::App;
use crate::core::tg;
use crate::model::Chat;

pub struct Meta {
    pub title: String,
    pub user: Option<String>,
    pub count: Option<i32>,
}

pub async fn fetch(app: &App, chat: i64) -> Option<Meta> {
    let peer = tg::peer(chat);
    let tl::enums::Peer::Channel(id) = &peer else { return None };
    let tl::enums::messages::ChatFull::ChatFull(f) = app.cl.get_chat_full(peer.clone()).await.ok()?;
    let ch = f.chats.iter().find_map(|c| match c {
        tl::enums::Chat::Channel(ch) if ch.id == id.channel_id => Some(ch),
        _ => None,
    })?;
    let count = match &f.full_chat {
        tl::enums::ChatFull::ChannelFull(cf) => cf.participants_count,
        _ => None,
    };
    Some(Meta { title: ch.title.clone(), user: ch.username.clone(), count })
}

pub async fn ensure(app: &App, chat: i64) -> Arc<Chat> {
    let cfg = app.chats.get(chat);
    if !cfg.title.is_empty() {
        return cfg;
    }
    if let Some(m) = fetch(app, chat).await {
        app.chats
            .edit(chat, |c| {
                c.title = m.title;
                c.user = m.user;
            })
            .await
            .ok();
    }
    app.chats.get(chat)
}
