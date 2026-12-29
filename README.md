# Verovioxide · 0.4.0 work order

Planning lives on the orphan `planning` branch. Never merge it into the code.
Read [AGENTS.md](AGENTS.md) and the owning plan and ledger at each handoff.
[Project 01](project01-verovioxide/project-plan.md) is the historical import.

Duncan uses `release/<Major>.<Minor>.x`. The integration branch for this cycle
is **`release/0.4.x`**, checked out at `.worktrees/release-0.4.x` and based on
`origin/main` at `edadb30`. Preserve Paul Schuegraf's commit and credit.
All four projects are planned. Duncan accepted Project03 on 2026-12-29 at
local release bdb2176b7dd11317de024bc142845fb9e37c0008 after independent
composition c9e04ec. P04 Arc01 continuation is authorized; dispatch is held
while Sofie aligns its comparison design/parents with the new priority:
capabilities, API design and code organisation before user perspective.
No audit, build, source or remote work starts in this planning handoff.

| Order | Project and current state | Result needed to advance |
| --- | --- | --- |
| 1 | [03 · CI reuse](project03-ci-reuse/project-plan.md) · accepted 2026-12-29 | [Accepted local CI scope and limits](project03-ci-reuse/closing-report.md#operator-acceptance), exact source bdb2176; no publication. |
| 2 | [04 · verovio-rs comparison](project04-verovio-rs-comparison/project-plan.md) · Arc01 authorized, dispatch held | [Continuation draft](project04-verovio-rs-comparison/arc01-comparative-audit/slice01-full-audit/cc-prompt-iteration01.md) retains the full audit, prioritizing API/capability/structural engineering. Sofie aligns parents before dispatch. Arc02 comparison/transfer follows accepted diagnosis; P02 remains paused. |
| 3 | [02 · Library](project02-library-hardening/project-plan.md) · paused before S12 integration | Reconcile CI and the fork, apply accepted improvements, add the supported Verovio version badge, complete the library gates and merge `hardening/0.4.0` into `release/0.4.x`. |
| 4 | [05 · vvoxide](project05-vvoxide-cli/project-plan.md) · planned | Build the [CLI and migrate the examples](project05-vvoxide-cli/artifacts/commands.md). Review, verify installation and merge `feature/vvoxide-cli` into `release/0.4.x`. |
| 5 | [02 · Release preparation](project02-library-hardening/arc03-local-release-preparation/arc-plan.md) · blocked | Resolve remaining blockers, bump, validate all four crates together and prepare release notes, assets, tag and publication instructions locally. |

Sofie coordinates the work and independent composition checks. Duncan retains
final project acceptance and publication. Local integration does not authorise
any remote push, issue, PR, tag, release, workflow dispatch or registry write.
