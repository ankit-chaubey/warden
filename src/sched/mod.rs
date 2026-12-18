// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

mod captcha;
mod due;
mod prune;
pub mod quiet;
mod repeat;

use std::sync::Arc;
use std::time::Duration;

use crate::app::App;

pub fn start(app: &Arc<App>) {
    tokio::spawn(quiet::run(app.clone()));
    tokio::spawn(due::run(app.clone()));
    tokio::spawn(prune::run(app.clone()));
    let a = app.clone();
    tokio::spawn(async move {
        let mut t = tokio::time::interval(Duration::from_secs(60));
        loop {
            t.tick().await;
            a.sweep();
        }
    });
}
