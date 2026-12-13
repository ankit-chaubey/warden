// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use mongodb::bson::doc;

use super::Db;
use crate::model::link::Link;

impl Db {
    pub async fn link_get(&self, uid: i64) -> mongodb::error::Result<Option<Link>> {
        self.links.find_one(doc! { "_id": uid }).await
    }

    pub async fn link_put(&self, l: &Link) -> mongodb::error::Result<()> {
        self.links.replace_one(doc! { "_id": l.id }, l).upsert(true).await?;
        Ok(())
    }
}
