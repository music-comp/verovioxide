# CDC verification · Project03 Slice01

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
