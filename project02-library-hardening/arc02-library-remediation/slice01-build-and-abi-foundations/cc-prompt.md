# CC implementation · Arc02 Slice01 · build and ABI foundations

Luna, CC (approved Luna 6 High), implement this first remediation increment and
return to Sol, CDC (approved Sol 6.1 High). Sofie independently accepted Arc01
composition at planning `adaeed6` and owns dispatch/higher-scale review. Same
explicit Autonomous Mode project authority and model selections apply. No agents,
push, merge, tag, publication or workflow/release mutation.

Project-relative prompt: `arc02-library-remediation/slice01-build-and-abi-foundations/cc-prompt.md`.
Confirm it is current. Source worktree `/Users/oubiwann/lab/music-comp/verovioxide/.worktrees/hardening`,
branch `hardening/0.4.0`, baseline `a2be888a958c96c88b1f9fec49c24d844058695f`;
native `7135340c3cbcdf3980e1c11c5311dab59fc17094`. Planning is orphan
`.worktrees/planning`; record actual dispatch HEAD. Revalidate clean state,
runtime, `VEROVIO_SOURCE_DIR`, native/output roots and ownership. Sofie hands you
source and planning mutation/index ownership explicitly. Preserve existing ignored
cache/evidence/bin outputs and main checkout. Sandbox startup may need a concrete
escalation because of the configured symlink root.

**Result:** fix B01/B02/B04/B05/B06/R09 and relevant early R10 tests; reach
>=95% actual included line coverage now. No upstream edits, license change,
public builder/JSON removal or pending native global/locale/exception policy work.
S1's native runtime remains unguarded; no hardened/prebuilt/release claim.

## Required reading and intake

Skill root (SKILLS): `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills`.
Reuse reliably loaded same-context material; recover missing/truncated content
in bounded complete reads. Record identity/extents and concise source-cited
contract readback in this slice's `artifacts/validation.md` before dependent edits.
Do not invent receipts or a separate intake artifact. Proceed after coherent
intake under existing authority; no extra permission gate.

| Kind | Exact material and purpose |
| --- | --- |
| Full | Source/planning/Project 02 AGENTS; this prompt/plan/six-row ledger; Project 02 and Arc02 plans/ledgers; Arc01 closing-report; Slice02 CDC verification: scope, accepted dependencies/qualifications and authority |
| Sections | Accepted roadmap `arc01-audit-and-remediation-plan/slice02-remediation-roadmap/artifacts/remediation-plan.md`: Contract/intake, root rows B01/B02/B04/B05/B06/R09/R10, S1, Validation/composition; apply later CDC qualifications where they supersede broad waits |
| Full | Root README, sys/data README; four manifests, native build.rs, C-char helper, existing query/options/PNG test and fixture bodies that will change; source-selected dependency/native consumers for each repair. Inspect source caller/definitions completely, not grep alone |
| Full entrypoints | collaboration-framework, project-management, work-verification, rust-guidelines, testing and software-design. Use current required authoring/intake/row-close rules already loaded; reload if unavailable in this context |
| Sections | Rust anti-patterns: scan all and read applicable entries, especially AP-09/15–17/25/33/68–69; core ID-13/18/39; unsafe US-03/09/19/21/31; Cargo build CG-BS-08–11 and publishing CG-PUB-11; read actual chapters before decisions |
| Full guides | testing 01-testing-discipline, 02-coverage-hardening, 03-validation-gates; project-management README plus 02–04; work-verification 01–05; engineering-methods 07-implementation-prompt-authoring (intake/readiness); software-design 03-names-as-promises, 05-units-and-valid-models, 08-boundaries-and-knowledge |
| Data / conditional | Inspect complete affected dependency/feature/target/source-input projection, resolved API sources and actual coverage report. Record selectors/counts/exclusions/errors separately from text reads. Load additional ownership/error/design/Cargo sections before consequential helper/refactor choices |

## Concrete recipe

1. **Correct source/output/input ownership in sys build.rs.** Discover explicit
   override, submodule or verified source archive before linking; reject an
   invalid explicit override even when an old shared cache exists. Remove the
   manifest-parent `target/verovio-cache` library shortcut. Use OUT_DIR-owned
   downloads/extraction/generated header/objects/archive, never mutate upstream
   or an override. Generate `git_commit.h` in a dedicated output include directory
   placed before native include directories; inspect quote-include precedence.
   Keep the current source list/definitions and working source fallback.
   Track every consumed source/header/include directory, build support and
   applicable environment input before any reuse path; let cc retain toolchain
   environment tracking. Cargo owns normal unchanged reuse. Preserve force-
   rebuild's explicit bypass intent without an always-changing rerun trigger.
   Protect old cache outputs rather than deleting them.
2. **Use target facts and real artifact identity.** Replace host cfg decisions
   with Cargo TARGET/target OS/env/arch. Enable `cc = {version="1",features=["parallel"]}`
   and Cargo jobserver scheduling. Keep C++20, existing platform definitions,
   archive names and target runtime linkage correct; prefer cc's target-aware
   compiler/standard-library behavior on source builds, consistent explicit
   linkage for prebuilt paths. Avoid duplicate/mismatched manual linkage.
   Emit a small deterministic JSON identity record next to the actual archive:
   target, Verovio/source identity, effective native build identity, archive path
   and digest. Mark the ABI **unguarded** now; S2 updates it when guards exist.
   Demonstrate Cargo JSON `build-script-executed` selects this package's exact
   out_dir, not find/head. Do not change the release workflow or claim new assets.
