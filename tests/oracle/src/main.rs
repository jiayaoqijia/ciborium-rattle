// Copyright 2026 The ciborium-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use ciborium_ll::{Decoder, Encoder, Header};
use std::collections::BTreeSet;

fn length(m: u8, n: Option<usize>) -> (u8, u8, u64) {
    match n {
        None => (m, 1, 0),
        Some(n) => (m, 0, n as u64),
    }
}

// A success carries the Rust header, bytes consumed and re-encoded prefix.
// For a float only the variant and consumed length come from Rust. Keep
// the raw payload for a separate bit-for-bit preservation check.
fn check(bytes: &[u8], output: &mut Vec<u8>) -> bool {
    output.push(bytes.len() as u8);
    output.extend(bytes);
    let mut decoder = Decoder::from(bytes);
    let Ok(h) = decoder.pull() else {
        output.push(0);
        return false;
    };
    let used = decoder.offset();
    output.push(used as u8);
    let (m, k, arg) = match h {
        Header::Positive(n) => (0, 0, n),
        Header::Negative(n) => (1, 0, n),
        Header::Bytes(n) => length(2, n),
        Header::Text(n) => length(3, n),
        Header::Array(n) => length(4, n),
        Header::Map(n) => length(5, n),
        Header::Tag(n) => (6, 0, n),
        Header::Break => (7, 1, 0),
        Header::Simple(n) => (7, 0, n as u64),
        Header::Float(_) => {
            let n = bytes[1..used].iter().fold(0u64, |n, &b| n * 256 + b as u64);
            (7, (used - 1) as u8, n)
        }
    };
    output.extend([m, k]);
    output.extend(arg.to_be_bytes());
    let mut wire: Vec<u8> = Vec::new();
    if k > 1 {
        wire.extend(&bytes[..used]);
    } else {
        let mut encoded = [0u8; 9];
        let mut rest = &mut encoded[..];
        Encoder::from(&mut rest).push(h).unwrap();
        let length = 9 - rest.len();
        wire.extend(&encoded[..length]);
    }
    output.push(wire.len() as u8);
    output.extend(wire);
    true
}

fn main() {
    let mut cases = BTreeSet::from([Vec::new()]);
    for b in 0..=255 {
        let mut bytes = vec![b];
        for i in 0..=10 {
            cases.insert(bytes.clone());
            bytes.push(0x80 + i);
        }
    }
    for n in 32..=255 { cases.insert(vec![0xf8, n]); }
    for n in 0..=u16::MAX {
        let [a, b] = n.to_be_bytes();
        cases.insert(vec![0xf9, a, b, 0x22, 0x33]);
        cases.insert(vec![0x19, a, b]);
    }
    let mut x = 1u64;
    for m in 0..7 {
        for n in [0u64, 1, 23, 24, 31, 32, 255, 256, 65535, 65536, 4294967295,
                  4294967296, u64::MAX - 1, u64::MAX] {
            for (a, width) in [(24, 1), (25, 2), (26, 4), (27, 8)] {
                let mut bytes = vec![m * 32 + a];
                bytes.extend(&n.to_be_bytes()[8 - width..]);
                bytes.extend([0xde, 0xad]);
                cases.insert(bytes);
            }
        }
        for _ in 0..4096 {
            x = x.wrapping_mul(6364136223846793005).wrapping_add(1);
            let mut bytes = vec![m * 32 + 27];
            bytes.extend(x.to_be_bytes());
            bytes.extend([1, 2, 3]);
            cases.insert(bytes);
        }
    }
    let mut output = Vec::new();
    let mut ok = 0;
    for bytes in &cases {
        if check(bytes, &mut output) { ok += 1; }
    }
    println!("{} distinct inputs, {} accepted, {} rejected", cases.len(), ok, cases.len() - ok);
    std::fs::write(std::env::args_os().nth(1).unwrap(), output).unwrap();
}
