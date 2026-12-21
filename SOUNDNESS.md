# Scope of the proof

## Contracts

The [implementation](ciborium_ll/src/lib.rt) is total under the usual toolchain and resource assumptions.
All three public operations accept arbitrary inputs of their declared types. No caller has to discharge a
precondition about input size, initial byte, major type or field compatibility.

- `Header::is_valid` decides the [model](ciborium_ll/specs/Lib.antt) predicate `valid` for every field tuple.
- `push` succeeds exactly on valid headers. Its output agrees byte for byte with `wire`.
- `pull` agrees with `decode` on the entire decision, the three fields and every remaining byte.
  On failure the model returns `None`. A successful decode refers to a header only.

The model represents byte strings as lists of natural numbers and headers as records.
Field bounds come from the implementation types. In particular, `argument` has 64 bits.
Numeric arguments use the shortest available header on output. The decoder also accepts longer widths.
A floating-point header is a width plus bits. All bit patterns are retained, including NaN payloads.

## An independent law

[readback](ciborium_ll/specs/Laws.antt) quantifies over a valid header `h` with an argument below 2⁶⁴
and every list `xs`. It proves `decode (wire h ++ xs) ≡ Some (h, xs)`. The argument bound is automatic
for a `u64`. The suffix can contain a body, more headers, malformed bytes or nothing at all.

The proof separates the major type and additional information by quotient and remainder. It uses the bounds
on each argument width to recover the number from its big-endian bytes. The width controls exactly how many
bytes to drop before returning the untouched suffix. No case inspects the contents of that suffix.

The [example](example/src/main.rt) composes the executable encoder and decoder and proves recovery of the
header in front of an arbitrary suffix. The model theorem also covers the suffix itself. The reverse direction
is intentionally different. For example, `18 01` is a valid encoding of 1. Reading and re-encoding gives `01`.

## Comparison with RFC 8949

The mapping below is a manual review of [sections 3.1–3.3](https://www.rfc-editor.org/rfc/rfc8949.html#section-3.1).
The proof relates programs to the model. There is no mechanized derivation from the document.

- Three high bits select the major type. Additional information 0 through 23 is inline.
  Values 24 through 27 require 1, 2, 4 or 8 following bytes. Truncation fails.
- Values 28 through 30 are reserved. Value 31 denotes indefinite length for major types 2–5
  and break for major type 7. Other uses fail.
- For major type 7, the form `f8 xx` requires `xx` to be at least 32, and `f9`, `fa` and `fb`
  denote float payloads of 2, 4 and 8 bytes respectively.
- A break is a legal header. Determining whether it is legal at this position in a data item requires context.
  No checks are made on text bodies, declared lengths versus available payload, tag semantics or map keys.

## Comparison with Rust

The comparison uses [ciborium-ll 0.2.2](https://github.com/enarx/ciborium/tree/fdf3ec5c53256000f8e12f06c361ca18026a8d99/ciborium-ll).
Its [header conversion](https://github.com/enarx/ciborium/blob/fdf3ec5c53256000f8e12f06c361ca18026a8d99/ciborium-ll/src/hdr.rs)
maps any one-byte argument after `f8` to `Simple`. RFC 8949 excludes `00` through `1f` there.
The differential corpus omits those cases. The Rattle driver asserts rejection of all 32 separately.

The Rust crate converts floats to `f64` and may choose a narrower width when encoding. The comparison checks
Rust's float variant and consumed length. Expected raw bits and re-encoded float bytes come directly from
the input. These checks cover bit preservation and give no guarantee about floating-point arithmetic.

## Trust boundary

A successful normal Bazel build checks the library and the example's contracted caller. The trust boundary
includes AnTT, the Rattle translation and library contracts, compiler, runtime and hardware. Allocation can fail
under resource pressure. There is no verification of Rust, the comparison programs, benchmarks or printing,
and no general equivalence claim for the upstream crate. This unaudited port is for research only.
