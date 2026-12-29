# CC assignment · Project 02 / Arc01 / Slice01 · full library audit

You are **Luna, CC**, requested by Duncan as **Luna 6 High**, in explicitly
authorised Autonomous Mode. Execute this diagnosis-only assignment and return
to **Sol, CDC (requested Sol 6.1 High)** for independent slice verification.
Sofie dispatches your context, coordinates build ownership and independently
reviews later arc/project composition. Requested model labels do not establish
an unreported backend identity; never invent that evidence. No subagent dispatch
is part of this assignment.

Assignment path, relative to Project 02:
`arc01-audit-and-remediation-plan/slice01-full-library-audit/cc-prompt.md`.
Initial assignment, no predecessor. Confirm it matches the current assignment
in `slice-plan.md`. Preserve this issued prompt unchanged.

## Outcome, authority and exact inputs

Deliver a complete, source-cited **code-auditing 2.0.0 diagnosis**, not repairs,
for every first-party library/build/tooling/test/example/docs surface at the
pinned revision. The next remediation-plan slice consumes your independently
accepted diagnosis. Duncan authorised a full audit and all relevant findings;
no additional time/effort cap was supplied. Scope-budget: complete first-party
coverage, consumed native contract traces, existing checks and focused witnesses.
No upstream engine audit, benchmark programme, broad security research or repeat
of unchanged failures. Stop named passes at an evidenced answer or named
missing-input/capacity boundary. If context headroom is inadequate, retain the
exact uninspected source/concept/concern bounds and report to CDC before claiming
completeness. Five actual refinement iterations maximum.

| Input | State |
| --- | --- |
| Source checkout | `/Users/oubiwann/lab/music-comp/verovioxide/.worktrees/hardening` |
| Branch and baseline | `hardening/0.4.0`, `a2be888a958c96c88b1f9fec49c24d844058695f` |
| Native submodule | `verovio`, `7135340c3cbcdf3980e1c11c5311dab59fc17094` (5.7.0) |
| Planning | `/Users/oubiwann/lab/music-comp/verovioxide/.worktrees/planning`, orphan `planning`; current committed Project 02 open set over intake `6a2ac7c54851b6f128ab5938b9fb26746e51ef4a` |
| Canonical skill root, abbreviated below as SKILLS | `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills` |
| Durable output | This slice's `artifacts/workbench/` plus normal slice close/ledger records |

Revalidate source/planning/native HEAD and dirt, effective cwd, runtime and
`VEROVIO_SOURCE_DIR`, relevant target/native-cache roots and mutation ownership.
Sofie has prepared native source and may supply baseline logs/probes. Treat
these as attributed evidence or leads; inspect primary source and draw your
own conclusions. Baseline observations do not prescribe desired finding counts.
The hardening tree's ignored `target/p02-evidence/` may contain oversight probes;
classify these as evidence, not shipped source, and preserve them.

**Binding:** no source edit, source formatting, source staging or source commit.
Do not repair code/tests/docs/manifests/workflows/native sources in this slice.
Temporary witness code/output under `/private/tmp` is allowed. Native and Cargo
checks can write caches/build outputs; coordinate ownership with Sofie before
running them, and do not race another build or recursive loader. Do not alter
lockfile/dependency versions, clean unknown-owned outputs, fetch new music,
replace fonts or initialise another native checkout. Protect the main checkout.
No push, merge, tag creation, publication, workflow dispatch or release/draft
mutation. Normal read-only network checks of dependency/release facts are within
the authorised audit; use supported tooling and record authoritative evidence.
Sandbox startup currently fails on its configured symlink root; escalate a
specific authorised command with its concrete purpose when necessary.

Planning mutation/index ownership passes from CDC through Sofie at dispatch.
Only mutate this slice's `ledger.md`, `closing-report.md` when real proposed
closure occurs, and `artifacts/**`. Source and parent project/arc plans remain
read-only. The slice plan may record factual intake/assignment status without
rewriting its contract; route scope/criteria changes to CDC. Do not create
`cdc-verification.md` or `cdc-retrospective.md`; CDC owns those after review.

## Required-reading manifest and intake

Read the following in order. Paths below resolve from the planning project or
source checkout as labelled; `SKILLS` is the literal absolute root above. A
required section includes its full content, tables/code and necessary definitions,
ending at the next peer heading unless an explicit range is given. Recover
truncation in contiguous bounded reads. Do not turn required-full into a skim.

