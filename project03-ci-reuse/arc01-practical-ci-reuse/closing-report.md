# Arc01 closing assembly · practical CI and local integration

**Accepted by Sofie, 2026-12-29.** Sol assembled the two slice reviews.
I verified their combined result on local `release/0.4.x` at
`bdb2176b7dd11317de024bc142845fb9e37c0008`. Duncan accepted Project03 on 2026-12-29 at this same source; see the
[Operator decision](../closing-report.md#operator-acceptance).

## Capability and slice walk

The [arc](arc-plan.md) promises practical source CI reuse, preserved quality/
platform checks and reviewed local integration from Paul's exact main commit.

| Slice | Delivered result and accepted evidence |
| --- | --- |
| [01 · Linux source CI](slice01-linux-source-ci/cdc-verification.md) | Reusable Linux stable/beta source validation, ccache plus Rust cache, PR-only cancellation, manual/release checks and formatting; meaningful query contracts resolve the inherited coverage gap. All 8 rows accepted after two preserved corrections. |
| [02 · Local integration](slice02-local-integration/cdc-verification.md) | Exact accepted fast-forward, unchanged native/Paul ancestry, same-tree evidence reuse and bounded release-path checks. All 4 rows accepted. |

Both planned slices are delivered; none deferred/dropped. Their
[retrospectives](slice01-linux-source-ci/cdc-retrospective.md) and
[S02 retrospective](slice02-local-integration/cdc-retrospective.md) are complete.

## Composition assembled for independent review

At the exact integrated tree, ci.yml selects Linux stable/beta. Its reusable
source-validation workflow establishes compiler/native/recipe identity, restores
content-checked compiler objects, bypasses the old unkeyed archive when its
producer runs, tests workspace/doctests and renders the real fixture. Stable
also checks formatting, warnings-denied Clippy and docs. PRs share their ref;
push/manual runs have distinct identities, avoiding pending-run replacement.

The manual platform wrapper retains stable/beta on Linux/macOS with real
all-features selection and safe local legacy fallback. prebuilt.yml first
checks the release ref, then requires that validation, retains four existing
platform builds and upload dependencies/explicit permissions. No routine
Windows job was invented. The actual release/prebuilt producer remains a
later library-hardening obligation; preserving it does not certify it.

The release tree matches the accepted feature exactly:
1f8a1531a1bdb55acf2354e945d8d3684d294828. The reviewed eight-file diff is unchanged;
Paul/edadb30 and all three assistant source commits/trailers remain intact.
No main/fork/hardening mutation or remote action accompanied integration.
S01 independently passes 501 tests and 3863/4059=95.17% included lines; query 176/176.
S02 reuses those exact-input gates and adds 11 actual release query tests plus
an SVG with 16 note groups matching 16 fixture notes. Source/diff equality and
saved output were independently checked by CDC, without a new build.

**Independent arc review · Sofie.** I inspected the exact release and feature
tips, the three commits and both trailers, the eight-path change from Paul's
commit, and the unchanged native gitlink. The diff hash matched S02. The
workflow lint and Cargo feature checks below were independently repeated.
On a fresh export of the release tree I ran the matching integration binary
serially. All 81 tests passed. Parsing the fixture and the newly rendered SVG
gave 16 pitched notes and 16 SVG note elements. Both slice commitments hold
together. [Arc row 03](ledger.md) is satisfied. See the
[project evidence](../closing-report.md#independent-verification).

## Limits, drift and project bubble-up

All root quality checks retain their actual populations; sys is excluded by
filename, native C++ and branches are not measured, and the Make target does
not enforce 95%. Current execution is local arm64 macOS/Rust 1.95. Hosted Linux
stable/beta/macOS/Windows and GitHub cache save/restore remain unexecuted.
No speedup, independent library-byte reproducibility, MSRV 1.85 or native safety
claim follows. Six prebuilt ShellCheck diagnostics are inherited and retained.

Tracked changes from S01: authorize useful public query tests for the inherited
floor, correct pending-versus-running cancellation and normalize numeric JSON
values without changing semantics. S02 clarified packet versus higher-gate
ownership while retaining actual composition. Issued prompts and all failed
attempts remain preserved. No cache product, source producer rewrite, timing
study or third-party work was added.

The proposed project capability has no unassigned mini-project promise. Future
P02 must reconcile this CI with its newer MSRV/features/source/header/prebuilt
workflows and replace legacy 5.7 assumptions deliberately. That is an existing
ordered obligation, not work activated here. Project04/P02/P05 remain paused;
Project02's four-crate release still waits for all projects/blockers. See
[project closing assembly](../closing-report.md) and [CDC arc analysis](cdc-retrospective.md).
