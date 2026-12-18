// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::sync::Arc;

use ferogram::tl;
use ferogram::update::IncomingMessage;

use crate::app::{App, Stats};
use crate::core::tg;
use crate::error::Res;
use crate::model::Chat;

pub struct Ctx<'a> {
    pub app: &'a Arc<App>,
    pub msg: &'a IncomingMessage,
    pub peer: tl::enums::Peer,
    pub chat: i64,
    pub uid: i64,
    pub cfg: Arc<Chat>,
    pub home: tl::enums::Peer,
    pub dm: bool,
}

impl<'a> Ctx<'a> {
    pub fn new(app: &'a Arc<App>, msg: &'a IncomingMessage) -> Option<Ctx<'a>> {
        let peer = msg.peer_id()?.clone();
        let chat = tg::key(&peer);
        let uid = msg.sender_user_id()?;
        Some(Ctx { app, msg, home: peer.clone(), dm: msg.is_private(), peer, chat, uid, cfg: app.chats.get(chat) })
    }

    pub fn retarget(&mut self, chat: i64) {
        self.chat = chat;
        self.peer = tg::peer(chat);
        self.cfg = self.app.chats.get(chat);
    }

    pub async fn staff(&self) -> bool {
        self.app.roles.exempt(&self.app.cl, &self.peer, self.uid).await
    }

    pub async fn exempt(&self) -> bool {
        self.cfg.approved.contains(&self.uid) || self.staff().await
    }

    pub fn topic(&self) -> Option<i32> {
        topic_of(self.msg)
    }

    pub async fn wipe(&self) -> Res<()> {
        Stats::bump(&self.app.stats.wiped);
        self.msg.delete_with(&self.app.cl).await?;
        Ok(())
    }

    pub async fn say(&self, html: impl AsRef<str>) -> Res<IncomingMessage> {
        Ok(self.msg.reply(ferogram::InputMessage::html(html)).await?)
    }
}

pub fn topic_of(m: &IncomingMessage) -> Option<i32> {
    let tl::enums::Message::Message(x) = &m.raw else { return None };
    match x.reply_to.as_ref()? {
        tl::enums::MessageReplyHeader::MessageReplyHeader(h) if h.forum_topic => h.reply_to_top_id.or(h.reply_to_msg_id),
        _ => None,
    }
}

impl Ctx<'_> {
    pub async fn note(&self, html: impl AsRef<str>) -> Res<IncomingMessage> {
        Ok(self.msg.respond(ferogram::InputMessage::html(html)).await?)
    }

    pub fn later(&self, m: IncomingMessage, secs: u64) {
        let cl = self.app.cl.clone();
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(secs)).await;
            m.delete_with(&cl).await.ok();
        });
    }
}
