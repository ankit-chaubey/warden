// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::gate::need;
use super::target::find;
use crate::core::roles::Need;
use crate::core::tg::mention;
use crate::ctx::Ctx;
use crate::error::Res;
use crate::store::Hist;
use crate::util::dur;
use crate::util::text::esc;

pub fn render(list: &[Hist]) -> String {
    list.iter()
        .map(|h| {
            let day = chrono::DateTime::from_timestamp(h.at, 0).map_or_else(|| "?".into(), |d| d.format("%Y-%m-%d %H:%M").to_string());
            let by = if h.admin == 0 { "auto".to_string() } else { mention(h.admin, &h.admin.to_string()) };
            let span = if h.secs > 0 { format!(" {}", dur::fmt(h.secs)) } else { String::new() };
            let why = if h.reason.is_empty() { String::new() } else { format!(" - {}", esc(&h.reason)) };
            format!("{day} {}{span} by {by}{why}", esc(&h.act))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub async fn history(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Ban).await?;
    let (id, _) = find(c, rest).await?;
    let list = c.app.db.hist_list(c.chat, id, 10).await?;
    if list.is_empty() {
        c.say("No recorded actions for that user.").await?;
        return Ok(());
    }
    c.say(format!("Last actions for {}:\n{}", mention(id, &id.to_string()), render(&list))).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn h(act: &str, admin: i64, reason: &str, secs: i64) -> Hist {
        Hist { chat: 1, uid: 2, admin, act: act.into(), reason: reason.into(), secs, at: 1_700_000_000 }
    }

    #[test]
    fn renders_manual_and_auto_entries() {
        let out = render(&[h("ban", 9, "a<b", 3600), h("spam:repeat", 0, "", 0)]);
        let lines: Vec<&str> = out.lines().collect();
        assert!(lines[0].starts_with("2023-11-14 22:13 ban 1h by <a href=\"tg://user?id=9\">9</a> - a&lt;b"));
        assert_eq!(lines[1], "2023-11-14 22:13 spam:repeat by auto");
    }
}
