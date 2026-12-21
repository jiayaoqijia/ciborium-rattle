<p align="center"><img src="docs/logo.svg" width="112" alt="A CBOR header followed by three untouched bytes" /></p>
<h1 align="center">ciborium-rattle</h1>
<p align="center"><strong>Encode a CBOR header and recover it without consuming the payload</strong><br />
The header operations of <a href="https://docs.rs/ciborium-ll/0.2.2/ciborium_ll/">ciborium-ll 0.2.2</a>
in <a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56">Rattle</a></p>
<p align="center">
  <a href="#formal-verification"><img src="https://img.shields.io/badge/round%20trip-proved-18634b" alt="Round trip proved" /></a>
  <a href="#tests"><img src="https://img.shields.io/badge/inputs-163091-255da3" alt="163,091 inputs" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-unaudited-orange" alt="Unaudited research" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--only-blue" alt="GPL-3.0-only" /></a>
</p>
<p align="center">
  <a href="#quickstart">Quickstart</a> · <a href="#formal-verification">Proofs</a> ·
  <a href="#design">Design</a> · <a href="#api">API</a> · <a href="#tests">Tests</a> ·
  <a href="#benchmarks">Benchmarks</a>
</p>

> [!WARNING]
> This is unaudited research software. Keep it out of production. Rattle is a research preview.

The byte `43` in hex announces a three-byte string. Reading that header leaves the next three bytes exactly
where they were. The [example](example/src/main.rt) also checks the caller for an arbitrary suffix.

```rust
let h = Header { major: 2, form: 0, argument: 3 };
let body = b"abc";
assert!(recover(h, body).unwrap() == h);
let (header, rest) = pull(b"\x43abc").unwrap();
assert!(header == h);
assert!(rest == body);
```

