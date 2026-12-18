// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::Pg;
use crate::error::Res;
use crate::store::Hist;

impl Pg {
    pub async fn hist_put(&self, h: &Hist) -> Res<()> {
        let sql = "INSERT INTO history (chat, uid, admin_id, act, reason, secs, at_ts) VALUES ($1, $2, $3, $4, $5, $6, $7)";
        self.conn().await?.execute(sql, &[&h.chat, &h.uid, &h.admin, &h.act, &h.reason, &h.secs, &h.at]).await?;
        Ok(())
    }

    pub async fn hist_cut(&self, before: i64) -> Res<u64> {
        Ok(self.conn().await?.execute("DELETE FROM history WHERE at_ts < $1", &[&before]).await?)
    }

    pub async fn hist_get(&self, chat: i64, uid: i64, limit: i64) -> Res<Vec<Hist>> {
        let sql = "SELECT admin_id, act, reason, secs, at_ts FROM history WHERE chat = $1 AND uid = $2 ORDER BY at_ts DESC LIMIT $3";
        let rows = self.conn().await?.query(sql, &[&chat, &uid, &limit]).await?;
        Ok(rows.iter().map(|r| Hist { chat, uid, admin: r.get(0), act: r.get(1), reason: r.get(2), secs: r.get(3), at: r.get(4) }).collect())
    }
}
