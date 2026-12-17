// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use futures::TryStreamExt;
use mongodb::bson::{doc, oid::ObjectId};
use mongodb::options::ReturnDocument;
use serde::{Deserialize, Serialize};

use super::Mongo;
use crate::model::Rich;
use crate::store::Repeat;

#[derive(Serialize, Deserialize)]
pub struct Row {
    #[serde(rename = "_id")]
    id: ObjectId,
    chat: i64,
    every: i64,
    pub next: i64,
    rich: Rich,
    #[serde(default)]
    wipe: bool,
    #[serde(default)]
    last: i32,
    #[serde(default)]
    fails: u8,
    by: i64,
}

impl From<&Repeat> for Row {
    fn from(r: &Repeat) -> Row {
        let id = ObjectId::parse_str(&r.id).unwrap_or_else(|_| ObjectId::new());
        Row { id, chat: r.chat, every: r.every, next: r.next, rich: r.rich.clone(), wipe: r.wipe, last: r.last, fails: r.fails, by: r.by }
    }
}

impl From<Row> for Repeat {
    fn from(r: Row) -> Repeat {
        Repeat { id: r.id.to_hex(), chat: r.chat, every: r.every, next: r.next, rich: r.rich, wipe: r.wipe, last: r.last, fails: r.fails, by: r.by }
    }
}

fn oid(id: &str) -> ObjectId {
    ObjectId::parse_str(id).unwrap_or_else(|_| ObjectId::from_bytes([0; 12]))
}

impl Mongo {
    pub async fn rep_add(&self, r: &Repeat) -> mongodb::error::Result<()> {
        self.repeats.insert_one(Row::from(r)).await?;
        Ok(())
    }

    pub async fn rep_list(&self, chat: i64) -> mongodb::error::Result<Vec<Repeat>> {
        let rows: Vec<Row> = self.repeats.find(doc! { "chat": chat }).sort(doc! { "next": 1 }).await?.try_collect().await?;
        Ok(rows.into_iter().map(Repeat::from).collect())
    }

    pub async fn rep_count(&self, chat: i64) -> mongodb::error::Result<u64> {
        self.repeats.count_documents(doc! { "chat": chat }).await
    }

    pub async fn rep_rm(&self, chat: i64, id: &str) -> mongodb::error::Result<bool> {
        Ok(self.repeats.delete_one(doc! { "_id": oid(id), "chat": chat }).await?.deleted_count > 0)
    }

    pub async fn rep_claim(&self, now: i64) -> mongodb::error::Result<Option<Repeat>> {
        let pipe = vec![doc! { "$set": { "next": { "$add": [now, "$every"] } } }];
        let r = self.repeats.find_one_and_update(doc! { "next": { "$lte": now } }, pipe).return_document(ReturnDocument::Before).await?;
        Ok(r.map(Repeat::from))
    }

    pub async fn rep_sent(&self, id: &str, msg: i32) -> mongodb::error::Result<()> {
        let up = doc! { "$set": { "last": msg, "fails": 0 } };
        self.repeats.update_one(doc! { "_id": oid(id) }, up).await?;
        Ok(())
    }

    pub async fn rep_failed(&self, id: &str) -> mongodb::error::Result<u8> {
        let up = doc! { "$inc": { "fails": 1 } };
        let r = self.repeats.find_one_and_update(doc! { "_id": oid(id) }, up).return_document(ReturnDocument::After).await?;
        Ok(r.map_or(0, |r| r.fails))
    }
}
