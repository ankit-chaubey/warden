// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::env;

pub struct Config {
    pub api_id: i32,
    pub api_hash: String,
    pub token: String,
    pub mongo: String,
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
            mongo: need("MONGODB_URI")?,
            db: env::var("MONGODB_DB").unwrap_or_else(|_| "warden".into()),
            session: env::var("SESSION_PATH").unwrap_or_else(|_| "warden.session".into()),
            owner: need("OWNER_ID")?.parse()?,
        })
    }
}
