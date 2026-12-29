# CDC verification · Slice09 · 2026-12-29

Sol independently reviewed source ae19c51c44283a820a60c7e64378eb087e71624e,
CC planning fd69ae76793fe207654538147d1dd8b8c645cb26 and the preserved S9
assignment. **Accepted: all eight rows at local prebuilt/Make/workflow scope.**
Stock native 7b6b58d8201a1f42245a09f20c024806bd9ae6ec is unchanged and clean.
No implementation/native edits by CDC; no Arc02 or release acceptance.

## Independent review and execution

Read all 14 changed paths: complete exporter, build/manifest helpers,
portable identity and environment tracking, source/bridge/prebuilt branches,
Make/workflows/docs/example/manifests and focused tests. The overlapping
build.rs reads repeat a boundary line only; actual source has one bridge call.
Recipe binds current sys build/shim/raw source, stock consumed headers/source,
target/runtime/profile/deployment, tools/flags and selected ABI macros.
Unsupported compiler overrides/cross/runtime combinations reject. Source
builds retain their earlier target paths; local prebuilt scope is deliberately
host-native macOS/GNU Linux. Raw still probes C/C++ compilers and standard
headers but requires no engine headers/source or Rust cxx.

Independent make lint, make test and cargo+1.85.0 check --workspace --all-targets
--locked pass at the exact source pin. **436 runtime=327+89+5+8+5+1+1,
plus85 doctests=521**. The isolated child repeat is not counted twice.
Current CC-generated profiles independently report **4994/5192=96.19%**,
198 missed; toolkit95.97%. This is report inspection, not new CDC
instrumentation. Sys filename-excluded/native uninstrumented. New Make
coverage enforces95%; all-target/all-feature Clippy and formatting pass.
Logs: /private/tmp/p02-cdc-s9-{lint,test,msrv,cov}.log.

Current exporter independently replayed the successful exact sys Cargo JSON
at /private/tmp/p02-s9-workflow-v4.json into /private/tmp/p02-cdc-s9-core,
with optional diagnostics outside the bundle. The 4587-byte manifest, current
recipe file hashes and independently recomputed diagnostic build-input hash
reconcile. Archive 43,591,224 bytes/hash
f3a819aacbda590226aaffe6539ab7e1cb610a76554d3c2daceef1900f8876a9
matches the selected producer. This reuses CC's produced core, not an
independent native recompilation or byte reproducibility claim.

Independent offline Rust1.85/mac13.3 release prebuilt suites at current source
pass raw 15 runtime+1doc and safe 416 runtime+81docs: **513 total**.
Existing compatible /private/tmp/p02-s9-workflow-consumer outputs were reused;
only the local transport/core verification reran, no engine compilation.
Current contract_witness independently produces19/19 byte-identical files
against the existing independent stock C++ witness. The fixture explicitly
uses expandNever; this does not close default timing P02-D01.
Logs: /private/tmp/p02-cdc-s9-{export,prebuilt-raw,prebuilt-safe,witness}.log.

Actual production checks reject wrong target, oversized manifest and corrupt
archive, with no verified-verovio.partial left, at
/private/tmp/p02-cdc-s9-negative-yw7c3vfa. Current exporter rejects existing
diagnostic destinations and in-bundle diagnostics, preserving the existing
caller file and leaving no failed bundle. Broader13-field/archive/invalidation/
environment/fallback/header tests remain CC-attributed at their actual logged
paths. Clarification: no-selection+bundled permits source fallback; an explicit
bad selection fails even with bundled, and force-rebuild ignores the selection.
The validation's grouped fallback sentence must be read with this policy.

Seven Make targets independently propagate injected Cargo exit37; package
and dry-run also fail before Cargo on mktemp failure. Evidence:
 /private/var/folders/_j/0spgkqmj781_drg31_1tzgtr0000gn/T/p02-cdc-s9-make-_rpfl_80.
