# CDC verification · Slice05

## Attempt01 · 2026-12-29 · correction required

Sol independently reviewed proposed source a6969c4aef457c50250883c7aea216f7c7801c37,
planning c4c81451a71eeb0308f9f1ebb99ff6bc59fc531f and preserved assignment
cc-prompt.md. Native is clean stock7b6b58d8201a1f42245a09f20c024806bd9ae6ec.
**Not accepted.** Supported JSON preservation needs
[correction01](cc-prompt-iteration01.md). No implementation/native edits by CDC.

### Independent evidence and limits

Reviewed changed bridge/build/manifest and safe ownership/error/options/render
contracts, actual tests, eight rows, close and validation. The69 documented
members plus three environment routes and16 nodoc classifications reconcile
with unchanged stock headers and accepted S2 inventory. This is a route map,
not proof of all accepted caller forms. All25 original roots plus P02-D01
remain accounted for; C01/C02/C04/C05/rawC03 and default Times remain open.
No default expandNever was introduced.

Independent make lint and RUST_TEST_THREADS=1 make test pass at the exact pin:
**427 runtime +85 doctests =512**, no failed/ignored tests. The isolated
exception child repeats one test and is not counted twice. The actual
CC-generated candidate profiles independently report **4834/5028=96.14%**,
194 missed; toolkit95.90%, native.rs71.11%, render93.71%. Sys is filename-
excluded and native C++ uninstrumented. This inspection is not a fresh CDC
instrumented run. Full1.85/package/feature gates remain CC-attributed in this
attempt. Sofie's exact-pin Linux links,1.85/mac13.3 outside consumer,19/19 C++
outputs and six-font geometry remain attributed; no Linux execution is inferred.

UniquePtr owns its Toolkit and dies before extracted resources. RefCell/Pin
access is scoped; copied output leaves no native borrow. CXX transport is
unsafe and private to the safe facade; raw73 remains independent. Safe
ctor/drop/controls/calls use the shared lock/reentry guard. Current tests
exercise loaded-handle thread transfer, resource lifetime, competing handles,
negative Sync, exception poison, first pending error and try_* alternatives.
TLS/default-path/counter reasoning and bounded transfer witnesses support
retained Send; they do not establish isolation from raw/foreign callers.
Catch-all recovery excludes actual OOM reporting failure, noexcept/destructor
termination, assertions and damaged invariants (US-03 documentation). No new
getter panic or successful Result masking a caught exception was found.
Native guarantees and policy remain held.

### S05-F01 · preserve the typed JSON reader

Options now uses deny_unknown_fields, changing a prior explicit acceptance
test to rejection. Corrected native keys lack old read aliases: supported
serialized minMeasureWidth and expansion reject. Restore the permissive reader
and those two aliases; emit canonical measureMinWidth and expand. This applies
to Options::from_json and direct Deserialize. Keep four unsupported fields/
builders removed. Actual mdiv_x_path_query already serialized as mdivXPathQuery
before S5; no fictional alias is required.

### S05-F02 · distinguish forwarding from checked projection

render_data now applies the strict metadata checker, rejecting native-accepted
scale80.0, exponent8e1 and unknown keys which native logs/ignores while rendering.
Preserve the existing JSON forwarder apart from necessary representability/
transport checks and provisional effective-route locale containment. New
set_options_json may retain its documented strict checked contract. Widening
forwarding must still reject nonrepresentable native double-to-int casts for
OptionInt, scale and xmlIdSeed before mutation, including exponent syntax.
This is a narrow boundary check, not a second general validation engine.

redo_layout now applies the general object/locale validator, although stock
RedoLayout reads only resetCache. Empty options and irrelevant setLocale keys
formerly accepted now reject. Restore native payload/default/warning behavior,
existing NUL/loaded-state safety and native errors. This route never calls
SetOptions and needs no effective-route locale guard.

The provisional guard on render_data and set_options_json was **Sofie's
engineering direction**, pending Duncan's native policy/compatibility review.
It is not Operator approval of engine policy. C02 remains unresolved.
False-like numeric coercions are not supported typed locale options; this
review does not require them.

Independent executable public probe:
 /private/tmp/p02-cdc-s5-preserve-ecaaor02/{main.rs,compile.log,probe.log}.
It reproduces both typed regressions, unchanged mdivXPathQuery, rejected
scale80.0/unknown render key and both rejected layout payloads.
Independent unmodified6.5 comparison:
 /private/tmp/p02-cdc-s5-stock-preserve.log.
Stock renders scale80.0/8e1 at scale80, renders with unknown key plus diagnostic,
and returns normally from empty layout and resetCache:false/setLocale:true.
Source toolkit.cpp:1278–1345,1711–1730 and options.cpp:327–330 explains the
boundaries. No unsafe out-of-range native cast was executed by CDC.

### Eight-row walk

| Row | Attempt01 disposition |
| --- | --- |
| 01 | Direct stock transport, optional bridge input tracking and independent raw73 inspected; current ABI/output tests pass. Pending whole-slice acceptance. |
| 02 | Scoped owned lifecycle, receivers, copies and resource ordering inspected; current lifetime/initialization/caller tests pass. |
| 03 | Standard/nonstandard/bad_alloc child, poison and sticky/try alternatives run; real OOM/termination limits retained. |
| 04 | Locking/reentry/TLS reasoning inspected and transfer/competing/!Sync witnesses run; no raw cooperation assumed. |
| 05 | New output/edit/help/font routes run, but legacy render_data/redo_layout forms regress (F02). Correction required. |
| 06 | Canonical keys/native behavior run, but old supported typed JSON/permissive reader regress (F01); forwarder differs from strict projection (F02). Correction required. |
| 07 | Current512 gates and96.14% report reproduced. Full1.85/feature/package checks attributed; correction paths need fresh gates. |
| 08 |69+3/16 and25+P02-D01 reconcile; source has both trailers. MIGRATION-0.4.md still calls safe fonts planned. Correct documentation and F01/F02 before close. |

