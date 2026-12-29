# Slice01 · acceptance ledger

Current: all eight rows independently accepted at
bdb2176b7dd11317de024bc142845fb9e37c0008; see [CDC verification](cdc-verification.md).
Historical proposed/correction notes below remain preserved. No merge yet.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P03-A01-S01-01 | Exact isolated branch baseline preserves Paul and all other work | Check release/0.4.x/feature ancestry at edadb30, native pin/status and named mutations | serious | Duncan branch direction | done | [Validation](artifacts/validation.md) | No reset/main/hardening mutation |
| P03-A01-S01-02 | Linux stable/beta keep substantive test, Clippy/fmt/docs and real example coverage | Walk actual selected commands/features/populations and local results | serious | Preserve quality; reduce duplicate work | done | [CDC acceptance](cdc-verification.md) | R03 resolved; exact numeric values/cardinality and both encodings checked. |
| P03-A01-S01-03 | Real native compilation uses safe content-checked compiler reuse | Verify CC/CXX ccache invocation, native/recipe/toolchain/target cache identity and no unkeyed archive/prebuilt shortcut | serious | Practical ccache mandate | done | [Validation](artifacts/validation.md) | No cache redesign/timing study |
| P03-A01-S01-04 | Trigger/concurrency/platform changes preserve release obligations | Inspect PR cancellation, branch routing, manual macOS, real all-features and unchanged release matrix | serious | Duncan platform direction | done | [Correction01](artifacts/validation-iteration01.md) | R02: PR ref groups; non-PR run IDs unique. Manual/release matrix preserved. |
| P03-A01-S01-05 | Narrow formatting fix preserves contributor API/test | Inspect options.rs diff/Paul ancestry and actual rustfmt result | correctness-grade | Existing CI failure | done | [Validation](artifacts/validation.md) | No behavior changes |
| P03-A01-S01-06 | Root checks and workflow correctness have truthful evidence | Make format/lint/test/coverage >=95%, actionlint and actual recipe/example checks; record any inherited blocker | serious | AGENTS | done | [Correction01](artifacts/validation-iteration01.md) | R01: 95.17% included lines after meaningful public query tests. |
| P03-A01-S01-07 | Shipped instructions and future hardening reconciliation remain accurate | Document manual/release effects, baseline features/MSRV, cache boundaries and P02 handoff | correctness-grade | Delivery contract | done | [Validation](artifacts/validation.md) | Badge/CLI are other projects |
| P03-A01-S01-08 | Independent review packet retains exact source and action boundaries | Scoped source/planning commits, both trailers, checks/limits, proposed close and clean handoff | correctness-grade | Framework | done | [Validation](artifacts/validation.md) | No remote action/merge yet |

CDC attempt01 at 9280adf is not accepted. [Iteration01](cc-prompt-iteration01.md)
addresses R01 coverage and R02 concurrency. Other proposed rows have bounded
verification in [CDC review](cdc-verification.md); correction and all eight rows
return for independent review before any merge or downstream activation.

Correction01 proposes R01/R02 resolved at source `ba2ade87829acc39942066742986dc1babd3ef9d`.
All rows await CDC acceptance. No integration has occurred.

Current correction01 review: R01/R02 are verified at full source
ba2ade87829acc39942066742986dc1babd3ef9d, including fresh 501 tests and 95.17%.
R03 blocks acceptance until [iteration02](cc-prompt-iteration02.md) normalizes
only the numeric query assertions. No S02/local merge or downstream activation.

Correction02 proposes R03 resolved at source
`bdb2176b7dd11317de024bc142845fb9e37c0008`. Rows 04 and 06 remain
proposed-done pending CDC review of the numeric representation fix.
See [correction02](artifacts/validation-iteration02.md). No integration occurred.

Final: correction02 independently accepted; R01/R02/R03 resolved,501 tests and
95.17% included coverage freshly reproduced. [Retrospective](cdc-retrospective.md).
S02/local integration and independent higher-scale composition remain open.
