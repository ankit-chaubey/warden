// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

mod chats;
mod hist;
mod pending;
mod people;
mod repeats;
mod schema;
#[cfg(test)]
mod tests;
mod warns;

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use deadpool_postgres::{Manager, ManagerConfig, Object, Pool, RecyclingMethod};
use tokio_postgres::config::ChannelBinding;
use tokio_postgres_rustls::MakeRustlsConnect;

use super::{Hist, Pending, Repeat, Set, Store, Warn};
use crate::error::{Error, Res};
use crate::model::Chat;
use crate::model::link::Link;

pub struct Pg {
    pool: Pool,
}

#[allow(deprecated)]
fn tls() -> Res<MakeRustlsConnect> {
    let roots = rustls::RootCertStore { roots: webpki_roots::TLS_SERVER_ROOTS.to_vec() };
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let cfg = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|e| Error::Db(e.to_string()))?
        .with_root_certificates(roots)
        .with_no_client_auth();
    Ok(MakeRustlsConnect::new(cfg))
}

pub async fn connect(url: &str) -> Res<Pg> {
    let mut cfg: tokio_postgres::Config = url.parse()?;
    cfg.channel_binding(ChannelBinding::Prefer);
    cfg.connect_timeout(Duration::from_secs(20));
    cfg.keepalives_idle(Duration::from_secs(60));
    let mgr = Manager::from_config(cfg, tls()?, ManagerConfig { recycling_method: RecyclingMethod::Verified });
    let pool = Pool::builder(mgr).max_size(5).build().map_err(|e| Error::Db(e.to_string()))?;
    let pg = Pg { pool };
    pg.conn().await?.batch_execute(schema::SCHEMA).await?;
    Ok(pg)
}

impl Pg {
    async fn conn(&self) -> Res<Object> {
        Ok(self.pool.get().await?)
    }
}

#[async_trait]
impl Store for Pg {
    async fn load_chats(&self) -> Res<Vec<Chat>> {
        self.chats_load().await
    }
    async fn save_chat(&self, c: &Chat) -> Res<()> {
        self.chats_save(c).await
    }
    async fn ids(&self, s: Set) -> Res<Vec<i64>> {
        self.sets_ids(s).await
    }
    async fn put(&self, s: Set, id: i64, by: i64, at: i64) -> Res<()> {
        self.sets_put(s, id, by, at).await
    }
    async fn del(&self, s: Set, id: i64) -> Res<bool> {
        self.sets_del(s, id).await
    }
    async fn load_ignored(&self, now: i64) -> Res<Vec<(i64, i64)>> {
        self.ignored_get(now).await
    }
    async fn save_ignored(&self, id: i64, until: i64) -> Res<()> {
        self.ignored_put(id, until).await
    }
    async fn add_repeat(&self, r: &Repeat) -> Res<()> {
        self.reps_add(r).await
    }
    async fn list_repeats(&self, chat: i64) -> Res<Vec<Repeat>> {
        self.reps_list(chat).await
    }
    async fn count_repeats(&self, chat: i64) -> Res<u64> {
        self.reps_count(chat).await
    }
    async fn rm_repeat(&self, chat: i64, id: &str) -> Res<bool> {
        self.reps_rm(chat, id).await
    }
    async fn claim(&self, now: i64) -> Res<Option<Repeat>> {
        self.reps_claim(now).await
    }
    async fn sent(&self, id: &str, msg: i32) -> Res<()> {
        self.reps_sent(id, msg).await
    }
    async fn failed(&self, id: &str) -> Res<u8> {
        self.reps_failed(id).await
    }
    async fn warn_add(&self, chat: i64, uid: i64, why: &str) -> Res<i32> {
        self.warns_add(chat, uid, why).await
    }
    async fn warn_sub(&self, chat: i64, uid: i64) -> Res<Option<i32>> {
        self.warns_sub(chat, uid).await
    }
    async fn warn_get(&self, chat: i64, uid: i64) -> Res<Option<Warn>> {
        self.warns_get(chat, uid).await
    }
    async fn warn_reset(&self, chat: i64, uid: i64) -> Res<()> {
        self.warns_reset(chat, uid).await
    }
    async fn pend_put(&self, p: &Pending) -> Res<()> {
        self.pends_put(p).await
    }
    async fn pend_take(&self, chat: i64, uid: i64) -> Res<Option<Pending>> {
        self.pends_take(chat, uid).await
    }
    async fn pend_due(&self, now: i64) -> Res<Option<Pending>> {
        self.pends_due(now).await
    }
    async fn link_get(&self, uid: i64) -> Res<Option<Link>> {
        self.links_get(uid).await
    }
    async fn link_put(&self, l: &Link) -> Res<()> {
        self.links_put(l).await
    }
    async fn hist_add(&self, h: &Hist) -> Res<()> {
        self.hist_put(h).await
    }
    async fn hist_list(&self, chat: i64, uid: i64, limit: i64) -> Res<Vec<Hist>> {
        self.hist_get(chat, uid, limit).await
    }
    async fn hist_prune(&self, before: i64) -> Res<u64> {
        self.hist_cut(before).await
    }
    async fn next_due(&self) -> Res<Option<i64>> {
        self.due_min().await
    }
}