Retain CC's original record and unaffected exact-pin evidence. Logs:
 /private/tmp/p02-cdc-s5-{lint,test,cov,build}.log.
S6/S8 assignment follows accepted correction; S7 native policy remains held.
No source/submodule/release/ref/remote change occurred.

## Correction01 final review · 2026-12-29 · accepted

Sol independently reviewed source2264938c56de2781fbbb7fc5a1a56b5f9f471706,
planning45a5cc5e3ff6b33fff2dd55784b72775dcc6b36b and preserved iteration01.
**All eight rows accepted. S05-F01 and S05-F02 closed.** Clean stock native
7b6b58d8201a1f42245a09f20c024806bd9ae6ec remains unchanged.

The three-path correction restores permissive Deserialize/from_json and both
old supported aliases while emitting native canonical keys. All four chosen
unsupported fields/builders remain removed. mdivXPathQuery is unchanged.
render_data forwards accepted native coercions/ignored keys but first checks
effective locale requests and double-to-i32 representability using finite,
truncated values. Stock SetOptions/OptionInt/scale/xmlIdSeed paths were traced.
The guard does not impose strict typed ranges on this legacy forwarder.
New set_options_json remains strict. redo_layout forwards empty/ignored/
malformed payloads through stock resetCache handling with NUL checking;
no SetOptions or locale mutation is performed by that route. MIGRATION now
describes the actual safe fonts, aliases and provisional containment.

Independent make lint, make test, cargo+1.85.0 check/test --workspace --locked
all pass at this pin: **433 runtime =327+89+5+8+2+1+1, plus85 doctests =518**.
The isolated child is not counted twice. The same external probe rebuilt
against the corrected candidate at /private/tmp/p02-cdc-s5-c1-preserve shows
both old aliases read/canonicalize, unknown typed keys remain readable,
mdiv spelling survives, scale80.0/ignored-key rendering succeeds and both
previously rejected layout payloads succeed. Current tests additionally
exercise exponent/coercion forms, no-mutation rejection of huge numbers and
locale requests, and actual resetCache-dependent geometry rather than only
successful calls. No unsafe huge cast was executed in native code.

The actual correction profiles independently report **4994/5192=96.19%**,
198 missed; toolkit95.97%. CC generated these profiles; CDC inspected rather
than reran instrumentation. Sys/native remain excluded/uninstrumented.
Independent logs use /private/tmp/p02-cdc-s5-c1-{lint,test,msrv-check,msrv-test,
build,cov}.log. Source diff check, both source trailers, clean source/native
and exact three-path scope verified. Correction-owned package bytes/consumer
and affected feature checks remain explicitly CC-attributed. Prior native/
bridge cross evidence applies to unchanged inputs at its original pin;
Sofie is separately rechecking final-source cross comparisons.

| Row | Final disposition and evidence applicability |
| --- | --- |
| 01 | Done. Native/bridge/build/raw files unchanged from reviewed candidate; direct route/symbol reasoning retained, raw ABI/output tests rerun on current stable and1.85. |
| 02 | Done. Ownership/receivers/lifetime code unchanged; current thread/lifetime/partial-init/copy/caller tests pass on both toolchains. |
| 03 | Done. Exception/fallback/poison code unchanged; current isolated throw and sticky/try/sentinel tests pass with original genuine limits. |
| 04 | Done. Locking/TLS/Send reasoning unchanged and current transfer/competing/reentry/!Sync witnesses pass. No new raw/foreign cooperation claim. |
| 05 | Done. Current output/edit/category/font/query tests pass; corrected legacy forward/layout forms independently observed. |
| 06 | Done. Both old readers, aliases/canonical emission/native state and forwarded numeric/ignored forms restored; strict setter remains distinct and removals authorized. |
| 07 | Done. Current518 stable/1.85 tests and check/lint reproduced,96.19% report derived. Package/features/cross checks remain accurately attributed; release composition remains S8. |
| 08 | Done. Eight rows,69+3/16 and25+P02-D01 retained; migration updated, source scope/trailers/clean stock checked and preserved correction record closed. |

S5 acceptance is safe binding/capability scope, not native soundness or release
acceptance. C01/C02/C04/C05/rawC03 and P02-D01 remain open. Sofie's provisional
locale containment still awaits Duncan's policy review. No distinct remaining
caller increment justifies S6; feature/package/quality follow-through transfers
explicitly to independent S8a. Final prebuilt contract S8b and native policy
S7 remain separate, with final policy-dependent assets held.

Sofie subsequently supplied final-source2264938 independent reruns at
/private/tmp/verovioxide-p02-cross.PIRjQV/{s5-mUzCSg,goldrun-mslkaT}:
aarch64/x86_64 Linux example/all-test binary links (not execution), mac13.3
Rust1.85 outside consumer,19/19 byte-identical stock outputs, permissive typed
reader on full native defaults and217/217 individual default reapplications.
Gootville/Leland/Petaluma byte/base64/file routes matched within each family
and had distinct E0A4 paths across families, with embedded TextComparison alias.
These are Sofie-attributed results, not CDC executions; final-pin applicability
now supersedes the interim-only limitation for these specific checks.
