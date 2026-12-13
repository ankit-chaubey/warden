// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use futures::TryStreamExt;
use mongodb::bson::{doc, oid::ObjectId};
use mongodb::options::ReturnDocument;
use serde::{Deserialize, Serialize};

use super::Db;
use crate::model::Rich;

#[derive(Clone, Serialize, Deserialize)]
pub struct Repeat {
    #[serde(rename = "_id")]
    pub id: ObjectId,
    pub chat: i64,
    pub every: i64,
    pub next: i64,
    pub rich: Rich,
    #[serde(default)]
    pub wipe: bool,
    #[serde(default)]
    pub last: i32,
    #[serde(default)]
    pub fails: u8,
    pub by: i64,
}

impl Db {
    pub async fn add_repeat(&self, r: &Repeat) -> mongodb::error::Result<()> {
        self.repeats.insert_one(r).await?;
        Ok(())
    }

    pub async fn list_repeats(&self, chat: i64) -> mongodb::error::Result<Vec<Repeat>> {
        self.repeats.find(doc! { "chat": chat }).sort(doc! { "next": 1 }).await?.try_collect().await
    }

    pub async fn count_repeats(&self, chat: i64) -> mongodb::error::Result<u64> {
        self.repeats.count_documents(doc! { "chat": chat }).await
    }

    pub async fn rm_repeat(&self, chat: i64, id: ObjectId) -> mongodb::error::Result<bool> {
        Ok(self.repeats.delete_one(doc! { "_id": id, "chat": chat }).await?.deleted_count > 0)
    }

    pub async fn claim(&self, now: i64) -> mongodb::error::Result<Option<Repeat>> {
        let pipe = vec![doc! { "$set": { "next": { "$add": [now, "$every"] } } }];
        self.repeats
            .find_one_and_update(doc! { "next": { "$lte": now } }, pipe)
            .return_document(ReturnDocument::Before)
            .await
    }

    pub async fn sent(&self, id: ObjectId, msg: i32) -> mongodb::error::Result<()> {
        let up = doc! { "$set": { "last": msg, "fails": 0 } };
        self.repeats.update_one(doc! { "_id": id }, up).await?;
        Ok(())
    }

    pub async fn failed(&self, id: ObjectId) -> mongodb::error::Result<u8> {
        let up = doc! { "$inc": { "fails": 1 } };
        let r = self.repeats.find_one_and_update(doc! { "_id": id }, up).return_document(ReturnDocument::After).await?;
        Ok(r.map_or(0, |r| r.fails))
    }
}
