# Sources and licenses

The Rattle implementation, contracts, proofs, examples and comparison programs use GPL-3.0-only.

- [RFC 8949](https://www.rfc-editor.org/rfc/rfc8949.html) by Carsten Bormann and Paul Hoffman is the syntax reference.
  This repository implements the header rules independently.
- [ciborium-ll 0.2.2](https://crates.io/crates/ciborium-ll/0.2.2) provides the reference API and Rust implementation.
  The drivers fetch it through Cargo under its [Apache-2.0 license](licenses/ciborium-ll/LICENSE).
  The archive SHA-256 is `57663b653d948a338bfb3eeba9bb2fd5fcfaecb9e199e87e1eda4d9e8b240fd9`.
- [Rattle and AnTT](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56)
  are separate build dependencies. Their licenses are in the linked repository.
