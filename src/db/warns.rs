// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use mongodb::bson::doc;
use mongodb::options::ReturnDocument;
use serde::{Deserialize, Serialize};

use super::Db;

#[derive(Clone, Serialize, Deserialize)]
pub struct Warn {
    #[serde(rename = "_id")]
    pub id: String,
    pub chat: i64,
    pub uid: i64,
    pub count: i32,
    #[serde(default)]
    pub why: Vec<String>,
}

fn key(chat: i64, uid: i64) -> String {
    format!("{chat}:{uid}")
}

impl Db {
    pub async fn warn_add(&self, chat: i64, uid: i64, why: &str) -> mongodb::error::Result<i32> {
        let push = doc! { "why": { "$each": [why], "$slice": -10 } };
        let up = doc! { "$inc": { "count": 1 }, "$set": { "chat": chat, "uid": uid }, "$push": push };
        let w = self
            .warns
            .find_one_and_update(doc! { "_id": key(chat, uid) }, up)
            .upsert(true)
            .return_document(ReturnDocument::After)
            .await?;
        Ok(w.map_or(1, |w| w.count))
    }

    pub async fn warn_sub(&self, chat: i64, uid: i64) -> mongodb::error::Result<Option<i32>> {
        let f = doc! { "_id": key(chat, uid), "count": { "$gt": 0 } };
        let up = doc! { "$inc": { "count": -1 }, "$pop": { "why": 1 } };
        let w = self.warns.find_one_and_update(f, up).return_document(ReturnDocument::After).await?;
        Ok(w.map(|w| w.count))
    }

    pub async fn warn_get(&self, chat: i64, uid: i64) -> mongodb::error::Result<Option<Warn>> {
        self.warns.find_one(doc! { "_id": key(chat, uid) }).await
    }

    pub async fn warn_reset(&self, chat: i64, uid: i64) -> mongodb::error::Result<()> {
        self.warns.delete_one(doc! { "_id": key(chat, uid) }).await?;
        Ok(())
    }
}
