# Slice01 · full first-party library diagnosis

Status: accepted diagnosis. Plan v1.1, 2026-12-28. Accepted assignment: `cc-prompt.md`.
CC Luna 6 High audits; CDC Sol 6.1 High independently verifies. Sofie owns
context dispatch and coordinated native baseline checks. Source identity,
authority, requested model settings and planning convention are in the parent
[project plan](../../project-plan.md). Read alongside the owning
[arc](../arc-plan.md) and [slice ledger](ledger.md).

## Goal and bounds

Produce a complete code-auditing 2.0.0 diagnosis for all first-party source,
tests, example/public-doc promises, manifests/build logic and workflows, with
bounded native consumer-contract analysis and evidence. The consumer is the
following remediation-plan slice and Duncan's local 0.4.0 release decision.
Usefulness, applicability and budget were authorised as part of the complete
Project 02 audit; no separate time cap was supplied. The concrete effort
boundary is this repository population plus consumed native contracts and
focused witnesses, not a general engine/security/performance research project.

Source is `.worktrees/hardening` on `hardening/0.4.0` at
`a2be888a958c96c88b1f9fec49c24d844058695f`; native submodule is pinned to
`7135340c3cbcdf3980e1c11c5311dab59fc17094`. Recheck clean state before audit.
No implementation repair, source formatting, staging or source commit is
permitted in this slice. Temporary public-path probe projects under `/private/tmp`
are allowed; coordinate native/cache/build writes through Sofie so source
inspection and mutation ownership stay stable. Do not change dependency
versions or lockfile to make baseline checks pass. Parent supplied baseline
observations are leads/attributed evidence, never a predetermined verdict.

## Method and artifact home

The prompt supplies the bounded required-reading manifest and concrete pass
recipe. Start with Toolkit construction → load → render/query → drop, tracing
native handles, temporary resources, returned C strings and global state. Then
compare typed/legacy file/memory paths and option schemas at their actual
consumers; inspect numerical bounds, PNG and failure effects. Trace resource
feature/packaging truth, native source/prebuilt/cache/linking logic, declared
MSRV, tests/oracles, Make/CI and public examples. Reconcile source, concepts
and concerns separately; search results are leads, not proof.

Durable reports belong in `artifacts/workbench/` beside this slice. Capture the
actual date (`date +%Y.%m.%d`) and produce the required dated index, report for
each audited language/tool boundary, and modernization synthesis. Expected
report slugs are `rust`, `cpp-boundary`, and `build-tooling` for Make/shell/YAML/
manifest integration; add or separate reports when actual discovery warrants.
The index must distinguish full first-party inspection from bounded upstream
C++ contract inspection and absent specialist guidance for tooling dialects.
The reports serve reproducibility, coverage reconciliation and finding-to-plan
handoff. Reuse existing durable evidence by reference. One concise
`artifacts/workbench/<DATE>-audit-evidence.md` may hold intake/readback, checks,
focused witnesses and logs needed to reproduce claims; no command-per-file
archive or redundant verifier product is required.

Every finding needs a stable root ID, severity by consequence, pinned location,
scale, trigger, observation, violated contract/burden, evidence limits,
plausible alternative/disconfirming check and repair direction. Include useful
negative evidence. Modernization proposals retain compatibility classification
and independent regression oracles without making source changes. Unknown
platform runs remain explicit; an incomplete applicable pass cannot be labelled
complete merely because the current machine cannot run it.

## Verification and exit

CDC reproduces each ledger verifier by inspecting the actual reports and
pinned source and re-running affected focused checks as needed. Review counts,
source/concept/concern coverage, actual pattern IDs, native ABI/global-state
witnesses, independent test expectations, root links, declared limits and source
unchanged state. Available native checks are evidence, not a requirement to
make a broken baseline green during diagnosis. Read-only formatting check is
allowed; `make format` belongs to repair slices. Any failed/missing check is
reported with exact command, owner and re-entry condition. Native/sanitizer
limits must be stated rather than masked by Miri-incompatible FFI skips.

Exit is an honest complete diagnosis with named remaining validation limits,
all report paths and root IDs reconciled, unchanged source, per-row proposed
close and independent CDC acceptance. Missing source or untraced applicable
contracts hold the affected completeness claim. Once accepted, the next slice
plans repairs; this prompt does not grant repair authority.

## Author readiness and assignment history

CDC inspected root/crate README and manifests; Make help/targets; workflow
bodies; handle construction/Drop/Send; resource extraction/feature reporting;
native cache/prebuilt discovery/linking; representative range/MEI/PNG paths;
integration test setup and claimed non-Sync test; native wrapper/global-state
entrypoints. Scope is evidence-only, so conclusions are intentionally open.
Audit guides 01–08 fully loaded; selected Rust/C++ and design/testing guidance
supports the concrete pass route and witness requirements in `cc-prompt.md`.
Required reading is bounded by exact sections; further source-selected concerns
load their home passages before that pass. This is a diagnosis recipe, not
an API redesign delegated to CC. No dependent repair decision is left for CC.

| Date | Prompt | Predecessor | Reason | Disposition |
| --- | --- | --- | --- | --- |
| 2026-12-28 | `cc-prompt.md` | none | Full authorised first-party diagnosis | Accepted after CC return `90194c2` and independent CDC review |

Five actual corrective iterations maximum; preserve issued prompts unchanged.
Create `closing-report.md`, CDC verification and retrospective only when their
corresponding work occurs. Next action owner after intake is CC; review owner
on return is CDC. Planning mutation/index ownership passes explicitly through
Sofie at dispatch and back before independent review.

## Version history

- 2026-12-28 · v1.1 · Accepted unchanged-source diagnosis after independent
  CDC source/report review and focused reproduction. Reviewer qualifications,
  including R09 and C01/C04 cleanup, are preserved in `cdc-verification.md` and
  carried into the remediation roadmap. Retrospective complete.
