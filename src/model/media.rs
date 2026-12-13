// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use ferogram::tl;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Src {
    pub k: u8,
    pub id: i64,
    pub msg: i32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Media {
    pub doc: bool,
    pub id: i64,
    pub hash: i64,
    pub fref: String,
    #[serde(default)]
    pub src: Option<Src>,
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub fn unhex(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(s.get(i..i + 2)?, 16).ok()).collect()
}

pub fn src_of(p: &tl::enums::Peer, msg: i32) -> Src {
    match p {
        tl::enums::Peer::User(u) => Src { k: 0, id: u.user_id, msg },
        tl::enums::Peer::Chat(c) => Src { k: 1, id: c.chat_id, msg },
        tl::enums::Peer::Channel(c) => Src { k: 2, id: c.channel_id, msg },
    }
}

impl Src {
    pub fn peer(&self) -> tl::enums::Peer {
        match self.k {
            0 => tl::enums::Peer::User(tl::types::PeerUser { user_id: self.id }),
            1 => tl::enums::Peer::Chat(tl::types::PeerChat { chat_id: self.id }),
            _ => tl::enums::Peer::Channel(tl::types::PeerChannel { channel_id: self.id }),
        }
    }
}

impl Media {
    pub fn from_media(m: &tl::enums::MessageMedia, src: Option<Src>) -> Option<Media> {
        match m {
            tl::enums::MessageMedia::Photo(p) => match p.photo.as_ref()? {
                tl::enums::Photo::Photo(x) => Some(Media { doc: false, id: x.id, hash: x.access_hash, fref: hex(&x.file_reference), src }),
                _ => None,
            },
            tl::enums::MessageMedia::Document(d) => match d.document.as_ref()? {
                tl::enums::Document::Document(x) => Some(Media { doc: true, id: x.id, hash: x.access_hash, fref: hex(&x.file_reference), src }),
                _ => None,
            },
            _ => None,
        }
    }

    pub fn input(&self) -> tl::enums::InputMedia {
        let file_reference = unhex(&self.fref).unwrap_or_default();
        if self.doc {
            tl::enums::InputMedia::Document(tl::types::InputMediaDocument {
                spoiler: false,
                id: tl::enums::InputDocument::InputDocument(tl::types::InputDocument { id: self.id, access_hash: self.hash, file_reference }),
                video_cover: None,
                video_timestamp: None,
                ttl_seconds: None,
                query: None,
            })
        } else {
            tl::enums::InputMedia::Photo(tl::types::InputMediaPhoto {
                spoiler: false,
                live_photo: false,
                id: tl::enums::InputPhoto::InputPhoto(tl::types::InputPhoto { id: self.id, access_hash: self.hash, file_reference }),
                ttl_seconds: None,
                video: None,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_roundtrip() {
        let b = vec![0u8, 1, 15, 16, 255];
        assert_eq!(unhex(&hex(&b)), Some(b));
        assert_eq!(unhex("abc"), None);
        assert_eq!(unhex("zz"), None);
    }

    #[test]
    fn src_roundtrip() {
        for p in [
            tl::enums::Peer::User(tl::types::PeerUser { user_id: 5 }),
            tl::enums::Peer::Chat(tl::types::PeerChat { chat_id: 6 }),
            tl::enums::Peer::Channel(tl::types::PeerChannel { channel_id: 7 }),
        ] {
            assert_eq!(src_of(&p, 1).peer(), p);
        }
    }

    #[test]
    fn builds_photo_and_document_inputs() {
        let m = Media { doc: false, id: 1, hash: 2, fref: "0a0b".into(), src: None };
        let tl::enums::InputMedia::Photo(p) = m.input() else { panic!("photo") };
        let tl::enums::InputPhoto::InputPhoto(i) = p.id else { panic!("input photo") };
        assert_eq!((i.id, i.access_hash, i.file_reference), (1, 2, vec![10, 11]));
        let d = Media { doc: true, ..m };
        assert!(matches!(d.input(), tl::enums::InputMedia::Document(_)));
    }
}
