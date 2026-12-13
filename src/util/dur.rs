// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

const MAX: i64 = 366 * 86_400;

pub fn parse(s: &str) -> Option<i64> {
    let mut total = 0i64;
    let mut num = String::new();
    let mut seen = false;
    for c in s.chars() {
        if c.is_ascii_digit() {
            num.push(c);
            continue;
        }
        let n: i64 = num.parse().ok()?;
        num.clear();
        let mul = match c.to_ascii_lowercase() {
            's' => 1,
            'm' => 60,
            'h' => 3600,
            'd' => 86_400,
            'w' => 604_800,
            _ => return None,
        };
        total = total.checked_add(n.checked_mul(mul)?)?;
        seen = true;
    }
    (seen && num.is_empty() && total > 0 && total <= MAX).then_some(total)
}

pub fn fmt(mut secs: i64) -> String {
    if secs <= 0 {
        return "0s".into();
    }
    let mut out = String::new();
    for (unit, size) in [('d', 86_400), ('h', 3600), ('m', 60), ('s', 1)] {
        if secs >= size {
            out.push_str(&format!("{}{unit}", secs / size));
            secs %= size;
        }
    }
    out
}

pub fn clock(s: &str) -> Option<u16> {
    let (h, m) = s.split_once(':')?;
    let (h, m): (u16, u16) = (h.parse().ok()?, m.parse().ok()?);
    (h < 24 && m < 60).then_some(h * 60 + m)
}

pub fn offset(s: &str) -> Option<i16> {
    let t = s.trim_start_matches("utc").trim_start_matches("UTC");
    let (sign, body) = match t.as_bytes().first()? {
        b'-' => (-1, &t[1..]),
        b'+' => (1, &t[1..]),
        _ => (1, t),
    };
    let mins = match body.split_once(':') {
        Some((h, m)) => h.parse::<i16>().ok()? * 60 + m.parse::<i16>().ok()?,
        None => body.parse::<i16>().ok()? * 60,
    };
    (mins <= 14 * 60).then_some(sign * mins)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_units() {
        assert_eq!(parse("30m"), Some(1800));
        assert_eq!(parse("1h30m"), Some(5400));
        assert_eq!(parse("2d"), Some(172_800));
        assert_eq!(parse("1w"), Some(604_800));
    }

    #[test]
    fn rejects_bad_input() {
        assert_eq!(parse("30"), None);
        assert_eq!(parse("h"), None);
        assert_eq!(parse("0m"), None);
        assert_eq!(parse("5x"), None);
        assert_eq!(parse("999999999999999d"), None);
    }

    #[test]
    fn formats() {
        assert_eq!(fmt(5400), "1h30m");
        assert_eq!(fmt(86_461), "1d1m1s");
    }

    #[test]
    fn clock_and_offset() {
        assert_eq!(clock("23:30"), Some(1410));
        assert_eq!(clock("24:00"), None);
        assert_eq!(offset("+5:30"), Some(330));
        assert_eq!(offset("-8"), Some(-480));
        assert_eq!(offset("utc+1"), Some(60));
        assert_eq!(offset("+20"), None);
    }
}
