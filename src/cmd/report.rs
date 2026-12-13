// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use ferogram::{InputMessage, tl};

use crate::core::{tg, who};
use crate::ctx::Ctx;
use crate::error::{Res, user};
use crate::util::text::{cut, esc};

fn link(user: &Option<String>, peer: &tl::enums::Peer, id: i32) -> String {
    match (user, peer) {
        (Some(u), _) => format!("https://t.me/{u}/{id}"),
        (None, tl::enums::Peer::Channel(ch)) => format!("https://t.me/c/{}/{id}", ch.channel_id),
        _ => String::new(),
    }
}

pub async fn report(c: &Ctx<'_>, rest: &str) -> Res<()> {
    let Some(target) = c.msg.get_reply().await? else { return user("Reply to the message you are reporting.") };
    let who_id = target.sender_user_id();
    if who_id == Some(c.uid) {
        return user("You cannot report yourself.");
    }
    if let Some(t) = who_id {
        if c.app.roles.exempt(&c.app.cl, &c.peer, t).await {
            return user("Admins cannot be reported.");
        }
    }
    if !c.app.cool.ready(c.chat, &format!("r{}", c.uid), 60) {
        return user("Wait a minute before reporting again.");
    }
    let admins: Vec<i64> = c.app.admins.list(&c.app.cl, c.chat).await.into_iter().filter(|a| *a != c.app.me && *a != c.uid).take(15).collect();
    let hidden: String = admins.iter().map(|a| format!("<a href=\"tg://user?id={a}\">\u{200b}</a>")).collect();
    let me = who::lookup(&c.app.cl, c.uid).await;
    let why = cut(rest.trim(), 200);
    let why = if why.is_empty() { String::new() } else { format!("\nReason: {}", esc(&why)) };
    let url = link(&c.cfg.user, &c.peer, target.id());
    let url = if url.is_empty() { String::new() } else { format!("\n<a href=\"{url}\">Go to message</a>") };
    let text = format!("Report from {}.{why}{url}{hidden}", tg::mention(c.uid, &me.first));
    target.reply(InputMessage::html(&text)).await?;
    c.wipe().await.ok();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_and_private_links() {
        let p = tl::enums::Peer::Channel(tl::types::PeerChannel { channel_id: 99 });
        assert_eq!(link(&Some("grp".into()), &p, 5), "https://t.me/grp/5");
        assert_eq!(link(&None, &p, 5), "https://t.me/c/99/5");
        assert_eq!(link(&None, &tl::enums::Peer::Chat(tl::types::PeerChat { chat_id: 1 }), 5), "");
    }
}
