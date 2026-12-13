// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

mod captcha;
pub mod quiet;
mod repeat;

use std::sync::Arc;
use std::time::Duration;

use crate::app::App;

pub fn start(app: &Arc<App>) {
    tokio::spawn(quiet::run(app.clone()));
    tokio::spawn(repeat::run(app.clone()));
    tokio::spawn(captcha::run(app.clone()));
    let a = app.clone();
    tokio::spawn(async move {
        let mut t = tokio::time::interval(Duration::from_secs(60));
        loop {
            t.tick().await;
            a.sweep();
        }
    });
}
