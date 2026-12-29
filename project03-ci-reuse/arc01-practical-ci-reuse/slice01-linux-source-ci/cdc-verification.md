# CDC verification · Project03 Slice01

Current: ACCEPTED after correction02 at
bdb2176b7dd11317de024bc142845fb9e37c0008. All eight rows are independently
verified; S02/local integration and higher-scale composition remain pending.

## Attempt01 · 2026-12-29 · correction required

Sol independently reviewed source 9280adf36e7f14414c96d13849cb9b04ba0303ed,
CC planning 2b6630685ad3090021c03a0ae430b43967dfb74a and current planning
c96e83ffadaacae78d0cb813f741ac66eb6def04. **Not accepted:** the inherited
coverage gate and one introduced workflow behavior require
[iteration01](cc-prompt-iteration01.md). No source changes, merge, remote action,
hosted workflow or timing experiment was performed by CDC.

### Independent checks and preserved evidence

The sole source parent and unchanged release/0.4.x are exact origin/main
edadb30f006e8c9b964368ea483151f689f70d87. Paul ancestry, field/builder/test
and native gitlink 7135340c3cbcdf3980e1c11c5311dab59fc17094 remain intact.
All six changed files were read. options.rs changes only assertion formatting.
The existing prebuilt platform matrix/artifact/upload steps remain; the upload
job retains its explicit contents:write permission despite the new read default.
The tag-ref guard matches validation and production to one caller ref.

Fresh CDC runs in /private/tmp/p03-cdc-s01.ERLjt1 passed cargo fmt check,
make lint, make test (304+80+23+8 runtime and 80+4+1 doctests = 500), and
warnings-denied source documentation. Existing Cargo/native outputs were reused
with exact supplied 5.7 archive, source override and compiler-cache environment;
this is independent command execution, not a new cold native build. The read-only
format check avoids a CDC source rewrite; CC's make format/diff evidence is
retained. Native compilation 315 misses/315 repeat hits remains CC-attributed.

Both actual example commands, routine source selection and seeded real
all-features fallback, ran independently. XML parsing shows 16 note groups in
each SVG, matching 16 pitched MusicXML notes. CC's 32 class-prefix matches include
noteheads and are not 32 musical notes. Output byte hashes vary with generated
IDs; no byte-equivalence or timing assertion is made. One initial CDC parser
assertion incorrectly used the 32 prefix count; deriving the oracle from the
fixture resolved that verifier mistake. A subsequent path typo in the scratch
check was also corrected; neither changed product source or the findings.

A separate four-compile CDC cache control retained the default input validation:
unchanged input hit once, changed header and changed flag missed; actual
program outputs were 1,1,2,5. Counters were 1 hit/3 misses. It used its own scratch
cache, not altered CC counters, and is a correctness check rather than a
benchmark or full native input-tracking proof. The current workflow's native/
compiler/recipe keys and force-rebuild route were traced against old build.rs.

Exact identity/ref shell bodies were independently extracted from current YAML.
Identity ran successfully in CC's isolated clean clone at 9280adf with matching
source-validation.yml and native pin. Matching tag passed, branch mismatch and
empty tag failed. Git metadata/refs of existing source/native repos were untouched.
New routine/reusable/manual workflow actionlint checks pass, and prebuilt syntax
passes with shellcheck disabled. CC's recorded six full-prebuilt ShellCheck
warnings match its byte-exact original baseline and remain inherited. The local
actionlint binary reports a development build, SHA256
fde9fd38d54856adb36ed11b069c5c82ea9e9f91f3f2d82a31f7a740d7558f04;
no unavailable version identity is invented. Diff checks pass.

The current coverage report was independently regenerated FROM CC's existing
unchanged instrumented profiles, not from another coverage test run. It confirms
3842/4059 included lines, 94.65%, 217 missed. Sys/native exclusions are unchanged.
The complete coverage rerun belongs to the correction. Hosted Linux stable/beta,
macOS/Windows, GitHub cache restore/save and actual PR queue behavior have not
been executed locally. Current source tests ran on local arm64 macOS/Rust 1.95.
No MSRV 1.85/native semantic safety or release-readiness claim follows.

### P03-S01-R01 · required coverage gate unmet

Row 06 remains blocked, exactly as CC reported. make coverage exits zero without
enforcing 95%; its 3842/4059 result is below the mandatory floor. This is inherited,
not a CI behavior regression, and does not justify a waiver or arbitrary test
changes. QueryOutput's seven element dispatches at query.rs:117–119,155–157,
195–197,235–237,275–277,315–317,355–357 are entirely unexecuted. Current
integration tests951 onward search timemap text for an id field and can skip
all assertions. The notated-ID assertion is also tautological.

Repair only the meaningful test contract: stable explicit IDs, unconditional
public get queries, exact page/attribute/MIDI/timing results and invalid-ID
errors. Selected fixture/expectations from independently reviewed 08439cd are
available; do not cherry-pick its producer/dependency/native changes or freeze
old expansion quirks. No production/API/behavior change is authorized. Rerun
unchanged root gates and inspect actual included population and >=95% result.

