// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

#![recursion_limit = "512"]
mod app;
mod cmd;
mod config;
mod conn;
mod core;
mod ctx;
mod error;
mod event;
mod guard;
mod health;
mod menu;
mod model;
mod rich;
mod router;
mod store;
mod sched;
mod util;

use std::sync::Arc;
use std::time::{Duration, Instant};

use anyhow::Context;
use ferogram::{Client, SqliteBackend};
use tokio::sync::Semaphore;
use tracing_subscriber::EnvFilter;

use app::{App, Stats, Stats as St, now};

const WORKERS: usize = 128;
const HANDLER_LIMIT: Duration = Duration::from_secs(45);

async fn build(cfg: config::Config) -> anyhow::Result<(Arc<App>, ferogram::ShutdownToken)> {
    let db = store::connect(&cfg).await.context("storage")?;
    let chats = core::cache::Chats::load(db.clone()).await?;
    let roles = core::roles::Roles::new(cfg.owner);
    roles.fill(db.ids(store::Set::Sudo).await?);
    let gm = core::gmute::Gmute::default();
    gm.fill(db.ids(store::Set::Gmute).await?);
    let lim = core::limiter::Limiter::default();
    for (id, until) in db.load_ignored(now()).await? {
        lim.restore(id, (until - now()).max(1) as u64);
    }
    let session = SqliteBackend::open(&cfg.session).context("session")?;
    let (cl, token) = Client::builder()
        .api_id(cfg.api_id)
        .api_hash(cfg.api_hash.clone())
        .session_backend(Arc::new(session))
        .connect()
        .await
        .map_err(|e| anyhow::anyhow!(e.to_string()))?;
    if !cl.is_authorized().await? {
        cl.bot_sign_in(&cfg.token).await?;
        cl.save_session().await?;
    }
    let me = cl.get_me().await?;
    let name = me.username.clone().unwrap_or_default();
    tracing::info!("running as @{name} ({})", me.id);
    let app = App {
        cl,
        db,
        me: me.id,
        name,
        since: Instant::now(),
        boot: now(),
        chats,
        roles,
        lim,
        clicks: core::limiter::Limiter::new(12.0, 3.0),
        gm,
        flood: Default::default(),
        marks: Default::default(),
        cool: Default::default(),
        wake: tokio::sync::Notify::new(),
        fx_user: core::burst::Burst::new(4.0, 0.5),
        fx_chat: core::burst::Burst::new(8.0, 1.0),
        fx_log: core::burst::Burst::new(10.0, 1.0),
        dup: Default::default(),
        fwd: Default::default(),
        raid: Default::default(),
        admins: Default::default(),
        stats: Stats::default(),
        cfg,
    };
    Ok((Arc::new(app), token))
}

async fn async_main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt().with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into())).init();
    let (app, token) = build(config::Config::load()?).await?;
    if let Some(port) = app.cfg.port {
        tokio::spawn(health::serve(port));
    }
    sched::start(&app);
    let gate = Arc::new(Semaphore::new(WORKERS));
    let mut updates = app.cl.stream_updates();
    let ended = loop {
        tokio::select! {
            _ = token.cancelled() => break false,
            _ = tokio::signal::ctrl_c() => break false,
            next = updates.next() => {
                let Some(u) = next else { break true };
                let Ok(permit) = gate.clone().try_acquire_owned() else {
                    St::bump(&app.stats.dropped);
                    continue;
                };
                let app = app.clone();
                tokio::spawn(async move {
                    if tokio::time::timeout(HANDLER_LIMIT, router::handle(&app, u)).await.is_err() {
                        tracing::warn!("handler timed out");
                    }
                    drop(permit);
                });
            }
        }
    };
    app.cl.save_session().await.ok();
    if ended {
        anyhow::bail!("update stream ended, exiting so the supervisor restarts the bot");
    }
    Ok(())
}

fn main() -> anyhow::Result<()> {
    tokio::runtime::Builder::new_multi_thread().enable_all().thread_stack_size(16 * 1024 * 1024).build()?.block_on(async_main())
}

