# Arc02 · library remediation

Status: active. S1–S5/S7 timing/S8a/S9 are accepted at bounded scopes;
S6 is reconciled. S10 native bugs and S11 support-only capture enabler are
independently accepted and Sofie-reported pushed. S12 actual Rust/source/header/
FFI/prebuilt integration is active after Duncan accepted Project04 at df296c55
and resumed Project02. Project03 is accepted at bdb2176.
[S12 continuation01](slice12-fork-and-ffi-integration/cc-prompt-iteration01.md)
first reconciles CI histories, then integrates the accepted fork and bindings.
After S12 deliver [S14 · optional midly](slice14-optional-midly/slice-plan.md).
Arc02 composition remains open; accepted library merges before Project05 CLI.
Updated 2026-12-29. Implement all 25 accepted roots and review qualifications
as useful checked increments, retaining current native/integration limits.
Planning stays separate. Arc01 composition was independently accepted by Sofie
at `adaeed6d71d42feffa8b2f4d678f62f047e7a0be`; its source baseline is
`a2be888a958c96c88b1f9fec49c24d844058695f`, Verovio
`7135340c3cbcdf3980e1c11c5311dab59fc17094`.

Consume the [accepted roadmap](../arc01-audit-and-remediation-plan/slice02-remediation-roadmap/artifacts/remediation-plan.md)
with the [governing CDC qualifications](../arc01-audit-and-remediation-plan/slice02-remediation-roadmap/cdc-verification.md),
not its superseded broad dependency holds. Same explicit Autonomous Mode roles:
Luna CC, Sol CDC independent slice review, Sofie independent arc composition;
requested model/settings and scope persist from the project plan. CC/CDC make
no external writes; Sofie owns authorized tested fork pushes after acceptance.
Public issue/PR drafts await Duncan review; release remains paused. Check
current ownership/pins at each handoff.

