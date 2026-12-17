// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::Pg;
use crate::error::Res;
use crate::store::Warn;

fn key(chat: i64, uid: i64) -> String {
    format!("{chat}:{uid}")
}

impl Pg {
    pub async fn warns_add(&self, chat: i64, uid: i64, why: &str) -> Res<i32> {
        let sql = "INSERT INTO warns (id, chat, uid, cnt, why) VALUES ($1, $2, $3, 1, ARRAY[$4::text])                    ON CONFLICT (id) DO UPDATE SET cnt = warns.cnt + 1,                    why = (warns.why || EXCLUDED.why)[GREATEST(1, cardinality(warns.why || EXCLUDED.why) - 9):]                    RETURNING cnt";
        Ok(self.conn().await?.query_one(sql, &[&key(chat, uid), &chat, &uid, &why]).await?.get(0))
    }

    pub async fn warns_sub(&self, chat: i64, uid: i64) -> Res<Option<i32>> {
        let sql = "UPDATE warns SET cnt = cnt - 1, why = why[1:GREATEST(cardinality(why) - 1, 0)] WHERE id = $1 AND cnt > 0 RETURNING cnt";
        Ok(self.conn().await?.query_opt(sql, &[&key(chat, uid)]).await?.map(|r| r.get(0)))
    }

    pub async fn warns_get(&self, chat: i64, uid: i64) -> Res<Option<Warn>> {
        let row = self.conn().await?.query_opt("SELECT cnt, why FROM warns WHERE id = $1", &[&key(chat, uid)]).await?;
        Ok(row.map(|r| Warn { id: key(chat, uid), chat, uid, count: r.get(0), why: r.get(1) }))
    }

    pub async fn warns_reset(&self, chat: i64, uid: i64) -> Res<()> {
        self.conn().await?.execute("DELETE FROM warns WHERE id = $1", &[&key(chat, uid)]).await?;
        Ok(())
    }
}
