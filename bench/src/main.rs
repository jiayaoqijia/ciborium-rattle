// Copyright 2026 The ciborium-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

fn parse(data: &[u8]) -> u64 {
    ciborium_ll::pull(data).unwrap().0.argument
}

fn main() {
    times::all();
}
