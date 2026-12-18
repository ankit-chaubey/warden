// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

mod chats;
mod hist;
mod links;
mod pending;
mod people;
mod repeats;
mod warns;

use async_trait::async_trait;
use mongodb::options::{ClientOptions, ResolverConfig};
use mongodb::{Client, Collection, IndexModel, bson::doc};

use super::{Hist, Pending, Repeat, Set, Store, Warn};
use crate::error::Res;
use crate::model::Chat;
use crate::model::link::Link;
use people::{Ignored, Uid};

pub struct Mongo {
    chats: Collection<Chat>,
    gmutes: Collection<Uid>,
    sudos: Collection<Uid>,
    ignored: Collection<Ignored>,
    repeats: Collection<repeats::Row>,
    warns: Collection<Warn>,
    pending: Collection<Pending>,
    links: Collection<Link>,
    history: Collection<Hist>,
}

async fn options(uri: &str) -> mongodb::error::Result<ClientOptions> {
    let first = match ClientOptions::parse(uri).await {
        Ok(o) => return Ok(o),
        Err(e) => e,
    };
    if !uri.starts_with("mongodb+srv://") {
        return Err(first);
    }
    tracing::warn!("system DNS failed for the SRV uri ({first}), retrying with public resolvers");
    for cfg in [ResolverConfig::cloudflare(), ResolverConfig::google(), ResolverConfig::quad9()] {
        if let Ok(o) = ClientOptions::parse(uri).resolver_config(cfg).await {
            return Ok(o);
        }
    }
    Err(first)
}

pub async fn connect(uri: &str, name: &str) -> Res<Mongo> {
    let client = Client::with_options(options(uri).await?)?;
    let raw = client.database(name);
    raw.run_command(doc! { "ping": 1 }).await?;
    let db = Mongo {
        chats: raw.collection("chats"),
        gmutes: raw.collection("gmutes"),
        sudos: raw.collection("sudos"),
        ignored: raw.collection("ignored"),
        repeats: raw.collection("repeats"),
        warns: raw.collection("warns"),
        pending: raw.collection("pending"),
        links: raw.collection("links"),
        history: raw.collection("history"),
    };
    db.make_indexes().await?;
    Ok(db)
}

impl Mongo {
    async fn make_indexes(&self) -> mongodb::error::Result<()> {
        let one = |k| IndexModel::builder().keys(k).build();
        self.repeats.create_index(one(doc! { "next": 1 })).await?;
        self.repeats.create_index(one(doc! { "chat": 1 })).await?;
        self.pending.create_index(one(doc! { "due": 1 })).await?;
        self.history.create_index(one(doc! { "chat": 1, "uid": 1, "at": -1 })).await?;
        Ok(())
    }
}

#[async_trait]
impl Store for Mongo {
    async fn load_chats(&self) -> Res<Vec<Chat>> {
        Ok(self.load_chats().await?)
    }
    async fn save_chat(&self, c: &Chat) -> Res<()> {
        Ok(self.save_chat(c).await?)
    }
    async fn ids(&self, s: Set) -> Res<Vec<i64>> {
        Ok(self.set_ids(s).await?)
    }
    async fn put(&self, s: Set, id: i64, by: i64, at: i64) -> Res<()> {
        Ok(self.set_put(s, id, by, at).await?)
    }
    async fn del(&self, s: Set, id: i64) -> Res<bool> {
        Ok(self.set_del(s, id).await?)
    }
    async fn load_ignored(&self, now: i64) -> Res<Vec<(i64, i64)>> {
        Ok(self.ignored_load(now).await?)
    }
    async fn save_ignored(&self, id: i64, until: i64) -> Res<()> {
        Ok(self.ignored_save(id, until).await?)
    }
    async fn add_repeat(&self, r: &Repeat) -> Res<()> {
        Ok(self.rep_add(r).await?)
    }
    async fn list_repeats(&self, chat: i64) -> Res<Vec<Repeat>> {
        Ok(self.rep_list(chat).await?)
    }
    async fn count_repeats(&self, chat: i64) -> Res<u64> {
        Ok(self.rep_count(chat).await?)
    }
    async fn rm_repeat(&self, chat: i64, id: &str) -> Res<bool> {
        Ok(self.rep_rm(chat, id).await?)
    }
    async fn claim(&self, now: i64) -> Res<Option<Repeat>> {
        Ok(self.rep_claim(now).await?)
    }
    async fn sent(&self, id: &str, msg: i32) -> Res<()> {
        Ok(self.rep_sent(id, msg).await?)
    }
    async fn failed(&self, id: &str) -> Res<u8> {
        Ok(self.rep_failed(id).await?)
    }
    async fn warn_add(&self, chat: i64, uid: i64, why: &str) -> Res<i32> {
        Ok(self.warn_add(chat, uid, why).await?)
    }
    async fn warn_sub(&self, chat: i64, uid: i64) -> Res<Option<i32>> {
        Ok(self.warn_sub(chat, uid).await?)
    }
    async fn warn_get(&self, chat: i64, uid: i64) -> Res<Option<Warn>> {
        Ok(self.warn_get(chat, uid).await?)
    }
    async fn warn_reset(&self, chat: i64, uid: i64) -> Res<()> {
        Ok(self.warn_reset(chat, uid).await?)
    }
    async fn pend_put(&self, p: &Pending) -> Res<()> {
        Ok(self.pend_put(p).await?)
    }
    async fn pend_take(&self, chat: i64, uid: i64) -> Res<Option<Pending>> {
        Ok(self.pend_take(chat, uid).await?)
    }
    async fn pend_due(&self, now: i64) -> Res<Option<Pending>> {
        Ok(self.pend_due(now).await?)
    }
    async fn link_get(&self, uid: i64) -> Res<Option<Link>> {
        Ok(self.link_get(uid).await?)
    }
    async fn link_put(&self, l: &Link) -> Res<()> {
        Ok(self.link_put(l).await?)
    }
    async fn hist_add(&self, h: &Hist) -> Res<()> {
        Ok(self.history_add(h).await?)
    }
    async fn hist_list(&self, chat: i64, uid: i64, limit: i64) -> Res<Vec<Hist>> {
        Ok(self.history_list(chat, uid, limit).await?)
    }
    async fn hist_prune(&self, before: i64) -> Res<u64> {
        Ok(self.history_prune(before).await?)
    }
    async fn next_due(&self) -> Res<Option<i64>> {
        Ok(self.due_next().await?)
    }
}
