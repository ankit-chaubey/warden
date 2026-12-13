// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use ferogram::tl;

use crate::ctx::Ctx;
use crate::error::{Res, user};
use crate::util::args::head;

pub async fn find<'a>(c: &Ctx<'_>, rest: &'a str) -> Res<(i64, &'a str)> {
    if let Some(r) = c.msg.get_reply().await? {
        return match r.sender_user_id() {
            Some(id) => Ok((id, rest)),
            None => user("That message has no user sender."),
        };
    }
    let (tok, tail) = head(rest);
    if tok.is_empty() {
        return user("Reply to a user, or pass an id or @username.");
    }
    if let Ok(id) = tok.parse::<i64>() {
        return Ok((id, tail));
    }
    match c.app.cl.resolve(tok.trim_start_matches('@')).await? {
        tl::enums::Peer::User(u) => Ok((u.user_id, tail)),
        _ => user("That is not a user."),
    }
}

pub async fn protect(c: &Ctx<'_>, id: i64) -> Res<()> {
    let roles = &c.app.roles;
    if id == c.app.me {
        return user("I will not act on myself.");
    }
    if id == c.uid {
        return user("Not on yourself.");
    }
    if roles.is_sudo(id) && !roles.is_owner(c.uid) || roles.is_owner(id) {
        return user("That user is protected.");
    }
    let target = roles.rights(&c.app.cl, &c.peer, id).await;
    if target.admin && !roles.is_sudo(c.uid) && !roles.rights(&c.app.cl, &c.peer, c.uid).await.creator {
        return user("Only the group owner can act on admins.");
    }
    Ok(())
}

pub fn split_dur(rest: &str) -> Res<(Option<i64>, &str)> {
    let (tok, tail) = head(rest);
    match crate::util::dur::parse(tok) {
        Some(s) if s >= 30 => Ok((Some(s), tail)),
        Some(_) => user("Minimum duration is 30s."),
        None => Ok((None, rest)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duration_prefix() {
        assert_eq!(split_dur("2h spam").unwrap(), (Some(7200), "spam"));
        assert_eq!(split_dur("spam links").unwrap(), (None, "spam links"));
        assert!(split_dur("10s x").is_err());
    }
}
