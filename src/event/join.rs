// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use ferogram::tl;
use ferogram::update::{JoinRequestUpdate, ParticipantUpdate};

use super::arrive::arrive;
use crate::app::App;
use crate::core::tg;
use crate::error::Res;

pub async fn request(app: &App, j: &JoinRequestUpdate) -> Res<()> {
    let chat = tg::key(&j.peer);
    if !app.chats.get(chat).approve {
        return Ok(());
    }
    let ok = !app.gm.has(j.user_id) && app.chats.get(chat).raid.until <= crate::app::now();
    app.cl.join_request(j.peer.clone(), j.user_id, ok).await?;
    Ok(())
}

pub async fn participant(app: &App, p: &ParticipantUpdate) -> Res<()> {
    let Some(new) = &p.new_channel_participant else { return Ok(()) };
    let was_out = matches!(&p.prev_channel_participant, None | Some(tl::enums::ChannelParticipant::Left(_)));
    let now_in = !matches!(new, tl::enums::ChannelParticipant::Left(_) | tl::enums::ChannelParticipant::Banned(_));
    if was_out && now_in {
        let chat = tg::key(&tl::enums::Peer::Channel(tl::types::PeerChannel { channel_id: p.chat_id }));
        arrive(app, chat, p.user_id, p.actor_id).await?;
    }
    Ok(())
}