| Kind and material | Exact scope and reason |
| --- | --- |
| Required-full: local instructions | Source root `AGENTS.md`, planning root `AGENTS.md`, Project 02 `AGENTS.md`; authority, placement, checks and both commit trailers |
| Required-full: current open set | This prompt, sibling `slice-plan.md` and `ledger.md`; current assignment, all eight rows and evidence home |
| Required-full: parent plans/ledgers | Project 02 `project-plan.md`, `ledger.md`, Arc01 `arc-plan.md`, `ledger.md`; current authorised scope, publication pause, roles and dependencies |
| Required-full: existing project context | Source root `README.md`, sys/data crate README; historical Project 01 plan and ledger are reference-only because they grant no new authority |
| Required-full: method entrypoints | `SKILLS/collaboration-framework/SKILL.md`, `project-management/SKILL.md`, `work-verification/SKILL.md`, `code-auditing/SKILL.md`, `testing/SKILL.md`, `rust-guidelines/SKILL.md`, `software-design/SKILL.md`, `cpp-guidelines/SKILL.md` |
| Required-section: contributor/intake rules | `SKILLS/engineering-methods/guides/01-engineering-methodology.md`: Notes for Codex, Implementation assignment authorship, Roles and Shared Invariants, Two-Contributor Workflow, Autonomous Mode (including subsections); `07-implementation-prompt-authoring.md`: Required reading and CC intake; roles/authority and honest receipt/readback contract |
| Required-full: audit v2 | `SKILLS/code-auditing/guides/01-audit-scope-and-map.md` through `08-runtime-and-boundary-checks.md`, all eight files, plus `templates/audit-record.md`; full source/concept/concern method and required report/handoff shape |
| Required-full: current planning/evidence method | `SKILLS/project-management/guides/README.md`, `02-canonical-planning-worktree.md`, `03-planning-top-down.md`, `04-closing-slices.md`; `SKILLS/work-verification/guides/01-ledger-discipline.md`, `02-evidence-strength.md`, `03-row-closure.md`, `04-silent-drop-checks.md`, `05-independent-verification.md`; necessary execution, preservation and proposed-close rules |
| Required-full: testing/design | `SKILLS/testing/guides/01-testing-discipline.md`, `03-validation-gates.md`; `SKILLS/software-design/guides/01-function-decomposition.md`, `02-complexity-and-responsibility.md`, `03-names-as-promises.md`, `05-units-and-valid-models.md`, `06-finding-shared-rules.md`, `08-boundaries-and-knowledge.md`; concrete concern passes and independent oracles |
| Required-section: Rust safety net and idioms | `SKILLS/rust-guidelines/guides/11-anti-patterns.md`: scan every AP heading/table row for applicability, read full AP-06, AP-09, AP-15–17, AP-24–25, AP-33–34, AP-68–69 and any other applicable entry before its pass. `01-core-idioms.md`: ID-13, ID-18, ID-30, ID-39; invariants, errors, resource cleanup, sentinels and borrowed boundaries |
| Required-section: Rust FFI/native build/package | `SKILLS/rust-guidelines/guides/09-unsafe-ffi.md`: US-01–03, US-09, US-16, US-18–24, US-27, US-31. `15-cargo/02-cargo-build-system.md`: CG-BS-08–11. `15-cargo/04-cargo-publishing.md`: CG-PUB-01–03, CG-PUB-10–12; exact ABI/ownership/global-state, host/target/cache/build/package/MSRV concerns |
| Required-section: C++ consumed boundary | `SKILLS/cpp-guidelines/guides/11-anti-patterns.md` full index/routine; `02-api-design.md` I.2 and I.30; `05-resource-management.md` R.1; `08-concurrency.md` CP.2. Entrypoint links incorrectly include `knowledge/cpp/`; installed guides actually live at `cpp-guidelines/guides/` as named here |
| Required-data: actual inventory | At pinned source: `git ls-files -z`, `git status --short --untracked-files=all`, submodule status and manifests/workflows/Make targets. Derive complete first-party paths, classify generated/vendor/data/output exclusions and relevant untracked source. Inspect full results losslessly, not a `head` sample. Separate data-query coverage from semantic reads |
| Required-full: first-party source population | Read every production Rust file and build.rs, all first-party tests (including inline), examples, manifests, Makefile, both workflow bodies and relevant shipped docs. Cargo.lock is required-data for exact resolved dependencies/rust-version/features and affected targets; query complete relevant entries/closure rather than treating an extension or a count as proof |
| Required-section: native source population | Compare every declared extern to `verovio/tools/c_wrapper.h` and `.cpp`; read each consumed implementation and its necessary definitions/callees in `include/vrv/{toolkit,resources,vrv,options}.h` and `src/{toolkit,resources,vrv,options}.cpp`, then other actual consumers as traces require. Native bounds are consumer contracts, not whole-engine completeness |
| Conditional: newly applicable concerns | Before a pass depending on additional Rust API/errors/ownership/concurrency/docs/performance/Cargo details, load the exact applicable chapter sections. If equality/order is involved load software-design `04-identity-and-equivalence.md`; if admission/retries matter load `09-atomic-admission.md`. Load relevant C++ exception/standard-library home sections for claims based on those rules. Discover any additional installed language/tool entrypoints; disclose absent specialists and apply common correctness checks |
| Conditional: coverage interpretation or source changes later | `SKILLS/testing/guides/02-coverage-hardening.md` when evaluating threshold gaps; it does not authorise repair here. No audit-time source changes are authorised |

