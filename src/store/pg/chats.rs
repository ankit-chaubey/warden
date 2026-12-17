// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::Pg;
use crate::error::Res;
use crate::model::Chat;
use crate::model::link::Link;

impl Pg {
    pub async fn chats_load(&self) -> Res<Vec<Chat>> {
        let rows = self.conn().await?.query("SELECT doc FROM chats", &[]).await?;
        rows.iter().map(|r| Ok(serde_json::from_value(r.get::<_, serde_json::Value>(0))?)).collect()
    }

    pub async fn chats_save(&self, c: &Chat) -> Res<()> {
        let doc = serde_json::to_value(c)?;
        let sql = "INSERT INTO chats (id, doc) VALUES ($1, $2) ON CONFLICT (id) DO UPDATE SET doc = EXCLUDED.doc";
        self.conn().await?.execute(sql, &[&c.id, &doc]).await?;
        Ok(())
    }

    pub async fn links_get(&self, uid: i64) -> Res<Option<Link>> {
        let row = self.conn().await?.query_opt("SELECT conns, main FROM links WHERE id = $1", &[&uid]).await?;
        Ok(row.map(|r| Link { id: uid, conns: r.get(0), primary: r.get(1) }))
    }

    pub async fn links_put(&self, l: &Link) -> Res<()> {
        let sql = "INSERT INTO links (id, conns, main) VALUES ($1, $2, $3) ON CONFLICT (id) DO UPDATE SET conns = EXCLUDED.conns, main = EXCLUDED.main";
        self.conn().await?.execute(sql, &[&l.id, &l.conns, &l.primary]).await?;
        Ok(())
    }
}
