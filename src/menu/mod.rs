// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

mod change;
mod pages;
mod panel;
mod press;
#[cfg(test)]
mod tests;

use ferogram::keyboard::{Button, InlineKeyboard};
use ferogram::{InputMessage, tl};

use crate::app::now;
use crate::cmd::gate::need;
use crate::core::roles::Need;
use crate::ctx::Ctx;
use crate::error::{Res, user};
use crate::model::Chat;
use crate::util::text::esc;

pub use press::press;

pub type Row = Vec<(String, String)>;

pub struct View {
    pub text: String,
    pub rows: Vec<Row>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Scope {
    Group,
    Dm,
    DmLinked,
}

impl Scope {
    pub fn settings(self) -> bool {
        self != Scope::Dm
    }

    pub fn dm(self) -> bool {
        self != Scope::Group
    }
}

pub fn btn(label: &str, data: impl Into<String>) -> (String, String) {
    (label.to_string(), data.into())
}

pub fn render(cfg: &Chat, data: &str, scope: Scope, now: i64) -> Option<View> {
    let mut p = data.strip_prefix("m:")?.split(':');
    match (p.next()?, p.next(), p.next()) {
        ("h", None, _) => Some(pages::home(scope)),
        ("h", Some(cat), None) => pages::page(cat, scope),
        ("s", None, _) if scope.settings() => Some(panel::home()),
        ("s", Some(name), None) if scope.settings() => panel::page(name, cfg, now),
        _ => None,
    }
}

pub fn input(v: &View) -> InputMessage {
    let mut kb = InlineKeyboard::new();
    for row in &v.rows {
        kb = kb.row(row.iter().map(|(t, d)| Button::callback(t.clone(), d.clone())).collect::<Vec<_>>());
    }
    InputMessage::html(&v.text).reply_markup(kb.into_markup())
}

pub fn heading(scope: Scope, cfg: &Chat, data: &str, text: &str) -> String {
    if scope != Scope::DmLinked || !data.starts_with("m:s") {
        return text.to_string();
    }
    let name = if cfg.title.is_empty() { cfg.id.to_string() } else { cfg.title.clone() };
    format!("Editing <b>{}</b>\n\n{text}", esc(&name))
}

pub async fn open(c: &Ctx<'_>, data: &str) -> Res<()> {
    let scope = match (c.dm, &c.peer) {
        (false, _) => Scope::Group,
        (true, tl::enums::Peer::Channel(_)) => Scope::DmLinked,
        _ => Scope::Dm,
    };
    if data.starts_with("m:s") {
        if scope == Scope::Dm {
            return user("Connect a group first with /connect.");
        }
        need(c, Need::Any).await?;
    }
    let Some(mut v) = render(&c.cfg, data, scope, now()) else { return Ok(()) };
    v.text = heading(scope, &c.cfg, data, &v.text);
    c.app.cl.send_message(c.home.clone(), input(&v)).await?;
    Ok(())
}
