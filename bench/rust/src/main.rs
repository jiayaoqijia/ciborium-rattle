// Copyright 2026 The ciborium-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

#[path = "../../src/times.rs"]
mod times;

fn parse(data: &[u8]) -> u64 {
    match ciborium_ll::Decoder::from(data).pull().unwrap() {
        ciborium_ll::Header::Positive(n) => n,
        _ => panic!("expected a positive integer"),
    }
}

fn main() {
    times::all();
}
