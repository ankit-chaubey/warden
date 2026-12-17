// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

use ferogram::Client;

use crate::config::Config;
use crate::core::admins::Admins;
use crate::core::burst::Burst;
use crate::core::cache::Chats;
use crate::core::cool::Cool;
use crate::core::dup::Dup;
use crate::core::flood::Flood;
use crate::core::gmute::Gmute;
use crate::core::limiter::Limiter;
use crate::core::marks::Marks;
use crate::core::raid::Raid;
use crate::core::roles::Roles;
use crate::store::Db;

#[derive(Default)]
pub struct Stats {
    pub seen: AtomicU64,
    pub cmds: AtomicU64,
    pub wiped: AtomicU64,
    pub dropped: AtomicU64,
}

impl Stats {
    pub fn bump(c: &AtomicU64) {
        c.fetch_add(1, Ordering::Relaxed);
    }

    pub fn get(c: &AtomicU64) -> u64 {
        c.load(Ordering::Relaxed)
    }
}

pub struct App {
    pub cl: Client,
    pub db: Db,
    pub cfg: Config,
    pub me: i64,
    pub name: String,
    pub since: Instant,
    pub boot: i64,
    pub chats: Chats,
    pub roles: Roles,
    pub lim: Limiter,
    pub clicks: Limiter,
    pub gm: Gmute,
    pub flood: Flood,
    pub marks: Marks,
    pub cool: Cool,
    pub wake: tokio::sync::Notify,
    pub fx_user: Burst,
    pub fx_chat: Burst,
    pub fx_log: Burst,
    pub dup: Dup,
    pub fwd: Flood,
    pub raid: Raid,
    pub admins: Admins,
    pub stats: Stats,
}

pub fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

impl App {
    pub fn sweep(&self) {
        self.lim.sweep();
        self.gm.sweep();
        self.flood.sweep();
        self.marks.sweep();
        self.cool.sweep();
        self.fx_user.sweep();
        self.fx_chat.sweep();
        self.fx_log.sweep();
        self.dup.sweep();
        self.fwd.sweep();
        self.raid.sweep();
        self.admins.sweep();
        self.roles.sweep();
    }
}
