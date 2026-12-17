// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use ferogram::{Client, tl};

use super::tg;
use crate::error::Res;

const PAGE: i32 = 200;
const PAGES: i32 = 10;

pub async fn scan(cl: &Client, channel: &tl::enums::InputChannel) -> Res<(usize, Vec<(i64, i64)>)> {
    let mut seen = 0;
    let mut dead = Vec::new();
    for page in 0..PAGES {
        let req = tl::functions::channels::GetParticipants {
            channel: channel.clone(),
            filter: tl::enums::ChannelParticipantsFilter::ChannelParticipantsRecent,
            offset: page * PAGE,
            limit: PAGE,
            hash: 0,
        };
        let tl::enums::channels::ChannelParticipants::ChannelParticipants(p) = cl.invoke(&req).await? else { break };
        if p.participants.is_empty() {
            break;
        }
        seen += p.participants.len();
        for u in &p.users {
            if let tl::enums::User::User(u) = u {
                if u.deleted {
                    dead.push((u.id, u.access_hash.unwrap_or(0)));
                }
            }
        }
        if (p.participants.len() as i32) < PAGE {
            break;
        }
    }
    Ok((seen, dead))
}

pub async fn remove(cl: &Client, channel: &tl::enums::InputChannel, id: i64, hash: i64) -> Res<()> {
    let participant = tl::enums::InputPeer::User(tl::types::InputPeerUser { user_id: id, access_hash: hash });
    for ban in [true, false] {
        let banned_rights = tl::enums::ChatBannedRights::ChatBannedRights(tg::banned(ban));
        cl.invoke(&tl::functions::channels::EditBanned { channel: channel.clone(), participant: participant.clone(), banned_rights }).await?;
    }
    Ok(())
}
