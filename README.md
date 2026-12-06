# signal-curriculum-nexus

The Curriculum Nexus's wire contract: what Flow, the `curriculum` CLI and
`curriculum-deploy` ask the Curriculum Nexus, and what it answers.

`ethos/signal.ethos` is a Signal root. ethos-zero generates
`src/generated/signal.rs` from it: `Input` and `Output`, the types they
carry, the `Answering` capabilities a Nexus implements, one per input, and
`impl Answerable for Input`, the dispatch a Nexus calls as
`input.answer(&nexus)`. `build.rs` regenerates the file at every build and
fails when the committed Rust differs.

On the socket, one big-endian u32 length-prefixed rkyv `Input` frame goes
out and one `Output` frame comes back. The n-th output answers the n-th
input; `Rejected` is the refusal any input may be answered with.
`ComposeMatchedStartup` asks for the startup as typed parts on this ordinary
frame, with no offer and no placed socket, and is answered by
`MatchedStartupComposed` or `Rejected`.

The `datom` feature derives the datom codec on every type, for a client that
reads an input from text or writes an output as text. A Nexus builds without
it.

`tests/published.rs` holds frames recorded from the Curriculum built before
this contract existed (e3ffb31): each reads as its `Input` or `Output` and
archives back to the same bytes.

### Matched Startup (CST1)

CST1 is a separate, explicitly selected socket contract for `MatchedInput`
and `MatchedOutput`. Its 40-byte server offer is four zeros, `CST1`, then the
raw SHA-256 of `ethos/signal.ethos`. The client verifies and echoes that same
offer before either side decodes an archive. After the echo, use one request
and one reply, each with a big-endian u32 length in `1..=64 MiB`. No downgrade
or shape sniffing. The injected exchange deadline is policy, not wire data.
The incumbent bare-archive `Input` and `Output` are not changed.

Matched Startup echoes the ordered declared selectors and remembered flows.
Each selector points at one placed provenance row. A part contains exact
native text and its hash; its nested provenance retains the Markdown segment
and legacy rendered-interior evidence. Composition ordinals recover global
dependency order, while placement ordinals follow each payload. ResolveSelector
echoes the opaque input and distinguishes a held identity, an unheld or invalid
selector, and a typed refusal.