3. **Bound and verify actual I/O.** `ureq` 3.2 has `Body::into_reader`; stream
   chunks to an OUT_DIR temporary file while hashing/counting. Suggested documented
   caps: 64 MiB source archive, 512 MiB prebuilt archive, 1 MiB manifest. Check
   overflow/limit and expected digest before extraction/link publication, clean
   partials with owned temporary/RAII state, and use tar's safe extraction boundary.
   Reused extracted source must have verified identity, not an existence-only
   directory. Apply output/stream/hash fixes to both source and prebuilt branches;
   later B03 owns the candidate manifest/guard contract. Keep fallback only with
   bundled enabled; a prebuilt-only failure stays explicit. No new persistent
   cache service or configurable test endpoint is needed. Factor small private
   policy helpers only where they enable meaningful production-path tests.
4. **Restore 1.85 and portable C char.** In toolkit.rs::ptr_to_string use
   `*const std::ffi::c_char`, matching all sys declarations without casts. Use
   resvg 0.45.1 as the compatible candidate (retain optional png feature), adapting
   actual resolved APIs if necessary. Restrict test image to no defaults + png.
   Resolve Cargo.lock under the 1.85 contract; remove unused/yanked codec closure
   through normal feature/dependency resolution. Verify actual workspace checks/
   tests on 1.85 and a fresh consumer outside source ancestry, not metadata alone.
   Do not raise MSRV or silently change renderer semantics to make compilation pass.
5. **Meaningful early R10/coverage work.** Existing query tests conditionally
   search timemap text for `"id":"` and can assert nothing. Add a small fixture
   under `test-fixtures/mei/query-ids.mei`, derived from existing simple MEI
   notes, with explicit IDs `p02-c`, `p02-d` and `p02-measure`, quarter C4 then D4,
   explicit MIDI tempo 120 and enough valid structure for rendering. No external
   score is needed. Exercise every typed query with no conditional skips:
   page 1; D4 attributes pname=d/oct=4/dur=4; D4 onset 500 ms and MIDI pitch 62;
   notated ID equals supplied ID without expansion; expansion IDs are [""] in
   this nonexpanded document; missing Page/Time are 0, missing Attrs/Times/MIDI
   JSON are {}, missing notated ID is the supplied string, expansion sentinel
   remains [""]. Derive timings from the fixture, inspect native consumers and
   verify exact schema before assertions; no production helper as expected value.
   Include Elements membership and Features/Features::with_options using known
   fixture IDs/intervals. Use structured JSON parsing, not broad prefix checks.
   Add embedded-NUL failure cases for ID-taking queries; do not pin the current
   feature-options JSON escaping defect as a required failure contract.
   Add nondefault *supported* native options (scale=80, valid dimensions/margins)
   and assert native effective values. Preserve pending unsupported-option policy.
   For resvg compatibility, decode a small rendered PNG and check exact requested
   dimensions and known background pixels; use actual local fixtures and separate
   file-success/error cases where relevant. No invalid-value policy repair is
   required here. Keep serial native tests. Preserve the existing decoder and
   useful content assertions; do not ignore tests or shrink coverage selection.
   Inspect missed lines and add further meaningful applicable regressions until
   included line coverage is >=95%, carrying remaining R10 scope to later slices.

## Paths, proof and return

Allowed source paths: `crates/verovioxide-sys/build.rs`, its Cargo.toml and
README.md, optional private `build_support.rs` and tests/build.rs under that
crate (plus src/lib.rs only for test-module wiring, preserving raw ABI);
`crates/verovioxide/Cargo.toml`, root Cargo.lock,
`crates/verovioxide/src/toolkit.rs` C-char helper/tests,
`crates/verovioxide/src/{query.rs,render.rs,options.rs}` tests and necessary
resvg API adaptation,
`crates/verovioxide/tests/integration_test.rs`, `test-fixtures/mei/query-ids.mei`,
and root README only affected build/MSRV guidance. No unrelated production query/
option/runtime behavior repair. If private shared build-support tests need matching
build/dev dependencies, keep those additions minimal in the named sys manifest.

Start with make help. Run make format, inspect diff, make lint, make test,
make coverage; read >=95% included numerator/denominator and module gaps, with
sys/native exclusions. Run actual locked 1.85 workspace check/tests and fresh
consumer; targeted native-input checks must include invalid override despite old
cache, read-only source, changed header/override versus unchanged reuse, bounded/
corrupt I/O through production helpers and actual output identity. Use existing
commands/controlled local fixtures before introducing new machinery. Compile
available foreign targets with real toolchains; record unavailable target/native
sanitizer limits honestly. Do not deliberately run UB or treat current native
safety defects as fixed. Serialize builds/generation and stable-input checks.

Retain concise commands/results/intake and limits in artifacts/validation.md,
then real closing-report and all six ledger dispositions. Commit source separately
from planning, enumerating each actual staged path (never git add . or -A), with
both trailers below. Planning writes are this slice's ledger/close/artifact and
factual slice-plan status only. Return source/native/planning pins, both scoped
commits, diff, focused/full checks, actual coverage, preserved/remaining roots
and bubble-up. Release ownership via Sofie; CDC independently verifies. Five
corrective iterations maximum; preserve every issued prompt.

Co-authored-by trailers required, separated from commit body by a blank line:
`Co-authored-by: Codex <noreply@openai.com>`
`Co-authored-by: Billo AI <ai-engineering@billo.systems>`
