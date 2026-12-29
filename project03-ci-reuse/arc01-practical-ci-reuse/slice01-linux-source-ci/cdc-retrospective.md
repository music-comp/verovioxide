# CDC retrospective · Project03 Slice01 · 2026-12-29

Sol accepts source bdb2176b7dd11317de024bc142845fb9e37c0008 after the
[three preserved review attempts](cdc-verification.md). The CI work keeps
useful checks while compiler-object reuse handles repeated native compilation;
local observations do not promise hosted speed or runner availability.

A successful Make exit hid the inherited coverage shortfall. The appropriate
repair was not more synthetic branches: known-ID public query tests replaced
conditional paths that never reached their assertions. They now check page,
attributes, timing, MIDI and error contracts and cover the missed dispatches.
Keeping the population/exclusions fixed makes the 95.17% result interpretable.

The concurrency review needed the distinction between running and pending
cancellation. A false cancel-in-progress condition does not preserve every
pending push in one group; PR refs and distinct non-PR run IDs express the
actual policy without a new queue mechanism.

Cross-engine numeric JSON is an independent contract detail. An integer and a
decimal can encode the same millisecond value while serde_json::Value equality
differs. Comparing typed numeric values, complete arrays and exact cardinality
preserves the musical observation without freezing a serializer's spelling.
Related MIDI scalars were reviewed together to avoid another analogous pass.

The correction scope stayed test-only; no producer, dependency, native or
engine behavior change was imported from prior hardening. Existing evidence
was reused only for unchanged inputs, with fresh tests/coverage where changed.
S02 should prove exact tree/ancestry and run useful path checks, while separate
higher-scale composition preserves the project gate. No framework change or
additional timing investigation is proposed.
