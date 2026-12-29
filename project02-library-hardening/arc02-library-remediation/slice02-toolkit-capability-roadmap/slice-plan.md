# Slice02 · Toolkit capability roadmap

Status: closed; CDC accepted with governing qualifications. Plan v1.2, 2026-12-28. Current assignment `cc-prompt.md`.
Planning only; no source/submodule edits or builds. Duncan endorsed designing
against `vrv::Toolkit`, with staged medium/long-term parity for Rust users.
The useful result is one source-grounded living capability/upgrade roadmap,
prioritising ordinary public Toolkit coverage for 0.4.0 and retaining all 25
hardening roots. This does not authorise later implementation scope.

Implementation reference: `hardening/0.4.0` at
`dc50036ee974cc348f47eebb617b58900e6bddeb`, native still 5.7.0
`7135340c3cbcdf3980e1c11c5311dab59fc17094`. Sofie preserved accepted S1 at
`archive/project02-s1-5.7.0` / `b5d658f`, replayed its two unchanged patches
onto Paul's original upstream commit `edadb30`, verified equal range-diff,
and retained his `system_max_per_page`. Source mutation remains with Sofie.
Target inventory is the supplied stock **6.5.0** archive at
`/private/tmp/verovioxide-p02-cross.PIRjQV/upstream650/verovio`, commit
`7b6b58d8201a1f42245a09f20c024806bd9ae6ec`, archive SHA256
`9a95980411f71cbf13e6a6f96bbd799768445819c4f17e33708158d16c19b52a`.
Its disposable CMake-generated `include/vrv/git_commit.h` is not upstream source.

Same approved Luna CC / Sol CDC independent review / Sofie higher-scale roles.
CC receives only planning mutation/index ownership through Sofie; source and
native outputs remain protected. Required scope, source evidence, use-case
oracles, bridge comparison and actual limits are in the [prompt](cc-prompt.md).
No private overlay is approved; bridge planning is a separate decision.

**Explicit shared-artifact home:** create only one living roadmap at
`project02-library-hardening/artifacts/toolkit-capability-roadmap.md`, linked
from this slice and the governing project/arc plans once it exists. Its shared
home supports future release inventories rather than duplicate per-slice maps.
Keep inventory, root/delta mapping, staging, options/font/ownership policy and
upgrade/coverage protocol in that same document. No separate per-language audit
report set, design tool, template library or placeholder close is required.
Issued prompt stays here; CC later writes closing-report and proposed ledger
evidence. CDC performs independent verification and retrospective.

Investigation agreement: Duncan explicitly requested this source-grounded
medium/long-term planning before code migration. Scope is documented/nodoc
Toolkit and bounded dependency traces necessary to classify beyond-Toolkit
capabilities, bridge risks and all existing roots; not a whole-engine audit.
No extra time cap. Stop when every named surface/root has an accountable
classification, useful staged witness and concrete decision/unknown owner.
Do not expand into prototypes/builds or future implementation. Five corrective
iterations maximum; preserve assignments and original evidence.

CDC readiness: inspected toolkit.h documented/nodoc/option/stream boundaries,
C-wrapper header/implementations and current Rust mapping; read 6.5 build/font
and output implementations. Sofie's category/native/font/CXX witnesses are
explicit independent inputs, not CC executions. S1 passed its own 5.7 contract;
that result does not certify this target or complete C++ capability coverage.

| Date | Prompt | Predecessor | Reason | Disposition |
| --- | --- | --- | --- | --- |
| 2026-12-28 | `cc-prompt.md` | none | Operator-endorsed direct Toolkit direction needs exact staged capability and bridge plan before migration | Ready for Sofie dispatch |

## Proposed close · v1.1

The [living roadmap](../../artifacts/toolkit-capability-roadmap.md) inventories
the pinned 6.5 surface and maps the accepted roots to staged user outcomes.
The [ledger](ledger.md) records six proposed dispositions. The
[closing report](closing-report.md) records evidence limits and the migration
proposal. Source and native trees remain unchanged. CDC owns independent
verification and retrospective before any subsequent implementation dispatch.

## Independent close

All six rows accepted in [CDC verification](cdc-verification.md); see the
[retrospective](cdc-retrospective.md). The living roadmap includes source
correction and explicit preservation/caller-first qualifications. No bridge,
overlay or code migration was dispatched.
