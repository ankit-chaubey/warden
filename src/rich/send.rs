// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use ferogram::keyboard::{Button, InlineKeyboard};
use ferogram::update::IncomingMessage;
use ferogram::{Client, InputMessage, tl};

use super::vars::{Vars, fill};
use crate::error::Res;
use crate::model::Rich;
use crate::model::media::Media;
use crate::model::rich::Fmt;

fn keyboard(r: &Rich, v: &Vars) -> Option<tl::enums::ReplyMarkup> {
    let mut kb = InlineKeyboard::new();
    let mut any = false;
    for row in &r.rows {
        let btns: Vec<Button> = row
            .iter()
            .filter_map(|b| {
                let url = if b.u == "{link}" { v.link.to_string() } else { b.u.clone() };
                (!url.is_empty()).then(|| Button::url(fill(&b.t, v, Fmt::Html).replace(['<', '>'], ""), url))
            })
            .collect();
        if !btns.is_empty() {
            any = true;
            kb = kb.row(btns);
        }
    }
    any.then(|| kb.into_markup())
}

fn body(r: &Rich, v: &Vars) -> InputMessage {
    let text = fill(&r.text, v, r.fmt);
    match r.fmt {
        Fmt::Html => InputMessage::html(&text),
        Fmt::Md => InputMessage::markdown(&text),
    }
}

async fn fresh(cl: &Client, m: &Media) -> Option<Media> {
    let src = m.src.clone()?;
    let got = cl.get_messages(src.peer(), &[src.msg]).await.ok()?;
    let msg = got.into_iter().find(|x| x.media().is_some())?;
    Media::from_media(msg.media()?, Some(src))
}

pub async fn deliver(cl: &Client, to: &tl::enums::Peer, r: &Rich, v: &Vars<'_>, reply: Option<i32>) -> Res<IncomingMessage> {
    let mut media = r.media.clone();
    let mut keys = true;
    let mut renewed = false;
    loop {
        let mut m = body(r, v).reply_to(reply);
        if keys {
            if let Some(kb) = keyboard(r, v) {
                m = m.reply_markup(kb);
            }
        }
        let sent = match &media {
            Some(x) => cl.send_file(to.clone(), x.input(), &m).await,
            None => cl.send_message(to.clone(), m).await,
        };
        match sent {
            Ok(s) => return Ok(s),
            Err(e) if keys && e.is("BUTTON_*") => keys = false,
            Err(e) if !renewed && e.is("FILE_REFERENCE_*") => {
                renewed = true;
                match &media {
                    Some(x) => media = fresh(cl, x).await.or(media),
                    None => return Err(e.into()),
                }
            }
            Err(e) => return Err(e.into()),
        }
    }
}
