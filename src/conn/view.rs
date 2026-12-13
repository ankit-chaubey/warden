// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use ferogram::update::CallbackQuery;

use crate::app::App;
use crate::core::limiter::Verdict;
use crate::core::roles::Need;
use crate::core::tg;
use crate::error::Res;
use crate::menu::{View, btn, input};
use crate::model::link::Link;
use crate::util::text::{cut, esc};

const PER: usize = 4;

pub fn slice(total: usize, page: usize) -> (usize, usize, usize, usize) {
    let pages = total.div_ceil(PER).max(1);
    let page = page.min(pages - 1);
    (page, page * PER, ((page + 1) * PER).min(total), pages)
}

pub fn title(app: &App, key: i64) -> String {
    let t = app.chats.get(key).title.clone();
    if t.is_empty() { "Group".into() } else { t }
}

pub fn build(l: &Link, names: &[String], page: usize) -> View {
    let (page, a, b, pages) = slice(l.conns.len(), page);
    if l.conns.is_empty() {
        return View {
            text: "<b>Connections</b>\nNone yet. Use /connect with a group id, @username or name.".into(),
            rows: vec![vec![btn("Home", "m:h")]],
        };
    }
    let primary = l.conns.iter().position(|k| *k == l.primary).map_or("none".to_string(), |i| esc(&names[i]));
    let text = format!("<b>Connections</b> (page {}/{pages})\nPrimary: <b>{primary}</b>\nTap a group to make it primary. Settings you change in this chat apply to the primary group.", page + 1);
    let mut rows: Vec<Vec<(String, String)>> = (a..b)
        .map(|i| {
            let mark = if l.conns[i] == l.primary { "✓ " } else { "" };
            vec![btn(&format!("{mark}{} ({})", cut(&names[i], 22), l.conns[i]), format!("c:s:{}", l.conns[i]))]
        })
        .collect();
    let mut nav = Vec::new();
    if page > 0 {
        nav.push(btn("Previous", format!("c:p:{}", page - 1)));
    }
    if page + 1 < pages {
        nav.push(btn("Next", format!("c:p:{}", page + 1)));
    }
    if !nav.is_empty() {
        rows.push(nav);
    }
    rows.push(vec![btn("Disconnect primary", "c:d"), btn("Home", "m:h")]);
    View { text, rows }
}

pub async fn load(app: &App, uid: i64, page: usize) -> Res<View> {
    let l = app.db.link_get(uid).await?.unwrap_or(Link { id: uid, ..Default::default() });
    let names: Vec<String> = l.conns.iter().map(|k| title(app, *k)).collect();
    Ok(build(&l, &names, page))
}

pub async fn press(app: &App, q: &CallbackQuery) -> Res<()> {
    let (Some(data), Some(mid), Some(peer)) = (q.data(), q.message_id, &q.chat_peer) else { return Ok(()) };
    let toast = |t: &str, alert: bool| {
        let t = t.to_string();
        async move { app.cl.answer_callback_query(q.query_id, Some(&t), alert).await.ok() }
    };
    if !app.roles.is_sudo(q.user_id) && app.clicks.check(q.user_id) != Verdict::Ok {
        toast("Slow down.", false).await;
        return Ok(());
    }
    let uid = q.user_id;
    let parts: Vec<&str> = data.split(':').collect();
    let mut page = 0;
    let mut note = String::new();
    match parts.as_slice() {
        ["c", "p", n] => page = n.parse().unwrap_or(0),
        ["c", "s", k] => {
            let key: i64 = k.parse().unwrap_or(0);
            let mut l = app.db.link_get(uid).await?.unwrap_or_default();
            l.id = uid;
            app.roles.forget(key, uid);
            if !l.conns.contains(&key) {
                note = "That connection is gone.".into();
            } else if !app.roles.can(&app.cl, &tg::peer(key), uid, Need::Any).await {
                l.remove(key);
                note = "You are no longer an admin there. Removed.".into();
            } else {
                l.pick(key);
                note = format!("Primary: {}", title(app, key));
            }
            app.db.link_put(&l).await?;
        }
        ["c", "d"] => {
            let mut l = app.db.link_get(uid).await?.unwrap_or_default();
            l.id = uid;
            let p = l.primary;
            note = if l.remove(p) { format!("Disconnected {}", title(app, p)) } else { "Nothing to disconnect.".into() };
            app.db.link_put(&l).await?;
        }
        ["c", "add", k] => match super::connect_key(app, uid, k.parse().unwrap_or(0)).await {
            Ok(t) => note = format!("Connected to {t}."),
            Err(e) => note = e.say().unwrap_or_else(|| "Could not connect.".into()),
        },
        _ => return Ok(()),
    }
    let v = load(app, uid, page).await?;
    if let Err(e) = app.cl.edit_message(peer.clone(), mid, input(&v)).await {
        if !e.is("MESSAGE_NOT_MODIFIED") {
            return Err(e.into());
        }
    }
    toast(&note, false).await;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paging_math() {
        assert_eq!(slice(0, 0), (0, 0, 0, 1));
        assert_eq!(slice(4, 0), (0, 0, 4, 1));
        assert_eq!(slice(5, 0), (0, 0, 4, 2));
        assert_eq!(slice(5, 1), (1, 4, 5, 2));
        assert_eq!(slice(5, 9), (1, 4, 5, 2));
        assert_eq!(slice(9, 2), (2, 8, 9, 3));
    }

    fn link(n: i64) -> (Link, Vec<String>) {
        let mut l = Link { id: 1, ..Default::default() };
        for i in 1..=n {
            l.add(-i).unwrap();
        }
        l.pick(-1);
        (l, (1..=n).map(|i| format!("Group {i}")).collect())
    }

    #[test]
    fn no_paging_buttons_for_four_or_fewer() {
        let (l, n) = link(4);
        let v = build(&l, &n, 0);
        let all: Vec<&String> = v.rows.iter().flatten().map(|b| &b.0).collect();
        assert!(!all.iter().any(|t| *t == "Next" || *t == "Previous"));
        assert_eq!(v.rows.len(), 4 + 1);
        assert!(all.iter().any(|t| *t == "Home"));
    }

    #[test]
    fn middle_page_has_both_nav_buttons() {
        let (l, n) = link(10);
        let v = build(&l, &n, 1);
        let all: Vec<&String> = v.rows.iter().flatten().map(|b| &b.0).collect();
        assert!(all.iter().any(|t| *t == "Next") && all.iter().any(|t| *t == "Previous"));
        assert!(v.text.contains("page 2/3"));
    }

    #[test]
    fn primary_marked_and_ids_shown() {
        let (l, n) = link(3);
        let v = build(&l, &n, 0);
        assert_eq!(v.rows[0][0].0, "✓ Group 1 (-1)");
        assert_eq!(v.rows[0][0].1, "c:s:-1");
    }

    #[test]
    fn callback_data_fits_limit() {
        let mut l = Link { id: 1, ..Default::default() };
        l.add(-1_001_234_567_890_123).unwrap();
        let v = build(&l, &["x".repeat(80)], 0);
        for (label, d) in v.rows.iter().flatten() {
            assert!(d.len() <= 64 && label.chars().count() <= 64, "{d}");
        }
    }

    #[test]
    fn empty_state_points_to_connect() {
        let v = build(&Link::default(), &[], 0);
        assert!(v.text.contains("/connect"));
        assert_eq!(v.rows.len(), 1);
    }
}
