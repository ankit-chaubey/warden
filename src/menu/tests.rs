// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::*;

fn walk(scope: Scope) -> Vec<(String, View)> {
    let cfg = Chat::named(1);
    let mut seen: Vec<(String, View)> = Vec::new();
    let mut todo = vec!["m:h".to_string()];
    while let Some(d) = todo.pop() {
        if seen.iter().any(|(s, _)| *s == d) {
            continue;
        }
        let v = render(&cfg, &d, scope, 0).unwrap_or_else(|| panic!("missing page {d}"));
        for (_, data) in v.rows.iter().flatten() {
            if data.starts_with("m:") {
                todo.push(data.clone());
            }
        }
        seen.push((d, v));
    }
    seen
}

#[test]
fn every_nav_target_renders() {
    assert!(walk(Scope::Group).len() > 15);
    assert!(walk(Scope::DmLinked).len() > 15);
    assert!(walk(Scope::Dm).len() >= 8);
}

#[test]
fn plain_dm_has_no_settings() {
    assert!(walk(Scope::Dm).iter().all(|(d, _)| !d.starts_with("m:s")));
    assert!(render(&Chat::named(1), "m:s", Scope::Dm, 0).is_none());
}

#[test]
fn home_buttons_depend_on_scope() {
    let has = |s: Scope, d: &str| render(&Chat::named(1), "m:h", s, 0).unwrap().rows.iter().flatten().any(|b| b.1 == d);
    assert!(has(Scope::Group, "m:s") && !has(Scope::Group, "c:p:0"));
    assert!(has(Scope::DmLinked, "m:s") && has(Scope::DmLinked, "c:p:0"));
    assert!(!has(Scope::Dm, "m:s") && has(Scope::Dm, "c:p:0"));
}

#[test]
fn callback_data_fits_telegram_limit() {
    for (_, v) in walk(Scope::Group) {
        for (label, data) in v.rows.iter().flatten() {
            assert!(data.len() <= 64, "{data}");
            assert!(!label.is_empty());
        }
        assert!(v.text.len() < 3500);
    }
}

#[test]
fn every_action_button_is_accepted() {
    let mut cfg = Chat::named(1);
    cfg.welcome.rich = Some(Default::default());
    for (_, v) in walk(Scope::Group) {
        for (_, data) in v.rows.iter().flatten() {
            if let Some(rest) = data.strip_prefix("s:") {
                let parts: Vec<&str> = rest.split(':').collect();
                assert_ne!(change::apply(&mut cfg, &parts, 0), Err(change::UNKNOWN), "{data}");
            }
        }
    }
}

#[test]
fn panels_reflect_state() {
    let mut cfg = Chat::named(1);
    cfg.captcha.on = true;
    cfg.captcha.math = true;
    let v = render(&cfg, "m:s:cap", Scope::Group, 0).unwrap();
    assert!(v.text.contains("Status: on") && v.text.contains("math"));
    assert!(v.rows[1].iter().any(|(l, _)| l == "✓ Math"));
    assert!(v.rows[0][0].0 == "Turn off");
}

#[test]
fn unknown_pages_are_none() {
    let c = Chat::named(1);
    assert!(render(&c, "m:h:zzz", Scope::Group, 0).is_none());
    assert!(render(&c, "m:s:zzz", Scope::Group, 0).is_none());
    assert!(render(&c, "x:h", Scope::Group, 0).is_none());
}

#[test]
fn heading_names_the_edited_group_only_in_linked_dm() {
    let mut cfg = Chat::named(7);
    cfg.title = "A<b>".into();
    assert!(heading(Scope::DmLinked, &cfg, "m:s:cap", "x").contains("A&lt;b&gt;"));
    assert_eq!(heading(Scope::DmLinked, &cfg, "m:h", "x"), "x");
    assert_eq!(heading(Scope::Group, &cfg, "m:s:cap", "x"), "x");
}