No destructive/real publishing target was run. Actual workspace package and
publish--workspace--dry-run success remain CC-attributed on installed current
Cargo; they do not imply that Cargo1.85 supports those workspace tooling flags
or that unpublished 0.4 dependencies are registry-ready. Current Make accurately
runs real validation and propagates failures. Actionlint on both workflows,
fixture parity and Python-O surface inventory independently pass. The workflow
is manual/read-only, contains no upload/release job and was not dispatched.

Final package files at /private/tmp/p02-s9-pack-ae19/package independently
match all recorded SHA256 values and VCS ae19c51, with safe29/data27/sys36 files.
Ordinary payloads match current source; safe README matches workspace root.
Normalized manifest/generated lock/VCS metadata are separate. Current exporter
is a checkout producer helper; consumers use the packaged sys validation code.
No old target/package artifact was mistaken for this candidate.
CC's outside-ancestry1.85 packaged consumers and source-route parity retain
their stated sibling staging/registry limits.

## Attributed parent evidence and archive limits

Sofie independently ran942511a in
/private/tmp/verovioxide-p02-cross.PIRjQV/s5-pluX5Y/simulated-runner:
offline1.85/mac13.3 release workflow,513 raw+safe,19/19 C++ outputs,
Linux x86/ARM test/example links (not execution), Intel macOS Rosetta521.
Later changes are docs/exporter only; her31756c1 diagnostic replay preserved
outputs and checked existing/in-bundle failures. These are attributed parent
executions. Final current exporter and source consumers were independently
replayed above; native/sys implementation is unchanged since942511a.

Her 43,591,224-byte independently built archive hashes to
e8b4f0d7142febd16fe5cd7833047f516a20acdc26a6d1bfda92179cbe3ba159,
different from the f3a819... archive reused by CDC. Outputs and sizes match;
**independently built library byte reproducibility is not established**.
Sofie observed an ar member timestamp1798528383 and UID/GID501/20, a plausible
metadata contributor, and found no home/temporary build paths in her release
archive. No exhaustive attribution of the binary difference is claimed.
Arc03 must inspect final archive metadata/privacy/determinism and assign
digests to each actual produced bundle. Per-bundle integrity is not cross-build
reproducibility or authenticity of arbitrary remote bytes.

## Eight-row final walk

| Row | Disposition |
| --- | --- |
| 01 | Done. Exact successful Cargo sys output, archive digest and current recipe/diagnostic hash independently reconcile; portable versus optional local diagnostics separated. |
| 02 | Done. Explicit local trust/identity and bounded production negatives independently exercised; no partials/caller damage. Broader negative matrix/invalidation retained with attribution. |
| 03 | Done. Current1.85 raw prebuilt suite links73 symbols and real outputs without Rust cxx/engine compilation. Runtime/compiler/header requirements documented. |
| 04 | Done. Matching stock headers/current recipe/private bridge checked; current safe497 tests and19 stock outputs independently pass. Outside packaged proofs attributed; no universal toolchain/profile claim. |
| 05 | Done. Complete manual read-only workflow inspected/actionlint passed; local commands replayed, no remote execution/upload. Future unprefixed0.4.0 path documented without availability assumption. |
| 06 | Done. Complete Make repair inspected, current lint/test run, seven failure paths and mktemp propagation independently checked; actual package/dry-run success attributed with tool/registry limits. |
| 07 | Done. Current 521 tests,1.85 all-target check,513 prebuilt tests and96.19% report reproduced; final package/VCS/source bytes and fixture/surface checks inspected. |
| 08 | Done. Eight rows and25 roots+P02-D01 retained, both source trailers parsed, clean native/source. S7 decision and final asset/version/Arc03 revalidation remain held. |

No material correction required. C01/C02/C04/C05/rawC03 and P02-D01 are still
open. No new CC assignment, native-policy experiment or Arc02 acceptance follows
from S9. Final0.4 bump, package sibling graph, native/header/prebuilt refresh,
all actual release assets/metadata and higher-scale composition remain later
obligations, with no external action authorized.
