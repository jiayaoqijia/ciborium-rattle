# Security

Keep this unaudited research library out of production. Report security problems privately through
[GitHub](https://github.com/jiayaoqijia/ciborium-rattle/security/advisories/new).
Provide project and compiler revisions, the minimal synthetic byte sequence and observed versus expected behavior.
Remove credentials, personal data, keys and live service details. Keep sensitive reports out of public issues.

A parsed header can announce a body larger than the input or available memory. Before allocating, check local limits
and available bytes. A map count counts pairs. Check arithmetic on sizes and offsets. A complete decoder must also
track nesting, handle break in context and validate strings, tags and payloads. This codec accepts non-preferred
integer widths. Review [SOUNDNESS.md](SOUNDNESS.md) before interpreting a successful parse.