Do not chase every reference-only history link as live instructions. Governing
local instructions and current assignment prevail; resolve binding conflicts
with CDC before affected work. Record concise required text extents, source
identity, conditional applicability and data-query selectors/results/errors in
`artifacts/workbench/<DATE>-audit-evidence.md` (or a dated report section if that
avoids a redundant file). Write a brief source-cited contract readback covering
population, native ownership/global risk, diagnosis-only authority, proof limits
and eight-row return. Receipts attest content loading; they do not prove
comprehension. Once intake is coherent, execute; this is no extra approval gate.

## Concrete audit route

Use named passes so all first-party source, concepts and concerns reconcile.
Record separate source bounds, concept owners/aliases/representations/consumers,
and applicable concerns with exact guidance. A whole-file read is necessary
where required but not sufficient to show a concept trace is complete.

1. **Map the product and its actual promises.** Start with root README, crate
   manifests/README and `make help`. Inventory tracked hidden configuration,
   full Rust/test/example surfaces, lockfile, fixtures and vendored resources.
   Record source vs generated vs upstream/data/output ownership and architecture
   evidence used or missing. Root docs plus crate/module boundaries and
   historical design context describe intent; missing architecture alone is
   not a defect. Build a concept map for handles/native global state, resource
   paths/fonts, strings/buffers, load recognition, options/JSON, pages, output
   paths/files, query identity/time, PNG sizing, target/native artifacts/cache,
   dependency/MSRV/features and package/release versions. Follow aliases and
   sinks rather than only matching literal names.
2. **Trace construction → load → render/query → drop across the FFI.** In
   `toolkit.rs`, follow `new`, `with_resource_path`, `without_resources`, `Drop`,
   the `unsafe impl Send`, shared/mutable receivers, string helpers, logging,
   resource mutation and every extern call. Compare **every** sys declaration
   against the pinned C wrapper header and implementation, argument/return
   widths, constness, bool conventions, buffer length narrowing, symbol coverage,
   string ownership/termination/invalidation and exception boundaries. Trace
   `SetCString`/`GetCString`, per-instance/native-static/thread-local storage and
   actual lifetime from native producer to Rust copy. Search global consumers
   and writers in native code; separate per-instance state from process-wide
   logging, ID/random/resource state. Derive what safe callers can do using
   two toolkits or concurrent static methods, not just one non-Sync handle.
   Do not claim the absence of Sync makes all native globals safe. Avoid running
   deliberate UB to prove source-evidenced unsoundness; bounded source traces
   and supported sanitizers/public witnesses may establish different claims.
