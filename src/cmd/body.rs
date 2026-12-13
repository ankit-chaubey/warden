// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::ctx::Ctx;
use crate::error::{Res, user};
use crate::model::Rich;
use crate::model::media::{Media, src_of};
use ferogram::update::IncomingMessage;
use crate::model::rich::Fmt;
use crate::util::args::head;

pub fn strip_words(s: &str, n: usize) -> &str {
    let mut s = s.trim_start();
    for _ in 0..n {
        s = match s.find(char::is_whitespace) {
            Some(i) => s[i..].trim_start(),
            None => "",
        };
    }
    s
}

pub fn fmt_of(rest: &str) -> (Fmt, &str) {
    match head(rest) {
        ("md", tail) => (Fmt::Md, tail),
        _ => (Fmt::Html, rest),
    }
}

fn media_of(m: &IncomingMessage) -> Option<Media> {
    let src = m.peer_id().map(|p| src_of(p, m.id()));
    m.media().and_then(|x| Media::from_media(x, src))
}

pub async fn read(c: &Ctx<'_>, rest: &str, skip: usize) -> Res<Rich> {
    let (fmt, rest) = fmt_of(rest);
    let reply = c.msg.get_reply().await?;
    let own = media_of(c.msg);
    let media = own.clone().or_else(|| reply.as_ref().and_then(media_of));
    let (plain, html) = if !rest.trim().is_empty() {
        let all = c.msg.html_text().unwrap_or_default();
        let html = if fmt == Fmt::Md { rest.to_string() } else { strip_words(&all, skip).to_string() };
        (rest.to_string(), html)
    } else if own.is_some() {
        (String::new(), String::new())
    } else if let Some(r) = &reply {
        let plain = r.text().unwrap_or_default().to_string();
        let html = if fmt == Fmt::Md { plain.clone() } else { r.html_text().unwrap_or_else(|| plain.clone()) };
        (plain, html)
    } else {
        return user("Give text, or reply to a message, photo, sticker, gif or file.");
    };
    match Rich::parse(fmt, &plain, &html, media.clone()) {
        Some(r) => Ok(r),
        None if media.is_some() => user("Captions can be at most 1000 characters."),
        None => user("Text is empty or longer than 3500 characters, or the media type is not supported."),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_leading_words() {
        assert_eq!(strip_words("/filter hi <b>x</b> y", 2), "<b>x</b> y");
        assert_eq!(strip_words("/a", 3), "");
    }

    #[test]
    fn detects_md_prefix() {
        assert_eq!(fmt_of("md **x**"), (Fmt::Md, "**x**"));
        assert_eq!(fmt_of("mdx y").0, Fmt::Html);
    }
}
