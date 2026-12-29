# CC assignment · narrow support-only native capture opt-out

Luna, implement this native enabler after Sofie hands over support/planning/
index/build ownership. Read [plan](slice-plan.md)/[six rows](ledger.md), S10
CDC review and actual fork AGENTS. Sol independently reviews. No new policy
choice or broad native hardening is requested.

Support verovioxide-support starts852c28e1946f9695ecb5b97c023982080df40d48.
Preserve develop 7b81177, all three existing topic branches/worktrees and their
commits, and Verovioxide ae19c51/native 7b6b58d. Commit on support only.
Do not create an upstream topic/issue/PR or change ordinary upstream defaults.

Use the smallest mechanism preserving the selected behavior:
- Prefer one protected virtual bool predicate, const and noexcept, default true,
  e.g. ShouldCaptureStdErr(). A private safe adapter subclass can later return
  false unconditionally. Add the same early return to both LogRedirectStart
  and LogRedirectStop, before inspecting/copying captured text, logging, reading
  or writing std::cerr.rdbuf. The false path must do no capture work.
- Preserve existing true/default bodies and legacy raw behavior. No global
  compile flag, new JSON key, mutable per-handle switch or constructor signature
  is needed. One predicate avoids two separately overridable redirect hooks.
  If source evidence favors a smaller equivalent approach, record the reason;
  do not broaden the API or change the requirement.
- Treat new virtual dispatch as a changed C++ ABI contract. Do not claim binary
  compatibility from an unchanged sizeof. Class headers/library/NO_RUNTIME and
  other actual CMake flags must match. No producer/prebuilt edit yet.

Prove baseline 852c28e1 and the repair in isolated matching native builds,
reusing valid outputs/dependencies where justified. CMake source cmake/,
C++20, BUILD_AS_LIBRARY=ON, measured mac13.3 and modest parallelism. Keep
generated headers in disposable archives. S10 build directories finish in
C03-only state, not the support composition: restore/verify the exact 852c28e1
source and matching headers before reusing any such baseline, or use a fresh
archive. Extract real CMake definitions,
includes and flags for every driver as S7/S10 demonstrated.

Create a small native probe exposing the protected redirect pair:
1. Default Toolkit/subclass inherits true. Before/after baseline capture,
   buffered diagnostic and restoration traces must match; verify the host
   stream is actually redirected while default capture is active and restored
   after stop. Keep these global-control tests isolated and restore their state.
   Include ordinary raw C conversion/output smoke, not only probe methods.
2. Immutable false override: install a test-owned host stream buffer/markers
   only in an isolated child. Both start and stop must preserve its identity
   and host writes. Exercise actual public conversion/cache-miss routes and
   record predicate hits so the test proves library-side virtual dispatch,
   not a driver-only shortcut. Valid musical output should match the default
   route; channel differences are intentional and documented.
3. Controlled failure after start, including a path with no normal stop and a
   path with stop invoked during stack unwinding. Host rdbuf/markers stay intact
   through catch and object destruction. Keep the false policy stable for the
   whole instance. No native/vendor throw injection or unsafe dangling-stream
   baseline is needed. Clearly label simulated bracket failure versus actual
   parser error evidence. Source inspection must establish the guard is first.
4. Recheck accepted support timing default/repeat/reload, per-handle Humdrum and
   truthful file outputs, including real capped write and diagnostics. Reuse
   the focused S7/S10 witnesses with freshly matched headers; do not rebuild
   unrelated develop topics or claim a full corpus/sanitizer/platform run.
   There is no changed Rust code, so no full Verovioxide Make suite is needed.

Use clang-format22.1.8 at
/private/tmp/verovioxide-p02-cross.PIRjQV/clangfmt22/clang_format/data/bin/clang-format
with the native .clang-format, including standalone probe files. Format changed
hand-written source only; no vendor/generated cleanup. Allowed native changes
are the minimal Toolkit header/implementation hook and explanatory native
comments. Test drivers/fixtures/output/commands go in this slice's artifacts.

Duncan's safe Rust policy includes keeping stderr and locale intact, unsafe raw
control documentation and C++ exception containment. This hook implements only
the native capture capability. S12 will wire the private CXX subclass, remove
the old StreamGuard restoration, verify the existing locale guard and FFI error
barriers, and integrate accepted fork/source/header/prebuilt identities. Do not
touch hardening/sys/Rust/build producer/submodule/resources, locale behavior or
raw exception policy now. Do not claim current Rust already uses the hook.

All work is local. No push, public message, workflow trigger, upstream topic,
external corpus edit, merge/tag/version/assets/release or Arc02 acceptance.
Sofie owns the already-authorized accepted support-only push after CDC review.

Record artifacts/validation.md with exact source/build/ABI/output mapping,
mechanism rationale/default preservation/failure traces and honest limitations.
Propose all six rows and closing-report.md. Preserve issued records. Commit
named support source paths separately from scoped planning evidence, with both
contiguous attribution trailers and verify both parse. Return source/planning
pins, refs/status and ownership through Sofie for independent acceptance.
