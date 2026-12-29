# CC assignment · reviewed CI fast-forward and integrated checks

Luna CC, execute after Sofie hands over release-worktree/planning/index/build
ownership and [S01 CDC acceptance](../slice01-linux-source-ci/cdc-verification.md)
is recorded at exactly bdb2176b7dd11317de024bc142845fb9e37c0008. Sol independently
reviews this [Slice02](slice-plan.md)/[four rows](ledger.md); Sofie later verifies
arc/project composition. No higher-scale closure or downstream execution follows
from CC self-checks. Existing requested models and two-contributor conventions
persist; do not dispatch agents.

Read root/planning AGENTS, Project03/Arc01 plans and ledgers, S01 verification/
retrospective/validation and current workflow instructions. Use current project-
management/work-verification and relevant Rust Cargo/testing/validation guidance.
This is the already-authorized local integration, not a new implementation,
benchmark or remote CI run. Preserve the issued prompt and prior records.

## Exact inputs and protected state

- Feature source: .worktrees/ci-reuse, feature/ci-reuse at
  bdb2176b7dd11317de024bc142845fb9e37c0008.
- Target: .worktrees/release-0.4.x, branch release/0.4.x at
  edadb30f006e8c9b964368ea483151f689f70d87 before this assignment.
- Native gitlink: 7135340c3cbcdf3980e1c11c5311dab59fc17094, unchanged 5.7.0.
- Main remains a2be888a958c96c88b1f9fec49c24d844058695f; origin/main remains
  edadb30. Hardening stays ae19c51c44283a820a60c7e64378eb087e71624e with
  its pre-existing unstaged detached native 86695068. Fork refs remain untouched.

Check actual top-level, branch, HEAD, full tracked/untracked state and index
before mutations. Preserve any other changes; if target/source has advanced or
is dirty in a conflicting way, stop and report exact drift rather than reset,
force or create a different merge. Do not checkout main or move feature/fork/
hardening refs. No source files may be edited as part of this integration.

## Local fast-forward only

Verify target is an ancestor of the exact accepted feature and Paul/edadb30 is
an ancestor of that feature. Then, from the implementation root or using the
verified absolute worktree path:

    git -C .worktrees/release-0.4.x merge --ff-only bdb2176b7dd11317de024bc142845fb9e37c0008

No reset/cherry-pick/rebase/squash/merge-commit fallback. The expected target HEAD
and tree become exactly the accepted bdb2176 commit/tree. Inspect the integrated
base-to-tip diff against the reviewed three-commit feature range, verify Paul
and all required assistant trailers, native gitlink and clean source/index.
A fast-forward creates no new authored source commit; do not manufacture one.
No literal 0.4.x branch and no merge to main.

Do not initialize/sync/update a shared submodule or change shared .git/config.
Do not stage or restore hardening's detached native gitlink. A verified local
source archive/VEROVIO_SOURCE_DIR may supply the same 5.7 pin for local checks
without altering the release checkout's submodule/config. Existing isolated
input /private/tmp/verovioxide-p03.ypDDI7/native and compiler cache are available;
recheck effective paths/pins and ownership before reuse. Leave generated native
headers and build outputs confined to scratch/normal ignored output homes.

## Integrated verification without duplicate compilation

Prove source and accepted tree identity before reusing S01 evidence. S01's exact
candidate has required Make gates, 501 tests and 3863/4059=95.17% included Rust
coverage; sys/native/hosted-platform limits remain explicit. Reuse that evidence
only with matching code, dependencies, toolchain/features/native recipe and
attribution. Do not call reuse a fresh full run. A changed input or real failure
requires the relevant fresh check and independent review, never a copied pass.

Run bounded checks in the RELEASE worktree to establish path/integration behavior:
- make help and cargo fmt --all -- --check; inspect current branch/source state.
- Run the focused serial query integration tests through the real source recipe:

      cargo test --locked -p verovioxide --features verovioxide-sys/force-rebuild --test integration_test test_query_

  Record the exact selected population. No mocked tests.
- Run the real render_musicxml example with the source-only routine feature
  selector and the existing MusicXML fixture into a fresh scratch path. Parse
  SVG and compare its 16 note groups to 16 pitched source notes, not the 32 prefix
  matches including noteheads. Require successful output/exit status.
- Validate CI/source-validation/platform workflow syntax with actionlint and
  prebuilt syntax/inherited diagnostics as previously documented. Verify PR
  versus push/manual grouping and retained manual/all-features/release-ref/
  upload/platform contracts from unchanged source. No hosted dispatch.

Use known isolated target/compiler caches and native source. Routine commands
must use the safe default/bundled+force-rebuild feature route, not an unknown
remote prebuilt. If an affected root/all-features check is rerun, retain the
actual seeded empty legacy manifest fallback from S01 in this worktree's own
ignored target/verovio-cache; do not trust/download a remote archive. No new
native cache product, timing experiment, cold build or unrelated repeated suite
is requested. Root gates remain requirements; unchanged exact-tree evidence
may be reused as the plan allows. Preserve existing outputs and all prior logs.

## Evidence, independent gates and return

Only this slice's ledger, artifacts/validation.md, proposed closing-report.md
and factual assignment status may change in planning. Record before/after
full refs/trees/diff/ownership, actual commands/results, precisely reused S01
records and all inherited platform/native/prebuilt/MSRV/release limitations.
No Project04 audit, Project02/S12 integration or Project05 implementation starts.

Propose the four rows and return for independent CDC review/retrospective.
Sofie subsequently provides separate arc/project composition; do not claim it
or close parent ledgers. After actual independent project closure, Sofie owns
the next Project04 assignment. Higher-scale gates are preserved rather than
embedded circularly in this child slice's self-checks.

Commit scoped named planning evidence with BOTH contiguous trailers and verify
both parse. Return exact target/source/planning/native pins, clean indexes and
ownership to Sofie. No remote action, push, workflow trigger, issue/PR, version
bump, tag, asset production, release or publication. Keep all other work paused.