The [current Operator decisions](../project-plan.md#operator-decisions-and-next-handoff)
supersede future 5.7-specific recipes. S1 remains an accepted historical 5.7
increment. All 25 roots need explicit 6.5 revalidation and retained/changed/new
boundary evidence; old proofs cannot be silently relabelled. Sofie preserved Paul's exact upstream contribution before S2, which recorded
complete C++ wrapper scope. S4/S5 delivered the stock 6.5/raw/resource/safe
migration; C exports alone still do not establish broader engine parity.

| Slice | Useful increment and actual dependencies | State |
| --- | --- | --- |
| [01 · Build and ABI foundations](slice01-build-and-abi-foundations/slice-plan.md) | B01/B02/B04/B05/B06/R09 and meaningful early R10; target/input/OUT_DIR truth, Rust 1.85 and >=95% included coverage. | Closed, CDC accepted b5d658f / native 5.7.0 |
| [02 · Toolkit capability roadmap (planning only)](slice02-toolkit-capability-roadmap/slice-plan.md) | Source-grounded 6.5 public Toolkit inventory, staged use-case roadmap and bridge comparison/proof plan; classify nodoc/beyond-Toolkit surfaces and define freshness/completeness checks. Prioritise ordinary 0.4.0 coverage and preserve all 25 hardening roots. | Closed; CDC accepted planning with explicit qualifications |
| [03 · Caller-contract hardening](slice03-caller-contract-hardening/slice-plan.md) | Integrated dc50036 / unchanged native 5.7: ZIP narrowing, page/range and safe-file validation, bounded PNG, MEI/JSON corrections and visible Paul pagination. Carries to stock 6.5 without bridge/native edits. | Closed; CDC accepted ca6faa1 after correction01 |
| [04 · Stock 6.5 producer/raw/resources](slice04-stock-650-producer/slice-plan.md) | Pinned engine producer, all 72 raw exports+editInfo compatibility, exact 15 data files, retired obsolete flags, own dual licensing/exact notices and working raw font registration. Existing safe API continues through C. | Closed; CDC accepted 8de13a6 / stock 7b6b58d; no engine patches |
| [05 · Direct CXX safe bindings](slice05-direct-toolkit-safe-bindings/slice-plan.md) | Direct Toolkit+narrow adapters, all supported receivers/owned lifetimes, Send/!Sync transfer proof, serialized safe entry points, observable fallback/error policy and ordinary new 6.5 capabilities/options. Raw C stays independent. | Closed; CDC accepted 2264938 after correction01; no native-safety claim |
| 06 · Behavior/feature follow-through | Remaining R05/R08/R10/R11 and feature/resource/query/PNG composition as identified by S4/S5; retain all caller tests and genuine user witnesses, no forced extra increment if already delivered. | No separate increment; completed caller work retained, remaining feature/package/quality obligations explicitly transfer to S8a |
| [07 · Native timing first](slice07-native-timing/slice-plan.md) | Focused D01 support and upstream-topic repair with direct C++/MEI before/after. | Closed; support 9ddc23b/topic 11bbf635 independently accepted and Sofie-reported push; Verovioxide integration pending |
| [08 · Consumer and delivery composition](slice08-consumer-delivery/slice-plan.md) | Remaining B03/B07/B08/B09/B10/R10, packages/features/MSRV/prebuilt/docs and exact third-party notices; current public API completeness claims must match the decided contract. Independent work proceeds as inputs allow; final matching native assets depend on actual native result. | Closed; S8a accepted a58eb78 and S9 local prebuilt follow-through accepted ae19c51. No release-ready claim |
| [09 · Verified local prebuilt contract](slice09-local-prebuilt-contract/slice-plan.md) | S8b follow-through: trusted local artifact/core/header/ABI identity, raw and private CXX consumers, real workflow and Make repairs, negative cases and package/quality follow-through. | Closed; CDC accepted ae19c51; no native overlay or final release assets |
| [10 · Native instance/write fixes](slice10-native-instance-and-write-fixes/slice-plan.md) | Independent C05/C03 commits/topics and eight-state native composition. | Closed; support 852c28e1/topics 5355dc18,d35ab706 independently accepted and Sofie-reported pushed; integration pending |
| [11 · Support capture hook](slice11-safe-host-capture-hook/slice-plan.md) | Minimal protected predicate guarding both redirects, default true, opted-out failure/no-op evidence, no upstream topic or default change. | Closed; CDC accepted 86695068 and Sofie reports push verified; safe Rust wiring remains S12 |
| [12 · Fork/FFI integration](slice12-fork-and-ffi-integration/slice-plan.md) | Exact fork producer/fallback, private safe-host adapter, complete Rust-facing CXX/raw exception containment, matching new local prebuilt and current consumer gates. | Active under continuation01; CI merge first, then fork/FFI; tracked7b6b58d and prepared unstaged866 at intake |
| [13 · Relocated comparison (Project04)](../../project04-verovio-rs-comparison/arc01-comparative-audit/slice01-full-audit/slice-plan.md) | Full audit-v2 diagnosis of immutable eaa3c251 product plus consumed native 8d42439; source/CI/package comparison, acknowledgement provenance and safe scratch correctness checks. | Paused/relocated to Project04; Sofie moves existing files. No parallel P02 audit activation |

Every repair owns its affected tests/docs as it lands; S8 is for remaining
composition, not a place to postpone every quality check. Root obligations stay
visible when portions land separately. Source branch commits are candidates,
not merged or published results. Keep raw/safe C03 failure checks, supported builder/JSON forms, documented
authorised removals, working examples and serial native tests. R11 now requires
the actual 6.5 bundled/runtime-font contract, not the obsolete selected-font tree. Numeric invalid-value policy is normal engineering:
256 MiB (268,435,456 bytes) per RGBA pixmap, checked before allocation, preserving
ordinary valid images; not a bound on total renderer memory.

Required code gates remain `make format` plus diff inspection, `make lint`,
`make test`, `make coverage` and >=95% actual included line coverage, with
meaningful root regressions, affected MSRV/features/native/package checks.
Report sys/native and unavailable platform limits. Use Cargo input tracking,
OUT_DIR and parallel cc rather than introducing an unnecessary cache product.
Existing unknown-owner outputs are protected. Retain baseline attribution and
review the actual changed inputs before reusing old evidence.

Duncan chose the native fork, superseding checked-copy changes. S7/S10 native
fixes and S11 capture hook are accepted; S12 integrates the chosen safe-host
requirements and contained FFI into actual Rust consumers.
Direct Toolkit migration is implemented and accepted in S5. Current delivery work is accepted
through S9, with final native-dependent revalidation outstanding. First-party licensing, unsupported typed
controls and obsolete font flags now have explicit Operator decisions. These
holds do not block unrelated authorised fixes. Detail next slices against accepted source and ready
work, retaining all remaining root obligations. CDC independently reviews slices
and writes retrospectives; Sofie independently verifies this arc's composition.

## Version history

- 2026-12-28 · v1.0 · Opened after independent Arc01 acceptance. Qualified the
  roadmap's overbroad waits, moved early R10/95% work into S1, retained full R11
  and raw/safe outputs, and applied documented 256 MiB PNG budget.

- 2026-12-28 · v1.1 · S1 independently accepted with its original 5.7
  scope. Added explicit 6.5 migration/delta before subsequent repairs, retained
  all 25 root obligations, replaced R11's obsolete selection contract with
  Duncan's mandatory-bundle/runtime-font choice and recorded authorised own-code
  dual licensing/removals/contributor preservation. Native repair moves to its
  own held slice; dispatch remains held for the current full-C++-surface question.

- 2026-12-28 · v1.2 · Next S2 is planning-only 6.5 Toolkit surface and
  living roadmap, following Duncan's direct-Toolkit direction. The implementation
  migration/delta remains a subsequent explicit assignment, not implicit code
  scope. Planning must preserve all 25 roots and propose source-grounded staging.

- 2026-12-28 · v1.3 · Opened planning-only S2 at integrated source
  `dc50036` (Sofie-attested unchanged S1 patch replay and Paul ancestry), pinned
  stock 6.5 archive and specified one shared living roadmap. Subsequent numbered
  migration/repair increments remain proposals pending this exact roadmap.

- 2026-12-28 · v1.4 · S2 proposed the [living capability roadmap](../artifacts/toolkit-capability-roadmap.md)
  against stock 6.5.0, with all 25 roots and the direct-Toolkit bridge
  comparison. CDC acceptance and Sofie’s arc composition remain pending.

- 2026-12-28 · v1.5 · S2 independently accepted with exact 85+3 and 25-root
  mapping, factual thread-local correction and full current-functionality
  preservation. Sofie sequenced one caller-contract increment under existing authority at dc50036 before
  migration. Reordered S3/S4 without weakening native holds or granting later
  engine execution. Living roadmap owns the same sequence and upgrade protocol.

- 2026-12-28 · v1.6 · Opened S3 caller contracts at dc50036/7135340.
  Corrected the prior attribution: caller-first is Sofie's sequencing under
  Duncan's existing Autonomous authority, not a new direct Operator instruction.
  Native/bridge holds and future6.5 behavior preservation remain unchanged.

- 2026-12-28 · v1.7 · S3 proposes the independent caller-contract increment
  at `ff76903` / native 5.7.0. Its [validation](slice03-caller-contract-hardening/artifacts/validation.md)
  records 96.60% included lines and real pagination and short-write checks.
  CDC review remains pending. S4 migration and native policy remain unassigned.

- 2026-12-28 · v1.7 · S3 attempt01 ff76903 reproduced its current tests
  and 96.60% report, but generic MEI path-byte preservation requires a narrow
  correction before acceptance. S4 remains unopened.

- 2026-12-28 · v1.8 · S3 accepted ca6faa1, 515 tests and 96.61% current
  included coverage. Opened S4 stock producer/raw/resources/licences, with
  runtime registration proven through raw APIs; S5 direct CXX and safe APIs
  separate. Correct Tinos notice supplements unchanged 15 stock files. No
  private native patch or publication authority added.

- 2026-12-29 · v1.9 · CC proposes S4 at `8de13a6` with stock
  `7b6b58d`. The [validation](slice04-stock-650-producer/artifacts/validation.md)
  records the 25-root delta, 498 tests and 96.90% included coverage.
  Native timing discovery P02-D01 and native policy remain open. S5 and S8
  retain their separate scopes. CDC acceptance is pending.

- 2026-12-28 · v1.9 · S4 accepted 8de13a6 with 498 tests and 96.90%
  report. Opened S5 direct CXX safe facade under explicit scoped ownership,
  observable legacy fallbacks/sticky errors, Send/TLS proof and binding-wide
  serialization. Native globals/raw clients/P02-D01 remain unresolved; no
  getter panic or custom cache is assigned.

- 2026-12-29 · v1.10 · [S5 proposed](slice05-direct-toolkit-safe-bindings/closing-report.md) at `a6969c4`, stock `7b6b58d`. Direct safe bindings and checked options pass 512 tests and 96.14% included coverage. Native policy and P02-D01 remain open. CDC acceptance is pending.

- 2026-12-29 · S5 [CDC attempt01](slice05-direct-toolkit-safe-bindings/cdc-verification.md)
  did not accept a6969c4. Independent512 tests/96.14% report pass; supported
  typed JSON/legacy forwarding regressions require preserved correction01.
  Stock 7b6b58d and native/P02-D01 holds are unchanged. Sofie's provisional
  effective-route locale containment awaits Operator policy review.

- 2026-12-29 · v1.11 · S5 correction01 proposed at `2264938` / stock `7b6b58d`. Restores typed JSON and forwarding compatibility. 518 tests, 96.19% included coverage. CDC recheck pending.

- 2026-12-29 · S5 correction01 accepted at 2264938:518 stable/1.85 tests,
  4994/5192=96.19% included lines; supported typed JSON/legacy forwarding
  restored. [CDC verification](slice05-direct-toolkit-safe-bindings/cdc-verification.md).
  Native/global/rawIO and P02-D01 remain open. No separate S6 residual;
  independent delivery follows as S8a, then S8b local prebuilt contract.

S6 disposition at S5 acceptance: R05 supported aliases/canonical keys, native
readback/Paul pagination and checked-versus-forwarded JSON are delivered in S5;
R08 loaded-state/owned queries and R12 escaped ordered JSON are delivered and
rerun through S3–S5, with genuine default timing retained under S7/P02-D01.
R11 exact bundled resources and six runtime routes/geometry are delivered in
S4–S5. R07 bounded/decoded PNG and file/range failures remain delivered S3
contracts and rerun in S5. R10 current 518 tests/96.19% floor is delivered.
Remaining feature all-target composition, package fixture consistency, fresh
dependency resolution and release-facing quality/docs belong to S8a below.
This closes the S6 caller increment by actual delivered work, not by waiving
native or delivery obligations. S7 native roots remain open.

- 2026-12-29 · Opened [Slice08 S8a](slice08-consumer-delivery/slice-plan.md)
  at 2264938/stock 7b6b58d after S5 acceptance. Feature/package/CI/docs residuals
  proceed independently of S7. Use verified native mac 13.3 default and explicit
  full-consumer/CI13.3; reject incompatible lower overrides with guidance.
  S8b verified local prebuilt contract remains a subsequent scoped assignment,
  with final native-policy-dependent assets held. No version/publication action.

- 2026-12-29 · S8a proposed at `a58eb784078c7a4c08771202dcea07569d61fbf7`; independent CDC review remains pending. S7 native policy and S8b prebuilt/release workflow contract remain open.

- 2026-12-29 · [S8a accepted](slice08-consumer-delivery/cdc-verification.md)
  at a58eb78/stock 7b6b58d, all eight rows. Independent518 workspace tests,
  no-default 333/PNG-only369 and 1.85 all-target check pass; report96.19%.
  Native13.3 output/package identities inspected; Sofie's exact-pin Rosetta/
  cross/README/19-output consumer results attributed. S9 owns independent
  local prebuilt/workflow/Make follow-through; S7 and final assets/version held.

- 2026-12-29 · Opened [numberedS9](slice09-local-prebuilt-contract/slice-plan.md),
  the S8b delivery follow-through, at a58eb78 after S8a acceptance3f6f543.
  A trusted local selection and measured raw/CXX consumers precede any asset
  claim. Preserve a future verified0.4.0 unprefixed-tag path without assuming
  remote assets. Workflow/Make failures must be exercised without publishing.
  S7-dependent revalidation,0.4.0 bump and final asset production remain held.

- 2026-12-29 · [S9 proposed](slice09-local-prebuilt-contract/closing-report.md)
  at `ae19c51c44283a820a60c7e64378eb087e71624e` with stock `7b6b58d`.
  Local trusted prebuilt production, raw/CXX consumption and workflow/Make
  follow-through have measured evidence. 521 unique workspace tests and
  4994/5192 included lines pass. Independent CDC review remains pending.
  S7 native policy and P02-D01, final revalidation and 0.4.0 assets/version
  remain held.

- 2026-12-29 · [S9 accepted](slice09-local-prebuilt-contract/cdc-verification.md)
  at ae19c51, eight rows. Current 521/513 tests and 19 output comparisons pass;
  archive integrity is per produced bundle, not independent byte reproduction.
  No separately ready implementation is assigned while native policy is held.
  The existing [living-roadmap decision point](../artifacts/toolkit-capability-roadmap.md#s7-native-policy-decision-point)
  records C01/C02/C04/C05/raw C03/P02-D01 options and recommends a narrow
  checked copy with unchanged submodule. This recommendation is not approval.
  Arc02 composition/acceptance and final native/profile/package/prebuilt refresh
  remain open; Arc03 also owns final artifact metadata/privacy/determinism.

- 2026-12-29 · [Slice07 timing](slice07-native-timing/slice-plan.md) opened
  after Duncan chose the fork. P02-D01 only; isolated develop topic creation
  assigned to CC, both develop refs preserved. Humdrum C05 and short writes
  C03 are separate independent follow-through. Sofie may push tested fixes
  after independent acceptance; issue/PR drafts remain local for Duncan.
  Fork integration into Verovioxide and remaining native policies are not
  automatically approved by this assignment.

S7 proposed on 2026-12-29. The focused native timing repair has separate
support and develop-topic commits and four-revision verification. See
[the Slice07 close](slice07-native-timing/closing-report.md). CDC review,
authorized fork push,
Verovioxide integration and remaining native policies are pending.

- 2026-12-29 · S7 timing accepted after independent four-state/actual-ABI
  builds and 96 cases. Sofie reports accepted heads pushed, develop unchanged.
  [S10](slice10-native-instance-and-write-fixes/slice-plan.md) is the next local
  assignment: two independent bug topics/support commits with individual and
  composition proof. Duncan's host stderr/locale/raw-control/FFI choice is
  recorded for later binding-local integration, not additional upstream policy.

S10 proposed on 2026-12-29. C05 and C03 have separate support commits and
develop topics with individual and combined native evidence. See
[the S10 close](slice10-native-instance-and-write-fixes/closing-report.md). CDC review, authorized fork pushes,
binding-local policy work and Verovioxide integration remain pending.

- 2026-12-29 · [S10 accepted](slice10-native-instance-and-write-fixes/cdc-verification.md),
  individual fixes and composition independently run from scratch; Sofie
  reports fork heads pushed. [S11](slice11-safe-host-capture-hook/slice-plan.md)
  is support-only and preserves ordinary capture defaults. S12 is the later
  coherent source/bridge/FFI/producer/prebuilt integration, not authorized
  execution by this packet. Whole-arc composition remains open.

S11 proposed on 2026-12-29. The support-only capture hook and its native
default/opt-out/failure checks are recorded in [the S11 close](slice11-safe-host-capture-hook/closing-report.md).
CDC review, authorized support push and S12 safe adapter integration remain
pending. Arc02 composition and release preparation remain open.

- 2026-12-29 · S11 independently accepted on 86695068 with fresh matching-header
  default/opt-out/unwind and S7/S10 native regressions. Sofie reports accepted
  support push verified. Opened S12 actual Rust/FFI/fork producer and matching
  local-prebuilt integration at ae19c51/stock 7b6b58d. Higher-scale acceptance,
  final release/version/assets and public issue/PR filing remain separate.

- 2026-12-29 · Duncan paused S12/builds and requested full independent
  comparative audit of ro-ag/verovio-rs eaa3c251, consumed native 8d42439.
  Opened S13 diagnosis only, all 69 tracked entries, source/test/build/CI/package
  and precise acknowledgement provenance. Sofie owns timing/primary research/
  CI recommendations. No fixes, external writes or added 0.4 requirements.

## Current resumption and integration dependency

Complete all plans, implement/review Project03 and merge CI into local
release/0.4.x first. Project04 then completes the full comparison. Assess each
recommendation; integrate accepted applicable changes into this plan/work, not
an automatic import of third-party findings. On P02 resumption reconcile new
CI with hardening's newer1.85/feature/native/package/prebuilt workflows without
overwriting/staging its detached native866 prematurely. Preserve actual pins.
S12, all25 roots/P02-D01, global/FFI guarantees, resource/notice/provenance,
quality/consumer/profile checks and independent composition remain obligations.
Add the6.5.0 support badge consistency TODO to affected shipped docs. After
independent Arc02 acceptance, merge reviewed library into release/0.4.x before
Project05 feature/vvoxide-cli. Final four-crate release belongs to gated Arc03.

2026-12-29 · Project04 transfer proposed. [comparison T01–T07](../../project04-verovio-rs-comparison/arc02-comparison-and-transfer/slice01-engineering-comparison-and-transfer/artifacts/comparison-and-transfer.md)
reinforces S12 and approved S14; native export stays default and synthesis
output is excluded. No child or arc acceptance is inferred. Resume only after
the independent P04 review/composition handoff, then reconcile CI and preserve
the detached native gitlink. Library integration precedes P05.

- 2026-12-29 · v1.12 · Duncan accepted Project04 and resumed P02. One staged
  S12 continuation preserves both CI/hardening histories and prepared native dirt,
  then coherent fork/FFI/source/header/local-prebuilt checks. No extra CI gate or
  higher-scale acceptance, S14/P05 activation or external authority is inferred.
