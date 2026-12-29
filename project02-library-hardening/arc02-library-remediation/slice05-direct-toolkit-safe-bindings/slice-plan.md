# Slice05 · direct Toolkit safe bindings

Status: closed; CDC accepted correction01 at2264938. Plan v1.0, 2026-12-28. Current assignment cc-prompt.md.
Deliver the safe Rust facade through direct stock vrv::Toolkit CXX+narrow
adapters, preserving supported APIs/Send/!Sync/receiver and resource lifetime,
and adding ordinary 6.5 capabilities. Raw 73 C compatibility remains independent.
S4 accepted 8de13a6455ca9a04b1f8ca2a329fc4455e7e1941 / native
7b6b58d8201a1f42245a09f20c024806bd9ae6ec,498 tests, 96.90% included coverage.
No engine patch, native policy resolution, publication or blanket safety claim.

Approved Luna CC / Sol CDC independent review / Sofie dispatch/composition.
Source .worktrees/hardening, hardening/0.4.0 at 8de13a6; orphan planning
ownership/index and verification outputs pass explicitly through Sofie.
Keep stock gitlink/data/notices, S3 caller contracts and Paul's ancestry/control.
Native C01/C02/C04/C05/raw C03 and P02-D01 remain open release blockers.

Preferred layout: optional private CXX compilation in sys beside cc, hidden
unsafe low-level transport and one owning safe facade. No safe unguarded bridge
escape. Batch native interface/adapters before the expensive build, then
iterate Rust facade/tests with Cargo reuse. No bespoke cache/new cache gate.
Native-input edits may rebuild; no weakened tracking or foreign archive reuse.

Concrete receiver/lifecycle/error/threading/new-method/option/gate recipe is
in the [prompt](cc-prompt.md). Legacy infallible methods retain documented
fallbacks, accessible sticky native errors and explicit try_* alternatives.
Result paths never turn C++ failure into successful empty/zero. After a native
exception reject further use of the affected handle; cleanup remains guarded.
No new getter panic or assumed raw-caller cooperation. Send must be supported
by explicit TLS/thread-transfer/lifetime proof, not a trait declaration alone.

Supporting artifacts/validation.md holds actual69+3 route/witness map, 16 nodoc
classifications,25+P02-D01 status, readback, native/direct-link, error/threading/
lifetime/package/check evidence and limitations. Use the one living roadmap,
not duplicate audits. CC later writes eight proposed ledger rows and close;
CDC independently verifies and writes retrospective. Five corrections maximum.

CDC readiness: actual 1.0.198 UniquePtr/opaque/exception/generated/direct/static/
custom catch-all and Linux evidence inspected; current facade receiver/error/
raw/resource paths and thread_local Resources/Object counters traced. CXX needs
factories, string/stream/slice adapters, not automatic parsing of every method.
Parent explicitly endorsed direct CXX+adapters, private sys layout, legacy
fallback+sticky error/try_* policy, serialization and Send/TLS proof; native
repair and actual OOM/destructor/global isolation are not implied.

| Date | Prompt | Predecessor | Reason | Disposition |
| --- | --- | --- | --- | --- |
| 2026-12-28 | cc-prompt.md | none | Accepted stock substrate enables direct safe Toolkit migration/new ordinary capabilities | Ready for Sofie dispatch |

CC proposes `a6969c4aef457c50250883c7aea216f7c7801c37` with stock `7b6b58d`. See the [validation](artifacts/validation.md) and [close](closing-report.md).

- 2026-12-29 · CDC attempt01: current512 tests/96.14% report reproduced;
  supported JSON/forwarding regressions require
  [iteration01](cc-prompt-iteration01.md). Original proposal preserved.
  Effective-route locale containment is Sofie's provisional engineering
  direction pending Duncan's policy review, not new Operator policy approval.

Correction01 proposed at `2264938` / stock `7b6b58d`. CDC recheck pending.

- 2026-12-29 · CDC accepted correction01 at2264938, all eight rows.
  Independent stable/1.85 gates pass518 tests and actual report96.19%.
  See [verification](cdc-verification.md) and [retrospective](cdc-retrospective.md).
  No separate S6 implementation residual; feature/delivery follow-through S8a,
  native S7 and final prebuilt S8b obligations remain explicit.
