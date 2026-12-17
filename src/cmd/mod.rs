// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

mod ban;
mod admin;
mod about;
mod anti;
mod disable;
mod goodbye;
mod history;
mod logchan;
mod spam;
mod zombies;
mod captcha;
mod body;
pub mod gate;
mod help;
mod info;
mod join;
mod locks;
mod pin;
mod port;
mod purge;
mod quiet;
mod raid;
mod report;
mod repeat;
mod staff;
mod sudo;
mod warn;
mod welcome;
mod filters;
mod target;

use crate::ctx::Ctx;
use crate::error::Res;

pub async fn run(c: &Ctx<'_>, name: &str, rest: &str) -> Res<()> {
    match name {
        "ban" | "tban" => ban::ban(c, rest).await,
        "unban" => ban::unban(c, rest).await,
        "kick" => ban::kick(c, rest).await,
        "mute" | "tmute" => ban::mute(c, rest).await,
        "unmute" => ban::unmute(c, rest).await,
        "pin" => pin::pin(c).await,
        "unpin" => pin::unpin(c).await,
        "unpinall" => pin::unpin_all(c).await,
        "purge" => purge::purge(c, rest).await,
        "del" => purge::del(c).await,
        "promote" => admin::promote(c, rest).await,
        "demote" => admin::demote(c, rest).await,
        "title" => admin::title(c, rest).await,
        "tag" => admin::tag(c, rest).await,
        "gmute" => sudo::gmute(c, rest).await,
        "ungmute" => sudo::ungmute(c, rest).await,
        "gmuted" => sudo::gmuted(c).await,
        "addsudo" => sudo::add(c, rest).await,
        "rmsudo" => sudo::rm(c, rest).await,
        "sudos" => sudo::list(c).await,
        "start" | "help" => help::show(c).await,
        "settings" => help::settings(c).await,
        "connect" => crate::conn::connect(c, rest).await,
        "connections" | "switch_connection" => crate::conn::list(c).await,
        "disconnect" => crate::conn::disconnect(c, rest).await,
        "ping" => info::ping(c).await,
        "status" => info::status(c).await,
        "id" => info::id(c).await,
        "staff" => staff::staff(c).await,
        "reload" => staff::reload(c).await,
        "setwelcome" => welcome::set(c, rest).await,
        "welcome" => welcome::show(c, rest).await,
        "resetwelcome" => welcome::reset(c).await,
        "wipewelcome" => welcome::wipe(c, rest).await,
        "setlink" => welcome::link(c, rest).await,
        "filter" => filters::add(c, rest).await,
        "stop" | "remove" => filters::stop(c, rest).await,
        "filters" => filters::list(c).await,
        "blacklist" => filters::black(c, rest).await,
        "unblacklist" => filters::unblack(c, rest).await,
        "blacklists" => filters::blacklists(c).await,
        "lock" => locks::lock(c, rest, true).await,
        "unlock" => locks::lock(c, rest, false).await,
        "locks" => locks::show(c).await,
        "allow" => locks::allow(c, rest, true).await,
        "disallow" => locks::allow(c, rest, false).await,
        "antiflood" => anti::flood(c, rest).await,
        "night" => quiet::night(c, rest).await,
        "silence" => quiet::silence(c, rest).await,
        "repeat" => repeat::add(c, rest).await,
        "repeats" => repeat::list(c).await,
        "unrepeat" => repeat::remove(c, rest).await,
        "export" => port::export(c).await,
        "import" => port::import(c).await,
        "joinlink" => join::link(c, rest).await,
        "autoapprove" => join::approve(c, rest).await,
        "warn" => warn::warn(c, rest).await,
        "unwarn" => warn::unwarn(c, rest).await,
        "resetwarns" => warn::reset(c, rest).await,
        "warns" => warn::show(c, rest).await,
        "warnlimit" => warn::limit(c, rest).await,
        "warnaction" => warn::action(c, rest).await,
        "captcha" => captcha::captcha(c, rest).await,
        "raid" => raid::raid(c, rest).await,
        "report" => report::report(c, rest).await,
        "setlog" => logchan::set(c, rest).await,
        "unsetlog" => logchan::unset(c).await,
        "log" => logchan::show(c).await,
        "history" => history::history(c, rest).await,
        "setgoodbye" => goodbye::set(c, rest).await,
        "goodbye" => goodbye::show(c, rest).await,
        "resetgoodbye" => goodbye::reset(c).await,
        "disable" => disable::disable(c, rest).await,
        "enable" => disable::enable(c, rest).await,
        "disabled" => disable::list(c).await,
        "spam" => spam::spam(c, rest).await,
        "zombies" => zombies::zombies(c, rest).await,
        "settitle" => about::title(c, rest).await,
        "setdescription" => about::description(c, rest).await,
        _ => Ok(()),
    }
}
