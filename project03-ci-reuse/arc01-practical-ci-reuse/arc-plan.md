# Arc01 · practical source CI and local integration

Status: closing assembled; both slices accepted, independent composition
pending. Plan v1.1, 2026-12-29. Implement the [project contract](../project-plan.md)
from exact main edadb30, preserve Paul and keep all later projects paused until
their prerequisites. No benchmark, producer rewrite or remote CI execution.

| Slice | Useful result | State and dependency |
| --- | --- | --- |
| [01 · Linux source CI](slice01-linux-source-ci/slice-plan.md) | Practical ccache+rust-cache, real Linux stable/beta/quality/example checks, manual macOS and release/all-features preservation, narrow formatting repair | Closed; CDC accepted bdb2176 after correction02, 501 tests / 95.17% |
| [02 · Local integration](slice02-local-integration/slice-plan.md) | Accepted CI moved into local release/0.4.x, exact-source check/composition and downstream handoff | Closed; exact reviewed bdb2176 integrated locally and CDC accepted; separate arc/project composition remains open |

CC owns implementation/self-checks; CDC independently accepts slices and records
retrospectives; Sofie independently verifies arc/project composition. Slice02
may use fast-forward local integration if history permits, preserving the
reviewed patch and Paul ancestry. It never touches main, hardening's working
gitlink or fork refs. No push/tag/publication. Source/documentation quality gates
remain in the [project ledger](../ledger.md) and [arc ledger](ledger.md).

## Closing assembly and version history

[Arc closing report](closing-report.md) and [CDC retrospective](cdc-retrospective.md)
are assembled. Sofie records independent composition at the actual integrated
source; row 03 stays open. Duncan's project acceptance is separate. No later
project starts from this assembly.

2026-12-29 · v1.1 · S01 strengthened query contracts and corrected PR/numeric
semantics without changing production behavior; S02 integrated the exact tree
and clarified child packet versus later higher-gate ownership. Both children
accepted; assembly replaces the earlier ready/open status, not the independent
composition requirement.
