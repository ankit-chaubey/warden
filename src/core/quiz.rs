// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use crate::util::rng::{below, shuffle};

pub struct Quiz {
    pub text: String,
    pub opts: Vec<i32>,
    pub ans: i32,
}

pub fn math() -> Quiz {
    let a = 2 + below(18) as i32;
    let b = 2 + below(18) as i32;
    let ans = a + b;
    let mut opts = vec![ans];
    while opts.len() < 4 {
        let d = ans + below(11) as i32 - 5;
        if d > 0 && !opts.contains(&d) {
            opts.push(d);
        }
    }
    shuffle(&mut opts);
    Quiz { text: format!("{a} + {b}"), opts, ans }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answer_is_among_distinct_options() {
        for _ in 0..200 {
            let q = math();
            assert_eq!(q.opts.len(), 4);
            assert!(q.opts.contains(&q.ans));
            let mut s = q.opts.clone();
            s.sort_unstable();
            s.dedup();
            assert_eq!(s.len(), 4);
            assert!(q.opts.iter().all(|o| *o > 0));
        }
    }

    #[test]
    fn text_matches_answer() {
        let q = math();
        let (a, b) = q.text.split_once(" + ").unwrap();
        assert_eq!(a.parse::<i32>().unwrap() + b.parse::<i32>().unwrap(), q.ans);
    }
}
