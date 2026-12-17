// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::{Row, View, btn};
use crate::model::kind::list;
use crate::model::quiet::Mode;
use crate::model::safety::{Act, SpamAct};
use crate::model::{Chat, Kind};
use crate::util::dur;

fn onoff(b: bool) -> &'static str {
    if b { "on" } else { "off" }
}

fn tog(b: bool, data: &str) -> Row {
    vec![btn(if b { "Turn off" } else { "Turn on" }, data)]
}

fn pick(label: &str, active: bool, data: String) -> (String, String) {
    btn(&if active { format!("✓ {label}") } else { label.to_string() }, data)
}

fn back() -> Row {
    vec![btn("Back", "m:s")]
}

fn secs_label(s: i64) -> String {
    if s == 0 { "off".into() } else { dur::fmt(s) }
}

pub fn home() -> View {
    let items = [("Overview", "ov"), ("Welcome", "wel"), ("Locks", "lock"), ("Flood", "flood"), ("Captcha", "cap"), ("Raid", "raid"), ("Warns", "warn"), ("Spam", "spam"), ("Night", "night"), ("Joins", "join")];
    let mut rows: Vec<Row> = items.chunks(3).map(|c| c.iter().map(|(n, p)| btn(n, format!("m:s:{p}"))).collect()).collect();
    rows.push(vec![btn("Back", "m:h")]);
    View { text: "<b>Settings</b>\nBrowse and change this group's settings.".into(), rows }
}

