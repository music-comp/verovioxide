# Slice 14 · MIDI files and optional midly integration

**Approved scope · 2026-12-29. Implementation pending.** Duncan accepted
midly behind a Cargo feature for Verovioxide. Project 04 owns the former
Slice 13. Wait for its transfer review, CI reconciliation and the integrated
6.5.0 producer in [Slice 12](../slice12-fork-and-ffi-integration/slice-plan.md).
This slice blocks library integration for 0.4.0. No assignment issued yet.

[Engineering evidence](../../../project04-verovio-rs-comparison/artifacts/midi.md) ·
[Acceptance](ledger.md) · [Arc](../arc-plan.md)

## Confirmed division of responsibility

Duncan chose “Keep native export available. Use midly for all Rust-side MIDI
interpretation.” This covers the library, the CLI and tests.

* Verovio generates the file. Every build keeps the native outputs including
  base64, file export, MIDI JSON and element queries. Rust handles base64
  decoding, ordinary byte buffers and checked writes. Keep path validation,
  native render failures, decoding errors and write errors. Remove the
  hand-written MThd check at ae19c51 toolkit.rs:2119. Document that opaque
  export carries no file-validation guarantee. Never parse and re-encode a
  native export just because the feature is enabled.
* Use midly directly for all Rust MIDI file or event interpretation. No local
  signature checks, chunk parser, event model, codec, editor or wrapper type.
  Replace signature-only integration checks with byte equality for transport
  and midly checks for musical content. Preserve negative cases.

## Proposed API and checks

* Put the default-off `midly` feature on the safe crate. Use `midly = ["dep:midly"]`
  with an optional 0.5 dependency, default features disabled and std enabled.
  Check the resolved version and Rust 1.85. Document public version coupling.
* Expose owned bytes as a standard `Vec<u8>` through a shared decode route.
  Prefer a feature-gated re-export of midly and a tested example using
  `midly::Smf::parse(&bytes)` and its event types and errors directly.
  The caller owns the bytes. Borrow from those bytes independently of Toolkit.
  Preserve metadata without permanent allocations or lossy lifetime conversion.
* Document parse errors separately from rendering, decoding and I/O errors.
  Test strict parsing in an isolated consumer. Feature unification can change
  midly's strictness, so verify the ordinary consumer separately and avoid
  changing export semantics when the optional dependency is present.
* Synthesis output is excluded from both library and CLI, not deferred.
  Device I/O, live scheduling and track editing are outside this approved scope.
  Project 05 conversion and bundles must still work without enabling midly.

Luna proposes evidence on the implementation branch and in this slice.
Sol independently verifies the slice. Sofie checks composition including
the packaged feature and CI before library integration. Retain all project
commit attribution, source isolation, release and publication boundaries.

## Project04 transfer

[T02](../../../project04-verovio-rs-comparison/arc02-comparison-and-transfer/slice01-engineering-comparison-and-transfer/artifacts/comparison-and-transfer.md) reinforces the approved P02-P07 scope.
Keep native MIDI export, JSON and timing available without midly. Parse only
for Rust interpretation with the optional dependency. Duncan excludes
synthesis output from the library and CLI. Live MIDI ports are a separate
unapproved capability. No second codec or editor is planned. S14 remains
pending after S12.
