// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use super::{Row, Scope, View, btn};

const MOD: &str = "<b>Moderation</b>\n/ban /unban /kick /mute /unmute [time] [reason]\n/warn /unwarn /warns /resetwarns\n/approve /unapprove /approved (skip locks, links, spam, flood)\n/history [user] (recent actions on a user)\n/zombies, /zombies clean (deleted accounts)\n/pin /unpin /unpinall\n/purge (reply), /purge from then /purge to, /purge &lt;id&gt; &lt;id&gt;, /del\n/report [reason] (reply, any member)";
const ADM: &str = "<b>Admins</b>\n/promote [+right -right] [title text], /demote\n/title text, /tag text\nRights: info delete ban invite pin promote full none";
const CON: &str = "<b>Content</b>\n/setwelcome /welcome [on|off] /resetwelcome /wipewelcome time|off /setlink\n/setgoodbye /goodbye [on|off] /resetgoodbye\n/settitle text, /setdescription text\n/filter text reply, /filter &quot;two words&quot; reply, or reply to any message with /filter text\n/remove text, /filters\nFilters and welcome accept photos, stickers, gifs, voice, video and files. Text matches as a whole word inside any message, add * for partial.\n/blacklist words, /unblacklist words, /blacklists\n/lock /unlock types, /locks, /allow /disallow domain\nForum topics: /tlock /tunlock types, /tlocks, /settopicrules, /cleartopicrules (send inside the topic)\nPlaceholders: {first} {last} {full} {username} {mention} {id} {group} {link} {count} {date}\nButtons: {btn:Label|https://url}, same line means same row. Start text with md for Markdown.";
const SAF: &str = "<b>Safety</b>\n/warnlimit n, /warnaction ban|kick|mute [time]\n/captcha on|off, /captcha mode button|math, /captcha time 2m\n/raid on|off|start|stop, /raid limit 8 30, /raid hold 10m, /raid act kick|ban\n/antiflood [on|off|limit secs|mute time]\n/spam, /spam repeat on|off, /spam emoji 10|off, /spam mentions 5|off, /spam forward on|off, /spam action delete|warn|mute 1h|ban";
const QUI: &str = "<b>Quiet time</b>\n/night 23:00 06:00 [+5:30], /night off, /night mode delete|lock\n/silence [time|off]";
const OTH: &str = "<b>Other</b>\n/repeat time [wipe] text, /repeats, /unrepeat id\n/export, /import (reply to file)\n/joinlink [title], /autoapprove on|off\n/save name text, /get name or #name, /notes, /clear name\n/setrules, /rules, /clearrules\n/ping /status /settings\n/id (reply to a message for its user and message id)\n/staff, /reload (refresh admin cache)\n/setlog @channel, /unsetlog, /log (action log channel)\n/disable cmd, /enable cmd, /disabled (hide commands from non-admins)\n/connect, /connections, /switch_connection, /disconnect (private chat: manage a group from here)";
const SUD: &str = "<b>Sudo</b>\n/gmute /ungmute /gmuted\n/addsudo /rmsudo /sudos (owner)";

const CATS: [(&str, &str, &str); 7] = [
    ("mod", "Moderation", MOD),
    ("adm", "Admins", ADM),
    ("con", "Content", CON),
    ("saf", "Safety", SAF),
    ("qui", "Quiet time", QUI),
    ("oth", "Other", OTH),
    ("sud", "Sudo", SUD),
];

fn related(cat: &str) -> &'static [(&'static str, &'static str)] {
    match cat {
        "con" => &[("Welcome", "wel"), ("Locks", "lock")],
        "saf" => &[("Warns", "warn"), ("Captcha", "cap"), ("Raid", "raid"), ("Flood", "flood"), ("Spam", "spam")],
        "qui" => &[("Night", "night")],
        "oth" => &[("Joins", "join")],
        _ => &[],
    }
}

pub fn home(scope: Scope) -> View {
    let mut rows: Vec<Row> = CATS.chunks(2).map(|c| c.iter().map(|(k, n, _)| btn(n, format!("m:h:{k}"))).collect()).collect();
    let mut last = Vec::new();
    if scope.settings() {
        last.push(btn("Settings", "m:s"));
    }
    if scope.dm() {
        last.push(btn("Connections", "c:p:0"));
    }
    if !last.is_empty() {
        rows.push(last);
    }
    View { text: "<b>Warden</b>\nPick a topic.".into(), rows }
}

pub fn page(cat: &str, scope: Scope) -> Option<View> {
    let (_, _, text) = CATS.iter().find(|(k, _, _)| *k == cat)?;
    let mut rows = Vec::new();
    if scope.settings() {
        let jump: Row = related(cat).iter().map(|(n, p)| btn(n, format!("m:s:{p}"))).collect();
        if !jump.is_empty() {
            rows.push(jump);
        }
    }
    rows.push(vec![btn("Back", "m:h")]);
    Some(View { text: (*text).to_string(), rows })
}
