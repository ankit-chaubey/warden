// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::gate::need;
use crate::core::admins::Staff;
use crate::core::meta;
use crate::core::roles::Need;
use crate::core::tg::mention;
use crate::ctx::Ctx;
use crate::error::{Res, user};
use crate::util::text::esc;

pub fn render(list: &[Staff]) -> String {
    let who = |s: &Staff| {
        let tag = s.rank.as_ref().map_or(String::new(), |r| format!(" ({})", esc(r)));
        let bot = if s.bot { " [bot]" } else { "" };
        format!("{}{tag}{bot}", mention(s.id, &s.name))
    };
    let mut out = String::from("<b>Group staff</b>");
    if let Some(o) = list.iter().find(|s| s.owner) {
        out.push_str(&format!("\nOwner: {}", who(o)));
    }
    let admins: Vec<String> = list.iter().filter(|s| !s.owner).take(60).map(|s| format!("- {}", who(s))).collect();
    if !admins.is_empty() {
        out.push_str(&format!("\nAdmins:\n{}", admins.join("\n")));
    }
    out
}

pub async fn staff(c: &Ctx<'_>) -> Res<()> {
    if c.dm {
        return user("Use this in a group.");
    }
    let list = c.app.admins.staff(&c.app.cl, c.chat).await;
    if list.is_empty() {
        return user("I could not read the admin list. Make sure I am in the group, then try /reload.");
    }
    c.say(render(&list)).await?;
    Ok(())
}

pub async fn reload(c: &Ctx<'_>) -> Res<()> {
    if c.dm {
        return user("Use this in a group.");
    }
    need(c, Need::Any).await?;
    c.app.admins.clear(c.chat);
    c.app.roles.clear_chat(c.chat);
    if let Some(m) = meta::fetch(c.app, c.chat).await {
        c.app
            .chats
            .edit(c.chat, |x| {
                x.title = m.title;
                x.user = m.user;
            })
            .await?;
    }
    let n = c.app.admins.staff(&c.app.cl, c.chat).await.len();
    c.say(format!("Refreshed. {n} admins found.")).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(id: i64, name: &str, rank: Option<&str>, owner: bool, bot: bool) -> Staff {
        Staff { id, name: name.into(), rank: rank.map(Into::into), owner, bot }
    }

    #[test]
    fn owner_first_then_admins() {
        let out = render(&[s(1, "Own<er", None, true, false), s(2, "Ann", Some("Mod"), false, false), s(3, "Bot", None, false, true)]);
        assert!(out.contains("Owner: <a href=\"tg://user?id=1\">Own&lt;er</a>"));
        assert!(out.contains("- <a href=\"tg://user?id=2\">Ann</a> (Mod)"));
        assert!(out.contains("[bot]"));
    }

    #[test]
    fn no_owner_line_when_missing() {
        assert!(!render(&[s(2, "Ann", None, false, false)]).contains("Owner"));
    }
}