3. **Compare public paths and promised failures.** Read all of `options.rs`,
   `query.rs`, `render.rs`, `toolkit.rs`, error/lib exports and their tests.
   Compare unified and legacy load sources, format selection, in-memory vs
   file sinks, option keys/enum values/defaults and actual native schema.
   Build a complete typed-key projection and compare it against native available
   options/native consumers; round-tripping the same Rust serializer is not
   proof that Verovio uses a key. Exercise small nondefault values independently
   where meaningful. Trace empty/unloaded/invalid input, NUL and invalid UTF-8,
   u32/int/usize conversions, page zero, reversed/boundary/overlarge page ranges,
   intermediate filesystem effects and partial success. Check PNG finite and
   nonfinite/zero/negative/large scales, dimensions/allocation and feature gates
   without creating unbounded allocations. Use chosen small witnesses and record
   what they cannot prove. Inspect long/flag-rich helpers for cohesive invariants
   versus scattered policy; do not propose extraction based on length alone.
4. **Trace resource feature truth end to end.** Compare data manifest features,
   unconditional or conditional `include_dir!`, `resource_dir`, extraction,
   `available_fonts`/`has_*`/default selection and safe-crate feature forwarding.
   Follow temporary directory ownership through native use and destruction.
   Inspect actual embedded/extracted/package selection, required Bravura/text
   baseline, font licenses/notices and pinned upstream provenance. Raw glyph/XML
   and score corpora are data; consume only local existing fixtures, and audit
   their integration/provenance instead of inventing content or reviewing every
   third-party glyph as authored code. Keep an accurate scope denominator.
5. **Trace build and distribution decisions.** Read all build.rs branches:
   source override/submodule/download precedence, cache identity and invalidation,
   archive verification/extraction and download limits, host vs TARGET, naming,
   platform/C++ flags/link directives, feature fallback and errors, writes
   outside OUT_DIR, environment rerun dependencies, source version consistency
   and parallel/cache reuse consequences. Compare both CI workflows, generated
   native artifact names/locations/hashes and runtime download consumer. Inspect
   current package manifests/lock/MSRV against resolved dependencies and documented
   feature claims. Distinguish static target risk from actually exercised target
   behavior. Audit current metadata/license/README/package inclusion and first
   consumer outside source ancestry; do not mutate existing release/draft state.
   Any missing registry sibling or platform run stays a named limitation.
6. **Check tests, docs and release promises as consumers.** Read every first-party
   test, inline unit module, serial marker, helper and example. Compare expected
   values to actual contracts and independently derived values, assertions to
   names promising round-trip/all fields/non-Sync, actual selected feature/test
   populations and CI/MSRV/platform coverage. Preserve useful independent oracle
   duplication and integration fixtures. Assess docs examples through their real
   type/feature/path semantics. Examine Make failure propagation and the exact
   meaning of `publish-dry-run`, root coverage exclusions and warning claims.
   Green checks prove their selected population only. Diagnose substantive gaps
   with reachable consequence or concrete change/testing burden, not checklist
   preferences or speculative rewrites.
7. **Reconcile and report.** Give source, concept and concern maps with inspected
   bounds/evidence; all applicable source must be accounted for. Mark absent
   only when the concern cannot apply and explain why; mark unknown with next
   source/guidance/owner/action. Include line/function, file/module, logical
   feature, crate, executable/example, codebase and workspace scales, with absent
   scales explained. Consolidate cross-language root causes once and cross-link
   the other reports. Preserve plausible alternative explanations and useful
   negative evidence. Modernization synthesis proposes smallest useful changes,
   preserved behavior, owners, prerequisites, compatibility class and regression
   checks. It is not the complete authorised repair plan or a source-change permit.

The initial leads visible in source include an unconditional data embedding
boundary, manually maintained extern declarations, a global-state-sensitive
Send promise, handwritten JSON keys, unsigned page-range capacity arithmetic,
and shared native cache decisions. Investigate independently; agreement with a
lead is not an acceptance criterion and disconfirmation is valuable evidence.
Sofie's available probes may sharpen a witness, but they cannot replace coverage.

## Checks and proof limits

Start with `make help` and inspect its effects. During diagnosis use existing
read-only gates and coordinated build/test/coverage checks. `make format` would
modify source and is held for remediation; use `cargo fmt --all -- --check` if
needed. Existing tests run unchanged. Do not serialise or rewrite tests to hide
baseline native-global failures, and do not reduce feature/test selections.
Ask Sofie for the owned native-check slot or available baseline evidence rather
than race shared caches. Exact useful checks include `make lint`, `make test`,
`make coverage`, `cargo test --workspace --locked`, affected no-default/all-feature
checks, Rust 1.85 checks and warnings-denied docs/package checks where available.
Choose the smallest adequate probes for individual findings; the audit does not
require repeatedly rebuilding identical baseline configurations.

