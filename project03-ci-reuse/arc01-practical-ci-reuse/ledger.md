# Arc01 · acceptance ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P03-A01-01 | Practical CI slice independently accepted at exact candidate | Walk all Slice01 rows and CDC verification, real checks and inherited blockers | serious | P03-P01/P02 | done | [S01 CDC acceptance](slice01-linux-source-ci/cdc-verification.md) | Accepted bdb2176;501 tests / 95.17%; integration/composition remain open |
| P03-A01-02 | Reviewed changes integrate into release/0.4.x with Paul and platform/quality gates preserved | Walk Slice02 ancestry/diff/consumer checks and source state | serious | P03-P03 | done | [S02 CDC verification](slice02-local-integration/cdc-verification.md) | Integrated exact bdb2176, local only |
| P03-A01-03 | Independent arc composition and retro route all residuals downstream | Sofie verifies exact final state, owner/limits and project/root links | correctness-grade | Framework | open | [Closing assembly](closing-report.md), [CDC retrospective](cdc-retrospective.md) | Sofie independent composition pending; no future activation |

Current: both slices are independently accepted at integrated bdb2176.
Rows 01/02 are done; row 03 remains OPEN for Sofie's independent composition.
CDC closing assembly/analysis is complete but is not that gate. No arc/project
acceptance or activation of future work follows; Duncan acceptance is pending.
