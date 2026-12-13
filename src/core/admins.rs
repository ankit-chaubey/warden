// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::time::{Duration, Instant};

use dashmap::DashMap;
use ferogram::{Client, tl};

use super::tg;

const TTL: Duration = Duration::from_secs(300);

#[derive(Clone, Debug, PartialEq)]
pub struct Staff {
    pub id: i64,
    pub name: String,
    pub rank: Option<String>,
    pub owner: bool,
    pub bot: bool,
}

#[derive(Default)]
pub struct Admins {
    map: DashMap<i64, (Instant, Vec<Staff>)>,
}

impl Admins {
    pub async fn staff(&self, cl: &Client, chat: i64) -> Vec<Staff> {
        if let Some(e) = self.map.get(&chat) {
            if e.0.elapsed() < TTL {
                return e.1.clone();
            }
        }
        match fetch(cl, chat).await {
            Some(list) => {
                self.map.insert(chat, (Instant::now(), list.clone()));
                list
            }
            None => Vec::new(),
        }
    }

    pub async fn list(&self, cl: &Client, chat: i64) -> Vec<i64> {
        self.staff(cl, chat).await.into_iter().map(|s| s.id).collect()
    }

    pub fn clear(&self, chat: i64) {
        self.map.remove(&chat);
    }

    pub fn sweep(&self) {
        self.map.retain(|_, (at, _)| at.elapsed() < TTL);
    }
}

fn name_of(u: &tl::types::User) -> String {
    let n = format!("{} {}", u.first_name.clone().unwrap_or_default(), u.last_name.clone().unwrap_or_default());
    let n = n.trim();
    if n.is_empty() { u.username.clone().unwrap_or_else(|| u.id.to_string()) } else { n.to_string() }
}

async fn fetch(cl: &Client, chat: i64) -> Option<Vec<Staff>> {
    let channel = tg::input_channel(cl, &tg::peer(chat)).await.ok()?;
    let req = tl::functions::channels::GetParticipants {
        channel,
        filter: tl::enums::ChannelParticipantsFilter::ChannelParticipantsAdmins,
        offset: 0,
        limit: 200,
        hash: 0,
    };
    let tl::enums::channels::ChannelParticipants::ChannelParticipants(p) = cl.invoke(&req).await.ok()? else { return None };
    let users: Vec<&tl::types::User> = p.users.iter().filter_map(|u| if let tl::enums::User::User(u) = u { Some(u) } else { None }).collect();
    let mut out: Vec<Staff> = p
        .participants
        .iter()
        .filter_map(|x| {
            let (id, rank, owner) = match x {
                tl::enums::ChannelParticipant::Creator(c) => (c.user_id, c.rank.clone(), true),
                tl::enums::ChannelParticipant::Admin(a) => (a.user_id, a.rank.clone(), false),
                _ => return None,
            };
            let u = users.iter().find(|u| u.id == id)?;
            (!u.deleted).then(|| Staff { id, name: name_of(u), rank, owner, bot: u.bot })
        })
        .collect();
    out.sort_by_key(|s| !s.owner);
    Some(out)
}
