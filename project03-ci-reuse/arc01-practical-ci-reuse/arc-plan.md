# Arc01 · practical source CI and local integration

Status: active; Slice01 accepted, Slice02 ready, 2026-12-29. Implement the [project contract](../project-plan.md)
from exact main edadb30, preserve Paul and keep all later projects paused until
their prerequisites. No benchmark, producer rewrite or remote CI execution.

| Slice | Useful result | State and dependency |
| --- | --- | --- |
| [01 · Linux source CI](slice01-linux-source-ci/slice-plan.md) | Practical ccache+rust-cache, real Linux stable/beta/quality/example checks, manual macOS and release/all-features preservation, narrow formatting repair | Closed; CDC accepted bdb2176 after correction02, 501 tests / 95.17% |
| [02 · Local integration](slice02-local-integration/slice-plan.md) | Accepted CI moved into local release/0.4.x, exact-source check/composition and downstream handoff | Open; accepted bdb2176 to unchanged release edadb30, exact prompt ready; later independent composition remains open |

CC owns implementation/self-checks; CDC independently accepts slices and records
retrospectives; Sofie independently verifies arc/project composition. Slice02
may use fast-forward local integration if history permits, preserving the
reviewed patch and Paul ancestry. It never touches main, hardening's working
gitlink or fork refs. No push/tag/publication. Source/documentation quality gates
remain in the [project ledger](../ledger.md) and [arc ledger](ledger.md).