### P03-S01-R02 · non-PR pending runs can be cancelled

ci.yml:13–15 groups every event by workflow/ref. Conditional cancel-in-progress
protects a running main/release run, but not a pending one: with one running and
one pending push on the same branch, a third replaces/cancels the pending push.
That violates the project's PR-only cancellation contract. This new behavior
is distinct from inherited prebuilt limitations.

GitHub's [official concurrency documentation](https://docs.github.com/en/actions/concepts/workflows-and-actions/concurrency)
confirms default groups permit only one pending run and replace older pending
runs. Keep PR runs grouped by their PR ref, but give push/manual events a unique
run identity; for example workflow + (PR ref if PR, otherwise run_id), retaining
conditional PR cancellation. No hosted experiment or new queue mechanism is
needed. Check syntax and explicit PR-versus-push/manual group cases.

### Eight-row walk

| Row | Attempt01 disposition |
| --- | --- |
| 01 | Verified at 9280adf. Exact base/release ancestry, Paul, native pin, scoped files and clean source checked. |
| 02 | Substantive populations preserved. Linux stable/beta source routing inspected; local root 500/doc/example checks pass. Hosted limits remain. |
| 03 | Source/recipe/compiler/feature guards and default ccache validation are sound at this scope; independent scratch content checks pass. Native hit proof is CC-attributed. |
| 04 | Correction required for R02. Manual macOS, real safe all-features fallback, release-ref guard, upload permission and original release matrix otherwise preserved. |
| 05 | Verified. Pure formatting and Paul test semantics preserved; format/lint pass. |
| 06 | Blocked by R01. Independent tests/lint/docs pass; existing coverage data confirms 94.65%, requiring corrected tests and a fresh coverage run. |
| 07 | Shipped descriptions accurately separate routine/default/bundled from all-features fallback and later hardening/native/MSRV obligations. Recheck any changed concurrency description. |
| 08 | Truthful initial packet/source scope/trailers checked; retain it and return a new corrected source/planning pin for independent review. No acceptance/merge yet. |

All higher-scale rows remain open. Slice02/local CI integration cannot start,
and P04/P02/P05 stay paused. Preserve this attempt and the issued initial prompt.

## Attempt02 · 2026-12-29 · minimal correction02 required

Exact source ba2ade87829acc39942066742986dc1babd3ef9d, planning
0659ac496b1e1d1e7a88fdc65903918e5fb83fcd. The full source SHA is verified
against Git and all committed correction evidence; the earlier shortened chat
omitted its last d, but the records are correct. Parent is 9280adf; release
remains edadb30 and native 7135340. Only the four authorized correction paths
changed. Fixture bytes exactly match reviewed 08439cd. Both source trailers parse.

Fresh independent formatting check, make lint, make test and make coverage
passed in /private/tmp/p03-cdc-c01.ZW4r3b, reusing validated native/Cargo outputs
without a cold native rebuild or timing experiment. Actual tests total 501;
fresh coverage is 3863/4059=95.17%, 196 missed, query 176/176=100%. Denominator
and exclusions are unchanged. No library code, dependency or threshold changed.
The positive known-ID oracles now execute unconditionally, missing-ID results
and all seven NUL rejection routes are meaningful, serial markers remain and
no tests were hidden. R01's coverage/vacuity repair is resolved at this scope.

R02 is resolved: PRs use their ref and non-PR events their run_id; cancellation
is still PR-only. Corrected workflow passes independent actionlint. Reusable/
manual/release/cache paths are byte-unchanged from the reviewed first candidate,
so first-pass verified/attributed evidence remains applicable with its hosted,
platform/native safety and legacy prebuilt limits. CI.md correctly states the
new grouping. No source, release, hardening or remote mutation was made by CDC.

### P03-S01-R03 · numeric representation must not become a query contract

Not accepted yet: test_query_times compares JSON Values to [500] and [1000].
Accepted 6.5 support proof emits [500.0] and [1000.0] for the same correct default
onset/offset. The existing hardening timing test also uses decimal Values.
This makes the new test fail during the intended engine migration despite
correct timing, violating the required baseline/future-hardening portability.

Primary proof is the accepted [S11 native result](../../../project02-library-hardening/arc02-library-remediation/slice11-safe-host-capture-hook/artifacts/workbench/results.json),
fixed/regression→timing→queries→target→detailed. An isolated Rust check against
the candidate's actual serde_json library confirms Value([500]) differs from
Value([500.0]), while decoding both as Vec<f64> produces exactly [500.0].
See json-number.rs/json-number.log in the CDC scratch directory. No 6.5 build
or source mutation was needed to demonstrate this representation mismatch.

All related assertions were inspected: MIDI time/pitch/duration also compare
numeric JSON directly. Their current native implementations emit integers,
but normalize these five numeric observations together to avoid the analogous
representation trap. Decode timing arrays to Vec<f64> and require exact one-
item 500/1000 values; require scalar numeric 500/62/500 values for MIDI. Reject
missing/null/string/boolean values. No tolerance, rounding, zero fallback,
expandNever or weakened onset/duration expectations. Attribute oct/dur remain
strings, as the native attribute serializer emits string pairs; page/time
already use typed Rust values, and IDs/empty objects/expansion array checks
have no numeric representation issue. No broader query changes are required.

