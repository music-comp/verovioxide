# Slice 14 · MIDI files and optional midly integration

**Approved scope · 2026-12-29. Implementation pending.** Duncan accepted
midly behind a Cargo feature for Verovioxide. Project 04 owns the former
Slice 13. Wait for its transfer review, CI reconciliation and the integrated
6.5.0 producer in [Slice 12](../slice12-fork-and-ffi-integration/slice-plan.md).
This slice blocks library integration for 0.4.0. No assignment issued yet.

[Engineering evidence](../../../project04-verovio-rs-comparison/artifacts/midi.md) ·
[Acceptance](ledger.md) · [Arc](../arc-plan.md)

## Design to verify at handoff

* Put the default-off `midly` feature on the safe crate. Use `midly = ["dep:midly"]`
  with an optional 0.5 dependency, default features disabled and std enabled.
  Check the resolved version and Rust 1.85. Document any exposed dependency
  types and their version compatibility. These names are the proposed API.
* Verovio generates the music. Preserve existing base64, file, query and
  MIDI JSON behaviour with either feature selection. Decode once through
  a shared checked route. Expose owned file bytes with no parser required.
  Keep path validation before writing and surface output failures.
* With the feature enabled, allow inspection via a parsed midly Smf borrowing
  the caller's rendered bytes. One possible shape is a small owned byte
  result with `as_bytes()`, `into_bytes()` and gated `parse(&self)`.
  Evaluate against existing RenderOutput conventions before choosing names.
  Keep the borrow independent of Toolkit. Preserve metadata. Avoid a parallel
  parser or event model, permanent allocations and lossy lifetime conversion.
* Document parse errors separately from rendering, decoding and I/O errors.
  Test strict parsing in an isolated consumer. Feature unification can change
  midly's strictness, so verify the ordinary consumer separately and avoid
  changing export semantics when the optional dependency is present.
* No device I/O, live scheduling, synthesis or track editor in this scope.
  Project 05 conversion and bundles must still work without enabling midly.

Luna proposes evidence on the implementation branch and in this slice.
Sol independently verifies the slice. Sofie checks composition including
the packaged feature and CI before library integration. Retain all project
commit attribution, source isolation, release and publication boundaries.
