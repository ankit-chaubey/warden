// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::connect;
use crate::model::Chat;
use crate::model::link::Link;
use crate::model::rich::Rich;
use crate::store::{Hist, Pending, Repeat, Set, Store};

async fn db() -> Option<impl Store> {
    let url = std::env::var("TEST_PG_URL").ok()?;
    let pg = connect(&url).await.expect("connect");
    for t in ["chats", "sets", "ignored", "repeats", "warns", "pending", "links", "history"] {
        pg.conn().await.unwrap().execute(&format!("TRUNCATE {t}"), &[]).await.unwrap();
    }
    Some(pg)
}

fn rep(id: &str, chat: i64, next: i64) -> Repeat {
    let rich = Rich { text: "hi".into(), ..Default::default() };
    Repeat { id: id.into(), chat, every: 100, next, rich, wipe: true, last: 0, fails: 0, by: 9 }
}

#[tokio::test]
#[ignore]
async fn chats_and_links_roundtrip() {
    let Some(db) = db().await else { return };
    let mut c = Chat::named(-1001);
    c.title = "Rust".into();
    c.locks = 5;
    db.save_chat(&c).await.unwrap();
    c.locks = 7;
    db.save_chat(&c).await.unwrap();
    let all = db.load_chats().await.unwrap();
    assert_eq!((all.len(), all[0].title.as_str(), all[0].locks), (1, "Rust", 7));
    assert!(db.link_get(5).await.unwrap().is_none());
    let mut l = Link { id: 5, ..Default::default() };
    l.add(-1).unwrap();
    l.add(-2).unwrap();
    db.link_put(&l).await.unwrap();
    let got = db.link_get(5).await.unwrap().unwrap();
    assert_eq!((got.conns, got.primary), (vec![-1, -2], -2));
}

#[tokio::test]
#[ignore]
async fn sets_and_ignored() {
    let Some(db) = db().await else { return };
    db.put(Set::Gmute, 1, 9, 100).await.unwrap();
    db.put(Set::Gmute, 1, 9, 101).await.unwrap();
    db.put(Set::Sudo, 2, 9, 100).await.unwrap();
    assert_eq!(db.ids(Set::Gmute).await.unwrap(), vec![1]);
    assert_eq!(db.ids(Set::Sudo).await.unwrap(), vec![2]);
    assert!(db.del(Set::Gmute, 1).await.unwrap());
    assert!(!db.del(Set::Gmute, 1).await.unwrap());
    db.save_ignored(7, 50).await.unwrap();
    db.save_ignored(8, 500).await.unwrap();
    assert_eq!(db.load_ignored(100).await.unwrap(), vec![(8, 500)]);
}

#[tokio::test]
#[ignore]
async fn repeats_claim_is_atomic_and_advances() {
    let Some(db) = db().await else { return };
    db.add_repeat(&rep("aaaaaaaaaaaaaaaaaaaaaaa1", -5, 100)).await.unwrap();
    db.add_repeat(&rep("aaaaaaaaaaaaaaaaaaaaaaa2", -5, 5000)).await.unwrap();
    assert_eq!(db.count_repeats(-5).await.unwrap(), 2);
    assert_eq!(db.next_due().await.unwrap(), Some(100));
    let a = db.claim(200).await.unwrap().unwrap();
    assert_eq!((a.id.as_str(), a.next, a.wipe), ("aaaaaaaaaaaaaaaaaaaaaaa1", 100, true));
    assert!(db.claim(200).await.unwrap().is_none());
    assert_eq!(db.next_due().await.unwrap(), Some(300));
    db.sent(&a.id, 77).await.unwrap();
    assert_eq!(db.failed(&a.id).await.unwrap(), 1);
    assert_eq!(db.failed(&a.id).await.unwrap(), 2);
    db.sent(&a.id, 78).await.unwrap();
    let list = db.list_repeats(-5).await.unwrap();
    assert_eq!((list[0].last, list[0].fails, list[0].rich.text.as_str()), (78, 0, "hi"));
    assert!(db.rm_repeat(-5, &a.id).await.unwrap());
    assert!(!db.rm_repeat(-6, &list[1].id).await.unwrap());
}

#[tokio::test]
#[ignore]
async fn warns_keep_last_ten_and_decrement() {
    let Some(db) = db().await else { return };
    for i in 1..=12 {
        assert_eq!(db.warn_add(-1, 2, &format!("r{i}")).await.unwrap(), i);
    }
    let w = db.warn_get(-1, 2).await.unwrap().unwrap();
    assert_eq!((w.count, w.why.len(), w.why[0].as_str(), w.why[9].as_str()), (12, 10, "r3", "r12"));
    assert_eq!(db.warn_sub(-1, 2).await.unwrap(), Some(11));
    assert_eq!(db.warn_get(-1, 2).await.unwrap().unwrap().why.len(), 9);
    db.warn_reset(-1, 2).await.unwrap();
    assert!(db.warn_get(-1, 2).await.unwrap().is_none());
    assert_eq!(db.warn_sub(-1, 2).await.unwrap(), None);
}

#[tokio::test]
#[ignore]
async fn pending_take_and_due() {
    let Some(db) = db().await else { return };
    db.pend_put(&Pending::new(-1, 5, 10, 3, 100)).await.unwrap();
    db.pend_put(&Pending::new(-1, 6, 11, 0, 900)).await.unwrap();
    assert_eq!(db.next_due().await.unwrap(), Some(100));
    let p = db.pend_take(-1, 5).await.unwrap().unwrap();
    assert_eq!((p.msg, p.ans), (10, 3));
    assert!(db.pend_take(-1, 5).await.unwrap().is_none());
    assert!(db.pend_due(500).await.unwrap().is_none());
    assert_eq!(db.pend_due(1000).await.unwrap().unwrap().uid, 6);
    assert_eq!(db.next_due().await.unwrap(), None);
}

#[tokio::test]
#[ignore]
async fn history_is_newest_first_and_scoped() {
    let Some(db) = db().await else { return };
    for (i, uid) in [(1, 7), (2, 7), (3, 8)] {
        let h = Hist { chat: -1, uid, admin: 9, act: format!("ban{i}"), reason: "x".into(), secs: 60, at: i };
        db.hist_add(&h).await.unwrap();
    }
    let l = db.hist_list(-1, 7, 10).await.unwrap();
    assert_eq!(l.iter().map(|h| h.act.as_str()).collect::<Vec<_>>(), vec!["ban2", "ban1"]);
    assert_eq!(db.hist_list(-1, 7, 1).await.unwrap().len(), 1);

    assert_eq!(db.hist_prune(2).await.unwrap(), 1);
    assert_eq!(db.hist_list(-1, 7, 10).await.unwrap().len(), 1);
    assert_eq!(db.hist_prune(100).await.unwrap(), 2);
}
