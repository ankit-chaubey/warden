// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::env;

pub struct Config {
    pub api_id: i32,
    pub api_hash: String,
    pub token: String,
    pub mongo: Option<String>,
    pub pg: Option<String>,
    pub port: Option<u16>,
    pub keep_days: i64,
    pub db: String,
    pub session: String,
    pub owner: i64,
}

fn need(k: &str) -> anyhow::Result<String> {
    env::var(k).map_err(|_| anyhow::anyhow!("missing env {k}"))
}

impl Config {
    pub fn load() -> anyhow::Result<Config> {
        Ok(Config {
            api_id: need("API_ID")?.parse()?,
            api_hash: need("API_HASH")?,
            token: need("BOT_TOKEN")?,
            mongo: env::var("MONGODB_URI").ok().filter(|v| !v.is_empty()),
            pg: env::var("DATABASE_URL").ok().filter(|v| !v.is_empty()),
            keep_days: env::var("HISTORY_DAYS").ok().and_then(|d| d.parse().ok()).unwrap_or(180),
            port: env::var("PORT").ok().and_then(|p| p.parse().ok()),
            db: env::var("MONGODB_DB").unwrap_or_else(|_| "warden".into()),
            session: env::var("SESSION_PATH").unwrap_or_else(|_| "warden.session".into()),
            owner: need("OWNER_ID")?.parse()?,
        })
    }
}