| Evidence | Scope |
|:--|:--|
| Proved | Exact header encoding, decoding and rejection against the model. Every valid header round-trips in front of any suffix. |
| Tested | Rust comparison on 163,091 inputs. Float checks cover the variant, width and raw bit preservation. |
| Reviewed by hand | The mapping between [RFC 8949](https://www.rfc-editor.org/rfc/rfc8949.html) and the model. |

## Features

- Read all eight major types, including indefinite lengths, break, tags and simple values.
- Carry unsigned arguments across the full `u64` range. Write ordinary arguments in the shortest width.
- Preserve binary16, binary32 and binary64 payloads bit for bit, including NaNs.
- Return a borrowed slice starting immediately after the header.

## Quickstart

Use x86-64 Linux with Git, Cargo, rustup, Python 3 and Bazel 9.3.1. See the
[Rattle build guide](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md).
If you already built this revision, start at the second clone in the same parent directory.

```bash
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496bb7566637d2bacf51c67d8c984d4e56
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

git clone https://github.com/jiayaoqijia/ciborium-rattle.git
cd ciborium-rattle
bazel build //...
bazel run //example
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/cbor.bin)
bazel run //tests/vector_test -- "$PWD/tests/vectors/cbor.bin"
```

Look for a zero build exit, `byte string, length 3` and `vector_test: 163091 passed, 0 failed`.

## Formal verification

For every valid header `h` and any remaining bytes `xs`, the [round-trip theorem](ciborium_ll/specs/Laws.antt)
proves `decode (wire h ++ xs) ≡ Some (h, xs)`. Each byte of the suffix survives, even if that suffix would be
invalid as a CBOR body.

```mermaid
flowchart LR
    h["Byte string, length 3"] --> w["43"]
    w --> x["43 61 62 63"]
    b["61 62 63"] --> x
    x --> p["Read one header"]
    p --> r["Byte string, length 3"]
    p --> y["61 62 63"]
    style y fill:#d3f9d8,stroke:#2b8a3e,color:#16213a
```

### What is proved

- `is_valid` checks the allowed combinations of major type, form and argument.
- `push` rejects invalid combinations and emits exactly the bytes defined by the [model](ciborium_ll/specs/Lib.antt).
- `pull` agrees with that model on success, failure, the resulting fields and the remainder.
- The theorem covers every representable argument. The [checked caller](example/src/main.rt) actually calls
  both routines, with a suffix of its own, to recover the header.

### What the proofs rest on

The grammar was translated by hand. The proof relies on Rattle, AnTT, standard library contracts and adequate
resources. See [SOUNDNESS.md](SOUNDNESS.md) for the law, the limits of the comparison and the trust boundary.

### What it took

The library has 95 lines of implementation, 26 of contracts, 41 of model definitions and 32 of proofs.
Counts omit comments, blank lines, tests and drivers. The proof count includes the round-trip law and its lemmas.

## Design

The first byte carries a three-bit major type and five bits of additional information.
An inline argument needs no more bytes. Larger values declare how many big-endian bytes to read.

```mermaid
flowchart LR
    b["Initial byte"] --> m["Major type"]
    b --> a["Additional information"]
    a -->|0 to 23| v["Inline argument"]
    a -->|24 to 27| w["Read 1, 2, 4 or 8 bytes"]
    a -->|28 to 30| e["Reject"]
    a -->|31| i["Indefinite or break"]
    m --> c["Check combination"]
    i --> c
    v --> c
    w --> c
```

## API

`ciborium_ll::pull(&[u8])` returns `Option<(Header, &[u8])>`. `push(Header)` returns `Option<Vec<u8>>`.
A caller can use `Header::is_valid()` before writing. The slice API replaces the upstream stream adapters.

| Major | Form | Meaning of `argument` |
|:--|:--|:--|
| 0 | 0 | Unsigned integer |
| 1 | 0 | Unsigned `n` representing the integer −1 − `n` |
| 2, 3 | 0 | Byte length of a byte string or UTF-8 text |
| 4, 5 | 0 | Number of array items or map pairs |
| 6 | 0 | Tag number |
| 7 | 0 | Simple value 0–23 or 32–255 |
| 2–5, 7 | 1 | Zero for an indefinite start or a break |
| 7 | 2, 4, 8 | Bits of a float in the specified number of bytes |

## What is missing

The port stops at a header. The caller must validate the body, check lengths, track nesting and decide where
a break is permitted. There is no Serde integration, stream I/O, float conversion or deterministic item validation.
Rust uses `f64` and may narrow its output. This port preserves the supplied float width.

For a separate implementation of deterministic CBOR items, see
[rattle-seeds/cbor](https://github.com/apenugon/rattle-seeds/tree/93962b78623c50eece71e7803cc2682968bd0d36/cbor).

## AI skill

The [skill](skills/ciborium-rattle/SKILL.md) explains the header fields and the law for callers.
The [plugin](.claude-plugin/plugin.json) packages it for Claude Code.

## Layout

| Path | Contents |
|:--|:--|
| [ciborium_ll/src](ciborium_ll/src) | Public operations, helpers and contracts |
| [ciborium_ll/specs](ciborium_ll/specs) | Model, byte lemmas and round-trip proof |
| [ciborium_ll/proofs](ciborium_ll/proofs) | Tactics for the library |
| [tests](tests) | Rust generator and Rattle driver |
| [bench](bench) | Timing loop shared between the two drivers |

## Tests

The [Rust generator](tests/oracle/src/main.rs) and [Rattle driver](tests/vector_test/src/main.rs) exercised
163,091 distinct inputs. There were 162,673 successful reads and 418 rejections. Cases include every possible
first byte, truncated arguments, every 16-bit unsigned argument, every binary16 bit pattern and thousands
of generated 64-bit arguments.

For ordinary headers the comparison checks the decision, fields, bytes consumed and Rust's re-encoding.
For floats it checks the Rust variant and bytes consumed, then checks that the Rattle port preserves the input bits.
The test appends the original suffix and repeats the read on every successful case.

[RFC 8949 section 3.3](https://www.rfc-editor.org/rfc/rfc8949.html#section-3.3) excludes `f8 00` through `f8 1f`.
The [Rust conversion](https://github.com/enarx/ciborium/blob/fdf3ec5c53256000f8e12f06c361ca18026a8d99/ciborium-ll/src/hdr.rs)
accepts those spellings. All 32 have separate rejection checks outside the comparison count.

### Planted bugs

All ten planted bugs left open contract goals. The unchanged library built successfully before and after
each group.

| Area | Deliberate changes |
|:--|:--|
| Field checks | Permit simple value 31, exclude indefinite maps, allow 65,536 as a binary16 payload |
| Encoding | Use two bytes for 23, multiply the major type by 31, write a 32-bit argument little-endian |
| Decoding | Read four bytes for an eight-byte argument, accept code 28, reject simple 32, return the wrong slice |

A separate edit changed the `f8` check from `n < 32` to `n < 31`. That version passed. Value 31 still fails
the independent `Header::is_valid` check. The edit therefore preserves the result for every input.

## Benchmarks

Nanoseconds per 1,000 pulls of a positive integer header. The [shared driver](bench/src/times.rs) reports the
best of nine runs of one million calls on an x86-64 Linux guest with an Intel Xeon at 2.20 GHz.
Rattle used O3. Rust 1.97.1 used release mode, LTO and one codegen unit.

| Header | Rattle | Rust | Rust + AVX2 |
|:--|--:|--:|--:|
| 1 byte | 10,182 | 16,231 | 14,703 |
| 3 bytes | 11,741 | 19,870 | 17,672 |
| 9 bytes | 10,400 | 13,329 | 13,251 |

The slice port took less time in these cases. The Rust driver creates a decoder per input and matches the
positive variant. The Rattle driver reads the argument field directly. Neither timing includes a payload.

```bash
bazel run //bench
(cd bench/rust && cargo run --release)
(cd bench/rust && RUSTFLAGS="-C target-feature=+avx2" cargo run --release)
```

## FAQ

**Does a valid header mean the body is present?** No. A single `43` byte succeeds with an empty remainder.
The caller must check that three bytes follow before reading the string.

**Does re-encoding reproduce the header bytes?** Only when the ordinary argument already uses its shortest
width. For instance, `18 01` decodes to 1 and re-encodes as `01`. Float widths are preserved.

## Security

Limit lengths before allocating and validate payloads separately. See the [security policy](SECURITY.md)
and [proof boundary](SOUNDNESS.md).

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md). Include the build exit, test count and a synthetic reproducer.

## License and credits

[GPL-3.0-only](LICENSE). [THIRD_PARTY.md](THIRD_PARTY.md) covers the reference crate, the standard and the toolchain.