| Row | Attempt02 disposition |
| --- | --- |
| 01 | Verified at full ba2ade…ef9d pin; exact parent/base/native, clean scope and both trailers. |
| 02 | R03 correction needed for required cross-engine query test portability; current 5.7 runtime remains green. |
| 03 | Unchanged producer/cache contract; first-pass evidence reused with honest limits. |
| 04 | Verified R02 fix and syntax; manual/release/platform/ref/permission obligations retained. |
| 05 | Unchanged formatting-only Paul repair retained. |
| 06 | Fresh independent 501 tests and 3863/4059=95.17% pass; no exclusions/threshold changes. |
| 07 | Changed cancellation documentation is accurate; existing feature/MSRV/native limitations remain. |
| 08 | Correct full committed pins and preserved records verified; correction02 must return for independent acceptance. |

[Iteration02](cc-prompt-iteration02.md) changes only numeric assertions in the
integration-test file. No S02 prompt or merge is issued before this correction
is independently accepted. Higher-scale closure and downstream projects remain
paused; no new investigation or timing programme is authorized.

## Attempt03 · 2026-12-29 · accepted after correction02

Sol independently accepts all eight S01 rows at exact source
bdb2176b7dd11317de024bc142845fb9e37c0008, planning proposal
d3b9be731e9a4b496b4fe376487c3aa70e7a78c2. The sole source parent is full
ba2ade87829acc39942066742986dc1babd3ef9d. Release/0.4.x remains
edadb30f006e8c9b964368ea483151f689f70d87; no merge occurred. Only the five
numeric observations in the two authorized query tests changed. Production,
fixture, workflows, features, dependencies, coverage population and native
7135340c3cbcdf3980e1c11c5311dab59fc17094 remain unchanged.

R03 is resolved: complete Vec<f64> arrays must equal exactly [500.0] and [1000.0],
and MIDI numeric values must equal 500/62/500. Missing/null/string/boolean inputs
fail; extra array entries fail. A separate isolated Rust control using the
candidate's actual serde_json library independently accepted both integer and
decimal JSON shapes and retained those rejection/cardinality checks. This
normalizes representation, not values, units or engine behavior. No tolerance,
rounding, zero fallback or expandNever was introduced. Attribute strings,
missing IDs, all seven NUL failures and serial markers remain intact.

Fresh CDC runs in /private/tmp/p03-cdc-c02.oflFCo independently pass formatting
check, make lint, make test and make coverage. Tests: 304+81+23+8 runtime plus
80+4+1 doctests = 501, zero failures/ignored. Coverage: 3863/4059=95.17% included
lines, 196 missed; query 176/176=100%. Data 93.81%, render 92.83% and toolkit 93.49%
remain explicit module gaps. Sys is excluded by filename, native C++ is not
instrumented and branch coverage is not measured. The threshold is verified
from the report, not the Make exit code. Native/Cargo outputs were validly
reused; no cold native build or timing experiment was performed. CC's make
format/diff record is retained; CDC used a non-mutating format check.

Unchanged source/docs/CI/cache/platform/reference/example evidence from attempts 01
and 02 is reused at identical inputs, with original attribution and limitations.
The real source/all-features SVG controls, actionlint and identity/ref/cache
controls did not need redundant reruns for two numeric test assertions. Actual
5.7 execution is fresh; the accepted 6.5 native representation plus the numeric
control establishes this narrow portability fix without claiming a new 6.5
library run. Hosted Linux stable/beta/macOS/Windows/cache operations, legacy
prebuilt production and later native/MSRV hardening remain unverified here.

| Row | Final independent disposition |
| --- | --- |
| 01 | Done. Exact full chain/base/Paul/native, scoped correction and clean source verified; source trailers parse. |
| 02 | Done. Meaningful unconditionally executed query contracts, R03 portability and retained real test/doc/example populations verified. |
| 03 | Done. Unchanged source/compiler identity, safe ccache checks and force-rebuild contract retain first-pass evidence and limits. |
| 04 | Done. Correct PR-only grouping and preserved manual/release/platform/ref/permission checks retain verified evidence. |
| 05 | Done. Pure formatting-only Paul change retained; final fmt/lint pass. |
| 06 | Done. Fresh 501 tests and 95.17% actual included line coverage; unchanged exclusions and honest platform limits. |
| 07 | Done. Shipped CI descriptions and future hardening/native/MSRV/feature boundaries remain accurate. |
| 08 | Done. Both corrections/initial records preserved, complete committed pins and clean handoff verified; no source mutation/remote action/merge by CDC. |

R01/R02/R03 are resolved. See the [retrospective](cdc-retrospective.md).
[S02](../slice02-local-integration/slice-plan.md) can now be dispatched for the
already-authorized exact fast-forward and integrated checks. S01 acceptance is
not S02, arc/project composition, release readiness or activation of P04/P02/P05.
