# CDC verification · Slice01 · 2026-12-28

Sol, CDC, independently reviews Luna's proposed close
`97742e469d861e6f1c8dd57f74b3515145d5505a` against the preserved
[assignment](cc-prompt.md). Candidate source is
`b5d658ffbbcd41fd54fe9bbeaabadbba15a242e2` (initial `8128c55`), native
`7135340c3cbcdf3980e1c11c5311dab59fc17094`, Verovio 5.7.0.
**Accepted: all six opening rows are done at this historical target.** This
accepts build/ABI foundations and the early R10 subset, not native soundness,
a 6.5.0 migration or release readiness. CDC made no source/submodule edits.

## Reproduced evidence and retained qualifications

Reviewed all 11 changed paths, complete final build script/helpers and affected
caller/test/manifest/docs contracts; the two scoped source commits have both
required trailers. Source, native and root checkout were clean at intake.
`make help`, independent `make lint`, `make test`, locked Rust 1.85 workspace
check and test passed. Each complete test execution passed 414 runtime tests
(303 + 78 + 23 + 8 + 2) and 85 doctests, without ignored/failed tests.
The outside-ancestry consumer at `/private/tmp/verovioxide-s1-consumer.OJCda7`
was inspected and independently run with `cargo +1.85.0 run --locked` against
this source, reusing Cargo-owned target outputs. Its original fresh lock/intake
is CC-attested; this is a fresh execution, not a claim of another fresh registry
resolution. It asserts SVG content from its own copied fixture.

Independent `cargo llvm-cov report --ignore-filename-regex verovioxide-sys`
reproduced **3,850/4,046 covered lines = 95.16%**, 196 missed, from the actual
retained profiles. CC generated these profiles with the corrected candidate's
`make coverage`; CDC did not rerun the unchanged instrumented population.
Included query/options/error/lib are 100%; render 92.83%, toolkit 93.49%,
data 93.81%. Sys is filename-excluded and C++ uninstrumented; neither is
certified by this percentage. Unchanged public source and current complete
ordinary/MSRV test executions corroborate the retained coverage applicability.

Independent source hashing reproduced all **601 consumed files** and
`99ab8fd7e1fb1ea7f0102ec52933dcd3fe43c2305b70809cca0d810420aeda9e`.
Archive hashes matched their actual identity records. Final identity/cc paths
were inspected: target inputs, compiler arguments, build/support hashes,
OUT_DIR archive, ABI `unguarded`, no shared existence-only cache selection.
The production bounded-copy/hash tests passed in both complete test runs.
The declared dependency changes retain the optional renderer and PNG decoder;
actual 1.85 execution establishes selected-graph compatibility.

Sofie's independent exact-candidate AArch64 Linux check, example and five test
binary links are retained from
`/private/tmp/verovioxide-p02-cross.PIRjQV/pin-b5d658ff.UHdLfq/{check,build,test}.log`.
These establish cross compilation/linking, not foreign execution. Her final
fallback three-build evidence at `fallback.NIsBxE/{pass1,pass2,pass3}.log`
shows real verified download/compile followed by unchanged Fresh reuse. CDC
compared every changed source path byte-for-byte to that snapshot and executed
its actual compiled build script with an invalid explicit override: exit 101,
`must contain src/`, despite existing successful outputs. Read-only override,
changed-header rebuild and fresh-lock consumer results in CC's
[validation](artifacts/validation.md) remain attributed, not relabelled as CDC
runs. Source inspection, independent input hash/path checks and exact-candidate
fallback evidence reconcile these probes without another long native compile.

Scratch CDC logs: `/private/tmp/verovioxide-p02-cdc-s1-{lint,test,msrv,msrv-test,consumer,coverage-report}.log`;
invalid-input log `/private/tmp/verovioxide-p02-cdc-invalid-g59lrw4t/result.log`.
The durable results and limitations are recorded here; scratch logs are not a
new validation-tool deliverable. No sanitizer, Windows/Intel Mac runtime,
prebuilt download success or publication check is claimed.

## Six-row walk and bubble-up

| Row | Independent disposition and actual observation |
| --- | --- |
| 01 | Done. Explicit-source validation precedes native reuse; consumed source hash and actual directory watches match; OUT_DIR owns extraction/header/archive; exact corrected fallback remains Fresh and invalid override fails. Retained read-only/header probes are qualified above. |
| 02 | Done. Actual target/env drives cc/link/archive names; bounded copy/hash production tests pass; final output hashes and unguarded identity reconcile. Sofie's real ARM Linux links corroborate portability, without claiming execution. Legacy release contract B03 remains open. |
| 03 | Done. Both current and declared 1.85 complete checks/tests pass; C-char matches sys, independent outside consumer executes; PNG decoding passes. No unsupported optional dependency/toolchain promise is inferred. |
| 04 | Done. Stable fixture gives literal timing/pitch/IDs and missing-ID/NUL cases for every typed query. Shared 500ms boundary intentionally includes both notes. Native nondefault options and decoded 128px/custom-background PNG assertions execute unconditionally. |
| 05 | Done. Required format/lint/test/coverage production was CC-attested at the corrected source; CDC independently reran lint/format-check/full current+1.85 tests and rederived the actual coverage numerator, denominator and module/exclusion limits. |
| 06 | Done. Six opening IDs equal six closing IDs, with no omissions; 11 named source paths and one validation artifact match scope. Both source trailers, clean pin boundaries, original assignment and honest remaining work are preserved. |

S1 delivers its original 5.7 build substrate. The tracking-only correction does
not change the safe API, native inputs or renderer; earlier unaffected probes
are retained with their original provenance. Remaining R10/all other audit
roots stay open in Arc02; no ABI guard is implied. Subsequent Operator choices
supersede only future design: 6.5.0 only, dual first-party licence, supported
option controls, new bundled/runtime font model, contributor preservation.
They do not retroactively turn the old baseline into 6.5 evidence.

The arc/project plans are amended before another assignment. Duncan now
endorses direct `vrv::Toolkit` design and a staged completeness/freshness
roadmap, whose next slice is planning-only. Sofie's independent documented
Toolkit inventory finds `PrintOptionUsage` missing from the C export mapping;
72 exports cannot be represented as full public C++ coverage. The roadmap
must classify the exact scope and bridge proof plan before migration execution.
Native policy/overlays remain unapproved. Sofie owns source integration of Paul;
CDC retains planning ownership. No source/build activity remains with CDC.
