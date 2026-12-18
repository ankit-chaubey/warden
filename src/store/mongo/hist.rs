// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use futures::TryStreamExt;
use mongodb::bson::doc;

use super::Mongo;
use crate::store::Hist;

impl Mongo {
    pub async fn history_add(&self, h: &Hist) -> mongodb::error::Result<()> {
        self.history.insert_one(h).await?;
        Ok(())
    }

    pub async fn history_list(&self, chat: i64, uid: i64, limit: i64) -> mongodb::error::Result<Vec<Hist>> {
        self.history.find(doc! { "chat": chat, "uid": uid }).sort(doc! { "at": -1 }).limit(limit).await?.try_collect().await
    }

    pub async fn history_prune(&self, before: i64) -> mongodb::error::Result<u64> {
        Ok(self.history.delete_many(doc! { "at": { "$lt": before } }).await?.deleted_count)
    }

    pub async fn due_next(&self) -> mongodb::error::Result<Option<i64>> {
        let p = self.pending.find_one(doc! {}).sort(doc! { "due": 1 }).await?.map(|p| p.due);
        let r = self.repeats.find_one(doc! {}).sort(doc! { "next": 1 }).await?.map(|r| r.next);
        Ok(match (p, r) {
            (Some(a), Some(b)) => Some(a.min(b)),
            (a, b) => a.or(b),
        })
    }
}
