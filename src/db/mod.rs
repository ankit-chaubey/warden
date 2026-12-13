// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

mod chats;
mod links;
mod pending;
mod people;
mod repeats;
mod warns;

use mongodb::options::{ClientOptions, ResolverConfig};
use mongodb::{Client, Collection, bson::doc};

use crate::model::Chat;

pub use people::{Ignored, Uid};
pub use pending::Pending;
pub use repeats::Repeat;
pub use warns::Warn;

#[derive(Clone)]
pub struct Db {
    pub chats: Collection<Chat>,
    pub gmutes: Collection<Uid>,
    pub sudos: Collection<Uid>,
    pub ignored: Collection<Ignored>,
    pub repeats: Collection<Repeat>,
    pub warns: Collection<Warn>,
    pub links: Collection<crate::model::link::Link>,
    pub pending: Collection<Pending>,
}

async fn options(uri: &str) -> mongodb::error::Result<ClientOptions> {
    let first = match ClientOptions::parse(uri).await {
        Ok(o) => return Ok(o),
        Err(e) => e,
    };
    if !uri.starts_with("mongodb+srv://") {
        return Err(first);
    }
    tracing::warn!("system DNS failed for the SRV uri ({first}), retrying with public resolvers");
    for cfg in [ResolverConfig::cloudflare(), ResolverConfig::google(), ResolverConfig::quad9()] {
        if let Ok(o) = ClientOptions::parse(uri).resolver_config(cfg).await {
            return Ok(o);
        }
    }
    Err(first)
}

impl Db {
    pub async fn connect(uri: &str, name: &str) -> mongodb::error::Result<Db> {
        let client = Client::with_options(options(uri).await?)?;
        let raw = client.database(name);
        raw.run_command(doc! { "ping": 1 }).await?;
        let db = Db {
            chats: raw.collection("chats"),
            gmutes: raw.collection("gmutes"),
            sudos: raw.collection("sudos"),
            ignored: raw.collection("ignored"),
            repeats: raw.collection("repeats"),
            warns: raw.collection("warns"),
            links: raw.collection("links"),
            pending: raw.collection("pending"),
        };
        db.indexes().await?;
        Ok(db)
    }
}
