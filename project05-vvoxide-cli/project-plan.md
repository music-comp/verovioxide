# Project 05 · vvoxide for composers, reviewers and publishers

**Planned. Blocks 0.4.0 release preparation.** Start from the local `release/0.4.x` tip
only after [Project 02 library work](../project02-library-hardening/project-plan.md)
is reviewed and merged there, including the engine badge and the adopted
[Project 04](../project04-verovio-rs-comparison/project-plan.md) recommendations.
[Command design and examples](artifacts/commands.md) · [Acceptance criteria](ledger.md).

Deliver `crates/verovioxide-cli` with package name `verovioxide-cli`, binary
`vvoxide` and one dependency path through the safe Rust library. Use a dedicated
`feature/vvoxide-cli` worktree. The first usable increment is rendering one
MusicXML file with `./bin/vvoxide` after `make build`. Finish the user examples,
CLI tests, packaging and local integration before handing the four-crate candidate
back to Project 02. Existing library developer examples and meaningful API
tests remain available. No new notation engine or network service is needed.

| Order | Deliverable on the feature branch | Dependency |
| --- | --- | --- |
| [01 · Build and engraving](arc01-build-and-render/arc-plan.md) | Workspace binary, Make installation, page rendering, fonts, options and resource paths. | Reviewed post-library `release/0.4.x`, working safe Toolkit and CI. |
| [02 · Score workflows](arc02-score-workflows/arc-plan.md) | Conversion, score checks and queries, publisher bundle. | Working CLI input and output conventions. |
| [03 · Documentation and integration](arc03-delivery/arc-plan.md) | All shell examples, CI smoke, package/install proof, reviewed merge to release/0.4.x and release handoff. | Both command arcs and accepted library contract. |

Command names are planned defaults. Recheck actual supported formats and
features against the merged library, and document any changed design before
dispatch. Plan each executable slice against that actual base. Keep the shared
version bump and release notes under Project 02 after integration.

## Authority and handoff

Duncan selected Autonomous Mode. Sol 6.1 High is CDC for planning and independent
slice review. Luna 6 High is CC for execution and self-checks. Sofie oversees
handoffs and independently verifies composition. Duncan retains final project
acceptance and publication. The names record the requested configuration.
Check branch and ownership at every handoff. Preserve prompts and provenance.
Every authored commit carries both trailers in AGENTS.md. No pushes, tags,
public issues, PRs, releases or registry writes under this plan.

## Version history

2026-12-29 · v1.0 · Duncan requested a new CLI crate, Make-installed binary,
workflow-oriented commands and migration of every runnable example.

2026-12-29 · v1.1 · [P04 T02/T03/T05/T06/T07](../project04-verovio-rs-comparison/arc02-comparison-and-transfer/slice01-engineering-comparison-and-transfer/artifacts/comparison-and-transfer.md)
reinforces safe API orchestration, native MIDI conversion and actual example
checks. Duncan excludes synthesis output from vvoxide and Verovioxide.
This is a firm product boundary, not a deferred feature.
Live MIDI ports are a separate unapproved capability. P05 still waits for
reviewed library integration into release/0.4.x.
