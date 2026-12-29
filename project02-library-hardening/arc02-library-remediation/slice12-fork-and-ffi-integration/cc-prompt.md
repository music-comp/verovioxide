# CC assignment · integrate fork and contain Rust FFI

Luna, after Sofie's handoff, implement this coherent integration on
hardening/0.4.0 plus this planning slice. Read [plan](slice-plan.md),
[eight rows](ledger.md), hardening/planning AGENTS, current affected crates,
S7/S10/S11 CDC reviews, the living roadmap, required collaboration/verification,
Rust unsafe/error/concurrency/Cargo, C++ exception/ownership and testing guides.
Sol independently verifies; Sofie owns composition. Do not dispatch agents.

## Exact inputs and mutation boundary

Hardening starts ae19c51c44283a820a60c7e64378eb087e71624e, current native
7b6b58d8201a1f42245a09f20c024806bd9ae6ec. Replace it with accepted, pushed
support 86695068bf53dd6f4335b9f8020a0011c14b593a. Immutable source archive:
https://github.com/music-comp/verovio/archive/86695068bf53dd6f4335b9f8020a0011c14b593a.tar.gz
SHA256 971c3f017749583bd826d20496cc1ecf23a78bc8619faee9975ee04a5985e50a;
root verovio-86695068bf53dd6f4335b9f8020a0011c14b593a. Sofie verified push
and archive/Git-tree equality. Local archive path is in the slice plan.

Check status, effective roots and ownership before mutations. In the EXISTING
isolated hardening/verovio submodule, verify its top-level, fetch the accepted
SHA using the explicit https://github.com/music-comp/verovio.git URL and switch
--detach to that exact SHA. Update hardening's tracked .gitmodules URL and
gitlink. Do NOT run git submodule sync, change shared .git/config or main,
checkout another submodule, alter fork/support/develop/topic refs or edit native
fork code. Both develop refs stay7b81177. No external write, push, issue/PR,
workflow trigger, upload, merge, tag, version bump or publication. Existing
native issue/PR drafts stay for Duncan review.

## Producer and ABI first

Update source URL/pin/archive hash/extracted root, expected consumed-source and
header checks, generated commit identity, native recipe/ABI markers and fallback
as one contract. The current official-stock fallback must not survive unnoticed.
Verify local checkout and packaged no-submodule fallback produce the same
accepted fork identity. Stock6.5 has the same version string and is insufficient:
reject stock or mixed consumed headers/core with actionable errors before unsafe
use. Do not label arbitrary modified sources as the exact approved fork. Preserve
source input tracking and target/compiler/flags/runtime/deployment identity,
OUT_DIR generated files, Cargo unchanged-build reuse and actual-input rebuilds.
Use the existing source validation/recipe approach; do not invent a cache system.

C05 changed class layout; S11 changed virtual dispatch. Match core, all consumed
headers and actual NO_RUNTIME/other ABI defines for every CXX driver/adapter.
Keep macOS 13.3 as the working native default/profile and reject explicit lower
incompatible targets with guidance. Preserve Rust 1.85 and raw-only build support.
The15 resource bytes and correct separate Tinos notice remain unchanged.

## Genuine safe host behavior and ownership

Use a private Toolkit subclass whose protected ShouldCaptureStdErr() const
noexcept override always returns false for its lifetime. The actual CXX-owned
object must use it. Remove StreamGuard restoration from safe adapters: safe
calls must neither redirect the host nor overwrite a legitimate host stream
change on exit. Exercise constructor, operations, errors, conversion/cache miss,
interleaving and drop through the real adapter, with in-call host observations,
not only before/after equality or the standalone native test subclass.

Keep host locale intact. Preserve effective protections on set_options_json
and render_data without rejecting unrelated supported keys/coercions, valid
exponent forms or redo_layout payloads. Retain out-of-domain native int-cast
guards. Prove locale identity/output through real operations/drop and a distinct
host-locale control; do not implement process-global safe restoration. Raw
setLocale/global-log controls remain unsafe and keep native defaults. Some
third-party warnings reaching stderr rather than Toolkit log are intentional.
Document host preservation and remaining native global-log limitations precisely.
Audit reachable sys/CXX helpers as well as the safe crate: doc-hidden public
functions are still callable. Keep the direct bridge private/explicitly unsafe
unless it enforces the same host/locale/ownership entry contract; a safe helper
must not bypass it with raw options or construction.

Preserve one owning object/resources, scoped interior borrow, existing &self
receivers, Send/!Sync and explicit cross-thread transfer proof for thread-local
resource/default-path/counters. No new unsafe trait claim. Coordinate all
binding-owned raw and CXX entries through one C++ entry mechanism, including
constructors/destructors/static/global routes. Rust-only locking cannot assume
raw callers cooperate. Avoid deadlock/reentrant unsoundness; document/test the
chosen reentry/error behavior. Arbitrary direct native/C clients outside our
wrappers remain an explicit limitation, not a mutex-based safety guarantee.

