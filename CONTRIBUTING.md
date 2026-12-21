# Contributing

Send security reports through the [private channel](SECURITY.md). Use only synthetic examples in issues.

1. Identify the relevant rule in [RFC 8949](https://www.rfc-editor.org/rfc/rfc8949.html) and its model definition.
2. Include a positive case, a malformed case and a suffix that should remain untouched. Document any Rust difference.
3. Preserve the contracts and the round-trip theorem. Explain changes in the scope of the API.
4. Run the [quickstart](README.md#quickstart) on x86-64 Linux and report the build exit and test count.
   For performance changes, run both timing drivers on the same host.

Contribute under GPL-3.0-only. Record third-party material and licenses in [THIRD_PARTY.md](THIRD_PARTY.md).
