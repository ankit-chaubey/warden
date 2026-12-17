// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use tokio_postgres::Row;

use super::Pg;
use crate::error::Res;
use crate::store::Repeat;

const COLS: &str = "id, chat, every_s, next_at, wipe, last_msg, fails, by_user, rich";

fn repeat(r: &Row) -> Res<Repeat> {
    Ok(Repeat {
        id: r.get(0),
        chat: r.get(1),
        every: r.get(2),
        next: r.get(3),
        wipe: r.get(4),
        last: r.get(5),
        fails: r.get::<_, i32>(6).clamp(0, 255) as u8,
        by: r.get(7),
        rich: serde_json::from_value(r.get::<_, serde_json::Value>(8))?,
    })
}

impl Pg {
    pub async fn reps_add(&self, r: &Repeat) -> Res<()> {
        let rich = serde_json::to_value(&r.rich)?;
        let sql = "INSERT INTO repeats (id, chat, every_s, next_at, wipe, last_msg, fails, by_user, rich) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)";
        let fails = r.fails as i32;
        self.conn().await?.execute(sql, &[&r.id, &r.chat, &r.every, &r.next, &r.wipe, &r.last, &fails, &r.by, &rich]).await?;
        Ok(())
    }

    pub async fn reps_list(&self, chat: i64) -> Res<Vec<Repeat>> {
        let sql = format!("SELECT {COLS} FROM repeats WHERE chat = $1 ORDER BY next_at");
        self.conn().await?.query(&sql, &[&chat]).await?.iter().map(repeat).collect()
    }

    pub async fn reps_count(&self, chat: i64) -> Res<u64> {
        let r = self.conn().await?.query_one("SELECT COUNT(*) FROM repeats WHERE chat = $1", &[&chat]).await?;
        Ok(r.get::<_, i64>(0) as u64)
    }

    pub async fn reps_rm(&self, chat: i64, id: &str) -> Res<bool> {
        Ok(self.conn().await?.execute("DELETE FROM repeats WHERE id = $1 AND chat = $2", &[&id, &chat]).await? > 0)
    }

    pub async fn reps_claim(&self, now: i64) -> Res<Option<Repeat>> {
        let sql = format!(
            "WITH c AS (SELECT * FROM repeats WHERE next_at <= $1 ORDER BY next_at LIMIT 1 FOR UPDATE SKIP LOCKED),              u AS (UPDATE repeats r SET next_at = $1 + r.every_s FROM c WHERE r.id = c.id RETURNING r.id)              SELECT {COLS} FROM c"
        );
        self.conn().await?.query_opt(&sql, &[&now]).await?.as_ref().map(repeat).transpose()
    }

    pub async fn reps_sent(&self, id: &str, msg: i32) -> Res<()> {
        self.conn().await?.execute("UPDATE repeats SET last_msg = $2, fails = 0 WHERE id = $1", &[&id, &msg]).await?;
        Ok(())
    }

    pub async fn reps_failed(&self, id: &str) -> Res<u8> {
        let r = self.conn().await?.query_opt("UPDATE repeats SET fails = fails + 1 WHERE id = $1 RETURNING fails", &[&id]).await?;
        Ok(r.map_or(0, |r| r.get::<_, i32>(0).clamp(0, 255) as u8))
    }
}
