// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::sync::Arc;

use dashmap::DashMap;
use tokio::sync::Mutex;

use crate::db::Db;
use crate::error::Res;
use crate::model::Chat;

pub struct Chats {
    map: DashMap<i64, Arc<Chat>>,
    db: Db,
    gate: Mutex<()>,
}

impl Chats {
    pub async fn load(db: Db) -> Res<Chats> {
        let map = DashMap::new();
        for c in db.load_chats().await? {
            map.insert(c.id, Arc::new(c));
        }
        Ok(Chats { map, db, gate: Mutex::new(()) })
    }

    pub fn get(&self, id: i64) -> Arc<Chat> {
        self.map.get(&id).map(|c| c.clone()).unwrap_or_else(|| Arc::new(Chat::named(id)))
    }

    pub fn ids(&self) -> Vec<i64> {
        self.map.iter().map(|e| *e.key()).collect()
    }

    pub fn titles(&self) -> Vec<(i64, String)> {
        self.map.iter().filter(|e| !e.title.is_empty()).map(|e| (*e.key(), e.title.clone())).collect()
    }

    pub fn len(&self) -> usize {
        self.map.len()
    }

    pub async fn edit<T>(&self, id: i64, f: impl FnOnce(&mut Chat) -> T) -> Res<T> {
        let out = {
            let mut e = self.map.entry(id).or_insert_with(|| Arc::new(Chat::named(id)));
            f(Arc::make_mut(&mut e))
        };
        let _g = self.gate.lock().await;
        let snap = self.get(id);
        self.db.save_chat(&snap).await?;
        Ok(out)
    }
}
