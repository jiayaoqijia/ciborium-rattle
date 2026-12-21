---
name: ciborium-rattle
description: Encode or decode one CBOR header with ciborium_ll and prove that the remaining input stays intact.
license: GPL-3.0-only
---

# Reading CBOR headers

Begin with [the example](../../example/src/main.rt). Use `ciborium_ll::pull(input)` to get a header and a borrowed
suffix. The suffix starts immediately after the header. It can be empty even when the header announces a long body.
Interpret a break or an indefinite marker only with the enclosing context in hand.

- Form 0 carries an ordinary argument. For major 1 this is the unsigned complement of the negative integer.
- Form 1 carries zero and represents indefinite length for majors 2–5 or a break for major 7.
- Forms 2, 4 and 8 carry raw float bits under major 7. Preserve the width explicitly.
- Use `push(h)` to make a header. Handle `None` for unsupported field combinations.

Import `readback` from `Rattle.ciborium_ll.specs.Laws` for proofs about `decode (wire h ++ suffix)`.
Check the [model](../../ciborium_ll/specs/Lib.antt) before making any statement about a complete CBOR item.

For a change, add cases in [the Rust generator](../../tests/oracle/src/main.rs) or the Rattle tests.
Run the [quickstart](../../README.md#quickstart) on x86-64 Linux. Only a successful normal build is a proof verdict.
Read [SOUNDNESS.md](../../SOUNDNESS.md) for limitations. Treat this as unaudited research.
