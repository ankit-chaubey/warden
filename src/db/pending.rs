// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use mongodb::bson::doc;
use serde::{Deserialize, Serialize};

use super::Db;

#[derive(Clone, Serialize, Deserialize)]
pub struct Pending {
    #[serde(rename = "_id")]
    pub id: String,
    pub chat: i64,
    pub uid: i64,
    pub msg: i32,
    pub ans: i32,
    pub due: i64,
}

impl Pending {
    pub fn new(chat: i64, uid: i64, msg: i32, ans: i32, due: i64) -> Pending {
        Pending { id: format!("{chat}:{uid}"), chat, uid, msg, ans, due }
    }
}

impl Db {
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
