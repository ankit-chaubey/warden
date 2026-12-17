// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use mongodb::bson::doc;

use super::Mongo;
use crate::store::Pending;

impl Mongo {
    pub async fn pend_put(&self, p: &Pending) -> mongodb::error::Result<()> {
        self.pending.replace_one(doc! { "_id": &p.id }, p).upsert(true).await?;
        Ok(())
    }

    pub async fn pend_take(&self, chat: i64, uid: i64) -> mongodb::error::Result<Option<Pending>> {
        self.pending.find_one_and_delete(doc! { "_id": format!("{chat}:{uid}") }).await
    }

    pub async fn pend_due(&self, now: i64) -> mongodb::error::Result<Option<Pending>> {
        self.pending.find_one_and_delete(doc! { "due": { "$lte": now } }).await
    }
}
