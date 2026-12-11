# signal-curriculum-nexus

The Curriculum Nexus's public wire contract: what its translator, the role
projector and a matching Flow client can ask, and what the Nexus answers.

`ethos/signal.ethos` is a Signal root. ethos-zero generates
`src/generated/signal.rs` from it: `Input` and `Output`, the types they
carry, the `Answering` capabilities a Nexus implements, one per input, and
`impl Answerable for Input`, the dispatch a Nexus calls as
`input.answer(&nexus)`. `build.rs` regenerates the file at every build and
fails when the committed Rust differs.

A connection greets with the generated `DIGEST`, which composes this
contract with the Nexus namespace it imports. Ethos Zero emits
`signal::Contracted` for `Input`; `ETHOS` retains the authored source. The n-th output answers
the n-th input; any input may instead be answered with `Rejected`, which carries a typed
`Refusal`. A frame that does not restore itself is answered by the serving
Nexus before it reaches Curriculum, so `Refusal` has no case for it.
`ComposeMatchedStartup` asks for the startup as typed parts on this ordinary
contract, and is answered by `MatchedStartupComposed` or `Rejected`.

The `datom` feature derives the datom codec on every type, for a client that
reads an input from text or writes an output as text. A Nexus builds without
it.

The `translating` feature gives `Input` the shared translator's `Enveloping`
and `Output` its `Answered`, so Curriculum's translator carries each call to
the Nexus as it was read and writes each answer back as it came. A Nexus and a
caller build without it.

The frames from Curriculum e3ffb31 under `tests/fixtures/` are historical,
not compatibility fixtures. Archive round trips use the current contract.

### Matched Startup

Matched Startup echoes the ordered declared selectors and remembered flows.
Each selector points at one placed provenance row. A part contains exact
native text and its hash; its nested provenance retains the Markdown segment
and legacy rendered-interior evidence. Composition ordinals recover global
dependency order, while placement ordinals follow each payload.

### Refusals

`RegistryFailure` is `InvalidRoles`, `Unreadable` or `RolesUndeclared`:
`RolesUndeclared` answers `ComposeRole` when no roles file is set. `Setting`
is gone: the meta contract names the settings.

A role packet takes its model from the model-role table when it names one of
the table's roles, and names its own model otherwise. `ComposeRole` is
refused `Unheld.{ RoleSelection WorkRole }` when no model holds the role it
names, and `Unrunnable.{ RoleSelection ModelName }` when its surface does not
run the model.
