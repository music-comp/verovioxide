# Arc01 · acceptance ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P03-A01-01 | Practical CI slice independently accepted at exact candidate | Walk all Slice01 rows and CDC verification, real checks and inherited blockers | serious | P03-P01/P02 | open | | Self-checks are proposed only |
| P03-A01-02 | Reviewed changes integrate into release/0.4.x with Paul and platform/quality gates preserved | Walk Slice02 ancestry/diff/consumer checks and source state | serious | P03-P03 | open | | Local only |
| P03-A01-03 | Independent arc composition and retro route all residuals downstream | Sofie verifies exact final state, owner/limits and project/root links | correctness-grade | Framework | open | | No implicit P02/P04/P05 activation |

Current: S01 correction01 is pending after [CDC review](slice01-linux-source-ci/cdc-verification.md)
of 9280adf. Coverage and non-PR concurrency remain blockers. All arc rows stay
open; reviewed local integration/composition has not occurred.
