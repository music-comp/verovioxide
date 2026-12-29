# Verovioxide · 0.4.0 work order

Planning lives on the orphan `planning` branch. Never merge it into the code.
Read [AGENTS.md](AGENTS.md) and the owning plan and ledger at each handoff.
[Project 01](project01-verovioxide/project-plan.md) is the historical import.

Duncan uses `release/<Major>.<Minor>.x`. The integration branch for this cycle
is **`release/0.4.x`**, checked out at `.worktrees/release-0.4.x` and based on
`origin/main` at `edadb30`. Preserve Paul Schuegraf's commit and credit.
All four active projects are planned. Project03 S01/S02 are independently
accepted and locally integrated at bdb2176. Closing reports/CDC analyses are
assembled; Sofie composition and Duncan final acceptance remain pending.
No future work is activated by this packet.

| Order | Project and current state | Result needed to advance |
| --- | --- | --- |
| 1 | [03 · CI reuse](project03-ci-reuse/project-plan.md) · closing assembly awaiting independent review | Reviewed CI is locally integrated. [Closing assembly](project03-ci-reuse/closing-report.md) awaits Sofie independent composition and Duncan acceptance; no next-stage dispatch here. |
| 2 | [04 · verovio-rs comparison](project04-verovio-rs-comparison/project-plan.md) · paused | [Resume the audit](project04-verovio-rs-comparison/arc01-comparative-audit/slice01-full-audit/artifacts/resume.md). Compare features, capabilities, quality and engineering. Integrate adopted recommendations into the Project 02 plans. |
| 3 | [02 · Library](project02-library-hardening/project-plan.md) · paused before S12 integration | Reconcile CI and the fork, apply accepted improvements, add the supported Verovio version badge, complete the library gates and merge `hardening/0.4.0` into `release/0.4.x`. |
| 4 | [05 · vvoxide](project05-vvoxide-cli/project-plan.md) · planned | Build the [CLI and migrate the examples](project05-vvoxide-cli/artifacts/commands.md). Review, verify installation and merge `feature/vvoxide-cli` into `release/0.4.x`. |
| 5 | [02 · Release preparation](project02-library-hardening/arc03-local-release-preparation/arc-plan.md) · blocked | Resolve remaining blockers, bump, validate all four crates together and prepare release notes, assets, tag and publication instructions locally. |

Sofie coordinates the work and independent composition checks. Duncan retains
final project acceptance and publication. Local integration does not authorise
any remote push, issue, PR, tag, release, workflow dispatch or registry write.
