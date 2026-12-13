// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::sync::Arc;

use ferogram::InputMessage;
use ferogram::media::MediaQuality;

use super::gate::need;
use crate::core::roles::Need;
use crate::ctx::Ctx;
use crate::error::{Res, user};
use crate::model::port::Portable;

const MAX_FILE: i64 = 256 * 1024;

pub async fn export(c: &Ctx<'_>) -> Res<()> {
    need(c, Need::Info).await?;
    let data = serde_json::to_vec_pretty(&c.cfg.export()).map_err(|e| crate::error::Error::User(e.to_string()))?;
    let up = c.app.cl.upload_concurrent(Arc::new(data), "warden-settings.json", "application/json", None).await?;
    let m = InputMessage::text("Reply to this file with /import in another group to copy these settings.");
    c.app.cl.send_file(c.home.clone(), up, &m).await?;
    Ok(())
}

pub async fn import(c: &Ctx<'_>) -> Res<()> {
    need(c, Need::Info).await?;
    let Some(r) = c.msg.get_reply().await? else { return user("Reply to an exported settings file.") };
    let Some(doc) = r.document() else { return user("That message has no file.") };
    if doc.size() > MAX_FILE {
        return user("File is too large.");
    }
    let Some(media) = r.media() else { return user("That message has no file.") };
    let path = std::env::temp_dir().join(format!("warden-{}-{}.json", c.chat.unsigned_abs(), c.msg.id()));
    c.app.cl.download_media(media, MediaQuality::Highest, &path, None).await?;
    let bytes = tokio::fs::read(&path).await;
    tokio::fs::remove_file(&path).await.ok();
    let parsed: Portable = match bytes.ok().and_then(|b| serde_json::from_slice(&b).ok()) {
        Some(p) => p,
        None => return user("That file is not a valid export."),
    };
    let mut next = (*c.cfg).clone();
    next.import(parsed).map_err(|e| crate::error::Error::User(e.to_string()))?;
    c.app.chats.edit(c.chat, |x| *x = next).await?;
    c.say("Settings imported.").await?;
    Ok(())
}
