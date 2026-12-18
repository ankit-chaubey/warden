// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

mod mongo;
mod pg;
mod types;

use std::sync::Arc;

use async_trait::async_trait;

use crate::config::Config;
use crate::error::Res;
use crate::model::Chat;
use crate::model::link::Link;

pub use types::{Hist, Pending, Repeat, Set, Warn};

#[async_trait]
pub trait Store: Send + Sync {
    async fn load_chats(&self) -> Res<Vec<Chat>>;
    async fn save_chat(&self, c: &Chat) -> Res<()>;
    async fn ids(&self, s: Set) -> Res<Vec<i64>>;
    async fn put(&self, s: Set, id: i64, by: i64, at: i64) -> Res<()>;
    async fn del(&self, s: Set, id: i64) -> Res<bool>;
    async fn load_ignored(&self, now: i64) -> Res<Vec<(i64, i64)>>;
    async fn save_ignored(&self, id: i64, until: i64) -> Res<()>;
    async fn add_repeat(&self, r: &Repeat) -> Res<()>;
    async fn list_repeats(&self, chat: i64) -> Res<Vec<Repeat>>;
    async fn count_repeats(&self, chat: i64) -> Res<u64>;
    async fn rm_repeat(&self, chat: i64, id: &str) -> Res<bool>;
    async fn claim(&self, now: i64) -> Res<Option<Repeat>>;
    async fn sent(&self, id: &str, msg: i32) -> Res<()>;
    async fn failed(&self, id: &str) -> Res<u8>;
    async fn warn_add(&self, chat: i64, uid: i64, why: &str) -> Res<i32>;
    async fn warn_sub(&self, chat: i64, uid: i64) -> Res<Option<i32>>;
    async fn warn_get(&self, chat: i64, uid: i64) -> Res<Option<Warn>>;
    async fn warn_reset(&self, chat: i64, uid: i64) -> Res<()>;
    async fn pend_put(&self, p: &Pending) -> Res<()>;
    async fn pend_take(&self, chat: i64, uid: i64) -> Res<Option<Pending>>;
    async fn pend_due(&self, now: i64) -> Res<Option<Pending>>;
    async fn link_get(&self, uid: i64) -> Res<Option<Link>>;
    async fn link_put(&self, l: &Link) -> Res<()>;
    async fn hist_add(&self, h: &Hist) -> Res<()>;
    async fn hist_list(&self, chat: i64, uid: i64, limit: i64) -> Res<Vec<Hist>>;
    async fn hist_prune(&self, before: i64) -> Res<u64>;
    async fn next_due(&self) -> Res<Option<i64>>;
}

pub type Db = Arc<dyn Store>;

pub async fn connect(cfg: &Config) -> Res<Db> {
    match (&cfg.pg, &cfg.mongo) {
        (Some(url), _) => {
            tracing::info!("storage: postgres");
            Ok(Arc::new(pg::connect(url).await?))
        }
        (None, Some(uri)) => {
            tracing::info!("storage: mongodb");
            Ok(Arc::new(mongo::connect(uri, &cfg.db).await?))
        }
        _ => crate::error::user("Set DATABASE_URL (Postgres or Neon) or MONGODB_URI."),
    }
}
