# Slice01 · build and ABI foundations

Status: closed; CDC accepted `b5d658f` on 2026-12-28. Plan v1.1, 2026-12-28. Current assignment `cc-prompt.md`.
Source: `.worktrees/hardening`, `hardening/0.4.0`,
`a2be888a958c96c88b1f9fec49c24d844058695f`; native
`7135340c3cbcdf3980e1c11c5311dab59fc17094`. Same authorised Luna CC /
Sol CDC review / Sofie composition roles, model selections and publication pause.
Planning/source mutation and index ownership pass explicitly via Sofie at dispatch.

Deliver target-correct, input-tracked native builds confined to Cargo outputs,
Rust 1.85-compatible rendering/test dependencies and c_char portability, plus
meaningful early R10 regressions reaching >=95% included line coverage. This
makes the library build/test contract reliable before pending native runtime
policy. It does not claim repaired concurrency, guarded archives or release
readiness. All actual code/tests/docs/build work goes to the source worktree.

Scope B01/B02/B04/B05/B06/R09 and the applicable early R10 subset. Exact allowed
source paths, recipe and oracles are in the prompt. No upstream edit, license
change, unsupported-option removal, global-state/locale/exception policy repair,
publishing or alteration of existing releases. Preserve old ignored outputs.
S2 owns remaining native runtime safety; later slices retain all other roots.
No pending unrelated decision blocks this slice.

Use real existing Make/Cargo checks, targeted build-input/download/target checks,
1.85 execution and independent query/options/PNG values. Current 94.64% baseline
means passing unchanged tests is insufficient: close relevant missed lines with
behavioral tests now, without ignoring failures or weakening coverage selection.
Report actual included numerator/denominator, sys/native exclusions and module
limits. Foreign target runs require actual toolchains; unperformed checks stay
explicit rather than fabricated. CDC independently reviews every ledger row.

Supporting evidence belongs to `artifacts/`: concise `validation.md` for commands,
results, intake/readback, build input/target probes and check limits. It serves
reproducibility/acceptance. Keep original ignored baseline logs by reference;
no per-command archive or new reusable validation tool product is required.
CC writes real closing-report and ledger evidence; CDC later writes review and
retrospective. No close records are pre-created.

CDC readiness: inspected actual 820-line native build branches, manifests and
locked dependency metadata, cc/ureq local APIs, safe C-char helper and existing
conditional query/PNG/options tests/native return shapes. Prompt supplies concrete
source/output/target/validation recipe and literal query oracles. Versioned
resvg 0.45.1 remains a candidate to verify during implementation; unexpected
incompatibility does not authorise changing Rust 1.85. Binding contracts and
held native/release boundaries are resolved for this slice; private helper
choices remain CC discretion. No new product/API policy is delegated here.

| Date | Prompt | Predecessor | Reason | Disposition |
| --- | --- | --- | --- | --- |
| 2026-12-28 | `cc-prompt.md` | none | First useful remediation increment after Arc01 composition acceptance | Issued for Sofie dispatch |

Five corrective iterations maximum; preserve prompts. Return source/planning
commits and all evidence for CDC independent review, then release ownership.

## Close and history

CC proposed close `97742e4` at exact source `b5d658f`; all six rows are
independently accepted in [CDC verification](cdc-verification.md), with
[retrospective](cdc-retrospective.md). This completed the original 5.7.0
contract. Future 6.5.0 migration/surface decisions are governed by the amended
project/arc plans; no next prompt is issued here.
