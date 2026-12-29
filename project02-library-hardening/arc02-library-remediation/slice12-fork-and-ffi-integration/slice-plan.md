# Slice12 · fork producer and contained Rust FFI integration

Status: paused by Duncan for CI examination and a separate comparative audit.
Plan v1.1, 2026-12-29. The issued prompt is preserved; no integration/build
resumption is authorized by S13.

Deliver the accepted fork fixes to actual Rust callers, preserve host stderr
and locale in safe Rust, and contain C++ exceptions across every Rust-facing
native entry point. This is one coherent integration contract: source/core/
headers, private safe adapter and guarded raw compatibility must identify the
same code. Implement in reviewable commits, batch C++ changes before expensive
full gates and reuse Cargo outputs for Rust-only iterations. No bespoke cache.

Intake hardening/0.4.0 ae19c51c44283a820a60c7e64378eb087e71624e,
stock gitlink7b6b58d8201a1f42245a09f20c024806bd9ae6ec. Accepted support
86695068bf53dd6f4335b9f8020a0011c14b593a is pushed, Sofie-confirmed. Its
archive is https://github.com/music-comp/verovio/archive/86695068bf53dd6f4335b9f8020a0011c14b593a.tar.gz,
SHA256 971c3f017749583bd826d20496cc1ecf23a78bc8619faee9975ee04a5985e50a,
root verovio-86695068bf53dd6f4335b9f8020a0011c14b593a. Sofie's local
copy is /private/tmp/verovioxide-p02-cross.PIRjQV/nativepin-866.LZfVRL/verovio.tar.gz;
she reports extracted tree equals Git archive. S7/S10/S11 independent reviews
establish the native fixes, not current Rust integration.

Duncan's chosen contract is safe host stderr/locale preservation, unsafe raw
control documentation and FFI exception containment. Direct CXX remains chosen.
Keep supported public functionality, Rust 1.85, Send/!Sync, existing receivers,
owned resources, first-error/fallible getter semantics, dual first-party licences
and all 15 unchanged stock resources/notices. No new upstream/default policy,
engine patch, version bump, release or higher-scale acceptance is assigned.

The [prompt](cc-prompt.md) and [eight rows](ledger.md) define executable scope.
Luna CC owns hardening/planning/index/builds only after Sofie's handoff; Sol CDC
independently reviews and Sofie owns arc composition. Fork and topic/develop
worktrees/refs remain read-only. Updating the existing isolated hardening
submodule uses an explicit fork fetch and detached checkout, never submodule
sync or shared Git configuration mutation. No external write.

Evidence must distinguish real integration from native-only proof and actual
runtime from link-only checks. Use current-candidate full Make, 1.85, feature,
package/source-fallback/local-prebuilt and affected target checks, with negative
stock/stale-header and injected-failure controls. Preserve the 25-root plus
P02-D01 reconciliation and remaining Arc03 asset/privacy/determinism limits.
No actual OOM, terminate/noexcept, invalid-pointer or arbitrary foreign-client
concurrency guarantee is inferred from catch/mutex tests.

| Date | Prompt | Predecessor | Reason | Disposition |
| --- | --- | --- | --- | --- |
| 2026-12-29 | cc-prompt.md | none | Accepted/pushed native fixes and capture enabler are ready for actual Rust/producer integration | Ready for Sofie dispatch |

2026-12-29 · Duncan paused S12. Sofie prepared only the isolated detached
submodule 86695068 (unstaged, no producer/source integration). S13 independently
audits verovio-rs; its diagnosis adds no 0.4.0 requirements and does not resume
this slice. All Verovioxide builds/integration remain paused.

2026-12-29 · Reordered dependency supersedes the earlier S13 route: all plans
first, reviewed Project03 CI in release/0.4.x, Project04 audit/recommendation
assessment and integration, then P02 resumes. Reconcile newer CI without
trampling the unstaged native gitlink. Issued prompts are preserved; CDC
supplies current source/dependency instructions on actual resumption. Accepted
library merges before Project05 CLI; Arc03 waits for all projects/four crates.
No execution is activated by this status record.

## Project04 transfer · proposed planning update

[Comparison T01/T03/T04/T05](../../../project04-verovio-rs-comparison/arc02-comparison-and-transfer/slice01-engineering-comparison-and-transfer/artifacts/comparison-and-transfer.md) reinforces the existing
S12 scope. Integrate 86695068 with matching source, headers, bridge/raw and
prebuilt provenance. Retain default/repeat/reload/fraction timing checks,
host stderr/locale and exception limits. Reconcile Project03 CI without
overwriting the unstaged native checkout. No new policy editor, geometry or
synthesis API. S12 remains paused pending independent P04 composition and
explicit resumption handoff; the issued prompt is unchanged.
