// Copyright 2026 The ciborium-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use std::hint::black_box;
use std::time::Instant;

fn measure(data: &[u8]) {
    let mut best = u64::MAX;
    for _ in 0..9 {
        let start = Instant::now();
        for _ in 0..1000000 {
            black_box(crate::parse(black_box(data)));
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    println!("{} bytes, {} ns per 1000 pulls", data.len(), best / 1000);
}

pub fn all() {
    measure(b"\x17");
    measure(b"\x19\xff\xff");
    measure(b"\x1b\x12\x34\x56\x78\x9a\xbc\xde\xf0");
}
