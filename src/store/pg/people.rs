// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::Pg;
use crate::error::Res;
use crate::store::Set;

impl Pg {
    pub async fn sets_ids(&self, s: Set) -> Res<Vec<i64>> {
        let rows = self.conn().await?.query("SELECT id FROM sets WHERE kind = $1", &[&s.name()]).await?;
        Ok(rows.iter().map(|r| r.get(0)).collect())
    }

    pub async fn sets_put(&self, s: Set, id: i64, by: i64, at: i64) -> Res<()> {
        let sql = "INSERT INTO sets (kind, id, by_user, at_ts) VALUES ($1, $2, $3, $4) ON CONFLICT (kind, id) DO UPDATE SET by_user = EXCLUDED.by_user, at_ts = EXCLUDED.at_ts";
        self.conn().await?.execute(sql, &[&s.name(), &id, &by, &at]).await?;
        Ok(())
    }

    pub async fn sets_del(&self, s: Set, id: i64) -> Res<bool> {
        Ok(self.conn().await?.execute("DELETE FROM sets WHERE kind = $1 AND id = $2", &[&s.name(), &id]).await? > 0)
    }

    pub async fn ignored_get(&self, now: i64) -> Res<Vec<(i64, i64)>> {
        let c = self.conn().await?;
        c.execute("DELETE FROM ignored WHERE until_ts <= $1", &[&now]).await?;
        let rows = c.query("SELECT id, until_ts FROM ignored", &[]).await?;
        Ok(rows.iter().map(|r| (r.get(0), r.get(1))).collect())
    }

    pub async fn ignored_put(&self, id: i64, until: i64) -> Res<()> {
        let sql = "INSERT INTO ignored (id, until_ts) VALUES ($1, $2) ON CONFLICT (id) DO UPDATE SET until_ts = EXCLUDED.until_ts";
        self.conn().await?.execute(sql, &[&id, &until]).await?;
        Ok(())
    }
}
