# Arc02 · library remediation

Status: active. Plan v1.0, 2026-12-28. Implement all 25 accepted audit roots and
review qualifications as useful checked library increments on `hardening/0.4.0`.
Planning stays separate. Arc01 composition was independently accepted by Sofie
at `adaeed6d71d42feffa8b2f4d678f62f047e7a0be`; its source baseline is
`a2be888a958c96c88b1f9fec49c24d844058695f`, Verovio
`7135340c3cbcdf3980e1c11c5311dab59fc17094`.

Consume the [accepted roadmap](../arc01-audit-and-remediation-plan/slice02-remediation-roadmap/artifacts/remediation-plan.md)
with the [governing CDC qualifications](../arc01-audit-and-remediation-plan/slice02-remediation-roadmap/cdc-verification.md),
not its superseded broad dependency holds. Same explicit Autonomous Mode roles:
Luna CC, Sol CDC independent slice review, Sofie independent arc composition;
requested model/settings and scope persist from the project plan. No external
action or publication is authorised. Check current ownership/pins at each handoff.

| Slice | Useful increment and actual dependencies | State |
| --- | --- | --- |
| [01 · Build and ABI foundations](slice01-build-and-abi-foundations/slice-plan.md) | Correct native source/output/target inputs, Rust 1.85 and portable C char, with meaningful early R10 tests and >=95% included line coverage. Needs accepted Arc01 only. B01/B02/B04/B05/B06/R09 and early R10. | Open |
| 02 · Native ownership and failure | C01/C02/C04/C05, instance Humdrum and true exception/global-state containment; needs S1 build substrate and the actual native policy decision. | Planned late; policy-dependent work held |
| 03 · Reliable loading and output | R01/R03/C03/R08, preserving documented sentinels and valid files. Safe ZIP/range/file work can proceed after needed S1 inputs; raw native file semantics retain their real overlay integration dependency, not a blanket wait on unrelated policy. | Ready portions independent of S2 |
| 04 · Options and queries | R05/R06/R12, actual native controls and safe JSON. MEI/escaping/nondefault regressions can proceed independently; only unsupported-option behavior waits for its policy decision. | Planned late |
| 05 · Resource selection and PNG | Full R11 selected byte tree/default/reporting and R07 bounded PNG; needs compatible renderer from S1 and actual resource consumers. No blanket native-policy or numeric approval hold. | Planned late |
| 06 · Consumer and delivery composition | Remaining B03/B07/B08/B09/B10/R10, source/package/feature/MSRV/prebuilt/docs truth. Independent fixture/gate/feature/docs fixes proceed as inputs allow; final legal signoff and matching guarded native archive depend on their actual decisions/results. | Planned late |

Every repair owns its affected tests/docs as it lands; S6 is for remaining
composition, not a place to postpone every quality check. Root obligations stay
visible when portions land separately. Source branch commits are candidates,
not merged or published results. Keep both raw/safe C03 failure checks, public
builder/JSON forms, working examples and serial native tests. No documentation-
only escape satisfies R11. Numeric invalid-value policy is normal engineering:
256 MiB (268,435,456 bytes) per RGBA pixmap, checked before allocation, preserving
ordinary valid images; not a bound on total renderer memory.

Required code gates remain `make format` plus diff inspection, `make lint`,
`make test`, `make coverage` and >=95% actual included line coverage, with
meaningful root regressions, affected MSRV/features/native/package checks.
Report sys/native and unavailable platform limits. Use Cargo input tracking,
OUT_DIR and parallel cc rather than introducing an unnecessary cache product.
Existing unknown-owner outputs are protected. Retain baseline attribution and
review the actual changed inputs before reusing old evidence.

Native policy, unsupported-option behavior and licensing remain genuine pending
owner decisions recorded in Project 02/Arc01. These are not approval gates for
unaffected authorised fixes. Detail next slices against accepted source and ready
work, retaining all remaining root obligations. CDC independently reviews slices
and writes retrospectives; Sofie independently verifies this arc's composition.

## Version history

- 2026-12-28 · v1.0 · Opened after independent Arc01 acceptance. Qualified the
  roadmap's overbroad waits, moved early R10/95% work into S1, retained full R11
  and raw/safe outputs, and applied documented 256 MiB PNG budget.
