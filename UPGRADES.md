# Upgrades

## 0.3.4 codec pins

The optional datom-codec and protos dependencies move to the revisions
Flow builds with, datom-codec 8c83c8e and protos 88d3cdb, as 0.3.1 on the
0.3 branch already had. The archive is unchanged.

## 0.3.3 faculty callers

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
