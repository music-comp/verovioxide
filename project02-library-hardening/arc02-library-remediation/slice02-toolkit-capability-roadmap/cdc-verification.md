# CDC verification · Slice02 · 2026-12-28

Sol independently reviewed Luna's proposed `cbe9d93622993df67215308b4c9f65405da1fffb`
against preserved assignment `6d3e034`. **Accepted as a source-grounded planning
result, with the governing qualifications below.** All six rows are done at
planning scope. No bridge selection, native overlay, later implementation,
complete Rust coverage or release readiness is accepted by this verdict.

Source remains clean integrated `dc50036ee974cc348f47eebb617b58900e6bddeb`,
native `7135340c3cbcdf3980e1c11c5311dab59fc17094` (5.7 history). The inventory
target is stock 6.5.0 commit `7b6b58d8201a1f42245a09f20c024806bd9ae6ec`,
archive hash recorded in the [living roadmap](../../artifacts/toolkit-capability-roadmap.md).
CDC made no source/submodule changes or builds.

## Independent reproduction

Read the full 584-line CC roadmap and six-path proposed change, the assignment,
all six opening/closing rows and actual relevant C++/Rust/option/resource/build
contracts. Reconciled all 85 roadmap declaration rows by source line/name with
supplied Clang AST: 69 main including lifecycle and 16 nodoc, no missing,
additional or duplicate declaration. Checked overload/default/constness and
native/C/Rust route distinctions, including int native time versus C double,
new font/export/status APIs, transient strings and missing category help.
Read toolkitdef.h: exactly three environment declarations, separate from 85
members. Reconciled all 25 root IDs against original language-report headings:
25 unique on both sides, empty symmetric difference. Recomputed schema counts:
9 groups, 227 entries, 9 cmdOnly; 38 typed rows, 34 matching mapped keys and
four unsupported controls. These are inventory counts, not effect coverage.

Inspected actual direct/shared/static CXX adapters, generated exception handler,
probe logs and supplemental custom handler. Static Mac proof reports actual
SVG/category use at Rust 1.85/CXX 1.0.198; ARM Linux is link-only. The standard
handler catches std::exception inside noexcept; the custom handler catches
integer and injected bad_alloc too, but its error callback can still allocate.
Sofie's independent executions remain attributed, not relabelled as CDC runs.
No OOM-recovery, full cleanup/global isolation, packaged static producer or
supported-target guarantee follows. Bounded Doc/Object/EditorToolkit/View/
DeviceContext/resource traces support staged design without a whole-engine audit.

## Governing qualifications and source corrections

1. **Environment precision.** Stock `src/resources.cpp:32` is
   `thread_local Resources::s_defaultPath`. The CC text incorrectly called all
   environment functions process-wide. CDC corrected this report-only fact:
   the resource default affects later construction on that thread; logging
   state remains process-global. A per-instance path remains the recommended
   construction route. This is not an approved concurrency repair.
2. **Preserve current functionality through migration.** The proposed smallest
   bridge proof is an additional discriminating proof, not permission to ship a
   temporary public subset. Account for every currently supported safe and raw
   operation before replacing transport. CXX Pin<&mut> must preserve existing
   public &self conventions via justified ownership/interior mutability; the
   removed native editInfo requires a deliberate compatibility route. Preserve
   supported outputs/features and Paul ancestry/control. Only Duncan's expressly
   approved unsupported controls and obsolete font flags may be removed.
3. **Separate bridge feasibility from native policy.** Custom CXX catch-all
   feasibility improved during review; defined no-unwind/fail-stop versus
   recoverable-error behavior, lifetime cleanup and actual error allocation
   need a precise proof contract. Global state/locale/Humdrum/raw IO policy
   and private overlays remain held for Duncan through Sofie. CXX is a
   recommendation for evaluated design, not an implemented safety result.
4. **Actual sequence.** Sofie's sequencing under Duncan's existing authority is one independent safe
   caller increment at dc50036 before bridge/stock-engine migration. ZIP length,
   ranges, honest safe output checks, bounded PNG, MEI and JSON fixes and real
   Paul pagination need no bridge approval. The living roadmap/arc now order
   S3 caller contracts, then S4 migration; all 25 roots and raw-native halves
   remain accounted. No new discretionary hold is introduced.
5. **Actionable living record.** CDC added high navigation to user outcomes,
   upgrade check and bridge comparison, and made existing medium/long-term
   stewardship/witness responsibilities explicit. Proposed weekly triage and
   response targets are proposals, not installed automation or an approved
   service obligation. Later engine expansion requires a real assigned user
   task; this roadmap grants no execution of those stages.

These qualifications preserve the original assignment/CC close and do not claim
self-acceptance of implementation repairs. The single living roadmap is the
explicit shared artifact; no duplicate inventory was introduced.

## Six-row walk and bubble-up

| Row | Disposition and independent result |
| --- | --- |
| 01 | Done. Exact 85 declaration / 3 environment reconciliation, route/default/type distinctions and 38→34 typed projection reproduced; resource-default scope corrected. |
| 02 | Done. All 16 nodoc capabilities classified with owned/unsafe/internal/deferred directions. Bounded traversal/edit/device/resource traces have lifetime/failure witnesses and explicit future assignment owners. |
| 03 | Done. Three bridge choices compare real ownership, stream, exceptions, build/MSRV/target/package costs; actual CXX source/evidence limits and supplemental catch-all checked. Design/native decisions remain explicit. |
| 04 | Done. All 25 roots reconcile exactly, current Operator licence/API/font/contributor/MSRV/coverage choices remain visible, source-proven 6.5 changes distinguished from old witnesses and future repairs. |
| 05 | Done. Concrete user outcomes and oracles cover ordinary Toolkit first, with staged extension ownership. Governing preservation and caller-first sequence prevent a temporary API loss or unrelated hold. |
| 06 | Done. Freshness compares declarations/options/resources/behavior and publishes explicit denominators; proposed automation is labelled. One shared roadmap, preserved prompt, six-row walk, source boundaries and required trailers checked. |

S2 supplies the requested design inventory and accountable parity/freshness plan.
It does not implement that parity. The arc/project update reflects source pin,
accepted planning, held native/bridge decisions and independent caller work.
CDC opens only the authorised S3 caller-contract increment, no migration
execution. Sofie retains design discussion and independent higher-scale review.
Local Markdown targets and whitespace pass; source/native pins remain unchanged.

Attribution correction recorded with the S3 opening: caller-first ordering was
Sofie's sequencing under Duncan's existing authority, not a new direct Duncan
instruction. The corrected body and living roadmap retain the same authorised
work and holds.