fn overview(c: &Chat, now: i64) -> View {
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

fn welcome(c: &Chat) -> View {
    let w = &c.welcome;
    let text = format!("<b>Welcome</b>\nStatus: {}\nMessage: {}\nAuto delete: {}\nSet the text with /setwelcome.", onoff(w.on), if w.rich.is_some() { "set" } else { "not set" }, secs_label(w.wipe as i64));
    let wipe = [(0u32, "Keep"), (30, "30s"), (60, "1m"), (300, "5m")].iter().map(|(s, n)| pick(n, w.wipe == *s, format!("s:wel:wipe:{s}"))).collect();
    View { text, rows: vec![tog(w.on, "s:wel:tog"), wipe, back()] }
}

fn locks(c: &Chat) -> View {
    let names: Vec<(String, String)> = Kind::all().map(|k| (if c.locks & k.bit() != 0 { format!("🔒 {}", k.name()) } else { k.name().to_string() }, format!("s:lock:{}", k.name()))).collect();
    let mut rows: Vec<Row> = names.chunks(3).map(<[_]>::to_vec).collect();
    rows.push(vec![btn("Toggle all media", "s:lock:media")]);
    rows.push(back());
    View { text: "<b>Locks</b>\nTap a type to lock or unlock it. Messages of locked types from non-admins are deleted.".into(), rows }
}

fn flood(c: &Chat) -> View {
    let f = &c.flood;
    let text = format!("<b>Anti-flood</b>\nStatus: {}\nTrips at {} messages in {}s\nMute: {}", onoff(f.on), f.limit, f.secs, dur::fmt(f.mute));
    let presets = [(4u8, 5u8), (6, 5), (10, 10)].iter().map(|(l, s)| pick(&format!("{l}/{s}s"), f.limit == *l && f.secs == *s, format!("s:flood:preset:{l}"))).collect();
    let mutes = [300i64, 3600, 86_400].iter().map(|s| pick(&dur::fmt(*s), f.mute == *s, format!("s:flood:mute:{s}"))).collect();
    View { text, rows: vec![tog(f.on, "s:flood:tog"), presets, mutes, back()] }
}

fn captcha(c: &Chat) -> View {
    let x = &c.captcha;
    let text = format!("<b>Captcha</b>\nStatus: {}\nMode: {}\nTime to answer: {}\nNeeds the ban users right.", onoff(x.on), if x.math { "math" } else { "button" }, dur::fmt(x.secs));
    let mode = vec![pick("Button", !x.math, "s:cap:mode:button".into()), pick("Math", x.math, "s:cap:mode:math".into())];
    let time = [60i64, 120, 300].iter().map(|s| pick(&dur::fmt(*s), x.secs == *s, format!("s:cap:time:{s}"))).collect();
    View { text, rows: vec![tog(x.on, "s:cap:tog"), mode, time, back()] }
}

fn raid(c: &Chat, now: i64) -> View {
    let r = &c.raid;
    let live = if r.until > now { format!("\nActive for {} more.", dur::fmt(r.until - now)) } else { String::new() };
    let text = format!("<b>Raid guard</b>\nStatus: {}\nTrips at {} joins in {}s, then {} for {}.{live}", onoff(r.on), r.limit, r.secs, r.act.name(), dur::fmt(r.hold));
    let presets = [(5u8, 30u8), (8, 30), (15, 60)].iter().map(|(l, s)| pick(&format!("{l}/{s}s"), r.limit == *l && r.secs == *s, format!("s:raid:preset:{l}"))).collect();
    let act = vec![pick("Kick", r.act == Act::Kick, "s:raid:act:kick".into()), pick("Ban", r.act == Act::Ban, "s:raid:act:ban".into())];
    let hold = [600i64, 3600, 21_600].iter().map(|s| pick(&dur::fmt(*s), r.hold == *s, format!("s:raid:hold:{s}"))).collect();
    let now_row = vec![btn("Start now", "s:raid:start"), btn("Stop", "s:raid:stop")];
    View { text, rows: vec![tog(r.on, "s:raid:tog"), presets, act, hold, now_row, back()] }
}

fn warn(c: &Chat) -> View {
    let w = &c.warn;
    let text = format!("<b>Warns</b>\nLimit: {}\nAt the limit: {}{}", w.limit, w.act.name(), if w.act == Act::Mute { format!(" for {}", dur::fmt(w.secs)) } else { String::new() });
    let limit = [2u8, 3, 5, 10].iter().map(|n| pick(&n.to_string(), w.limit == *n, format!("s:warn:limit:{n}"))).collect();
    let act = [("Mute", Act::Mute, "mute"), ("Kick", Act::Kick, "kick"), ("Ban", Act::Ban, "ban")].iter().map(|(n, a, k)| pick(n, w.act == *a, format!("s:warn:act:{k}"))).collect();
    View { text, rows: vec![limit, act, back()] }
}

fn night(c: &Chat, now: i64) -> View {
    let q = &c.quiet;
    let win = q.win.map_or("not set".to_string(), |w| format!("{:02}:{:02} to {:02}:{:02}, UTC{:+}", w.from / 60, w.from % 60, w.to / 60, w.to % 60, w.off as f32 / 60.0));
    let sil = if q.until > now { "on" } else { "off" };
    let text = format!("<b>Night mode</b>\nWindow: {win}\nMode: {}\nSilence: {sil}\nSet the window with /night 23:00 06:00 +5:30.", if q.mode == Mode::Lock { "lock group" } else { "delete messages" });
    let mode = vec![pick("Delete", q.mode == Mode::Delete, "s:night:mode:delete".into()), pick("Lock", q.mode == Mode::Lock, "s:night:mode:lock".into())];
    let silence = vec![btn("Silence off", "s:night:sil:0"), btn("Silence 1h", "s:night:sil:3600"), btn("Silence 8h", "s:night:sil:28800")];
    View { text, rows: vec![mode, silence, vec![btn("Clear window", "s:night:off")], back()] }
}

fn spam(c: &Chat) -> View {
    let s = &c.spam;
    let text = format!(
        "<b>Anti-spam</b>\nRepeats: {}\nEmoji limit: {}\nMention limit: {}\nForward bursts: {}\nAction: {}",
        onoff(s.repeat),
        if s.emoji == 0 { "off".into() } else { s.emoji.to_string() },
        if s.mentions == 0 { "off".into() } else { s.mentions.to_string() },
        onoff(s.fwd),
        s.act.name()
    );
    let flags = vec![btn(if s.repeat { "Repeats: on" } else { "Repeats: off" }, "s:spam:repeat"), btn(if s.fwd { "Forwards: on" } else { "Forwards: off" }, "s:spam:fwd")];
    let emoji = [0u8, 5, 10, 20].iter().map(|n| pick(&if *n == 0 { "Emoji off".to_string() } else { format!("Emoji {n}") }, s.emoji == *n, format!("s:spam:emoji:{n}"))).collect();
    let ment = [0u8, 3, 5, 10].iter().map(|n| pick(&if *n == 0 { "Tags off".to_string() } else { format!("Tags {n}") }, s.mentions == *n, format!("s:spam:mentions:{n}"))).collect();
    let acts = [("Delete", SpamAct::Delete, "delete"), ("Warn", SpamAct::Warn, "warn"), ("Mute", SpamAct::Mute, "mute"), ("Ban", SpamAct::Ban, "ban")].iter().map(|(n, a, k)| pick(n, s.act == *a, format!("s:spam:act:{k}"))).collect();
    View { text, rows: vec![flags, emoji, ment, acts, back()] }
}

fn join(c: &Chat) -> View {
    let text = format!("<b>Joins</b>\nAuto approve join requests: {}\nCreate a link with /joinlink.", onoff(c.approve));
    View { text, rows: vec![tog(c.approve, "s:join:tog"), back()] }
}

pub fn page(name: &str, c: &Chat, now: i64) -> Option<View> {
    Some(match name {
        "ov" => overview(c, now),
        "wel" => welcome(c),
        "lock" => locks(c),
        "flood" => flood(c),
        "cap" => captcha(c),
        "raid" => raid(c, now),
        "warn" => warn(c),
        "spam" => spam(c),
        "night" => night(c, now),
        "join" => join(c),
        _ => return None,
    })
}
