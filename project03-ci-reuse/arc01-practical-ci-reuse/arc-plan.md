# Arc01 · practical source CI and local integration

Status: active; Slice01 correction02 pending, 2026-12-29. Implement the [project contract](../project-plan.md)
from exact main edadb30, preserve Paul and keep all later projects paused until
their prerequisites. No benchmark, producer rewrite or remote CI execution.

| Slice | Useful result | State and dependency |
| --- | --- | --- |
| [01 · Linux source CI](slice01-linux-source-ci/slice-plan.md) | Practical ccache+rust-cache, real Linux stable/beta/quality/example checks, manual macOS and release/all-features preservation, narrow formatting repair | Source ba2ade reviewed; 501 tests / 95.17%, R01/R02 verified; minimal numeric correction02 remains before acceptance |
| [02 · Local integration](slice02-local-integration/slice-plan.md) | Accepted CI moved into local release/0.4.x, exact-source check/composition and downstream handoff | Planned; requires actual independently accepted Slice01 pin; no separate implementation before that |

CC owns implementation/self-checks; CDC independently accepts slices and records
retrospectives; Sofie independently verifies arc/project composition. Slice02
may use fast-forward local integration if history permits, preserving the
reviewed patch and Paul ancestry. It never touches main, hardening's working
gitlink or fork refs. No push/tag/publication. Source/documentation quality gates
remain in the [project ledger](../ledger.md) and [arc ledger](ledger.md).
