// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use ferogram::tl;

use crate::app::App;
use crate::core::tg;
use crate::error::{Res, user};

const SLOTS: usize = 8;

fn slot(r: &mut tl::types::ChatBannedRights, i: usize) -> &mut bool {
    match i {
        0 => &mut r.send_messages,
        1 => &mut r.send_media,
        2 => &mut r.send_stickers,
        3 => &mut r.send_gifs,
        4 => &mut r.send_games,
        5 => &mut r.send_inline,
        6 => &mut r.send_polls,
        _ => &mut r.embed_links,
    }
}

pub fn flip(r: &mut tl::types::ChatBannedRights, lock: bool, mask: u32) -> u32 {
    let mut out = 0;
    for i in 0..SLOTS {
        let s = slot(r, i);
        if lock && !*s {
            *s = true;
            out |= 1 << i;
        } else if !lock && mask & (1 << i) != 0 {
            *s = false;
        }
    }
    out
}

pub async fn apply(app: &App, chat: i64, lock: bool, mask: u32) -> Res<u32> {
    let peer = tg::peer(chat);
    let tl::enums::Peer::Channel(id) = &peer else { return user("Supergroups only.") };
    let tl::enums::messages::ChatFull::ChatFull(f) = app.cl.get_chat_full(peer.clone()).await?;
    let ch = f.chats.iter().find_map(|c| match c {
        tl::enums::Chat::Channel(ch) if ch.id == id.channel_id => Some(ch),
        _ => None,
    });
    let Some(tl::enums::ChatBannedRights::ChatBannedRights(mut r)) = ch.and_then(|c| c.default_banned_rights.clone()) else {
        return user("Cannot read the group permissions.");
    };
    let flipped = flip(&mut r, lock, mask);
    let input = app.cl.resolve_to_input_peer(&peer).await?;
    let req = tl::functions::messages::EditChatDefaultBannedRights {
        peer: input,
        banned_rights: tl::enums::ChatBannedRights::ChatBannedRights(r),
    };
    app.cl.invoke(&req).await?;
    Ok(if lock { flipped } else { 0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> tl::types::ChatBannedRights {
        tl::types::ChatBannedRights {
            view_messages: false,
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

    #[test]
    fn lock_records_only_changed_flags() {
        let mut r = base();
        r.send_polls = true;
        let m = flip(&mut r, true, 0);
        assert!(r.send_messages && r.send_media && r.send_polls);
        assert_eq!(m & (1 << 6), 0);
        assert_ne!(m & 1, 0);
    }

    #[test]
    fn unlock_restores_only_flipped() {
        let mut r = base();
        r.send_polls = true;
        let m = flip(&mut r, true, 0);
        flip(&mut r, false, m);
        assert!(!r.send_messages);
        assert!(r.send_polls);
    }
}