## Complete Rust-facing exception boundary

Inventory every CXX and raw entry, including three constructors, destructor,
all 73 legacy raw names (72 native plus editInfo alias), global controls and any
new diagnostic accessors. Keep legacy Rust names/signatures/return lifetimes
and the alias to EditResponse. Prefer binding-owned prefixed/versioned C++ raw
exports and Rust link_name mappings: wrappers call original native C functions
while still on the C++ stack and catch before returning to Rust. Keep the
upstream bare C exports/default behavior distinct; do not claim those exports
were rewritten or permit a Rust legacy name to bypass the barrier.

Retain/complete safe CXX catch-all, sticky first-error/poison behavior and
fallible alternatives. No new getter panic or successful Result masking a
caught exception. Constructor failure must not leak an owned half-object.
Raw pointer/bool/number/void fallbacks alone are ambiguous: provide accessible
bounded, allocation-free thread-local diagnostics with explicit first-pending,
read/take/clear semantics. Preserve raw native sentinels when no exception
occurred. Document handle state/disposal after a caught failure and raw pointer,
lifetime/global-control/serialization obligations; raw API remains unsafe.

A raw default-capture call can throw between redirect start and stop. Its
exception cleanup must not leave host stderr referencing a subsequently freed
Toolkit buffer. Evaluate/test a narrow raw exceptional cleanup path separately
from the safe opt-out path; never reinstall the safe StreamGuard. Check destructor
behavior and noexcept/termination limits explicitly. Standard/nonstandard throws
and injected bad_alloc must become observable errors at every affected return
category. Test hooks stay binding-local/test-scoped, not native fork edits or
unguarded public safe entry points. No extern C-unwind or Rust catch_unwind
substitute for C++ containment. Actual OOM/error-report allocation failure,
invalid pointers, assertions and terminate remain stated limits.

## Regressions, local artifacts and practical checks

Carry S7/S10 witnesses into actual integrated safe/raw tests: default 500/1000ms,
repeat 1500/2000ms, fractions/query order/reload, independent Humdrum conversion/
cache/clear/drop and interleaved writes. Remove the default Times defect claim
only after real default tests pass, never by setting expandNever. Recheck all
nine raw output families for normal bytes, one-byte post-open failures, missing
parents and diagnostic/sentinel preservation; child-only file limits. Keep safe
checked writers and typed/non-UTF8 path behavior. Preserve Paul pagination,
old supported Options JSON aliases/unknown-field behavior, MEI/query/PNG and
all documented Toolkit/environment/16 nodoc classifications, font routes/edit/
category help, resources/features and ownership failures. Reuse focused native
witnesses and existing tests; do not create a second testing framework.

Update local prebuilt manifest/recipe/exporter/docs/CI consumers for the new
core and locally compiled guard/CXX requirements. A raw-only consumer needs no
engine headers or CXX feature, though the small guard may need a C++ compiler.
Safe consumers need exact matching engine headers/ABI. Use existing caller-
selected local trust, no untrusted remote prebuilt, digest self-reference or
asset availability assumption. Export and consume a NEW local bundle with
raw-only and CXX outside consumers; reject old stock bundles, wrong pin/header/
ABI/target/recipe/digest and mixed inputs. Verify source-fallback and package
consumers outside ancestry plus unchanged reuse/input tracking. Per-produced-
bundle integrity does not claim independent build byte reproducibility. Preserve
the later unprefixed 0.4.0 asset route and Arc03 metadata/privacy/determinism review.

Start with make help. Batch native/producer edits and run focused tests before
full make format (inspect diff), make lint, make test, make coverage; read actual
included population and establish >=95% lines, sys/native exclusions explicit.
Run locked and fresh Rust 1.85 consumers, supported feature/raw-only/CXX paths,
packaged inputs and relevant workflow/Make dry commands without publishing.
Use available target tooling for Linux links and macOS 13.3 consumer/runtime;
distinguish link-only/foreign-runtime limits. Sofie can supply exact-candidate
independent cross evidence after your candidate is stable. Do not rerun an
unchanged long build without a changed input or unresolved concern. Preserve
unknown-owned outputs. No final release assets/version or Arc02 acceptance.

Record artifacts/validation.md, focused fixtures/commands/results under artifacts,
full 25-root+P02-D01 disposition and remaining limitations. Update shipped safety,
coverage/freshness/migration/producer/package claims to actual guarantees. Propose
all eight rows and closing-report.md. Preserve issued records. Commit reviewable
named hardening changes separately from planning evidence; BOTH attribution
trailers contiguous in one paragraph and verify both parsed. Return exact source/
planning/gitlink pins, checks, remaining limits and all ownership to Sofie for
independent CDC review. Stop for a concrete conflicting product decision, not
for routine implementation choices already within this mandate.