Required gates that fail at baseline are findings/evidence, not audit-time repair
work. Record command, cwd, toolchain, selectors/features/env, result, exclusions,
limits and re-entry owner. Read actual coverage figures and denominator: root
llvm-cov ignores `verovioxide-sys` by filename and does not enforce 95%. Existing
platform/feature coverage may be incomplete. A source-grounded static diagnosis
can be complete while a specific platform runtime validation remains unavailable;
state the distinction. Miri cannot execute arbitrary native C++; record its
limits and do not present skipped native paths as soundness proof. No new broad
validator/wrapper product or fabricated test is required.

For example, to assess an invalid render-file failure, use an isolated temporary
destination containing known sentinel bytes, call the real API with the selected
invalid page and observe both its return and resulting bytes/existence. Contrast
with one small valid fixture/page. A nonempty file alone misses false success or
truncation. For an option key, trace the builder's emitted spelling to the native
reader and compare an independently chosen nondefault result; serializing then
deserializing the same spelling cannot establish native support. These are
inspection/proof recipes, not prescribed findings or a proposed replacement API.

## Outputs, commit and return

Capture `DATE` using `date +%Y.%m.%d`. Under this slice's `artifacts/workbench/`,
write the full v2 outputs:

- `<DATE>-audit-index.md`: pinned population, architecture/guidance sources,
  language/tool boundary map, coverage reconciliation, report links, root IDs and
  severity counts, external/platform/runtime limits and unresolved owners.
- `<DATE>-audit-results-rust.md`, `<DATE>-audit-results-cpp-boundary.md`,
  `<DATE>-audit-results-build-tooling.md` (or justified discovered language/tool
  slugs): findings by category/severity, inspected scales/concerns and bounded
  negative evidence. C++ report is explicitly a consumed upstream boundary.
  Build-tooling covers Make/shell/YAML/TOML and release integration; disclose
  absent specialist guidance and still apply all common checks.
- `<DATE>-audit-modernization-synthesis.md`: supported themes and repair
  directions, smallest useful moves, preserved code, owners/dependencies,
  local-refactor/compatibility/behavior-change classification and regression
  oracles, plus explicit deferrals/uncertainty and their re-entry evidence.
- Optional `<DATE>-audit-evidence.md` for concise intake/readback, reproducible
  witnesses/checks and durable supporting evidence when not already in reports.
  Use it for a concrete reproducibility need, not a redundant command archive.

Each finding has stable root ID, severity with consequence/exposure rationale,
pinned `path:line`/range, scale/category, trigger and caller observation,
violated promise or demonstrated burden, evidence and limits, plausible alternative,
a disconfirming check and repair direction. Severity is Blocker for shipped
bug/unsoundness/data loss/security exposure/unrecoverable failure, High for realistic
correctness risk, Medium for demonstrated reliability/understanding/testing/change
burden, Low for small local wording/maintenance costs. Do not inflate certainty
with severity or copy one cross-language cause as multiple root findings.

When the real work warrants proposed closure, write `closing-report.md` with
assignment/source/plan identity, all eight ledger rows, commands/evidence strengths,
silent-drop comparison, concrete bubble-up to Arc01, unknowns/owners and next
review action. Update ledger proposed dispositions with evidence explicitly
**attested**, not independent acceptance. Leave any unproved completeness row
open; no report-count or desired-finding quota can close it.

Before committing, inspect planning/source/index state and enumerate actual files.
Stage **only** this slice's `ledger.md`, `closing-report.md`, permitted factual
slice-plan updates if any, and individually named files created under its
`artifacts/`. Never `git add .`, `git add -A`, stage source, or include another
owner's paths. Use a scoped planning commit with both trailers, separated from
the body by a blank line:

```text
Co-authored-by: Codex <noreply@openai.com>
Co-authored-by: Billo AI <ai-engineering@billo.systems>
```

Return the exact issued prompt path, source/native/planning SHAs and dirty-input
qualification, scoped commit(s), report/close paths, concise coverage and findings
summary, checks/limits and unresolved decisions. Release planning mutation/index
ownership back through Sofie to CDC; do not begin repairs or the next slice.
CDC will independently inspect source/reports and reproduce relevant evidence.
