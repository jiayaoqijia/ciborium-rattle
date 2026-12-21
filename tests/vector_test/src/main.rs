// Copyright 2026 The ciborium-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use ciborium_ll::{Header, pull, push};

fn main() {
    // RFC 8949 section 3.3 prohibits all these spellings.
    for n in 0..32 {
        assert!(pull(&[0xf8, n]).is_none());
    }
    for h in [
        Header { major: 8, form: 0, argument: 0 },
        Header { major: 7, form: 0, argument: 24 },
        Header { major: 7, form: 0, argument: 256 },
        Header { major: 7, form: 2, argument: 65536 },
        Header { major: 7, form: 4, argument: 4294967296 },
        Header { major: 0, form: 1, argument: 0 },
        Header { major: 4, form: 1, argument: 1 },
        Header { major: 2, form: 3, argument: 0 },
    ] {
        assert!(!h.is_valid());
        assert!(push(h).is_none());
    }
    let file = std::env::args().nth(1).unwrap();
    let bytes = std::fs::read(&file).unwrap();
    let mut passed = 0;
    let mut pos = 0;
    while pos < bytes.len() {
        let size = bytes[pos] as usize;
        pos += 1;
        let input = &bytes[pos..pos + size];
        pos += size;
        let used = bytes[pos] as usize;
        pos += 1;
        let result = pull(input);
        assert!(result.is_some() == (used != 0));
        if let Some((h, tail)) = result {
            assert!(tail == &input[used..]);
            assert!(h.major == bytes[pos] && h.form == bytes[pos + 1]);
            pos += 2;
            assert!(h.argument.to_be_bytes().as_slice() == &bytes[pos..pos + 8]);
            pos += 8;
            let width = bytes[pos] as usize;
            pos += 1;
            assert!(h.is_valid());
            let mut encoded = push(h).unwrap();
            assert!(encoded.as_slice() == &bytes[pos..pos + width]);
            pos += width;
            encoded.extend_from_slice(tail);
            let (again, suffix) = pull(encoded.as_slice()).unwrap();
            assert!(again == h && suffix == tail);
        }
        passed += 1;
    }
    assert!(passed == 163091);
    println!("vector_test: {} passed, 0 failed", passed);
}
