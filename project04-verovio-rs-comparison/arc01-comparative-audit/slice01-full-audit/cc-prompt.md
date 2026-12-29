# CC assignment · full independent verovio-rs comparative audit

Luna, act as CC under the existing requested Luna 6 High / Sol CDC 6.1 High /
Sofie oversight arrangement. After Sofie's planning handoff, deliver a full
code-auditing 2.0.0 diagnosis, not repairs. Read [plan](slice-plan.md),
[eight rows](ledger.md) and [exact inventory](artifacts/source-inventory.tsv).
Preserve this initial prompt. No subagent dispatch. S12 and all Verovioxide
integration/build activity remain paused throughout this separate assignment.

## Exact inputs, scope and immutable boundaries

Audit ALL 69 tracked entries of /private/tmp/verovioxide-ci.p6IPf7/candidate,
HEAD eaa3c2512c44b323441edf86882cb99073eec3f1. Intake is clean. There are 67
regular blobs, one symlink and native gitlink 8d42439dc9231f6c87779287b542febcb3d609b3
(Verovio 6.2.1). The native submodule is uninitialized. The data symlink is
crates/verovio-data/data → ../verovio-sys/vendor/verovio/data. This is a full
whole-product review, including audio/MIDI/playback/lookup/styling/raster,
all tests/examples/benchmarks, data/build/FFI, docs/manifests and hidden workflows.
The declared read/play scope intentionally excludes MEI editing: assess actual
promises and callers rather than grading it against our different product.

Recheck HEAD, complete tracked/untracked state, modes, symlink/native pin and
available architecture/instructions before the first pass and on resume.
The read-only candidate and every existing implementation/fork checkout/ref/
index/config stay untouched. Do not initialize its native submodule, run Cargo
there, write a lockfile, format source, add tests to it or create a Git worktree
that changes its repository metadata. Any build/test/package experiment runs
in a NEW scratch copy under /private/tmp with independent output/Git metadata
as needed. Record how that copy faithfully represents the source/package path.

The exact native object 8d42439 is already in
/Users/oubiwann/lab/music-comp/verovioxide/.worktrees/verovio-support.
Read-only git archive/show or an independent local clone/copy can populate the
scratch native tree without touching existing refs/config. Preserve symlink and
submodule packaging semantics; a plain archive without Git metadata may change
Cargo's selected package files, so do not mistake that population for the real
Git/package boundary. Keep generated headers/lockfiles/outputs in scratch.
Public dependency reads needed by ordinary checked builds may populate only
scratch/Cargo caches; no remote writes or workflow execution.

Hardening comparator HEAD is ae19c51c44283a820a60c7e64378eb087e71624e, tracked
stock 6.5 gitlink 7b6b58d. Its detached submodule86695068 is an unstaged Sofie
preparation, not integration. Do not build/change/stage it or the fork. Our
accepted evidence is historical at its exact pins. No fixes, public messages,
issues/PRs, publication, version/tags, uploads or new 0.4.0 requirements. No
offensive vulnerability discovery, exploit construction or broad fuzz/crash
campaign. Ordinary Rust/C++ ownership, API and error correctness plus benign
functional checks are within this audit.

## Required method and guidance

Read project/planning AGENTS, current Project02/Arc02 plans and ledgers, this
open set, candidate README/CONTRIBUTING/NOTICE and any actual instructions.
Missing architecture/specialist guidance is a named gap, not an invented fact.
Use the installed skill root
/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills.
Load current collaboration-framework, project-management guides README and
canonical layout/top-down/closing passages, work-verification entrypoint and
ledger/evidence/row/silent-drop/independent-review guides. Only propose done;
CDC owns cdc-verification.md and cdc-retrospective.md after your return.

Read code-auditing/SKILL.md, ALL eight guides and templates/audit-record.md.
Maintain separate source, concept and concern maps; scan every runtime concern
for applicability. Read actual selected domain/design/testing sections BEFORE
its pass, not just their titles. Use Rust anti-patterns/core idioms followed
by applicable ownership/errors/API/FFI/concurrency/numerics/performance/testing/
documentation/Cargo build/package guidance; C++ anti-patterns/API/ownership/
exception/lifecycle/concurrency guidance; testing discipline/validation gates;
software-design decomposition/responsibility/promises/identity/units/shared-rule/
boundary passages as applicable. Cite real pattern IDs in findings, never guessed
numbers. Discover additional tool/dialect guidance and disclose absence (YAML,
embedded shell/Nix still receive common code/build/operational checks).

Full reads cover all 67 regular blobs, the link definitions and consumed native
implementations. Every applicable source, concept and concern receives a bounded
pass/disposition. A path count or Cartesian matrix does not establish completion.
For native scope compare every direct CXX declaration and header/implementation,
then trace each consumed Toolkit/resources/options/global-state operation into
exact 8d42439 definitions/callees. Inspect both sides, actual compilation macros,
ABI/layout/lifetime/exception assumptions. Do not project our 6.5 source facts onto
6.2.1. Upstream beyond the consumed boundary is explicitly excluded, not silently
marked reviewed.

## Full product passes and ordinary correctness evidence

Start from real user operations and independently expected observations:
load/render/output, metadata/score reading, MIDI/tempo/time/unit conversion,
track/channel/program/note policy, audio/SoundFont ownership and WAV data,
lookup/maps/IDs/order, styling/font/PNG/PDF/resource registration or embedding,
errors/empty/document state, handle/thread transfer and cleanup. Trace aliases,
validation and second calculators across production code, fixtures and tests.
Check useful existing behavior and legitimate variation; similarity alone is
not a defect or a reason to consolidate. Do not force our audit roots/results
or a finding quota onto the third-party product.

