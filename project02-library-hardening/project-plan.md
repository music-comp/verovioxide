---
project: project02-library-hardening
status: active
depends-on: ["Verovio 5.7.0 native contract and resources"]
blocks: ["local 0.4.0 publication decision"]
related: ["project01-verovioxide", "music-comp/verovioxide"]
---

# Project 02 · a hardened library and reviewable 0.4.0 candidate

Deliver a complete evidence-led audit, a remediation plan covering every
finding, the resulting fixes, and locally verified 0.4.0 release preparation
for the safe, sys and data crates. The first useful result is an independently
reviewed diagnosis that lets Duncan and CDC choose responsible repairs. The
usable implementation result belongs on `hardening/0.4.0`, with user docs,
tests, examples and packaging alongside the affected code. The final result is
a locally reviewable release candidate and publication packet, paused before
publication. This plan does not claim historical Project 01 acceptance.

## Authority and current preflight

Duncan explicitly authorised **Project 02 in full Autonomous Mode**, including
full audit, a complete remediation plan, all fixes and local 0.4.0 release
preparation (release notes, tag readiness and crates.io preparation). This is
the explicit project-wide override of the framework's arc-default scope.
No push, merge, publication or external release mutation is authorised. Preserve
existing releases and drafts. Tag readiness is an inspected candidate SHA,
tag name and commands for later approval; creating a tag is not needed now.
Local commits are authorised and remain reviewable. Do not trigger workflows
that upload release assets. A later publication decision belongs to Duncan.

| Input or owner | Recorded state |
| --- | --- |
| Implementation intake | `main` at `a2be888a958c96c88b1f9fec49c24d844058695f`, clean at intake |
| Implementation worktree | `.worktrees/hardening`, branch `hardening/0.4.0`, same initial SHA; root checkout protected |
| Native contract | Submodule Verovio 5.7.0 at `7135340c3cbcdf3980e1c11c5311dab59fc17094` in the hardening worktree |
| Planning intake | Orphan `planning`, `.worktrees/planning`, `6a2ac7c54851b6f128ab5938b9fb26746e51ef4a`, clean |
| CDC | Sol, explicitly requested Sol 6.1 High; planning, design and independent slice review |
| CC | Luna, explicitly requested Luna 6 High; audit/implementation and self-checks |
| Oversight and independent higher-scale reviewer | Sofie, existing parent context; dispatch, native/check setup and fresh arc/project composition |
| Contributor arrangement | Two contributors (CDC + CC), with Sofie's separate oversight/composition context; no CRC role |
| Model evidence | Requested names/settings recorded as supplied by Duncan; platform-reported backend identity is separate and may be unavailable |
| Verification | `cdc-verification.md` for slices; independent Sofie composition attributed in arc/project closing records; project Operator gate remains explicit |
| Mutable ownership | CDC initially owns planning mutation/index; Sofie owns setup/check activity in hardening until explicit CC handoff; one owner per worktree at a time |

Duncan supplied no additional time or effort cap. The agreed investigation
budget is complete relevant first-party coverage plus bounded traces through
the native contracts actually consumed, existing validation and focused witnesses
for suspected root causes. It excludes an upstream Verovio engine audit,
benchmark programme or repeated unchanged failed probes. Stop a pass at its
evidenced answer or an explicit missing-input/capacity boundary; retain unknowns
and seek CDC resolution without silently reducing coverage. Five corrective
iterations per slice remain the framework limit. No new readiness gate is added.

Use collaboration-framework 3.3.0, project-management 3.0.0,
work-verification 2.8.0, code-auditing 2.0.0, Rust guidance and repository
AGENTS. Canonical installed skill root is
`/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills`.
Keep required reading, source state and pending decisions in each assignment.
The sandbox currently cannot start because a configured writable root has a
symlink component; proportionate escalated commands are the working tool path.
Revalidate identities, local changes and mutation ownership after each handoff.

## Roadmap and actual dependencies

| Arc | Useful result and delivery home | Required input | State |
| --- | --- | --- | --- |
| [01 · Audit and remediation plan](arc01-audit-and-remediation-plan/arc-plan.md) | Full v2 dated reports, independently accepted diagnosis and every-finding repair roadmap in canonical planning | Pinned implementation/native source and available native check evidence | Closed; both slices and independent Sofie composition accepted |
| [02 · Library remediation](arc02-library-remediation/arc-plan.md) | Correct safe/native/resource/build contracts with meaningful regressions, documentation and required checks on `hardening/0.4.0` | Accepted Arc01 findings and complete remediation roadmap; split into coherent useful slices by root cause | Active; S1 build/ABI foundations and early R10/95% work open |
| 03 · Local 0.4.0 release preparation | Versioned source, release notes, inspected packages, consumer validation and tag/publication packet on the candidate branch and owning planning evidence | Accepted Arc02 changes, clean candidate and package-native validation | Planned; pause before external action |

