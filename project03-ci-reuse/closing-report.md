# Project 03 · CI integrated locally

**Accepted by Duncan, 2026-12-29.** Sofie's independent arc/project review is
recorded at planning c9e04ecfd2205c81e006f8cc18910754a2937709. Accepted source:
local release/0.4.x bdb2176b7dd11317de024bc142845fb9e37c0008, native 5.7 baseline.
Scope is the local CI mini-project and preserved verification limits, not native
hardening, remote CI performance, release production or publication. P02 stays
paused. P04 Arc01 continuation is authorized but dispatch is currently held
while Sofie aligns its parent design with Duncan's new structural/API priority.

## Operator acceptance

Duncan's explicit decision, relayed for this record on 2026-12-29:

> Accept Project 03 and continue the planned verovio-rs comparison

This closes the Project03 acceptance gate at the exact source above, after
independent composition. The later instruction prioritizes capabilities, API
design and code organisation; P04 dispatch is held for matching parent-plan
updates. No source/build/remote action or timing programme is authorized here.

## Independent verification

I checked the release worktree against the reviewed feature tip and Paul's
`edadb30`. The tree is `1f8a1531a1bdb55acf2354e945d8d3684d294828`.
The SHA-256 of `git diff --binary origin/main HEAD` matches the
[integration evidence](arc01-practical-ci-reuse/slice02-local-integration/artifacts/validation.md).
The three commits preserve Paul’s ancestry and both trailers. Only the eight
reviewed paths changed. The gitlink remains 7135340, the 5.7 baseline.

- **P03-P01.** I checked the shared workflow, concurrency groups, native
  identity and restore keys, and the locked feature tree. Routine selection
  includes bundled data, PNG and force-rebuild with no prebuilt downloader.
  One stable job covers quality, tests and the example. Beta runs the tests
  and example. I inspected the cache controls and the final independent
  [S01 results](arc01-practical-ci-reuse/slice01-linux-source-ci/cdc-verification.md).
  The log totals were 501 passed, zero failed or ignored, and 196 missed of
  4,059 included lines (95.17% covered). Sys and C++ are excluded. These are
  the exact candidate's results, reused after the fast-forward. I independently
  ran 81 integration tests and the 16-note rendering check on exported source
  with the previously built binaries, as recorded in the arc review.
- **P03-P02.** I ran cargo fmt and actionlint. The three source and platform
  workflows passed. The prebuilt workflow passed syntax checking, with six
  pre-existing ShellCheck findings identical to the base after ignoring line
  numbers. I checked the manual macOS path, release tag guard and platform
  dependency, plus the existing Windows release lane. Hosted runners, cache
  transfer, remote speed and release production remain unverified.
- **P03-P03.** The release branch is exactly three commits past Paul. Both
  local tips match and the patch passes git diff --check. Main remains
  a2be888 locally. Hardening remains ae19c51 with the pre-existing unstaged
  native checkout at 86695068. No other integration was performed.
- **P03-P04.** I reviewed both slice ledgers, the arc handoff, the CDC
  retrospectives and the [work order](../README.md). The comparison is next.
  The 6.5 producer, newer CI checks, badge, CLI and four-crate release have
  named owners. None has been silently dropped or declared complete here.

Sofie · independent technical verification passed. Operator acceptance was
pending at this review; the subsequent decision is recorded above.

## Intended result and one-arc walk

The [project](project-plan.md) promises practical compiler-object reuse with
existing Rust caching, real source tests/quality/example checks, routine Linux
stable/beta, manual macOS and preserved release obligations. It excludes a
new cache system, timing study and the native/library hardening itself.

| Arc | Outcome and present gate |
| --- | --- |
| [01 · Practical CI/integration](arc01-practical-ci-reuse/closing-report.md) | Both planned slices delivered and CDC-accepted, exact reviewed tree integrated locally; independent composition passed. |

No planned arc/slice was silently dropped. The [CDC arc retrospective](arc01-practical-ci-reuse/cdc-retrospective.md)
and [project retrospective](cdc-retrospective.md) synthesize the actual outcome
and limits rather than treating assembled records as independent acceptance.

## CDC review summary

| Project row | Assembled result |
| --- | --- |
| P03-P01 | Source-only routine features, real ccache input validation/identity and retained Rust cache; meaningful tests, Clippy/fmt/docs and real example preserved. Final independent S01 evidence: 501 tests, 95.17% included lines. |
| P03-P02 | macOS removed from automatic PR dependency, retained in manual/release validation; genuine all-features fallback and existing four release targets preserved. No routine Windows job existed. Hosted execution remains unverified. |
| P03-P03 | Reviewed three-commit CI candidate exactly fast-forwarded into local release/0.4.x; Paul/native/source trees and trailers independently checked, bounded release checks pass. |
| P03-P04 | Child reviews/retrospectives and this assembly are ready. Independent disposition is recorded above. |

The [arc assembly](arc01-practical-ci-reuse/closing-report.md) traces actual
workflow/test/release interactions. S02's [independent review](arc01-practical-ci-reuse/slice02-local-integration/cdc-verification.md)
confirms tree 1f8a1531a1bdb55acf2354e945d8d3684d294828 and exact source/diff
identity. S01's full gates are reused at identical inputs, not portrayed as
new release-directory runs; CC executed 11 release queries and an independently
parsed 16-note output. No synthetic merge commit or unreviewed fix was added.

## Remaining gates, limits and downstream handoff

Duncan has accepted this scoped CI project. The local merge did not publish
anything. The authorized next work is [P04 Arc01](../project04-verovio-rs-comparison/project-plan.md),
with dispatch held for the updated design/ownership handoff.

Current native is still 5.7.0; source/workspace versions are unchanged. No Rust 1.85,
native safety, trusted prebuilt production, foreign runtime, hosted cache or
speed guarantee is established. Root coverage excludes sys/native and reports
no branch coverage; Make's exit code alone does not enforce the floor. Existing
prebuilt ShellCheck/producer issues are preserved for P02, not hidden or declared
fixed. No release/asset/tag/publication readiness follows from this mini-project.

P04 Arc01 alone may continue after the current dispatch hold is resolved.
P04 Arc02, resumed P02/newer-CI/S12 reconciliation and P05 CLI remain behind
their actual gates/handoffs. P02 owns later 6.5 source/
header/ABI/local-prebuilt and deliberate MSRV/feature reconciliation; do not copy
the temporary legacy prebuilt guard blindly. Its Arc03 still waits for all
projects/blockers and four integrated crates. Badge/CLI scope remains with its
owners. Main, origin/main, fork and pre-existing hardening native dirt are
preserved. No push, hosted workflow, public post, version bump, tag or upload
was performed. This packet requests no external action.
