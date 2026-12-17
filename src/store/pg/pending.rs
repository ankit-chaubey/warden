// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use tokio_postgres::Row;

use super::Pg;
use crate::error::Res;
use crate::store::Pending;

const COLS: &str = "id, chat, uid, msg, ans, due";

fn pend(r: &Row) -> Pending {
    Pending { id: r.get(0), chat: r.get(1), uid: r.get(2), msg: r.get(3), ans: r.get(4), due: r.get(5) }
}

impl Pg {
    pub async fn pends_put(&self, p: &Pending) -> Res<()> {
        let sql = "INSERT INTO pending (id, chat, uid, msg, ans, due) VALUES ($1, $2, $3, $4, $5, $6)                    ON CONFLICT (id) DO UPDATE SET msg = EXCLUDED.msg, ans = EXCLUDED.ans, due = EXCLUDED.due";
        self.conn().await?.execute(sql, &[&p.id, &p.chat, &p.uid, &p.msg, &p.ans, &p.due]).await?;
        Ok(())
    }

    pub async fn pends_take(&self, chat: i64, uid: i64) -> Res<Option<Pending>> {
        let sql = format!("DELETE FROM pending WHERE id = $1 RETURNING {COLS}");
        Ok(self.conn().await?.query_opt(&sql, &[&format!("{chat}:{uid}")]).await?.as_ref().map(pend))
    }

    pub async fn pends_due(&self, now: i64) -> Res<Option<Pending>> {
        let sql = format!(
            "DELETE FROM pending WHERE id = (SELECT id FROM pending WHERE due <= $1 ORDER BY due LIMIT 1 FOR UPDATE SKIP LOCKED) RETURNING {COLS}"
        );
        Ok(self.conn().await?.query_opt(&sql, &[&now]).await?.as_ref().map(pend))
    }

    pub async fn due_min(&self) -> Res<Option<i64>> {
        let sql = "SELECT LEAST((SELECT MIN(due) FROM pending), (SELECT MIN(next_at) FROM repeats))";
        Ok(self.conn().await?.query_one(sql, &[]).await?.get(0))
    }
}
