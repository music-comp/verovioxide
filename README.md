# Verovioxide planning · current routing

Updated 2026-12-29. Planning only; never merge this orphan branch into source.
Read AGENTS.md and each owning plan/ledger before execution. All Project02–05
plans must be installed before implementation. Duncan resolved the branch convention: release/<Major>.<Minor>.x, here
release/0.4.x in .worktrees/release-0.4.x. No implementation/dispatch until all
Project02–05 plans are installed and ownership is handed over.
Main and every existing implementation/fork checkout remain protected.

| Project | Purpose and current route | Source/integration dependency |
| --- | --- | --- |
| [01 · Historical import](project01-verovioxide/project-plan.md) | Preserved prior records, no new authority | No execution |
| [02 · Library hardening](project02-library-hardening/project-plan.md) | Existing accepted increments retained; S12 and release work paused, comparison moved out to Project04 | Resume only after reviewed CI is locally integrated, comparison completes and accepted recommendations are assessed/integrated; merge accepted library before CLI |
| [03 · CI reuse](project03-ci-reuse/project-plan.md) | Practical ccache+rust-cache/source CI; first implementation project once all planning is installed | feature/ci-reuse off the chosen release branch rooted at exact origin/main edadb30; reviewed CI integrates first |
| [04 · verovio-rs comparison](project04-verovio-rs-comparison/project-plan.md) | Independent full audit, moved from old P02S13; detailed plans/files installed by Sofie | After CI integration; diagnose immutable product, then disposition recommendations for P02 |
| [05 · vvoxide CLI](project05-vvoxide-cli/project-plan.md) | CLI plus all examples/install/Make; detailed plan installed by Sofie | feature/vvoxide-cli from accepted library integration, then merge locally into release branch |

Do not create a literal 0.4.x branch. No branch was created by this planning
pass. Preserve Paul Schuegraf's
origin/main edadb30 contribution and credit throughout local integration.

Project02 [Arc03](project02-library-hardening/arc03-local-release-preparation/arc-plan.md)
waits for ALL projects/blockers and four crates on the integrated release branch.
Only then local versions/packages/notes/assets/tag readiness/crates.io preparation
advance. No push, remote workflow action, upload, tag creation or publication.
Sofie owns installation of Project04/05; their links are routing targets pending
that handoff, not acceptance or implementation authority. Native 6.5.0 badge
consistency is Project02; CLI/examples/install/Make are Project05.
