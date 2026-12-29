# CC assignment · practical CI reuse from current main

Luna CC, implement [Slice01](slice-plan.md)/[eight rows](ledger.md) after Sofie
confirms all Project02–05 plans are installed and hands over the named source/
planning/index/build ownership. Sol CDC independently reviews. Existing requested
model/workflow settings persist; do not spawn agents. Read root/planning AGENTS,
Project03/Arc01 plans and ledgers, current workflow/build/manifests/tests,
[practical CI note](../../../project04-verovio-rs-comparison/arc01-comparative-audit/slice01-full-audit/artifacts/sofie-ci-timing.md),
current collaboration/project-management/work-verification, Rust Cargo/build/
feature/error guidance, testing/validation and actual cache tool documentation.
This is implementation, not another timing study or third-party audit.

## Branches and scope

Baseline origin/main is edadb30f006e8c9b964368ea483151f689f70d87 (Paul's merged
system_max_per_page contribution). There is no local release/0.4.x at planning intake.
Create release/0.4.x at that exact pin in .worktrees/release-0.4.x, then
feature/ci-reuse off it in an isolated .worktrees/ci-reuse. If either exists, inspect and preserve it;
report conflicting ancestry instead of reset/overwrite. No main checkout or
merge. Native baseline is Verovio 5.7 pinned 7135340, not the hardening 6.5 fork.
Use a verified isolated native source/archive or supplied VEROVIO_SOURCE_DIR;
never change another checkout/gitlink/shared submodule URL/config to obtain it.

Only .github/workflows CI/manual validation changes, concise shipped CI
instructions (e.g. .github/CI.md), and the narrow rustfmt repair in
crates/verovioxide/src/options.rs are assigned. Inspect the exact Paul diff;
preserve his field/builder/test and attribution. Native build.rs, manifests,
versions, library behavior, badges and CLI/Make product design are not assigned.
No hardening/fork/third-party source changes, no merge into release/0.4.x until independent
acceptance and Slice02 handoff. All work local: no push, workflow trigger,
remote mutation, issue/PR, tag, upload or publication.

## Practical workflow recipe

Routine Linux stable+beta fits current main. Use one compatible stable lane
for fmt/warnings-denied Clippy/docs/tests and the actual render_musicxml fixture
example, plus beta tests. Eliminate redundant standalone cargo build and
separate native-heavy quality jobs when tests/one stable lane already cover
them. Preserve substantive unit/integration/doctest/feature populations and
observable SVG content (not just an empty output path). Use a temp output.
No MSRV 1.85 pass claim at this old dependency baseline; later integrated
hardening keeps its deliberate 1.85 locked/fresh-resolution and feature checks.

Keep Swatinem/rust-cache and add ccache wrapping CC/CXX for actual cc::Build
source compilation. Use practical installed/action setup, modest bounded cache,
OS/architecture/compiler/profile/flags-compatible namespaces and ccache's real
content/header validation. Never enable unsafe sloppiness to force hits or
cache an unverified libverovio.a/prebuilt across identities. Restore compatible
compiler objects across revisions only because ccache revalidates inputs.
Rust-only changes should not invalidate native compiler objects unnecessarily.

Old build.rs tracks only itself and VEROVIO_SOURCE_DIR, and its separate
libverovio.a cache lacks source/target identity. Scope restored Cargo artifacts
by actual clean native pin plus producer recipe/build.rs/manifests and relevant
compiler/profile inputs so Cargo cannot skip a changed native producer. A
simple inspected workflow key suffices; do not invent another cache system.
Routine commands should use normal default-safe PNG/data/bundled features plus
--features verovioxide-sys/force-rebuild, WITHOUT prebuilt. This causes real
compiler checking when the producer runs; ccache supplies safe object reuse.
Confirm actual features through Cargo metadata/tree rather than assuming that
--all-features means only safe features. Do not try the obsolete remote binary
path merely to achieve a faster green CI result.

Retain a REAL all-features validation in manual/release checks as appropriate.
For this baseline it includes the known legacy prebuilt attempt/fallback;
record that behavior honestly and never relabel a bundled-only run all-features.
A legacy downloader or missing asset is not permission to trust an unknown
archive. Preserve the substantive gate and carry remaining legacy/prebuilt
limitations to P02, where accepted stronger producer/local-trust workflows
replace it on integration. No remote availability assumption or gate deletion.

Move unreliable hosted macOS from routine PR completion to workflow_dispatch/
manual validation and required pre-release validation. Preserve its meaningful
source/test/example coverage and relevant toolchain/profile scope, not merely
an echo/manual name. Explain the loss of automatic macOS PR feedback and the
mandatory release follow-through. Keep .github/workflows/prebuilt.yml's existing
release platform matrix/checks; no release trigger is run, no routine Windows
job is added (none exists). Do not certify the old release recipe as fixed.

Add least-permission workflow settings and concurrency that cancels superseded
PR runs only. Route main, literalrelease/0.4.x and intended PRs correctly; branch names
are not version bumps. Avoid unnecessary duplicate work across stable/beta/
manual jobs while preserving each useful guarantee. Local names/private YAML
layout are your discretion; explain justified alternatives inside this contract.

## Verification and handoff

Start make help. Run root make format and inspect only the intended formatting
diff, then make lint, make test and make coverage; read the report and establish
>=95% included lines at the actual candidate. Root gates remain required. If a
baseline failure or coverage shortfall is inherited, record exact commands,
input/population and owner and return the concrete blocker; do not hide tests,
manufacture coverage or expand into unassigned hardening. No claimed gate waiver.

Use actionlint (Sofie's cached 1.7.12 path may be available), actual workflow/
command inspection and local source checks, not mocked green CI. Verify compiler
wrapping on an actual native compile and inspect correctness of cache keys/
feature population; record cache observations without a timed benchmark. A small
scratch correctness control may check unchanged/header/flag invalidation without
editing native repository code. Do not repeatedly rebuild unchanged native
inputs once answered. Hosted Linux/macOS jobs remain unexecuted locally; state
platform/runtime limits. No new behavioral test suite is needed for a formatting
and CI-only change; retain and execute existing meaningful checks.

Write artifacts/validation.md with before/after check populations, exact source/
cache/feature/command evidence, all platform/release obligations and limitations.
Update shipped CI instructions and propose the eight rows/closing-report.md.
Only this slice's evidence/ledger/factual status may change in planning; preserve
issued prompt and parents. Commit scoped named source paths separately from
planning with BOTH contiguous attribution trailers and verify both parse.
Return exact source/planning/native pins, branch/status evidence, gate results/
blockers and ownership to Sofie. Do not self-accept or merge. CDC/Sofie will
prepare the exact reviewed local release/0.4.x integration in Slice02; no out-of-order
P02/P04/P05 implementation is authorized by this assignment.
