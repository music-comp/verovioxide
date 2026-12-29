# Slice11 · support-only safe-host capture hook

Status: closed; six rows independently accepted. Plan v1.1, 2026-12-29.
Support-only native enabler for the already chosen safe-host requirement.
No upstream topic, default-policy change or Verovioxide integration.

Native intake 852c28e1946f9695ecb5b97c023982080df40d48 on verovioxide-support
contains accepted timing, C05 and C03. All three focused develop topics and
both develop refs remain untouched. Verovioxide stays ae19c51/native 7b6b58d.
Luna CC implements after Sofie's ownership handoff; Sol CDC independently
reviews; Sofie owns the accepted support-only fork push. CC remains local.

Duncan requires safe Rust to preserve host stderr/locale, document unsafe raw
controls and contain exceptions at FFI. S11 provides the narrow native stream
opt-out only. S12 later selects it in the safe CXX adapter, removes that
adapter's old stream-restoration guard, retains locale protection and adds/
verifies raw-boundary containment plus coherent source/prebuilt provenance.
The safe Rust requirement is not claimed complete by this hook alone.

| Mechanism | Assessment |
| --- | --- |
| One protected virtual const/noexcept capture predicate, default true | Preferred. One stable override decides both start/stop; guards can return before any host stream or capture-buffer access. No mutable flag, JSON key or constructor change. |
| Two virtual redirect hooks | Works with paired no-op overrides, but enlarges override/vtable surface and allows an inconsistent start/stop pair. More flexibility than needed. |
| Per-handle flag/setter or constructor option | Adds state/API and lifetime/reset/toggle rules, including changing policy while capture is active. Unnecessary for the safe adapter's immutable opt-out. |

Prefer one predicate such as ShouldCaptureStdErr() const noexcept. Name/style
may follow the native conventions, but keep both redirect operations no-ops
for a permanently opted-out instance, including failure/unwind. The base
returns true and ordinary Toolkit/C callers retain upstream capture behavior.
Place the check before capture inspection, allocation/logging and rdbuf access.
This adds a C++ vtable contract even if sizeof stays unchanged; rebuilt matching
headers/core and later new identities are mandatory. Do not reuse old stock
prebuilts or pretend the Rust producer already uses this fork revision.

The [prompt](cc-prompt.md) and [six rows](ledger.md) are executable scope.
Evidence lives under artifacts/workbench/validation, no upstream issue/PR draft
is required. No vendor/global locale/raw exception, Rust/sys/producer/gitlink/
resource or release changes. Keep all existing native fixes in the support line.

| Date | Prompt | Predecessor | Reason | Disposition |
| --- | --- | --- | --- | --- |
|2026-12-29|cc-prompt.md|none|S10 accepted; minimal default-preserving capture opt-out can precede S12 integration|Ready for Sofie dispatch|

CC proposed close on 2026-12-29. [Validation](artifacts/validation.md)
and [six rows](ledger.md) record the support-only hook and its limits.
[Close](closing-report.md) returns the work for independent CDC review.

CDC independently accepted support 86695068 after fresh matching-ABI two-state
execution; see [verification](cdc-verification.md) and [retrospective](cdc-retrospective.md).
Sofie reports the accepted support push verified, develop unchanged. Safe Rust
is not wired yet; S12 owns complete binding and source/prebuilt integration.
