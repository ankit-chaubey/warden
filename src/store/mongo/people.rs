// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use futures::TryStreamExt;
use mongodb::bson::doc;
use serde::{Deserialize, Serialize};

use super::Mongo;
use crate::store::Set;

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

impl Mongo {
    fn set(&self, s: Set) -> &mongodb::Collection<Uid> {
        match s {
            Set::Gmute => &self.gmutes,
            Set::Sudo => &self.sudos,
        }
    }

    pub async fn set_ids(&self, s: Set) -> mongodb::error::Result<Vec<i64>> {
        let all: Vec<Uid> = self.set(s).find(doc! {}).await?.try_collect().await?;
        Ok(all.into_iter().map(|u| u.id).collect())
    }

    pub async fn set_put(&self, s: Set, id: i64, by: i64, at: i64) -> mongodb::error::Result<()> {
        self.set(s).replace_one(doc! { "_id": id }, Uid { id, by, at }).upsert(true).await?;
        Ok(())
    }

    pub async fn set_del(&self, s: Set, id: i64) -> mongodb::error::Result<bool> {
        Ok(self.set(s).delete_one(doc! { "_id": id }).await?.deleted_count > 0)
    }

    pub async fn ignored_load(&self, now: i64) -> mongodb::error::Result<Vec<(i64, i64)>> {
        self.ignored.delete_many(doc! { "until": { "$lte": now } }).await?;
        let all: Vec<Ignored> = self.ignored.find(doc! {}).await?.try_collect().await?;
        Ok(all.into_iter().map(|i| (i.id, i.until)).collect())
    }

    pub async fn ignored_save(&self, id: i64, until: i64) -> mongodb::error::Result<()> {
        self.ignored.replace_one(doc! { "_id": id }, Ignored { id, until }).upsert(true).await?;
        Ok(())
    }
}
