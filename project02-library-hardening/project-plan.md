---
project: project02-library-hardening
status: active
depends-on: ["Project03 reviewed CI integrated", "Project04 audit/recommendations assessed", "Verovio 6.5.0 target and clarified public wrapper contract"]
blocks: ["local 0.4.0 publication decision"]
related: ["project01-verovioxide", "project03-ci-reuse", "project04-verovio-rs-comparison", "project05-vvoxide-cli", "music-comp/verovioxide"]
---

# Project 02 · a hardened library and reviewable 0.4.0 candidate

Deliver a complete evidence-led audit, a remediation plan covering every
finding, the resulting fixes, and locally verified 0.4.0 release preparation
for the safe, sys and data crates plus the later Project05 CLI crate at the
final four-crate release gate. The first useful result is an independently
reviewed diagnosis that lets Duncan and CDC choose responsible repairs. The
usable implementation result belongs on `hardening/0.4.0`, with user docs,
tests, examples and packaging alongside the affected code. The final result is
a locally reviewable release candidate and publication packet, paused before
publication. This plan does not claim historical Project 01 acceptance.

## Current status · 2026-12-29

Implementation is ae19c51c44283a820a60c7e64378eb087e71624e on
hardening/0.4.0, with tracked stock Verovio 6.5 gitlink
7b6b58d8201a1f42245a09f20c024806bd9ae6ec. Sofie detached only the isolated
submodule at 86695068, unstaged; producer integration has not happened.
Arc01 is accepted. Arc02's
S1–S5, S8a and [S9](arc02-library-remediation/slice09-local-prebuilt-contract/cdc-verification.md)
are independently accepted at their recorded scopes; S6's caller obligations
were delivered through S3–S5 and residual consumer work through S8a/S9.
Current 521 workspace tests, 1.85 all-target checks, 513 local prebuilt tests,
19 output comparisons and 96.19% included Rust coverage do not certify native
safety or whole-arc readiness.

