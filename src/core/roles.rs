// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::time::{Duration, Instant};

use dashmap::{DashMap, DashSet};
use ferogram::{Client, tl};

use super::tg;

const TTL: Duration = Duration::from_secs(45);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rights {
    pub member: bool,
    pub creator: bool,
    pub admin: bool,
    pub ban: bool,
    pub del: bool,
    pub pin: bool,
    pub invite: bool,
    pub promote: bool,
    pub info: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Need {
    Any,
    Ban,
    Del,
    Pin,
    Invite,
    Promote,
    Info,
}

impl Rights {
    pub fn owner() -> Rights {
        Rights { member: true, creator: true, admin: true, ban: true, del: true, pin: true, invite: true, promote: true, info: true }
    }

    pub fn allows(&self, n: Need) -> bool {
        if self.creator {
            return true;
        }
        self.admin
            && match n {
                Need::Any => true,
                Need::Ban => self.ban,
                Need::Del => self.del,
                Need::Pin => self.pin,
                Need::Invite => self.invite,
                Need::Promote => self.promote,
                Need::Info => self.info,
            }
    }
}

pub struct Roles {
    owner: i64,
    sudo: DashSet<i64>,
    cache: DashMap<(i64, i64), (Instant, Rights)>,
}

impl Roles {
    pub fn new(owner: i64) -> Roles {
        Roles { owner, sudo: DashSet::new(), cache: DashMap::new() }
    }

    pub fn fill(&self, ids: Vec<i64>) {
        ids.into_iter().for_each(|i| {
            self.sudo.insert(i);
        });
    }

    pub fn is_owner(&self, uid: i64) -> bool {
        uid == self.owner
    }

    pub fn is_sudo(&self, uid: i64) -> bool {
        uid == self.owner || self.sudo.contains(&uid)
    }

    pub fn add_sudo(&self, uid: i64) -> bool {
        self.sudo.insert(uid)
    }

    pub fn rm_sudo(&self, uid: i64) -> bool {
        self.sudo.remove(&uid).is_some()
    }

    pub fn sudos(&self) -> Vec<i64> {
        let mut v: Vec<i64> = self.sudo.iter().map(|i| *i).collect();
        v.sort_unstable();
        v
    }

    pub fn clear_chat(&self, chat: i64) {
        self.cache.retain(|(c, _), _| *c != chat);
    }

    pub fn forget(&self, chat: i64, uid: i64) {
        self.cache.remove(&(chat, uid));
    }

    pub async fn rights(&self, cl: &Client, chat: &tl::enums::Peer, uid: i64) -> Rights {
        let key = (tg::key(chat), uid);
        if let Some(e) = self.cache.get(&key) {
            if e.0.elapsed() < TTL {
                return e.1;
            }
        }
        let r = fetch(cl, chat, uid).await.unwrap_or_default();
        self.cache.insert(key, (Instant::now(), r));
        r
    }

    pub async fn can(&self, cl: &Client, chat: &tl::enums::Peer, uid: i64, need: Need) -> bool {
        self.is_sudo(uid) || self.rights(cl, chat, uid).await.allows(need)
    }

    pub async fn exempt(&self, cl: &Client, chat: &tl::enums::Peer, uid: i64) -> bool {
        self.is_sudo(uid) || self.rights(cl, chat, uid).await.admin
    }

    pub fn sweep(&self) {
        self.cache.retain(|_, (at, _)| at.elapsed() < TTL);
    }
}

async fn fetch(cl: &Client, chat: &tl::enums::Peer, uid: i64) -> Option<Rights> {
    let channel = tg::input_channel(cl, chat).await.ok()?;
    let participant = cl.resolve_to_input_peer(&tg::user_peer(uid)).await.ok()?;
    let req = tl::functions::channels::GetParticipant { channel, participant };
    let tl::enums::channels::ChannelParticipant::ChannelParticipant(p) = cl.invoke(&req).await.ok()?;
    Some(match p.participant {
        tl::enums::ChannelParticipant::Creator(_) => Rights::owner(),
        tl::enums::ChannelParticipant::Admin(a) => {
            let tl::enums::ChatAdminRights::ChatAdminRights(r) = a.admin_rights;
            Rights {
                member: true,
                admin: true,
                ban: r.ban_users,
                del: r.delete_messages,
                pin: r.pin_messages,
                invite: r.invite_users,
                promote: r.add_admins,
                info: r.change_info,
                creator: false,
            }
        }
        tl::enums::ChannelParticipant::Banned(_) | tl::enums::ChannelParticipant::Left(_) => Rights::default(),
        _ => Rights { member: true, ..Default::default() },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creator_passes_everything() {
        assert!(Rights::owner().allows(Need::Promote));
    }

    #[test]
    fn admin_needs_specific_right() {
        let r = Rights { admin: true, member: true, ban: true, ..Default::default() };
        assert!(r.allows(Need::Ban));
        assert!(!r.allows(Need::Del));
        assert!(r.allows(Need::Any));
    }

    #[test]
    fn member_gets_nothing() {
        let r = Rights { member: true, ..Default::default() };
        assert!(!r.allows(Need::Any));
    }

    #[test]
    fn sudo_set_and_owner() {
        let r = Roles::new(1);
        assert!(r.is_sudo(1));
        assert!(!r.is_sudo(2));
        r.add_sudo(2);
        assert!(r.is_sudo(2));
        assert!(r.rm_sudo(2));
        assert!(!r.is_sudo(2));
    }
}
