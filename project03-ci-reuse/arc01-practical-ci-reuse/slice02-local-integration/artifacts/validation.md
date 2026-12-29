# S02 · local integration validation

29 December 2026. Proposed for independent CDC review.

## Exact integration

Before, `release/0.4.x` at
`edadb30f006e8c9b964368ea483151f689f70d87` was clean, including the index.
The clean `feature/ci-reuse` candidate was
`bdb2176b7dd11317de024bc142845fb9e37c0008`. The base is its ancestor and
is Paul Schuegraf's commit. The authorized `merge --ff-only` advanced only
the local release branch to that exact candidate. No merge commit was created.

Both tips have tree `1f8a1531a1bdb55acf2354e945d8d3684d294828`.
The binary base-to-tip diff SHA-256 was
`45c2e889f89b888c94f8765a473f98b853eda02044f26ac10966a359df157203`
in both worktrees. The eight changed paths are CI.md, ci.yml,
platform-validation.yml, prebuilt.yml, source-validation.yml, options.rs
(formatting only), integration_test.rs and query-ids.mei. The three commits
`9280adf`, `ba2ade8`, `bdb2176` retain both required trailers, parsed
with `git interpret-trailers --parse`. The native gitlink remains
`7135340c3cbcdf3980e1c11c5311dab59fc17094`.

## Integrated checks

The release worktree used Rust 1.95.0, aarch64-apple-darwin, and the isolated
native source/compiler cache and Cargo target from
`/private/tmp/verovioxide-p03.ypDDI7`. A fresh Git archive of the pinned
native commit matched that source byte-for-byte except for the generated
`include/vrv/git_commit.h` (empty commit string). No shared submodule
configuration or checkout was changed.

- `make help` and `cargo fmt --all -- --check` passed.
- `cargo test --locked -p verovioxide --features
  verovioxide-sys/force-rebuild --test integration_test test_query_` passed
  11 selected tests, 70 filtered. The tests retain their serial markers.
- `cargo run --locked --example render_musicxml --features
  verovioxide-sys/force-rebuild -- test-fixtures/musicxml/simple.musicxml
  <fresh-scratch-output>` succeeded. XML parsing found 16 SVG note groups
  and 16 pitched source notes. Prefix matching also counts noteheads.
- Actionlint passed for ci.yml, source-validation.yml and
  platform-validation.yml. Prebuilt syntax passed with shellcheck disabled.
  Full actionlint reported the six inherited prebuilt diagnostics, matching
  attempt01's four SC2086, one SC2129 and one SC2193.
- A local grouping control verified same-PR supersession, different-PR
  separation and unique main/release push and manual groups. Inspection
  confirmed unchanged workflow routing, read permissions, manual all-features
  matrix, release-ref gate, four release build targets and upload dependency
  and permissions. No hosted workflow was dispatched.

Logs are `s02-{make-help,format,query,example,prebuilt-actionlint}.log` in the
scratch directory above. The generated SVG is `s02-example.1hyNhV`.

## Reused evidence and limits

Exact source tree, manifests, lockfile, native pin and recipe match the
accepted S01 candidate. [S01 CDC verification](../../slice01-linux-source-ci/cdc-verification.md)
and [correction02 validation](../../slice01-linux-source-ci/artifacts/validation-iteration02.md)
record fresh 501 passing tests, 3,863/4,059 included lines (95.17%), and
query.rs 176/176. S01's lint, documentation, all-features example, cache,
workflow and release-ref controls remain applicable at the identical inputs.
These full gates were **reused**, not rerun in the release worktree.
The coverage report excludes sys by filename, omits native C++ and does not
measure branches; the Make target does not enforce the floor.

The legacy all-features control used an empty local hash manifest to exercise
bundled fallback, not a trusted prebuilt download. Hosted Linux stable/beta,
macOS, Windows release and GitHub cache save/restore remain unverified.
Rust 1.85 compatibility, native safety and prebuilt production remain
Project02 obligations. No release, tag, publication or remote action occurred.

Main remains `a2be888a958c96c88b1f9fec49c24d844058695f`, origin/main
`edadb30f006e8c9b964368ea483151f689f70d87`. Hardening remains
`ae19c51c44283a820a60c7e64378eb087e71624e` with its pre-existing unstaged
native checkout `86695068bf53dd6f4335b9f8020a0011c14b593a`. The release,
feature and planning indexes were clean at handoff. Project04, Project02 and
Project05 remain paused until the separate slice and higher-scale gates.
