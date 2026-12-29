# Arc01 · acceptance ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P03-A01-01 | Practical CI slice independently accepted at exact candidate | Walk all Slice01 rows and CDC verification, real checks and inherited blockers | serious | P03-P01/P02 | done | [S01 CDC acceptance](slice01-linux-source-ci/cdc-verification.md) | Accepted bdb2176;501 tests / 95.17%; integration/composition remain open |
| P03-A01-02 | Reviewed changes integrate into release/0.4.x with Paul and platform/quality gates preserved | Walk Slice02 ancestry/diff/consumer checks and source state | serious | P03-P03 | open | | Local only |
| P03-A01-03 | Independent arc composition and retro route all residuals downstream | Sofie verifies exact final state, owner/limits and project/root links | correctness-grade | Framework | open | | No implicit P02/P04/P05 activation |

Current: S01 independently accepted at bdb2176 with 501 tests and 95.17%
included coverage; all three review findings resolved. S02 exact local
integration is open. Rows 02/03 stay open until integrated verification and
separate independent composition; no whole-arc/project acceptance yet.