Arc02's scope includes every accepted relevant finding, severity first and
ordered by real dependencies. No opportunistic rewrite or blanket deprecation
is pre-approved. Repair directions are hypotheses until source-grounded design
selects the contract. Consequential public API, lifecycle, compatibility or
architecture changes must be recorded before affected implementation. Ordinary
engineering choices inside the authorised contract continue autonomously;
ambiguous product/architecture choices return to Duncan through Sofie.

## Definition of done

The sibling [ledger](ledger.md) is the acceptance spine. Complete source,
concept and concern coverage must reconcile; named unavailable platform/runtime
checks retain their limits. All findings need a written disposition and an
implementation/validation owner, including Low findings. A finding can be
withdrawn with disconfirming evidence; deferral requires rationale, owner and
re-entry condition, and does not erase the authorised all-fixes objective.
Unresolved correctness or soundness findings prevent release readiness.

For code changes follow root AGENTS: inspect existing tests, run `make format`
and inspect the diff, then `make lint`, `make test` and `make coverage`; read
the report and establish at least 95% line coverage over its actual included
Rust population. The default llvm-cov target excludes `verovioxide-sys` and does
not enforce 95%; report exclusions and module gaps rather than broadening its
claim. Add affected feature/MSRV/native/public-package checks where needed.
Preserve the declared Rust 1.85 contract unless Duncan explicitly chooses a
change after evidence and tradeoffs. A current-toolchain pass is not MSRV proof.

Release preparation must inspect the generated package boundary, local
cross-crate 0.4.0 dependency resolution, licenses/notices/resources, documented
examples and a consumer outside source ancestry. Registry dry runs cannot prove
unpublished sibling availability; use honest local package/registry staging
when needed and record exactly what crates.io checks remain pending. Source
presence or `cargo package --list` alone is not a successful package build.
Native/platform and automated-CI limits stay visible. No new test-wrapper
product is required when existing commands and small temporary witnesses suffice.

CDC writes retrospectives at slice, arc and project close in Autonomous Mode.
Sofie independently checks arc/project composition against the actual candidate;
child acceptance cannot establish it. Final reporting identifies delivered
source SHA, planning SHA, checks, remaining risks and the publication pause.
Operator acceptance remains separate from technical candidate readiness.

## Current next action and version history

Slice01 diagnosis from CC `90194c2` is independently accepted with explicit
reviewer qualifications; source remains unchanged. Slice02 delivers the
complete remediation roadmap with governing CDC qualifications. CDC hands planning ownership to Sofie for Luna
dispatch; CC returns proposed-done planning for independent review. License,
API and native-policy recommendations remain unsettled pending their actual
owner decisions; unaffected authorised work does not need another permission
ritual. Sofie accepted independent Arc01 composition at `adaeed6`; Arc02 S1 is now open.

- 2026-12-28 · v1.0 · Opened Project 02 from clean implementation/planning
  intake and Duncan's explicit Autonomous Mode project authorisation. Separate
  diagnosis from repair planning and implementation; preserve publication pause.

- 2026-12-28 · v1.1 · Arc01 slice01 diagnosis accepted and slice02 roadmap
  opened. All 25 roots and CDC qualifications remain in scope; preserving
  existing forms/metadata is the conservative recommendation, not an invented
  Operator policy approval.

- 2026-12-28 · v1.2 · Arc01 both slices accepted and composition assembled.
  Repair planning preserves all 25 roots, advances independent fixes on actual
  prerequisites, moves meaningful coverage tests into S1 and requires full R11
  selected-byte delivery. Ordinary numeric bounds use documented 256 MiB per
  RGBA pixmap; unrelated native/API/licensing choices remain pending.

- 2026-12-28 · v1.3 · Sofie accepted Arc01 composition at `adaeed6`. Opened
  Arc02 S1 with build/MSRV/C-char fixes and meaningful early R10 tests to meet
  the existing >=95% included line floor. Independent later repairs follow
  actual prerequisites; no new approval gate or policy approval is inferred.
