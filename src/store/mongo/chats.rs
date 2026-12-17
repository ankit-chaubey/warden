// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use futures::TryStreamExt;
use mongodb::bson::doc;

use super::Mongo;
use crate::model::Chat;

impl Mongo {
    pub async fn load_chats(&self) -> mongodb::error::Result<Vec<Chat>> {
        self.chats.find(doc! {}).await?.try_collect().await
    }

    pub async fn save_chat(&self, c: &Chat) -> mongodb::error::Result<()> {
        self.chats.replace_one(doc! { "_id": c.id }, c).upsert(true).await?;
        Ok(())
    }
}
