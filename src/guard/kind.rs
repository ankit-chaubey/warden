// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use ferogram::tl;
use ferogram::update::IncomingMessage;

use super::url;
use crate::model::Kind;

pub fn doc_kind(attrs: &[tl::enums::DocumentAttribute]) -> Kind {
    let mut kind = Kind::File;
    let mut animated = false;
    for a in attrs {
        match a {
            tl::enums::DocumentAttribute::Sticker(_) => return Kind::Sticker,
            tl::enums::DocumentAttribute::Animated => animated = true,
            tl::enums::DocumentAttribute::Audio(x) => return if x.voice { Kind::Voice } else { Kind::Audio },
            tl::enums::DocumentAttribute::Video(v) => kind = if v.round_message { Kind::Round } else { Kind::Video },
            _ => {}
        }
    }
    if animated && matches!(kind, Kind::Video | Kind::File) { Kind::Gif } else { kind }
}

fn media_kind(m: &tl::enums::MessageMedia) -> Option<Kind> {
    use tl::enums::MessageMedia as M;
    Some(match m {
        M::Photo(_) => Kind::Photo,
        M::Document(d) => match d.document.as_ref()? {
            tl::enums::Document::Document(doc) => doc_kind(&doc.attributes),
            _ => Kind::File,
        },
        M::Geo(_) | M::GeoLive(_) | M::Venue(_) => Kind::Geo,
        M::Contact(_) => Kind::Contact,
        M::Poll(_) => Kind::Poll,
        M::Game(_) => Kind::Game,
        _ => return None,
    })
}

pub struct Found {
    pub kinds: Vec<Kind>,
    pub urls: Vec<String>,
}

pub fn classify(msg: &IncomingMessage) -> Found {
    let mut out = Vec::new();
    if msg.forward_header().is_some() {
        out.push(Kind::Fwd);
    }
    if msg.via_bot_id().is_some() {
        out.push(Kind::Inline);
    }
    out.extend(msg.media().and_then(media_kind));
    let urls = url::urls(msg);
    if !urls.is_empty() {
        out.push(Kind::Link);
    }
    if urls.iter().any(|u| url::is_invite(u)) {
        out.push(Kind::Invite);
    }
    Found { kinds: out, urls }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tl::enums::DocumentAttribute as A;

    fn audio(voice: bool) -> A {
        A::Audio(tl::types::DocumentAttributeAudio { voice, duration: 1, title: None, performer: None, waveform: None })
    }

    fn video(round: bool) -> A {
        A::Video(tl::types::DocumentAttributeVideo {
            round_message: round,
            supports_streaming: false,
            nosound: false,
            duration: 1.0,
            w: 1,
            h: 1,
            preload_prefix_size: None,
            video_start_ts: None,
            video_codec: None,
        })
    }

    #[test]
    fn voice_vs_audio() {
        assert_eq!(doc_kind(&[audio(true)]), Kind::Voice);
        assert_eq!(doc_kind(&[audio(false)]), Kind::Audio);
    }

    #[test]
    fn round_video_vs_video() {
        assert_eq!(doc_kind(&[video(true)]), Kind::Round);
        assert_eq!(doc_kind(&[video(false)]), Kind::Video);
    }

    #[test]
    fn animated_video_is_gif() {
        assert_eq!(doc_kind(&[video(false), A::Animated]), Kind::Gif);
        assert_eq!(doc_kind(&[A::Animated]), Kind::Gif);
    }

    #[test]
    fn plain_document_is_file() {
        assert_eq!(doc_kind(&[A::Filename(tl::types::DocumentAttributeFilename { file_name: "a.zip".into() })]), Kind::File);
        assert_eq!(doc_kind(&[]), Kind::File);
    }
}
