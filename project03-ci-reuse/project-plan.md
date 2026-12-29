---
project: project03-ci-reuse
status: accepted
depends-on: ["origin/main edadb30 and complete Project02–05 planning"]
blocks: []
related: ["project02-library-hardening", "project04-verovio-rs-comparison", "project05-vvoxide-cli"]
---

# Project03 · practical CI reuse

Plan v1.3, 2026-12-29. Duncan chose a small local CI project before comparison,
library integration and CLI work. Keep real tests, Clippy, formatting, docs
and a rendered example while reducing duplicated native compilation and
removing hosted macOS capacity from routine PR completion. No timing study.
All Project02–05 plans are prepared before implementation starts; Sofie owns
Project 04 and 05 plans, now installed. Out-of-order execution stays paused.

Current: accepted by Duncan on 2026-12-29 at local release/0.4.x
bdb2176b7dd11317de024bc142845fb9e37c0008, after Sofie's independent composition
c9e04ec. [Acceptance and bounded scope](closing-report.md#operator-acceptance).
P04 Arc01 is authorized next, with dispatch held while Sofie revises its
structural/API-focused parent design. P02, later comparison/transfer execution
and CLI/release work remain behind their recorded gates.

## Source, delivery and authority

At intake there was no local release/0.4.x. Duncan resolved the convention as
`release/<Major>.<Minor>.x`, with .worktrees/release-0.4.x for this release. The release integration branch is
release/0.4.x, created from origin/main edadb30f006e8c9b964368ea483151f689f70d87,
which preserves Paul Schuegraf's merged contribution. Implement only on
feature/ci-reuse off that branch in an isolated worktree. Main stays unchanged.
After independent review, integrate accepted CI into local release/0.4.x FIRST; no
push, remote action/workflow change, workflow trigger, release or publication.

Use the existing rust-cache plus ccache through CC/CXX for real source compiler
work. Routine Linux stable+beta fits this baseline; do not falsely claim 1.85
MSRV passes before Project02's dependency/native fixes are integrated. After
hardening resumes, reconcile the newer stable/1.85/fresh-resolution/feature/
package/prebuilt workflows, retaining their substantive gates. Cache objects,
not an unverified target-independent libverovio.a. Keep actual source/header/
compiler/target/profile/flags and recipe inputs effective. No bespoke cache.

The [practical source note](../project04-verovio-rs-comparison/arc01-comparative-audit/slice01-full-audit/artifacts/sofie-ci-timing.md)
is attributed evidence, not authority for another measurement programme or
promised speedup. The note is now under Project 04.

## One useful arc

| Arc | Result | Dependencies and gate |
| --- | --- | --- |
| [01 · Practical CI reuse](arc01-practical-ci-reuse/arc-plan.md) | Source-only Linux stable+beta, consolidated quality work, content-checked compiler cache, manual macOS and intact release checks; accepted CI integrated into release/0.4.x | All plans installed, exact baseline, CC self-checks and independent CDC slice review, then Sofie independent project composition |

The [project ledger](ledger.md), arc and slice ledgers own acceptance. Luna CC
implements after handoff, Sol CDC independently reviews, Sofie owns oversight/
local integration coordination and independent arc/project composition. Existing
requested models/Autonomous conventions persist. All commits have both contiguous
trailers. Planning/source indexes and worktrees have one named owner.

## Preservation and verification

Keep source tests and meaningful doctests, warnings-denied Clippy/fmt/docs and
real render_musicxml fixture execution. Combine compatible stable checks and
remove redundant standalone cargo build when tests already compile it. Keep
beta tests; do not duplicate every quality job across toolchains. Cancel only
superseded PR runs, not main/release work. Use correct branch routing for main,
release/0.4.x and the intended feature-PR path, least permissions and observable cache
configuration. Do not add routine Windows: none exists. Existing prebuilt
release matrix/platform checks remain; moving routine macOS to manual changes
feedback timing and requires deliberate macOS validation before release.

Manual/release checks retain a REAL all-features validation where applicable,
not a relabelled bundled subset. Current main's all-features enables old prebuilt
and force-rebuild paths; document that legacy behavior and retain the substantive
check without using unknown remote archives as a shortcut. Corrected hardening
source/prebuilt semantics must replace it when integrated. No current legacy
release workflow is certified merely by preserving it.

Fix only the existing narrow options.rs rustfmt failure while preserving Paul's
field/builder/test. Retain root Make format/lint/test/coverage gates and >=95%
included line requirement. Record inherited failures accurately; no hidden tests,
percentage manipulation or unassigned hardening repairs. Such a blocker returns
with exact evidence, owner and release impact; no gate waiver is invented.
Use actionlint/current workflow syntax, command inspection and local actual
source/cache correctness checks; no hosted run or speed claim is implied.

## Boundaries and follow-through

Project02 and old S12/S13 execution stay paused until Project03 reviewed CI is
in release/0.4.x, then Project04 audit completes and recommendations are explicitly
assessed/integrated into Project02. Do not reconcile hardening now or trample
its unstaged detached native 86695068. Later Project02 owns safe reconciliation
with its newer CI and all remaining native/FFI/release blockers. Project05 CLI
starts from the accepted library on release/0.4.x and later merges there. Final Project02
Arc03 waits for all projects/blockers and FOUR crates on release/0.4.x; local only.

No badge or CLI/Make product work belongs here: native 6.5.0 support badge is a
Project02 consistency TODO; CLI/all examples/install/Make belong to Project05.
Any necessary scope change returns to CDC; ordinary workflow choices proceed
within these explicit constraints. No benchmark or source-cache redesign.

## Version history and pending close

2026-12-29 · v1.1 · Arc01 supplies two accepted children and exact local bdb2176
integration, with meaningful query gates and preserved workflow/platform scope.
Closing reports and CDC analyses are assembled; the prior implementation-ready
status is superseded. Independent arc/project composition and Duncan acceptance
remain pending. [Project retrospective](cdc-retrospective.md). No scope expansion
or downstream activation is made by this update.

2026-12-29 · v1.2 · Sofie verified composition after integration. Local technical criteria passed. Duncan’s acceptance remains pending.

2026-12-29 · v1.3 · Duncan explicitly accepted Project03 and continued the
planned comparison, after independent composition c9e04ec at source bdb2176.
Current acceptance supersedes the prior Operator-pending status, not the
recorded native/MSRV/platform/remote/release limitations. P04 dispatch is held
for the subsequent capability/API/code-organisation design update.
