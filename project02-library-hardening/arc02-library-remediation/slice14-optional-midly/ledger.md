# Slice 14 · acceptance ledger

Approved scope is distinct from completion. All delivery checks remain open.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P02-A02-S14-01 | midly is optional and usable in the published safe API | Compare normal dependency graphs and clean outside consumers for default, no defaults, midly alone and combined features. Verify packaged manifest, docs, MSRV and disabled API absence. | serious | Duncan · P02-P07 | open | | Inspect normal edges separately from dev dependencies and lockfiles. |
| P02-A02-S14-02 | Bytes, base64 and binary files agree | Render real MEI. Compare bytes across routes and feature states, including failure on missing score, malformed transport and unwritable destination. Check unaffected MIDI JSON and timing. | serious | P02-A02-06 | open | | Preserve existing return types. Verify opaque export performs no MIDI inspection in either build. |
| P02-A02-S14-03 | Parsed events borrow owned bytes and describe the score | Read after Toolkit drop. Use midly types and APIs directly. Verify pitches, repeated C5, timing, releases, metadata and parse errors. Use independent strict controls on truncated data and reject a wrong-note control by content. | serious | Project 04 MIDI evidence | open | | Inspect source and tests for any remaining bespoke MIDI checks or models. |
| P02-A02-S14-04 | Required checks and package guarantees hold | Run normal project checks, coverage and enabled tests. Review docs, CI, public dependency compatibility, release instructions and package consumer with CDC. | correctness-grade | P02-P03/P04 | open | | Record exact pins and limitations. |

Transfer evidence · [T02](../../../project04-verovio-rs-comparison/arc02-comparison-and-transfer/slice01-engineering-comparison-and-transfer/artifacts/comparison-and-transfer.md).
Rows 01–04 remain open. The feature graph, opaque byte equality, strict
negative and musical event oracles remain independent checks.
