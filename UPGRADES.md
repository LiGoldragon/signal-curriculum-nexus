# Upgrades

## 0.17.1 — the docs tell the Signal 18 account

The README, the `src/lib.rs` comment, the `ethos/signal.ethos` header comment
and `tests/contracted.rs` still said `Input` implements `signal::Contracted`
with the Ethos as its `CONTRACT_SOURCE`, greeting with the file's digest. That
went with 0.17.0. They now say what holds at signal 18: every generated type
bears `::signal::Contracted` with its own `CONTRACT_DIGEST`, and the greeting
is `::signal::Greeting` on `Input`, `Input`'s digest composed with `Output`'s.

Nothing breaks and no type changes. The greeting is unchanged,
`-1305716095855699233` before and after; `tests/contracted.rs` now pins it.
Pins are unchanged. No action to upgrade.

## 0.17.0 — the 3cah line on Signal 18.0.0 (S18) and Ethos Zero 52.0.1 (E)

This is the 3cah line (branch `3cah-0c7a93`: the ModuleKind names in signal
markdown, the text test, the missing system module fault) repinned on E and
S18. The main-line 0.16.0 (`b9358f5`) is superseded by this release and
should not be pinned; take 0.17.0.

The contract takes signal 18.0.0 (1ba7c85), nexus 0.18.0 (b066d9d) for
`Unobserved`, translator 0.14.0 (6c878ba) as `shared-translator`,
translator-contract 0.7.0 (ff0629a), datom-codec 0.41.0 (f95ddde) and the
generator ethos-zero 52.0.1 (ffd49c2); protos stays at 0.37.0 (e1d7e966).
`src/generated/signal.rs` is regenerated at ethos-zero 52.0.1 from this
line's own `ethos/signal.ethos`: every generated type now bears
`::signal::Contracted`, and `Input` bears `::signal::Greeting`.

- **Breaking, on the wire:** the greeting changes, `2904650885236034063`
  (0.16.0 on this line, Signal 13) to `-1305716095855699233` (this release).
  Use the client built with the daemon.
- **Breaking, in Rust:** the hand-written `impl signal::Contracted for Input`
  is gone, since the generated impl replaces it; so are
  `Input::CONTRACT_SOURCE` and `Input::contract_digest()`. The greeting is
  `<Input as signal::Greeting>::GREETING`, and the authored source is still
  `ETHOS`. `Input` and `Output` each bear their own `CONTRACT_DIGEST`.
- `build.rs` compares `generated.rust`, which ethos-zero's `generate()` returns
  since 41.
- No type changes shape; the archive layout is unchanged.

To upgrade: repin this contract with signal 18.0.0, nexus b066d9d and
translator 6c878ba / ff0629a together, read the greeting through `Greeting`,
and take the daemon and its clients from this release.

## 0.15.1 — dependency revision

The public contract takes `Unobserved` from nexus `aaf1949` and the
translation traits from translator `86999b7`, so it uses the same Rust
types as Curriculum 0.4.3. The Ethos source, Signal greeting and archive
layout are unchanged.

## 0.15.0 a role packet its model-role table cannot place

`Refusal` gains two variants after `UnknownRole`, so a reply's archive
moves and both sides take 0.15.0 together:

- `Unheld.{ RoleSelection WorkRole }`: the packet names a role of the
  model-role table (vision:model-roles:0) that no model holds, or the table
  cannot be read.
- `Unrunnable.{ RoleSelection ModelName }`: the model the packet's role or
  its own declaration names is one its surface does not run, or one with no
  model id.

`ModelName` and `WorkRole` are plain names, so a model or a role added to
the table is data. Every other type keeps its shape.

## 0.14.0 the one codec, and nothing the serving Nexus now answers

The contract moves to the codec every crate of Flow 58d9a7a takes: signal
13.0.0 (5864ab82), datom-codec 0.40.0 (740e59ca), protos 0.37.0 (e1d7e966)
and the generator ethos-zero 36.0.0 (e6081fcc). `ethos/signal.ethos` is
ported whole to its syntax, `⟦ T ⟧` where it wrote `Vector<T>`, and
`src/generated/signal.rs` is regenerated with it: the generated Rust names
`alloc::` and `core::` paths, derives `Compositional` where it derived
`Composing`, and keeps every other type's shape. `Input` implements
`signal::Contracted` with the authored source as its `CONTRACT_SOURCE`,
exposed as `ETHOS`, so a connection greets with the contract's digest. The
`datom` feature now also turns on `signal/datom`.

