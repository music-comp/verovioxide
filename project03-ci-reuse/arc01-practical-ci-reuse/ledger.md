# Arc01 · acceptance ledger

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P03-A01-01 | Practical CI slice independently accepted at exact candidate | Walk all Slice01 rows and CDC verification, real checks and inherited blockers | serious | P03-P01/P02 | done | [S01 CDC acceptance](slice01-linux-source-ci/cdc-verification.md) | Accepted bdb2176;501 tests / 95.17%; integrated and checked |
| P03-A01-02 | Reviewed changes integrate into release/0.4.x with Paul and platform/quality gates preserved | Walk Slice02 ancestry/diff/consumer checks and source state | serious | P03-P03 | done | [S02 CDC verification](slice02-local-integration/cdc-verification.md) | Integrated exact bdb2176, local only |
| P03-A01-03 | Independent arc composition and retro route all residuals downstream | Sofie verifies exact final state, owner/limits and project/root links | correctness-grade | Framework | done | [Closing assembly](closing-report.md), [CDC retrospective](cdc-retrospective.md) | Sofie accepted the combined result at bdb2176 |

Sofie accepted the arc on 2026-12-29; Duncan accepted the scoped Project03
on the same date at bdb2176, after independent composition c9e04ec.
[Operator record](../closing-report.md#operator-acceptance).
