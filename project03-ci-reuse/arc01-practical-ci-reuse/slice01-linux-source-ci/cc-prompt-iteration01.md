# CC correction01 · query contract and PR-only cancellation

Luna, after Sofie hands back source/planning/index/build ownership, correct the
two findings in [CDC attempt01](cdc-verification.md). This is the first refinement
of the existing [Slice01](slice-plan.md)/[eight rows](ledger.md), not a new slice.
Preserve cc-prompt.md and the initial proposed close/evidence. Sol independently
reviews the return. No subagents, behavior changes or new investigation.

## Exact baseline and permitted paths

Source 9280adf36e7f14414c96d13849cb9b04ba0303ed on feature/ci-reuse;
release/0.4.x stays edadb30f006e8c9b964368ea483151f689f70d87. Native stays
7135340c3cbcdf3980e1c11c5311dab59fc17094 (5.7). Planning intake includes
CC 2b66306, Sofie c96e83f and the CDC review/open iteration. Recheck actual
pins/status and ownership before work. No main/release merge, native checkout/
shared config change or hardening/P04/P05 execution. All source changes remain
local on the existing feature branch.

Only these source paths are authorized:
- crates/verovioxide/tests/integration_test.rs: strengthen public query tests.
- test-fixtures/mei/query-ids.mei: small known-ID fixture, preferably byte-identical
  to the applicable fixture at reviewed 08439cd2c0bc89010b4993d824e1a639f89d0fcb.
- .github/workflows/ci.yml: correct concurrency grouping only.
- .github/CI.md: concise cancellation clarification if useful.

No production Rust/C++/build.rs/manifest/lockfile/threshold/exclusion/feature-
policy changes, PNG hardening or unrelated refactor. Preserve Paul formatting/
API/test and all existing workflow capabilities. Do not cherry-pick08439cd:
it also changes native producer, dependencies and ABI, outside this assignment.
Read only its selected query diff/fixture for appropriate already-reviewed ideas.
Do not copy the whole old block blindly; minimize future hardening conflicts.

## R01 · make the public query tests actually assert

The report 3842/4059=94.65% leaves seven typed element-query dispatches completely
unexecuted. Existing tests seek an id field in timemap text and can skip every
assertion; one notated-ID assertion is tautological. Replace conditional ID
search/if-let-Ok with a tiny explicit-ID MEI and unconditional successful/error
assertions through public Toolkit::get. Keep serial markers and the real
existing test cases; strengthen or regroup coherently without hiding tests.

Use two quarter notes C4/D4 at 120 BPM, known p02-c/p02-d IDs and a known measure.
Load the actual fixture and paginate before querying. Independent expected
observations include page 1, pname d/oct=4/dur=4, notated ID p02-d, scalar onset
500 ms, MIDI pitch 62/time 500/duration 500 and detailed 500–1000 ms timing. Parse
JSON, do not accept merely a brace prefix or compare only to the same production
helper. Check missing IDs where the existing public contract specifies sentinel
results and embedded-NUL rejection through ALL seven typed element queries:
Page, Attrs, Time, Times, ExpansionIds, MidiValues and NotatedId.

Do not freeze the old 5.7 non-expanded ExpansionIds [empty-string] quirk as a
new cross-version promise, or copy incidental feature-option/timing-boundary
assertions unrelated to the correction. The typed ExpansionIds route can be
covered with its real invalid-ID error contract. Known-ID successful page/
attribute/MIDI/time/notated checks plus all-query rejection should keep this
small and meaningful. Default detailed timing is intentionally correct for
5.7 and the accepted future fork fix; do not introduce expandNever, loosen it
to zero or repair the engine. Stock 6.5's known P02-D01 remains a separate
integration obligation until the already-accepted fork is consumed.

No required count of new tests or lines. The behavioral contract is the reason
for the tests; use the unchanged coverage report to establish the actual floor.
Do not add dead assertions, ignore/exclude code, remove useful tests, change
coverage instrumentation or claim native C++ is covered by Rust percentage.

## R02 · preserve all non-PR runs

Current workflow/ref grouping shares one concurrency slot for main/release
pushes. GitHub replaces an older pending run even when cancel-in-progress is
false. Group PRs by PR ref; give non-PR push/manual runs unique identities.
Recommended minimal expression: existing workflow prefix plus
(github.ref for pull_request, otherwise github.run_id), keeping
cancel-in-progress limited to pull_request. An equivalent simple solution is
fine if it preserves the contract. No new queue product or hosted experiment.

Validate same-PR grouping, different-PR separation and unique main/release/
manual identities. Run actionlint on the changed workflow and inspect branch
routing/boolean behavior. Keep the existing reusable workflow, cache keys,
manual/all-features and release platform/ref/upload contracts intact.
Official source: https://docs.github.com/en/actions/concepts/workflows-and-actions/concurrency.

## Checks, preserved limits and return

Use current root/planning/project/arc/slice instructions, work-verification,
Rust query/error/FFI guidance, testing/independent oracles and the precise
08439cd test context before edits. No new source/build behavior is assigned.
Start make help, run focused serial query tests, make format with scoped diff
inspection, make lint, make test and a FRESH make coverage. Read actual counts,
modules/exclusions and establish >=95% included lines. Record failures honestly;
no waiver. Add warnings-denied docs/actionlint and real example recipe checks
as affected; reuse unchanged first-pass native/cache/platform evidence with
explicit attribution instead of repeating expensive unchanged compilation or
adding a timing experiment. Caches/build outputs must remain in their existing
isolated ownership; preserve source trees/unknown outputs.

Current inherited prebuilt ShellCheck diagnostics and unavailable hosted
Linux/macOS/Windows/cache-save/restore runs remain disclosed. Exact default/
force-rebuild and real seeded all-features semantics stay in place. No remote
archive trust/download shortcut, no new MSRV or native safety claim.

Append a dated correction section or distinct iteration validation artifact
without erasing attempt01, update ledger/proposed closing-report with actual
source/planning/check pins and resolve both IDs explicitly. CDC owns verification
and final retrospective; do not self-accept. Commit only named changed source
paths and separate scoped planning evidence, both contiguous attribution trailers
and both parsed. Return all ownership/source status to Sofie for independent
CDC review. No merge, push, workflow trigger, tag, version, release or publication.
