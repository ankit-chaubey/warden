// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use ferogram::tl;

use super::gate::need;
use super::target::find;
use crate::core::roles::{Need, Rights};
use crate::core::tg;
use crate::ctx::Ctx;
use crate::error::{Res, user};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Grant {
    pub info: bool,
    pub del: bool,
    pub ban: bool,
    pub invite: bool,
    pub pin: bool,
    pub promote: bool,
}

impl Grant {
    pub fn starter() -> Grant {
        Grant { del: true, ban: true, invite: true, pin: true, ..Default::default() }
    }

    pub fn of(r: &Rights) -> Grant {
        Grant { info: r.info, del: r.del, ban: r.ban, invite: r.invite, pin: r.pin, promote: r.promote }
    }

    fn set(&mut self, name: &str, v: bool) -> bool {
        match name {
            "info" => self.info = v,
            "delete" | "del" => self.del = v,
            "ban" => self.ban = v,
            "invite" => self.invite = v,
            "pin" => self.pin = v,
            "promote" => self.promote = v,
            "full" => *self = Grant { info: v, del: v, ban: v, invite: v, pin: v, promote: v },
            "none" => *self = Grant::default(),
            _ => return false,
        }
        true
    }

    pub fn apply(&mut self, tokens: &[&str]) -> Result<(), String> {
        for t in tokens {
            let (v, name) = match t.strip_prefix('-') {
                Some(n) => (false, n),
                None => (true, t.trim_start_matches('+')),
            };
            if !self.set(&name.to_lowercase(), v) {
                return Err(format!("Unknown right: {t}"));
            }
        }
        Ok(())
    }

    pub fn within(&self, r: &Rights) -> bool {
        r.creator
            || (!self.info || r.info) && (!self.del || r.del) && (!self.ban || r.ban) && (!self.invite || r.invite) && (!self.pin || r.pin) && (!self.promote || r.promote)
    }
}

fn split_title(rest: &str) -> (&str, Option<&str>) {
    let low = rest.to_lowercase();
    let at = low.split_whitespace().position(|w| w == "title");
    match at {
        Some(n) => {
            let idx = rest.split_whitespace().take(n).map(|w| w.len() + 1).sum::<usize>().min(rest.len());
            (rest[..idx].trim(), Some(rest[idx..].trim_start().get(5..).unwrap_or("").trim()))
        }
        None => (rest, None),
    }
}

fn rank_ok(s: &str) -> Res<String> {
    if s.chars().count() > 16 {
        return user("Titles are limited to 16 characters.");
    }
    Ok(s.to_string())
}

pub async fn promote(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Promote).await?;
    let (id, rest) = find(c, rest).await?;
    if id == c.app.me {
        return user("I cannot promote myself.");
    }
    c.app.roles.forget(c.chat, id);
    let cur = c.app.roles.rights(&c.app.cl, &c.peer, id).await;
    let (flags, title) = split_title(rest);
    let mut g = if cur.admin { Grant::of(&cur) } else { Grant::starter() };
    let toks: Vec<&str> = flags.split_whitespace().collect();
    if !cur.admin && !toks.is_empty() && toks.iter().all(|t| t.starts_with('-')) {
        g = Grant::starter();
    }
    g.apply(&toks).map_err(crate::error::Error::User)?;
    let mine = c.app.roles.rights(&c.app.cl, &c.peer, c.uid).await;
    if !c.app.roles.is_sudo(c.uid) && !g.within(&mine) {
        return user("You cannot grant rights you do not have.");
    }
    let rank = title.map(rank_ok).transpose()?;
    c.app
        .cl
        .set_admin(c.peer.clone(), id, |b| {
            let b = b.change_info(g.info).delete_messages(g.del).ban_users(g.ban).invite_users(g.invite).pin_messages(g.pin).add_admins(g.promote);
            match rank {
                Some(r) => b.rank(r),
                None => b,
            }
        })
        .await?;
    c.app.roles.forget(c.chat, id);
    c.audit(id, "promote", "", 0).await;
    c.say(format!("{} promoted.", tg::mention(id, "User"))).await?;
    Ok(())
}

pub async fn demote(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Promote).await?;
    let (id, _) = find(c, rest).await?;
    c.app.cl.set_admin(c.peer.clone(), id, |b| b).await?;
    c.app.roles.forget(c.chat, id);
    c.audit(id, "demote", "", 0).await;
    c.say(format!("{} demoted.", tg::mention(id, "User"))).await?;
    Ok(())
}

pub async fn title(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Promote).await?;
    let (id, text) = find(c, rest).await?;
    let rank = rank_ok(text.trim())?;
    let channel = tg::input_channel(&c.app.cl, &c.peer).await?;
    let Some(user_in) = tg::input_user(&c.app.cl, id).await else { return user("I do not know that user yet.") };
    let participant = c.app.cl.resolve_to_input_peer(&tg::user_peer(id)).await?;
    let got = c.app.cl.invoke(&tl::functions::channels::GetParticipant { channel: channel.clone(), participant }).await?;
    let tl::enums::channels::ChannelParticipant::ChannelParticipant(p) = got;
    let tl::enums::ChannelParticipant::Admin(a) = p.participant else { return user("That user is not an admin. Use /tag for members.") };
    c.app.cl.invoke(&tl::functions::channels::EditAdmin { channel, user_id: user_in, admin_rights: a.admin_rights, rank: Some(rank) }).await?;
    c.say("Title updated.").await?;
    Ok(())
}

pub async fn tag(c: &Ctx<'_>, rest: &str) -> Res<()> {
    need(c, Need::Info).await?;
    let (id, text) = find(c, rest).await?;
    let rank = rank_ok(text.trim())?;
    let peer = c.app.cl.resolve_to_input_peer(&c.peer).await?;
    let participant = c.app.cl.resolve_to_input_peer(&tg::user_peer(id)).await?;
    c.app.cl.invoke(&tl::functions::messages::EditChatParticipantRank { peer, participant, rank }).await?;
    c.say("Tag updated.").await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_and_remove_tokens() {
        let mut g = Grant::starter();
        g.apply(&["+info", "-ban"]).unwrap();
        assert!(g.info && !g.ban && g.del);
    }

    #[test]
    fn full_and_none() {
        let mut g = Grant::default();
        g.apply(&["full"]).unwrap();
        assert!(g.promote && g.pin);
        g.apply(&["none", "pin"]).unwrap();
        assert!(g.pin && !g.del);
    }

    #[test]
    fn unknown_token_errors() {
        assert!(Grant::default().apply(&["fly"]).is_err());
    }

    #[test]
    fn subset_check() {
        let mine = Rights { admin: true, member: true, ban: true, ..Default::default() };
        assert!(Grant { ban: true, ..Default::default() }.within(&mine));
        assert!(!Grant { pin: true, ..Default::default() }.within(&mine));
        assert!(Grant::starter().within(&Rights::owner()));
    }

    #[test]
    fn title_split() {
        assert_eq!(split_title("ban pin title Chief Mod"), ("ban pin", Some("Chief Mod")));
        assert_eq!(split_title("ban pin"), ("ban pin", None));
        assert_eq!(split_title("title Boss"), ("", Some("Boss")));
    }
}