The `translating` feature is new: under it `Input` implements
`translator_contract::Enveloping` (translator 08f3f45; the Caller is
translator 834a40c's) and `Output` implements `Answered`, each carrying the
value as it is, so the shared translator adapter serves Curriculum's text.

Removed:

- The whole CST1 graph: `MatchedInput`, `MatchedOutput`, `StartupRefusal`,
  `SelectorRefusal`, `SelectorStanding` and `SelectorResolution`;
  `src/matched.rs` with its `OFFER`, `CONTRACT_SOURCE`, `FRAME_LIMIT` and
  `FrameLength`; and `ethos/cst1.offer`. The serving Nexus greets by the
  contract digest, so no offer is needed and no second socket. The ordinary
  `ComposeMatchedStartup`, with its selection, composition, mappings,
  provenance and rendering types, stays.
- `Setting`, with `RegistryFailure::Unset` and `RegistryFailure::Unsupported`:
  the settings are the meta contract's, and a request names none.
- `Refusal::Undecodable`: the serving Nexus answers a frame that does not
  restore itself (nexus 2cfaf66, `ExchangeFault::UnreadableQuery`), so
  Curriculum never sees one.
- `Refusal::MemoryUnavailable`: the new Curriculum has no memory actor that
  can be unavailable.

Added: `RegistryFailure::RolesUndeclared`, the answer to `ComposeRole` when no
roles file is set. `SourceFault::RefreshUnobserved`, right after
`RefreshUnstartable`, carries the shared library's `nexus::Unobserved` whole
(nexus 2cfaf66, imported as `[ :nexus:[ Unobserved ] ]`): the refresh is an
emission Curriculum's translator makes, and an emission that went unobserved
is neither a failed nor an unstarted refresh. The `datom` feature also turns
on `nexus/datom`. `RegistryFailure` is `InvalidRoles`, `Unreadable`,
`RolesUndeclared`; `Refusal` is `RegistryUnavailable`, `InvalidRequest`,
`UnknownModule`, `UnknownRole`, `RecordMissing`, `SourceIntegrity`.

The archive of `Refusal` and `RegistryFailure` changes, since variants leave
and join. Callers move with Curriculum 0.4.0 and a Flow after 0.99, together:
bare frames have no negotiation and must not be decoded across these
revisions.

## 0.13.0 typed refusals

The ordinary `Rejected` stays at output position 7 but carries a `Refusal`,
not a string. The CST1 startup and selector refusals also carry typed
causes. Its offer keeps the CST1 greeting and identifies the new contract.
Switch the ordinary server and clients together: bare frames have no
negotiation and must not be decoded across these revisions.

## 0.12.6 formatted

0.12.5's nesting is formatted as rustfmt writes it, so the gate's `fmt` check
passes. Nothing else changes.

## 0.12.5 a module's own headings stand under its opening

`markdown::ModuleBody` and its `Nested` trait push a module's own
headings down together, so that the shallowest stands at level three, under
the module's title at level one and its description at level two, as
vision:curriculum:0 inserts a module in a prompt; fenced code is left as
written. The opening now parts the title from the description with a blank
line, as that module's example does. The wire, the archive and the offer are
unchanged from 0.12.4; a producer that frames a segment with these takes a
new segment hash, which its provenance already carries.

## 0.12.4 the offer fences the current contract

`ethos/cst1.offer` fenced the contract of 0.12.0 and 0.12.1: 0.12.2 and 0.12.3 changed
`ethos/signal.ethos` and left the offer's digest behind. The offer is now
the SHA-256 of the current contract, and `tests/matched.rs` proves it, so
a CST1 peer on 0.12.0 to 0.12.3 is refused by a 0.12.4 peer. The rkyv
archive is unchanged from 0.12.3.

## 0.12.3 faculty callers

Startup and role caller lists carry the faculty's two words, such as
`{ Design System }`, without the model. This changes the archived
caller payload; switch Curriculum and its Flow client together.

## 0.1.0

The contract moves out of the Curriculum crate, and out of Flow's copy of
it, into this repository. Curriculum's `Query` and `Outcome` are `Input` and
`Output`; every variant, payload and position is unchanged, and the frames
are byte for byte those Curriculum already speaks (`tests/published.rs`).
Two outputs are named in the past tense of their inputs: `ResolvedSkills`
is `SkillsResolved` and `ResolvedSources` is `SourcesResolved`. They keep
their positions, so their rkyv bytes are unchanged and only their datom text
changes.

Curriculum's own file formats, its module declarations, roles and workspace
projection, stay in Curriculum and import these types.

## 0.2.0 typed identity wire break

Module identities now cross the wire as `{ Spirit subject Single.0 }` or
`{ Spirit subject Span.{ 0 1 } }`, with typed registry kinds and versions.
The 0.1.0 archive frames are historical. The 0.2.0 reader and writer use matched contract versions; rkyv enum layout provides no reliable guarantee that a reader rejects every frame from an older contract.

## 0.3.0 notion modules

ModuleKind appends Notion after Raw. Existing kind positions stay unchanged; peers must use this matched contract to exchange the new kind. Notion retains its own identity and source path and is composed with knowledge-side modules.

## 0.6.0 explicit module versions

This contract starts from the typed revision containing both Notion and State
(`0712f352`). An explicit module version travels as `Triple.{ 2 3 5 }`.
`Single.2` and `Span.{ 2 3 }` keep their Datom spelling and meaning.
Module number validation and binding belong to the consumer.

An archived `Versions` now holds a larger payload. Match the exact Signal
revision on both peers; an archive from another cohort may be refused or may
decode as a different value. Old textual forms do not imply cross-cohort
rkyv compatibility.

## 0.7.0 module references

Module-bearing requests now take `ModuleReference`, including the system and
user module vectors in ComposeStartup. `Single.2` in a request selects the
newest concrete version under 2 and includes the original containing spans.
`Pair.{ 2 3 }` selects the newest concrete version under 2.3, without spans.
`Triple.{ 2 3 5 }` selects exactly 2.3.5, without spans. Explicit legacy
`Span` requests are unchanged.

Results and declarations continue to use `ModuleIdentity`. They do not admit
`Pair`. `Single.2` in a result names the actual legacy declaration, 2.0.0.
Even an older request that decodes with identical bytes may select a different
module in the new cohort; use the same exact contract on both peers.

## 0.8.0 no-span contract

The concrete identity contains `Number.{ Version Subversion Revision }` (three
integers). `Single.V` and `Pair.{ V S }` request the newest point within their
numeric prefix; `Exact.{ V S R }` requests just that point. `Span`, `All` and the
former `Triple` request are not accepted. Reply identities contain the three
numbers directly; they never contain a reference selector.

This is a new binary cohort. Do not send previous archives to its socket or
rely on byte validation to distinguish cohorts. There is no negotiation and
the wire does not read or migrate any stored Flow history.

## 0.9.0 Markdown composition

Startup and role-context modules carry the exact UTF-8 byte length and
SHA-256 of their Markdown segment. The segment begins with its authored
module name as an H1, optionally has an H2 for the verified description,
then a blank line and the target-rendered body. The list opening and
inter-module separators are outside the segment. The role description is
still separate and is identified as such in its provenance. The existing
source, body and rendered interior digests keep their meanings.

Run only a matched producer and consumer on a separate endpoint; archive
validation is not version negotiation. This does not read or migrate Flow
history and does not change module selection.

## 0.11.0 three-number module titles

A module segment's H1 title holds its three numbers, `# { Vision example 2.3.5 }`,
whichever spelling its source basename has: a legacy `2.md` is titled
`# { Vision example 2.0.0 }`, and no `Number.{ … }` wrapper appears in a title.
The module ID, the H2 description, the separators and the body are unchanged.
Every segment's bytes, and so its length and digest, change with its title:
run only a matched producer and consumer.

## 0.12.0 matched startup on the ordinary wire

`Input` gains `ComposeMatchedStartup(MatchedStartupSelection)` at position 6,
after `ComposeRole`, and `Output` gains its answer,
`MatchedStartupComposed(MatchedStartupComposition)`, at position 6. `Rejected`
stays the refusal any input may be answered with, past the last input, and so
moves from position 6 to position 7. The typed selectors, parts, digests and
provenance are unchanged; the CST1 types are unchanged.

The ordinary frame carries no greeting and no version: a peer of another
cohort is not told apart. Inputs 0 to 5 archive as before, but an older reader
fails validation on input 6, and a `Rejected` from either side is read by a
peer of the other cohort as an invalid tag or as a different value. Run only a
matched producer and consumer. `Answering` gains `compose_matched_startup`, so
every Nexus implementing it must add that capability to build.

The CST1 offer is the SHA-256 of `ethos/signal.ethos`, and so changes with this
contract.

## 0.15.2: flat module provenance

The shared Markdown name reader accepts the canonical
`kind:topic:V.S.R.md` at a source root as well as historical nested paths.
The filename must name the same concrete identity as the provenance.
Rendered headings, the Signal schema, and the wire greeting do not change.

## 0.16.0: module kinds as names

ModuleKind is the authored kind name, a string, checked by Curriculum
against the kind table it is configured with; no enum of kinds is left
in the contract. Existing Datom names remain unchanged. Rebuild binary
peers with this contract together; the archived enum and string are not
interchangeable.

`RequestFault.NoSpiritOrIntent` becomes `RequestFault.NoSystemModule`:
a startup is refused when none of its modules is placed in the system
prompt, whichever kinds the table places there. Its discriminant is
unchanged; a client matching the Datom name matches the new one.

The 0.15.3 build of branch 3cah-0c7a93 carried the first paragraph alone
and was never released.
