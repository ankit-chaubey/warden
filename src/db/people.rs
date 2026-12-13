// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use futures::TryStreamExt;
use mongodb::bson::doc;
use serde::{Deserialize, Serialize};

use super::Db;

#[derive(Serialize, Deserialize)]
pub struct Uid {
    #[serde(rename = "_id")]
    pub id: i64,
    #[serde(default)]
    pub by: i64,
    #[serde(default)]
    pub at: i64,
}

#[derive(Serialize, Deserialize)]
pub struct Ignored {
    #[serde(rename = "_id")]
    pub id: i64,
    pub until: i64,
}

impl Db {
    pub async fn indexes(&self) -> mongodb::error::Result<()> {
        use mongodb::IndexModel;
        let idx = IndexModel::builder().keys(doc! { "next": 1 }).build();
        self.repeats.create_index(idx).await?;
        let idx = IndexModel::builder().keys(doc! { "chat": 1 }).build();
        self.repeats.create_index(idx).await?;
        let idx = IndexModel::builder().keys(doc! { "due": 1 }).build();
        self.pending.create_index(idx).await?;
        Ok(())
    }

    pub async fn ids(&self, c: &mongodb::Collection<Uid>) -> mongodb::error::Result<Vec<i64>> {
        let all: Vec<Uid> = c.find(doc! {}).await?.try_collect().await?;
        Ok(all.into_iter().map(|u| u.id).collect())
    }

    pub async fn put(&self, c: &mongodb::Collection<Uid>, id: i64, by: i64, at: i64) -> mongodb::error::Result<()> {
        c.replace_one(doc! { "_id": id }, Uid { id, by, at }).upsert(true).await?;
        Ok(())
    }

    pub async fn del(&self, c: &mongodb::Collection<Uid>, id: i64) -> mongodb::error::Result<bool> {
        Ok(c.delete_one(doc! { "_id": id }).await?.deleted_count > 0)
    }

    pub async fn load_ignored(&self, now: i64) -> mongodb::error::Result<Vec<Ignored>> {
        self.ignored.delete_many(doc! { "until": { "$lte": now } }).await?;
        self.ignored.find(doc! {}).await?.try_collect().await
    }

    pub async fn save_ignored(&self, id: i64, until: i64) -> mongodb::error::Result<()> {
        self.ignored.replace_one(doc! { "_id": id }, Ignored { id, until }).upsert(true).await?;
        Ok(())
    }
}
