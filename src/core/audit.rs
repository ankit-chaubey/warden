// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use ferogram::InputMessage;

use crate::app::{App, now};
use crate::core::tg::{self, mention};
use crate::ctx::Ctx;
use crate::store::Hist;
use crate::util::dur;
use crate::util::text::{cut, esc};

pub fn line(title: &str, act: &str, uid: i64, admin: i64, reason: &str, secs: i64) -> String {
    let who = if admin == 0 { "auto".to_string() } else { mention(admin, &admin.to_string()) };
    let span = if secs > 0 { format!(" for {}", dur::fmt(secs)) } else { String::new() };
    let why = if reason.is_empty() { String::new() } else { format!("\nReason: {}", esc(&cut(reason, 200))) };
    let target = if uid == 0 { String::new() } else { format!(": {}", mention(uid, &uid.to_string())) };
    format!("<b>{}</b>\n{}{span}{target}\nBy: {who}{why}", esc(title), esc(act))
}

pub async fn record(app: &App, chat: i64, uid: i64, admin: i64, act: &str, reason: &str, secs: i64) {
    let h = Hist { chat, uid, admin, act: act.to_string(), reason: cut(reason, 200), secs, at: now() };
    if let Err(e) = app.db.hist_add(&h).await {
        tracing::warn!("history write failed: {e}");
    }
    let cfg = app.chats.get(chat);
    if cfg.log == 0 || !app.fx_log.take(chat) {
        return;
    }
    let text = line(&cfg.title, act, uid, admin, reason, secs);
    if let Err(e) = app.cl.send_message(tg::peer(cfg.log), InputMessage::html(&text)).await {
        tracing::debug!(chat, "log post failed: {e}");
    }
}

impl Ctx<'_> {
    pub async fn audit(&self, uid: i64, act: &str, reason: &str, secs: i64) {
        record(self.app, self.chat, uid, self.uid, act, reason, secs).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_manual_action() {
        let s = line("Rust <Chat>", "ban", 5, 9, "spam & ads", 3600);
        assert!(s.starts_with("<b>Rust &lt;Chat&gt;</b>\nban for 1h: <a href=\"tg://user?id=5\">5</a>"));
        assert!(s.contains("By: <a href=\"tg://user?id=9\">9</a>"));
        assert!(s.contains("Reason: spam &amp; ads"));
    }

    #[test]
    fn actions_without_a_target() {
        let s = line("G", "purge", 0, 9, "40 messages", 0);
        assert!(s.contains("\npurge\nBy:") && s.contains("Reason: 40 messages"));
    }

    #[test]
    fn automatic_action_without_reason() {
        let s = line("G", "spam:repeat", 5, 0, "", 0);
        assert!(s.contains("By: auto") && !s.contains("Reason") && !s.contains(" for "));
    }
}
