// Copyright (c) 2026 Ankit Chaubey <ankitchaubey.dev@gmail.com>
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::hash::{BuildHasher, RandomState};

pub fn below(n: u64) -> u64 {
    if n == 0 {
        return 0;
    }
    RandomState::new().hash_one(0u8) % n
}

pub fn shuffle<T>(v: &mut [T]) {
    for i in (1..v.len()).rev() {
        v.swap(i, below(i as u64 + 1) as usize);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn below_is_bounded_and_varies() {
        let draws: Vec<u64> = (0..64).map(|_| below(10)).collect();
        assert!(draws.iter().all(|d| *d < 10));
        assert!(draws.iter().any(|d| *d != draws[0]));
        assert_eq!(below(0), 0);
    }

    #[test]
    fn shuffle_keeps_items() {
        let mut v: Vec<i32> = (0..20).collect();
        shuffle(&mut v);
        v.sort_unstable();
        assert_eq!(v, (0..20).collect::<Vec<_>>());
    }
}
