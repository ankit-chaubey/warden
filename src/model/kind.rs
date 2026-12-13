// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Kind {
    Photo,
    Video,
    Round,
    Sticker,
    Gif,
    Voice,
    Audio,
    File,
    Fwd,
    Poll,
    Contact,
    Geo,
    Game,
    Inline,
    Link,
    Invite,
}

const NAMES: [(&str, Kind); 16] = [
    ("photo", Kind::Photo),
    ("video", Kind::Video),
    ("round", Kind::Round),
    ("sticker", Kind::Sticker),
    ("gif", Kind::Gif),
    ("voice", Kind::Voice),
    ("audio", Kind::Audio),
    ("file", Kind::File),
    ("forward", Kind::Fwd),
    ("poll", Kind::Poll),
    ("contact", Kind::Contact),
    ("location", Kind::Geo),
    ("game", Kind::Game),
    ("inline", Kind::Inline),
    ("link", Kind::Link),
    ("invite", Kind::Invite),
];

const MEDIA: [Kind; 8] = [
    Kind::Photo,
    Kind::Video,
    Kind::Round,
    Kind::Sticker,
    Kind::Gif,
    Kind::Voice,
    Kind::Audio,
    Kind::File,
];

impl Kind {
    pub fn bit(self) -> u32 {
        1 << NAMES.iter().position(|(_, k)| *k == self).unwrap_or(0)
    }

    pub fn name(self) -> &'static str {
        NAMES.iter().find(|(_, k)| *k == self).map_or("", |(n, _)| n)
    }

    pub fn all() -> impl Iterator<Item = Kind> {
        NAMES.iter().map(|(_, k)| *k)
    }

    pub fn parse(s: &str) -> Option<Vec<Kind>> {
        let s = s.to_lowercase();
        match s.as_str() {
            "media" => Some(MEDIA.to_vec()),
            "all" => Some(Kind::all().collect()),
            "forwards" | "fwd" => Some(vec![Kind::Fwd]),
            "files" | "document" | "doc" => Some(vec![Kind::File]),
            "stickers" => Some(vec![Kind::Sticker]),
            "links" | "url" => Some(vec![Kind::Link]),
            "geo" => Some(vec![Kind::Geo]),
            other => NAMES.iter().find(|(n, _)| *n == other).map(|(_, k)| vec![*k]),
        }
    }
}

pub fn mask(kinds: &[Kind]) -> u32 {
    kinds.iter().fold(0, |m, k| m | k.bit())
}

pub fn list(m: u32) -> Vec<&'static str> {
    Kind::all().filter(|k| m & k.bit() != 0).map(Kind::name).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bits_are_unique() {
        let all = mask(&Kind::all().collect::<Vec<_>>());
        assert_eq!(all.count_ones(), 16);
    }

    #[test]
    fn parse_aliases() {
        assert_eq!(Kind::parse("media").unwrap().len(), 8);
        assert_eq!(Kind::parse("Forwards"), Some(vec![Kind::Fwd]));
        assert!(Kind::parse("nope").is_none());
    }

    #[test]
    fn list_roundtrip() {
        let m = mask(&[Kind::Gif, Kind::Poll]);
        assert_eq!(list(m), vec!["gif", "poll"]);
    }
}