**Native route chosen:** Duncan created music-comp/verovio and directed
verovioxide-support fixes plus focused upstream contributions. The
[living roadmap](artifacts/toolkit-capability-roadmap.md#s7-native-policy-decision-point)
records this choice, superseding the checked OUT_DIR-copy proposal.
[Slice07 timing](arc02-library-remediation/slice07-native-timing/cdc-verification.md)
is independently accepted on support 9ddc23b/topic 11bbf635. Sofie reports both
accepted heads pushed atomically; both develop refs remain 7b81177.
[Slice10](arc02-library-remediation/slice10-native-instance-and-write-fixes/cdc-verification.md)
is independently accepted: support 72bf02d8→852c28e1 and topics 5355dc18/
d35ab706 pass individual and composition tests. Sofie reports those heads pushed
atomically; develop remains7b81177. Native support now contains the three
focused bug fixes, while Verovioxide still uses stock 7b6b58d.

[Slice11](arc02-library-remediation/slice11-safe-host-capture-hook/cdc-verification.md)
is independently accepted on support 86695068 after fresh matching-header native
checks. Sofie reports its push verified, develop unchanged. Defaults remain
unchanged; no upstream topic was added. [S12](arc02-library-remediation/slice12-fork-and-ffi-integration/slice-plan.md)
is resumed by Duncan after [Project04 acceptance](../project04-verovio-rs-comparison/closing-report.md#operator-acceptance-and-resumption--2026-12-29). [Project03 CI](../project03-ci-reuse/project-plan.md)
was accepted at bdb2176 on local release/0.4.x. [Project 04](../project04-verovio-rs-comparison/project-plan.md)
owns the relocated S13 audit and accepted comparison/transfer.
Current [S12 continuation01](arc02-library-remediation/slice12-fork-and-ffi-integration/cc-prompt-iteration01.md)
first reconciles CI history, then integrates the fork and contained FFI.

Duncan approved [optional midly support](arc02-library-remediation/slice14-optional-midly/slice-plan.md)
for 0.4.0. Deliver S14 after S12 and before library integration. Implementation
is pending. Ordinary MIDI exports remain available without the feature.

For the resumed increment, reconcile CI with hardening's newer workflows without overwriting
its unstaged detached 866 gitlink. Retain deliberate 1.85/fresh-resolution and
native/header/package/prebuilt gates. Deliver S12 and every remaining root plus
P02-D01, independently accept Arc02, then merge reviewed library implementation
into release/0.4.x BEFORE [Project05 CLI](../project05-vvoxide-cli/project-plan.md).
Project05 owns CLI/all examples/install/Make. Native 6.5.0 support badge consistency
is a Project02 TODO. Final release preparation waits for ALL projects/blockers,
four crates on release/0.4.x and independent composition; no publication.

Duncan explicitly chose: keep host stderr and locale intact in safe Rust,
document unsafe raw controls and contain C++ exceptions at FFI. Some third-party
warnings may remain stderr. This is later binding-local integration, not a
broader upstream-policy change. Verovioxide source/tracked gitlink/producer remain
unchanged; only the detached native working checkout is prepared. Arc02 composition, final native/profile/package/prebuilt
revalidation, version/assets and Arc03 remain open.

## Authority and current preflight

Duncan explicitly authorised **Project 02 in full Autonomous Mode**, including
full audit, a complete remediation plan, all fixes and local 0.4.0 release
preparation (release notes, tag readiness and crates.io preparation). This is
the explicit project-wide override of the framework's arc-default scope.
Local reviewed merges into release/0.4.x are now authorized in the explicit
project order; main remains protected. No Verovioxide push, publication or
external release mutation is authorized. Preserve
existing releases and drafts. Tag readiness is an inspected candidate SHA,
tag name and commands for later approval; creating a tag is not needed now.
Local commits are authorised and remain reviewable. Duncan separately authorized
tested fork pushes, owned by Sofie after independent acceptance; CC is local-only.
Issue/PR drafts await Duncan’s review before public filing. Do not trigger workflows
that upload release assets. A later publication decision belongs to Duncan.

| Input or owner | Recorded state |
| --- | --- |
| Implementation intake | `main` at `a2be888a958c96c88b1f9fec49c24d844058695f`, clean at intake |
| Implementation worktree | `.worktrees/hardening`, branch `hardening/0.4.0`, current ae19c51; root checkout protected |
| Historical audit/S1 native contract | Submodule Verovio 5.7.0 at `7135340c3cbcdf3980e1c11c5311dab59fc17094` in the hardening worktree |
| 0.4.0 native target | Duncan chose Verovio 6.5.0 only; tag `version-6.5.0`, commit `7b6b58d8201a1f42245a09f20c024806bd9ae6ec`, tar SHA256 `9a95980411f71cbf13e6a6f96bbd799768445819c4f17e33708158d16c19b52a` (Sofie-verified target; producer/raw/resources and direct safe migration accepted in S4/S5) |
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
| [02 · Library remediation](arc02-library-remediation/arc-plan.md) | Correct safe/native/resource/build contracts with meaningful regressions, documentation and required checks on `hardening/0.4.0` | Accepted Arc01 findings and complete remediation roadmap; split into coherent useful slices by root cause | Active; S1–S5/S8a/S9 accepted at bounded scopes, S6 reconciled; native fixes/capture enabler accepted in fork; S12 paused until CI integration and Project04 audit/recommendation disposition; old S13 relocates to Project04; arc composition remains open |
| [03 · Four-crate local 0.4.0 release preparation](arc03-local-release-preparation/arc-plan.md) | Integrated library+CLI source, all four packages/notes/install/examples, final native/profile/assets and local tag/crates.io packet | Project03 CI integrated, Project04 audit/recommendations disposed, Arc02 accepted and library merged, Project05 accepted/merged, every blocker resolved on release/0.4.x | Planned and blocked; no version/assets/tag/publication now |

Arc02's scope includes every accepted relevant finding, severity first and
ordered by real dependencies. No opportunistic rewrite or blanket deprecation
is pre-approved. Repair directions are hypotheses until source-grounded design
selects the contract. Consequential public API, lifecycle, compatibility or
architecture changes must be recorded before affected implementation. Ordinary
engineering choices inside the authorised contract continue autonomously;
ambiguous product/architecture choices return to Duncan through Sofie.

## Ordered execution and branch convention

All Project02–05 plans precede implementation. Duncan explicitly resolved
`release/<Major>.<Minor>.x`: release/0.4.x in .worktrees/release-0.4.x, rooted at
origin/main edadb30 with Paul preserved. No literal 0.4.x branch. Project03
feature/ci-reuse integrates first, Project04 diagnoses next, then Project02
assesses/integrates accepted recommendations and resumes hardening. Reconcile
workflow changes carefully, preserving the currently unstaged native checkout.
Reviewed library implementation merges locally before feature/vvoxide-cli.
Project05 includes all examples/install/Make and its reviewed CLI joins the
same release branch. Project02 Arc03 waits for all projects/blockers and four
crates. No main merge, push, remote workflow action, tag or publication.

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

Release preparation waits for the ordered projects and four integrated crates
on release/0.4.x. It must inspect every generated package boundary, local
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

## Operator decisions and next handoff

These choices supersede future portions of the original 5.7 roadmap, not its
historical observations or accepted S1 evidence. Every one of the 25 root IDs
and all reviewer qualifications remain tracked and must be revalidated at 6.5.

- **Target 6.5.0 only for 0.4.0.** Migrate build/FFI/resources and perform a
  focused full boundary delta audit before relying on old findings or proofs.
  Source selection must not silently choose a different engine version.
- **MIT OR Apache-2.0 throughout first-party code.** Update own metadata and
  corresponding licence texts/docs. Preserve third-party rights/provenance;
  this choice does not relicense Verovio or its fonts/dependencies.
- **Remove unsupported fields/builders in 0.4.0 and document migration.**
  Verify against 6.5: the non-equivalent `svgXmlDeclaration`,
  `svgFontFaceInclude`, `midiTempo`, `midiVelocity` typed controls were removed in S5; retain useful supported controls by correct `measureMinWidth`
  and `expand` mapping. Do not remove supported APIs by inference.
- **Follow 6.5.0; retire obsolete font flags and document runtime registration.**
  Replace old selected-font-tree plans with the actual 15-file native data set:
  Leipzig default, Bravura fallback, four Tinos text faces and matching support
  files. Verify exact bytes/notices and real load/render behavior. Document
  and test runtime registration of user-supplied fonts with matching SMuFL
  metadata; do not redistribute obsolete assets merely for a test. Historical
  Liberation provenance remains historical, not a new bundled requirement.
- **Preserve the merged contributor.** Sofie fetched exact upstream main
  `edadb30f006e8c9b964368ea483151f689f70d87`, Paul Schuegraf's PR #1
  (@pschuegr), with `system_max_per_page`. After S1 acceptance, Sofie preserves
  the old accepted S1 tip under a local branch and replays only the two
  unpublished source commits onto that upstream commit. Preserve attribution,
  add release credit and test visible one-system-per-page behavior at 6.5
  (`systemMaxPerPage`, native range 0..24), not only serialization.
- **Fork chosen for native fixes.** Duncan created music-comp/verovio and chose
  verovioxide-support plus focused upstream contributions, superseding the
  proposed private OUT_DIR changes. The first assignment is local timing only.
  Duncan subsequently chose safe-host stderr/locale preservation and FFI
  containment for later binding-local work; no
  unguarded prebuilt or blanket native policy is silently accepted.

Duncan endorses designing directly against **`vrv::Toolkit`**, with the
medium/long-term aim that Rust users have the same capabilities as C++ users,
staged where necessary. The accepted planning slice produced a source-grounded
6.5.0 public Toolkit inventory and one linked living staged roadmap, prioritising
ordinary 0.4.0 Toolkit capabilities. It must classify lifecycle/operating
environment/options, documented API including `PrintOptionUsage`, nodoc public
capabilities and extension boundaries into score traversal/editing, rendering
devices/callbacks and other engine subsystems. A count of C exports alone does
not establish coverage; reconcile the published 100% claim honestly.

S2 compared CXX, a handwritten direct adapter and upstream C against
use cases, failure/ownership/build/MSRV/package/upgrade costs. S5 delivered
CXX+narrow adapters with owned receivers/lifetimes, serial safe entry points,
fallible alternatives and observable legacy fallbacks. Raw73 remains separate.
Sofie preserved Paul's original commit at contributor integration dc50036;
S4 then migrated native/resources to6.5, and S8a credited/tested his pagination.
The [living roadmap](artifacts/toolkit-capability-roadmap.md) retains the
historical85+3 inventory and current 69+3 route map,16 nodoc classifications
and longer-term capability stages. Those future stages confer no execution
authority. S9 completes the independent local prebuilt/Make/workflow increment;
native timing work now starts in the approved fork; remaining compatibility
policies are distinct, not a pending bridge selection.

Rust 1.85, meaningful tests and >=95% included line coverage remain required.
Ordinary independent repairs may proceed when their actual inputs/ownership are
ready; the holds above apply to their named work, not every unrelated fix.

## Version history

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

- 2026-12-28 · v1.4 · S1 accepted at `b5d658f` / native 5.7.0, six rows,
  >=95% included line coverage. Recorded Duncan's 6.5-only, first-party dual
  licence, unsupported-control removal and runtime-font/flag decisions plus
  contributor preservation. Kept the native-overlay hold and new unresolved
  complete-C++-wrapper surface question explicit; dispatch waits for Sofie's
  clarification/integration handoff. Historical diagnosis remains preserved.

- 2026-12-28 · v1.5 · Duncan endorsed direct `vrv::Toolkit` design and a
  staged capability/freshness roadmap. Next assignment is planning-only surface
  inventory/bridge comparison, prioritising ordinary 0.4.0 capabilities; it
  grants no later execution. Hardening ownership returned to Sofie immediately
  after S1 acceptance for contributor integration; CDC keeps planning ownership.

- 2026-12-28 · v1.6 · CC proposed the [6.5 capability roadmap](artifacts/toolkit-capability-roadmap.md)
  for independent review. Implementation migration and native-policy decisions
  remain unassigned and held respectively.

- 2026-12-28 · v1.7 · S2 roadmap accepted at planning scope with exact 85+3
  declarations and 25 roots, current behavior preservation and native hold.
  Sofie's caller-first sequencing under Duncan's existing authority opens independent safe fixes at integrated
  dc50036; bridge/stock 6.5 migration remains a later resolved design assignment.

- 2026-12-28 · v1.8 · Opened [S3 caller contracts](arc02-library-remediation/slice03-caller-contract-hardening/slice-plan.md)
  at integrated dc50036 with unchanged5.7 native. Attribution correction:
  caller-first sequencing is Sofie's decision under Duncan's existing authority.
  No new direct Operator instruction or bridge/native approval is claimed.

- 2026-12-28 · v1.9 · CC proposed [S3 caller contracts](arc02-library-remediation/slice03-caller-contract-hardening/closing-report.md)
  at `ff76903` with native 5.7 unchanged. CDC independently reviews the
  eight rows. Bridge/6.5 migration and held native decisions remain open.

- 2026-12-28 · v1.10 · S3 corrected path behavior independently accepted
  at ca6faa1, 515 tests and 96.61% included coverage. S4 now migrates stock 6.5
  producer/raw/resources and own dual licensing, keeping existing safe callers
  on C until separate S5 direct CXX. Six raw font routes are demonstrated now;
  safe ergonomic routes remain S5. Stock Tinos notice discrepancy is documented
  with a separate pinned correct notice, not edited resource bytes. Native
  policy/overlays and publication remain held.

- 2026-12-29 · v1.11 · [S4 proposed](arc02-library-remediation/slice04-stock-650-producer/closing-report.md)
  at `8de13a6` / stock `7b6b58d`. The local producer, raw API and resources
  use 6.5.0. The native timing discrepancy P02-D01 remains open for policy
  review. S5 safe CXX, S7 native policy and S8 release composition remain
  separate. No publication authority was exercised.

- 2026-12-28 · v1.11 · S4 accepted at producer/raw/resource scope, 498 tests,
 96.90% included coverage. P02-D01 adds a default timing defect beyond the
 original 25 roots; native owner/Operator resolution is required before release,
 not silently supplied through expansion options. S5 migrates safe CXX with
 all supported behavior, owned lifetimes, serialized entry points and proven
 Send/!Sync. Legacy getters keep documented fallbacks with accessible native
 errors and try_* alternatives, no new panic. Native repairs remain held.

- 2026-12-29 · v1.12 · [S5 proposed](arc02-library-remediation/slice05-direct-toolkit-safe-bindings/closing-report.md) at `a6969c4`, stock `7b6b58d`. Safe direct Toolkit access and ordinary capabilities are locally exercised. 512 tests and 96.14% included coverage. S6 behavior composition, S7 native policy including P02-D01, and S8 release preparation remain separate. CDC acceptance is pending.

- 2026-12-29 · S5 [CDC attempt01](arc02-library-remediation/slice05-direct-toolkit-safe-bindings/cdc-verification.md)
  did not accept a6969c4. Independent512 tests/96.14% report pass; supported
  typed JSON/legacy forwarding regressions require preserved correction01.
  Stock 7b6b58d and native/P02-D01 holds are unchanged. Sofie's provisional
  effective-route locale containment awaits Operator policy review.

- 2026-12-29 · v1.13 · [S5 correction01](arc02-library-remediation/slice05-direct-toolkit-safe-bindings/closing-report.md) proposed at `2264938`, stock `7b6b58d`. 518 tests and 96.19% included coverage. Native policy and release work remain open.

- 2026-12-29 · [S5 accepted](arc02-library-remediation/slice05-direct-toolkit-safe-bindings/cdc-verification.md)
  at 2264938/stock 7b6b58d after compatibility correction:518 stable/1.85 tests,
  96.19% included lines. All69+3/16 and 25+P02-D01 accounted. No native-policy
  or release acceptance. S6 has no distinct caller residual; feature/package/
  quality follow-through moves to independent S8a, prebuilt contract to S8b.

- 2026-12-29 · [Slice08 S8a](arc02-library-remediation/slice08-consumer-delivery/slice-plan.md)
  opened for actual remaining independent feature/package/MSRV/CI/docs work at
  accepted 2264938. S6 caller obligations are explicitly reconciled in Arc02.
  S7 native policy and S8b local prebuilt/final asset obligations remain separate.
  No new release/publication authority or version bump.

- 2026-12-29 · S8a consumer-delivery candidate `a58eb784078c7a4c08771202dcea07569d61fbf7` proposed for independent review. Native policy, prebuilt contract and release preparation remain open.

- 2026-12-29 · [S8a accepted](arc02-library-remediation/slice08-consumer-delivery/cdc-verification.md)
  at a58eb78/stock 7b6b58d with eight rows/518 current tests and 96.19% report.
  Packages, features,1.85,CI/docs and native 13.3 have bounded evidence.
  S9 (S8b follow-through) owns local prebuilt/workflow/Make residuals; native
  policy and P02-D01 plus final version/assets/release composition remain held.

- 2026-12-29 · [Slice09](arc02-library-remediation/slice09-local-prebuilt-contract/slice-plan.md)
  opened as S8b follow-through at a58eb78: verified local prebuilt trust/
  identity/raw+CXX consumers and workflow/Make repair. Future0.4.0 asset naming
  retains unprefixed tags; no remote availability, upload or final production
  is authorized. Native policy/default timing and final bump/assets remain held.

- 2026-12-29 · [S9 proposed](arc02-library-remediation/slice09-local-prebuilt-contract/closing-report.md)
  at `ae19c51c44283a820a60c7e64378eb087e71624e` with stock `7b6b58d`.
  Local trusted prebuilt production, raw/CXX consumption and workflow/Make
  follow-through have measured evidence. 521 unique workspace tests and
  4994/5192 included lines pass. Independent CDC review remains pending.
  S7 native policy and P02-D01, final revalidation and 0.4.0 assets/version
  remain held.

- 2026-12-29 · [S9 independently accepted](arc02-library-remediation/slice09-local-prebuilt-contract/cdc-verification.md)
  at ae19c51/stock 7b6b58d:521 workspace and 513 prebuilt tests,19/19 outputs,
  96.19% included report, packages/negatives/Make/workflow evidence with limits.
  Independently built archives differ; Arc03 retains final metadata/privacy/
  determinism and per-produced-bundle digest checks. Top-level status now
  reflects completed migration/delivery and the held S7 decision, not old S3
  proposals. No Arc02 acceptance or new native/release assignment.

- 2026-12-29 · Preserved issued planning history and corrected Git trailer
  spacing. The [planning revision map](artifacts/planning-pin-map.md) resolves
  the earlier references to identical trees. No implementation or acceptance
  decision changed.

- 2026-12-29 · Fork route chosen and focused Slice07 native timing opened.
  Support7b6b58d and both develop refs7b81177 are independently pinned locally.
  CC may create a separate develop topic/worktree and commit the minimal fix;
  Sofie owns authorized tested fork pushes after CDC acceptance. Drafts await
  Duncan review; no Verovioxide producer/gitlink or release change assigned.
  [Planning pin map](artifacts/planning-pin-map.md) resolves normalized historical
  planning revisions; issued evidence wording and implementation pins remain intact.

- 2026-12-29 · S7 timing accepted on support 9ddc23b/topic 11bbf635 after
  independent fresh builds,96 cases and true CMake-ABI replay. Sofie reports
  authorized atomic fork pushes; no issue/PR filing. S10 opens independent
  C05/C03 topics, two support commits and composition proof. Safe-host stderr/
  locale/raw-control/FFI requirements are now Operator-decided for later
  integration; no broad upstream policy changes or Arc02 acceptance.

- 2026-12-29 · S10 independently accepted on the named support/topic commits
  after fresh eight-state proofs; Sofie reports accepted atomic fork push.
  S11 opens a support-only one-predicate capture enabler, defaults unchanged.
  S12 hardening/producer/FFI integration remains unassigned; current Rust source,
  native gitlink and release state are unchanged.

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

- 2026-12-29 · Duncan reordered all work: complete Project02–05 plans first,
  then Project03 reviewed CI into release/0.4.x, Project04 audit/recommendation
  disposition, resumed P02/CI reconciliation/S12 and accepted library merge,
  Project05 CLI merge, finally P02 Arc03 four-crate preparation. Convention:
  `release/<Major>.<Minor>.x`, worktree .worktrees/release-0.4.x. No main or
  remote action is authorized.

- 2026-12-29 · v1.4 · [P04 transfer T01–T07](../project04-verovio-rs-comparison/arc02-comparison-and-transfer/slice01-engineering-comparison-and-transfer/artifacts/comparison-and-transfer.md)
  reinforces S12/S14 and Arc03; no new blanket capability requirement.
  Duncan excludes synthesis output from Verovioxide and vvoxide. Native MIDI
  export and optional midly interpretation remain in scope. P04 comparison
  review/composition and the resumption handoff remain pending. Preserve the
  25 roots plus P02-D01, native/FFI limits, Paul’s credit and 6.5 badge TODO.

- 2026-12-29 · v1.5 · Duncan accepted Project04 at df296c55 and explicitly resumed
  Project02 Autonomous Mode. S12 continuation01 merges accepted CI history from
  release bdb2176 into hardening ae19c51 first, preserving unstaged native866,
  then integrates actual fork/FFI/provenance and current gates. S14 follows;
  synthesis is excluded, P05/release remain later, external boundaries unchanged.