Cover all production Rust and C++, manifests/build.rs at every crate, all inline
and integration tests, examples/benchmarks, README/CHANGELOG/notices and hidden
CI/config. Inspect FFI lengths/ownership/error promises and host/thread-local/
global behavior as ordinary correctness, using well-formed isolated controls.
Do not pursue exploitability. Distinguish deliberate unsupported surface from
an unsafe/incorrect implementation of a promised operation.

Run applicable repository-native format-check/lint/build/test/doc/MSRV/feature
and package checks in scratch, after reading their effects. Select supported
feature combinations: sanitize and sanitize-thread are mutually exclusive,
so an all-features rejection is not itself a defect. Exercise default and
advertised png/pdf/audio behavior where available, no-default public consumer,
Rust 1.85 and the actual dependency resolution. There is no tracked Cargo.lock;
record toolchain, resolution date, generated lock/digest and exact failure
instead of pinning dependencies or rewriting manifests to manufacture a pass.
Inspect package lists and actual unpacked consumer boundaries outside ancestry,
including native source and data symlink resolution, notices and README code.
State unpublished sibling/index and unavailable runtime limits truthfully.

Use existing real tests and focused, small independent public-path witnesses.
Check assertions/expected populations, vacuous or shared-predicate oracles,
feature selection, negative/error/edge and applicable round-trip cases. No
mock CLIs/substitute implementations. Any additional witness files live only
in scratch/artifacts. Keep checks non-destructive, bounded and reasoned; no
hardware/live playback, fetched protected music/fonts/SoundFonts, global Git
mutations or parent host-state/file-limit changes. Any necessary stream/locale/
limit controls run in isolated test children with explicit restoration and
limits, without changing the desktop environment. Do not add our 95%
coverage gate to this repository. If relevant coverage/sanitizer tools or audio
fixtures are unavailable, record source/test analysis and exact limits rather
than claiming runtime proof. Stop unchanged failed checks after an evidenced
answer; keep uninspected work open instead of dropping it.

## Workflows, provenance and careful comparison

Read ALL current workflow bodies as code: ci.yml, audit.yml, codeql.yml and
publish.yml, plus dependabot, shell.nix, deny.toml and embedded shell. Trace
actual checkout/submodules/targets/toolchains/compiler flags, native input
tracking, Rust/native cache keys/invalidation/restore/save, feature/test/
sanitizer populations, trigger/concurrency and publication/package effects.
Never execute publication commands or trigger workflows. YAML configuration
proves intended paths, not runner success, cache hits or elapsed speed.

Sofie owns Actions timing data/primary external research, our old build.rs
counterpart and CI recommendations. She may add artifacts/sofie-ci-timing.md
when planning ownership returns. Cite it as attributed if present, otherwise
leave measured timing outside your claim; do not duplicate that investigation
or wait for it to inspect current workflow correctness. Source-grounded CI
facts and unanswered questions belong in your report; relative speed/caching
recommendations must not masquerade as measured results.

Specifically assess README.md:255 acknowledgement that tarball-pinning patterns
were borrowed from verovioxide. Trace the actual current build scripts and
bounded local history/blame/log-S around that claim. Separate present behavior,
historical evidence and the author's attribution. Do not infer copying,
comparative code quality, legal obligations or licence compatibility from the
acknowledgement, similar names or similarity. Record actual licence/notice/
package contents and demonstrable inconsistencies factually; disputed legal
conclusions remain unasserted. Sofie independently handles our historical build
counterpart comparison; do not retell it without attributed evidence.

Provide an easy-to-skim comparison of goals, public capability, native/version/
resource/source strategy, ownership/errors/concurrency, tests/features/MSRV,
packages/docs and current CI code. Link evidence and compare like configurations;
separate built/executed, linked-only, inspected and unverified claims. Identify
useful ideas and real differences without treating broader capability as
inherently better. Any proposed transfer to Verovioxide is optional diagnosis,
not a new 0.4 requirement or permission to resume S12.

## Durable output and return

Capture date with date +%Y.%m.%d. Under this slice's artifacts/workbench create
<DATE>-audit-index.md, <DATE>-audit-results-rust.md,
<DATE>-audit-results-cpp.md, appropriate language/tool reports for build/CI/
packaging (stable tool slugs, gaps explicit), and
<DATE>-audit-modernization-synthesis.md. The index owns complete maps, architecture
sources, language/tool applicability, severity/root counts and cross-links.
One root ID per cause, precise source locations, trigger/consequence/evidence,
plausible alternative/disconfirming check and concrete repair direction. Record
bounded negative evidence that protects sound code, scale/coherence observations,
unknowns and each source/concept/concern disposition. Synthesis orders proposed
moves by dependencies and labels local refactor/compatibility/behavior change,
with owner/preserved behavior/verification; no fixes are authorized.

Keep the concise comparison in synthesis or one linked artifact, not duplicate
reports. Preserve exact commands, scratch identities/outputs, exclusions and
source-before/after checks; reconcile report IDs/counts/locations/links and all
69 entries before claiming full completion. Named gaps remain explicit and
incomplete coverage remains labelled incomplete. No time cap or finding quota
was supplied; budget is complete relevant product/boundary coverage, existing
checks and focused proofs, not a benchmark or engine-audit programme.

Only edit this slice's artifacts, ledger/proposed closing-report and factual
assignment status. Parent plans, S12 prompt and all source stay read-only.
Do not overwrite Sofie's separate timing note. Propose all eight rows with
closing-report.md when earned, preserve issued records and commit named planning
paths only with BOTH required contiguous trailers. Verify both parse. Return
planning/source/native pins, scratch evidence, actual checks, open limits and
ownership to Sofie for independent CDC review. Do not self-accept the audit.
