// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::panel::{back, onoff};
use super::{Row, View, btn};
use crate::model::Chat;
use crate::model::kind::list;
use crate::model::quiet::Mode;

pub fn home() -> View {
    let items = [
        ("Overview", "ov"),
        ("Welcome", "wel"),
        ("Locks", "lock"),
        ("Flood", "flood"),
        ("Captcha", "cap"),
        ("Raid", "raid"),
        ("Warns", "warn"),
        ("Spam", "spam"),
        ("Night", "night"),
        ("Joins", "join"),
    ];
    let mut rows: Vec<Row> = items.chunks(3).map(|c| c.iter().map(|(n, p)| btn(n, format!("m:s:{p}"))).collect()).collect();
    rows.push(vec![btn("Back", "m:h")]);
    View { text: "<b>Settings</b>\nBrowse and change this group's settings.".into(), rows }
}

pub fn overview(c: &Chat, now: i64) -> View {
    let locks = list(c.locks);
    let night = c.quiet.win.map_or("no window".to_string(), |w| format!("{:02}:{:02} to {:02}:{:02}", w.from / 60, w.from % 60, w.to / 60, w.to % 60));
    let text = format!(
        "<b>Overview</b>\nWelcome: {}\nCaptcha: {} ({})\nRaid guard: {}{}\nAnti-flood: {} ({}/{}s)\nWarns: {} then {}\nLocks: {}\nBlacklist: {} words, filters: {}\nAllowed domains: {}\nNight: {} ({})\nSilence: {}\nSpam checks: {}, action {}\nGoodbye: {}\nLog channel: {}\nDisabled commands: {}\nAuto approve joins: {}",
        onoff(c.welcome.on),
        onoff(c.captcha.on),
        if c.captcha.math { "math" } else { "button" },
        onoff(c.raid.on),
        if c.raid.until > now { " (active now)" } else { "" },
        onoff(c.flood.on),
        c.flood.limit,
        c.flood.secs,
        c.warn.limit,
        c.warn.act.name(),
        if locks.is_empty() { "none".into() } else { locks.join(", ") },
        c.words.len(),
        c.replies.len(),
        c.links.allow.len(),
        night,
        if c.quiet.mode == Mode::Lock { "lock" } else { "delete" },
        if c.quiet.until > now { "on" } else { "off" },
        if c.spam.any() { "on" } else { "off" },
        c.spam.act.name(),
        onoff(c.goodbye.on),
        if c.log == 0 { "off" } else { "on" },
        c.disabled.len(),
        onoff(c.approve),
    );
    View { text, rows: vec![back()] }
}
