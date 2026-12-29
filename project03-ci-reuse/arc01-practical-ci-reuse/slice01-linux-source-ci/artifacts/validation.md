# Slice01 validation

## Identity and scope

Base and local release/0.4.x are `edadb30f006e8c9b964368ea483151f689f70d87`,
including Paul Schuegraf's systemMaxPerPage contribution. Feature candidate
`9280adf36e7f14414c96d13849cb9b04ba0303ed` is on
`.worktrees/ci-reuse`. The native gitlink remains
`7135340c3cbcdf3980e1c11c5311dab59fc17094` (5.7.0). The release
worktree remains at the base. No main, hardening, native ref or remote changes.

`make help` preceded `make format`. Formatting changed only the line wrap of
Paul's assertion in options.rs. The field, builder and test remain unchanged.
The remaining changes are the four workflow files and .github/CI.md.

Native build input was materialized with read-only `git archive` of the
exact gitlink from the existing native object into
`/private/tmp/verovioxide-p03.ypDDI7/native`. The old build script generated
its git_commit.h there. Local gates used VEROVIO_SOURCE_DIR pointing there,
CARGO_TARGET_DIR in the same scratch directory, six Cargo jobs, and verified
ccache 4.14.4 from the supplied binary. The build script's separate
`target/verovio-cache` is ignored and confined to the feature worktree.
No source or submodule config was edited to obtain native input.

## Root gates

- `make format` succeeded. Diff inspected.
- `make lint` succeeded, including warnings-denied workspace Clippy and fmt.
- `make test` succeeded, 500 tests including doctests.
- `make coverage` exited zero. Its included line total is 3,842/4,059,
  **94.65%**, below the required 95%. The Make command does not enforce the
  threshold. It excludes `verovioxide-sys` by filename. This is an inherited
  gate gap, with the prior a2be888 baseline reported at 94.64%. It remains
  open for separate meaningful test coverage work. No gate waiver or
  behavioral/test changes are included here.
- `cargo llvm-cov report --ignore-filename-regex verovioxide-sys --show-missing-lines`
  succeeded. Included misses are data/lib.rs 13/210, query.rs 21/176,
  render.rs 48/669, toolkit.rs 135/2073. Options, error and lib have no
  missed lines. The scratch log `logs/coverage-missing.log` lists exact
  uncovered lines, including query.rs 117–119, 155–157, 195–197,
  235–237, 275–277, 315–317 and 355–357. The 95% threshold requires at
  least 15 additional covered lines if the denominator stays constant.
  Coverage alone does not establish behavior.

## Cache and workflow checks

The reusable workflow checks the checked-out native gitlink and clean native
tree, hashes the producer, manifests, lockfile and workflow, and scopes Cargo
cache identity by OS, architecture, Rust/compiler/SDK/flags and recipe.
ccache objects use compiler/recipe keys with a compatible compiler restore
prefix. No commit SHA is in the exact key, so Rust-only changes can reuse
objects. ccache retains default direct checking and empty sloppiness, with
compiler content checking. Cargo runs with force-rebuild for bundled source,
which bypasses the old unkeyed archive when the build script runs.

Actual native compile used `CC="ccache cc" CXX="ccache c++"`. Initial
compilation recorded 315 misses. Repeating the forced source build recorded
315 direct hits for those 315 native calls. The separate scratch C++ control
compiled unchanged source twice, changed a header, then changed a flag.
It recorded one hit and three misses. No elapsed-time claim is made.

The workflow identity shell was extracted and run in an independent scratch
clone with the exact native commit. The native pin, compiler and recipe hashes
were emitted successfully. The clone received the historical native tree
through a local Git object pack; the shared native checkout was unchanged.
The release-ref guard was extracted from prebuilt.yml and run with matching
tag, branch mismatch and empty tag. Exit codes were 0, 1 and 1.

actionlint passed for ci.yml, source-validation.yml and
platform-validation.yml. Prebuilt syntax passed with shellcheck disabled.
Full actionlint reports the same six inherited shellcheck diagnostics on the
original and changed prebuilt.yml, at shifted line numbers (SC2086, SC2193,
SC2129). Logs are in the scratch logs directory. No hosted workflow ran.

The routine feature tree from
`cargo tree --locked -e features -i verovioxide-sys --features verovioxide-sys/force-rebuild`
contains bundled and force-rebuild, with default bundled-data and PNG through
verovioxide, and no prebuilt. The all-features tree adds prebuilt. The manual
and release workflow explicitly seeds an empty local legacy hash manifest,
so the real all-features build takes the prebuilt error and bundled fallback
without downloading or trusting a remote binary. A successful prebuilt
download is outside this evidence.

## Coverage follow-up

The missed query.rs lines include public `QueryOutput` delegation for
`Page::of` (117–119), `Attrs::of` (155–157), `Time::of` (195–197),
`Times::of` (235–237), `ExpansionIds::of` (275–277),
`MidiValues::of` (315–317), and `NotatedId::of` (355–357).
These are candidate integration-test routes with a real loaded score and
independently expected IDs/times. The separate coverage owner should select
meaningful contracts and rerun the full gate. Other uncovered paths include
render.rs 750–809 and toolkit.rs 285–296. Some error paths may require
environment-specific conditions.

## Actual source recipes

On arm64 macOS with Rust 1.95.0, the following ran against the feature
candidate with the pinned native source and isolated target/cache described
above. The routine and all-features commands each passed 500 tests including
doctests. Each Clippy and documentation command passed with warnings denied.

- `cargo test --locked --workspace --features verovioxide-sys/force-rebuild`
- `cargo clippy --locked --workspace --features verovioxide-sys/force-rebuild -- -D warnings`
- `RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --features verovioxide-sys/force-rebuild --no-deps`
- `cargo run --locked --example render_musicxml --features verovioxide-sys/force-rebuild -- test-fixtures/musicxml/simple.musicxml <scratch>/routine.svg`
- The same test, Clippy, doc and example commands with `--all-features`
  replacing the feature selector. The local hash manifest contained `{}`,
  producing the expected prebuilt failure and bundled fallback. No remote
  archive was downloaded. The routine SVG was 14,468 bytes and the
  all-features SVG 14,441 bytes. Both contained `<svg` and 32
  `class="note` matches by line-count grep.

Logs are under `/private/tmp/verovioxide-p03.ypDDI7/logs`. The final
compiler-cache counters were 1,770 direct hits and 315 misses across
2,085 cacheable calls. These are local observations of this source and
toolchain. The Linux stable/beta, hosted macOS, Windows release matrix,
and GitHub cache save/restore paths have not run on hosted runners here.
The release workflow retains the existing platform builds and upload
steps, and now requires the reusable all-features platform validation.
The local all-features fallback does not verify the legacy prebuilt producer.
