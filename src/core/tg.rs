// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use ferogram::{Client, tl};

use crate::error::{Res, user};

const CHAN: i64 = 1_000_000_000_000;

pub fn key(p: &tl::enums::Peer) -> i64 {
    match p {
        tl::enums::Peer::Channel(c) => -CHAN - c.channel_id,
        tl::enums::Peer::Chat(c) => -c.chat_id,
        tl::enums::Peer::User(u) => u.user_id,
    }
}

pub fn peer(key: i64) -> tl::enums::Peer {
    if key <= -CHAN {
        tl::enums::Peer::Channel(tl::types::PeerChannel { channel_id: -key - CHAN })
    } else {
        tl::enums::Peer::Chat(tl::types::PeerChat { chat_id: -key })
    }
}

pub fn user_peer(id: i64) -> tl::enums::Peer {
    tl::enums::Peer::User(tl::types::PeerUser { user_id: id })
}

pub async fn input_channel(cl: &Client, p: &tl::enums::Peer) -> Res<tl::enums::InputChannel> {
    match cl.resolve_to_input_peer(p).await? {
        tl::enums::InputPeer::Channel(c) => Ok(tl::enums::InputChannel::InputChannel(tl::types::InputChannel {
            channel_id: c.channel_id,
            access_hash: c.access_hash,
        })),
        _ => user("This works only in supergroups."),
    }
}

pub async fn input_user(cl: &Client, id: i64) -> Option<tl::enums::InputUser> {
    match cl.resolve_to_input_peer(&user_peer(id)).await.ok()? {
        tl::enums::InputPeer::User(u) => Some(tl::enums::InputUser::InputUser(tl::types::InputUser {
            user_id: u.user_id,
            access_hash: u.access_hash,
        })),
        _ => None,
    }
}

pub fn mention(id: i64, name: &str) -> String {
    format!("<a href=\"tg://user?id={id}\">{}</a>", crate::util::text::esc(name))
}

pub fn banned(view_messages: bool) -> tl::types::ChatBannedRights {
    tl::types::ChatBannedRights {
        view_messages,
        send_messages: false,
        send_media: false,
        send_stickers: false,
        send_gifs: false,
        send_games: false,
        send_inline: false,
        embed_links: false,
        send_polls: false,
        change_info: false,
        invite_users: false,
        pin_messages: false,
        manage_topics: false,
        send_photos: false,
        send_videos: false,
        send_roundvideos: false,
        send_audios: false,
        send_voices: false,
        send_docs: false,
        send_plain: false,
        edit_rank: false,
        send_reactions: false,
        manage_linked_peers: false,
        until_date: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_roundtrip_channel() {
        let p = tl::enums::Peer::Channel(tl::types::PeerChannel { channel_id: 1234 });
        let k = key(&p);
        assert_eq!(k, -1_000_000_001_234);
        assert!(matches!(peer(k), tl::enums::Peer::Channel(c) if c.channel_id == 1234));
    }

    #[test]
    fn key_roundtrip_chat() {
        let p = tl::enums::Peer::Chat(tl::types::PeerChat { chat_id: 77 });
        assert_eq!(key(&p), -77);
        assert!(matches!(peer(-77), tl::enums::Peer::Chat(c) if c.chat_id == 77));
    }

    #[test]
    fn mention_escapes_name() {
        assert_eq!(mention(5, "a<b"), "<a href=\"tg://user?id=5\">a&lt;b</a>");
    }
}

pub fn silence(b: ferogram::participants::BannedRightsBuilder) -> ferogram::participants::BannedRightsBuilder {
    b.send_messages(true)
        .send_media(true)
        .send_stickers(true)
        .send_gifs(true)
        .send_games(true)
        .send_inline(true)
        .send_polls(true)
        .embed_links(true)
}
