# Project 02 remediation roadmap · proposed 2026-12-28

## Contract and intake

Planning `48c1607bff922437efdbf03c5226dbc1f9717dc8` on `planning`.
Source `hardening/0.4.0`
`a2be888a958c96c88b1f9fec49c24d844058695f`, native
`7135340c3cbcdf3980e1c11c5311dab59fc17094`. Both clean, including untracked
files. No source build or edit was performed. The accepted
[slice01 review](../../slice01-full-library-audit/cdc-verification.md)
qualifies the [dated reports](../../slice01-full-library-audit/artifacts/workbench/2026.12.28-audit-index.md).
The review accepts diagnosis, not a working release.

Binding requirements are Rust 1.85, existing public builder signatures and
serialized forms, valid existing paths, project-wide local preparation authority
and the publication pause. Every accepted root is assigned once. Consequential
native and API policies below await Duncan's decisions through Sofie.
Unaffected work may proceed within the approved project. No release, tag,
push or merge is authorized.

Required-full inputs were read in bounded chunks. Source/planning/Project 02
AGENTS, current prompt/plan/ledger, Project 02 and Arc01 plans/ledgers, slice01
close/ledger/verification/retrospective and six dated reports were inspected.
Root/sys/data README, four manifests, Makefile and both workflows were read.
The combined report read truncated and the missing build and synthesis reports
were recovered separately. Source inspection focused on the referenced toolkit,
render, query, options, error, data and build bodies, native wrapper, toolkit,
options, resources and log consumers, tests and examples as cited. No full
engine re-audit was undertaken.

The installed collaboration-framework, project-management, work-verification,
code-auditing, Rust, testing, software-design and C++ entrypoints and required
full guides were loaded. Engineering methodology Roles and Shared Invariants,
Two-Contributor Workflow, Autonomous Mode and prompt-authoring author
responsibility and sections 1–7 were read, including intake/readiness.
Project-management README/02–04, work-verification 01–05, code-auditing 04–05,
testing 01/03 and software-design 03/05/06/08 support the plan. Rust anti-patterns
were scanned across all 70 entries with applicable entries loaded, plus
ID-13/18/30/39, US-01–03/09/16/18–24/27/31 and CG-BS-08–11,
CG-PUB-01–03/10–12. C++ 11 index/routine, I.2/I.30, R.1, CP.2 and exception
E.12/E.17 were loaded from the installed guides. Conditional design 01/02/04/09
and testing 02 inform decomposition, identity, publication and coverage. Prior
text from the same context was reused where applicable. Reading receipts attest
delivery of text, not comprehension.

Complete data projections used `^## ([RCB]\d\d) ·` over all three result
reports, yielding 25 unique IDs. Python tomllib read all four manifests and
the complete lock, selecting resvg/usvg/image/cc/ureq/tiny-skia and yanked dev
dependencies. The option projection compared all 37 typed fields under camelCase
to `$.groups.*.options` in the attributed native response, 210 names, six missing.
An initial local query for cc registry metadata matched a directory and failed
with IsADirectoryError after printing the relevant resvg/usvg/image rows.
The locked cc source was inspected directly. Cached registry metadata lists
resvg 0.45.1 Rust 1.67.1 and usvg 0.45.1 Rust 1.65.0, against 0.46.0 requiring
1.87.0. The candidate remains unbuilt here. [Versioned resvg API](https://docs.rs/resvg/0.45.1/resvg/)
confirms reexports, and [usvg Tree](https://docs.rs/usvg/0.45.1/usvg/struct.Tree.html)
confirms from_str and size. Exact API and transitive 1.85 execution remain
implementation checks. The attempted tiny-skia docs page was unavailable;
pinned local tiny-skia 0.11.4 source supplies Pixmap::new and encode_png signatures.

## Decisions and held work

| Decision | Recommendation and alternative | Owner and dependency |
| --- | --- | --- |
| Native policy | Checked narrow OUT_DIR overlay, all-entry native guard, per-instance Humdrum, no process locale or std::cerr stream-buffer replacement. Reject setLocale:true before mutation. Alternative is an upstream change or globally coordinated host policy, which needs upstream/host participation and still requires exception cleanup. Removing Send breaks callers and leaves process globals. | Duncan via Sofie decides native policy, including diagnostic capture changes. S2 and dependent guarded calls/prebuilts held pending that decision. Build scaffold S1 can proceed. |
| Unsupported options | Retain builders, fields and JSON spelling; map only verified equivalent native controls, return specific existing OptionsError for unsupported effective requests. Alternative is implementing new MIDI/SVG semantics or changing fields, with larger behavior or compatibility costs. | Duncan via Sofie decides public behavior. Hold S4 unsupported-option policy and S2 rejection of locale until resolved. Ordinary escaping, bounds and test work can proceed. |
| Licensing | Retain Apache-2.0 package metadata pending provenance review. Reconcile NOTICE, upstream LGPL v3 files and font notices with actual distribution obligations. Alternative is changing licensing metadata or distribution arrangement after owner review. No relicensing assumed. | Duncan via Sofie with distribution owner. Hold final B07 license signoff and Arc03 readiness until resolved. |
| Numeric and partial output | Recommend reject invalid dimensions/ranges before effects, bounded PNG allocation, and report partial filesystem failure without promising rollback of existing files. Preserve successful outputs and documented sentinels. Transactional directory replacement is a larger behavior change. | CDC owns compatibility review with Duncan for changes to public promises. S3/S5 use existing errors. Allocation ceiling and changed legacy sentinel need recorded decisions before affected work. |

## Delivery order

These are proposed Arc02 slices. Paths and symbols below refer to the pinned
source and must be rechecked against the preceding accepted slice. Each slice
owns its affected tests and docs, runs the local code gates and returns for
independent review. S1 and independent S3/S5 test preparation can proceed
within existing authority while decisions are pending. S2 and its dependants
wait for the native decision. S4's unsupported-option behavior waits for the
API decision. S6 package signoff and Arc03 wait for licensing.

| Slice | Useful result | Dependencies and ownership |
| --- | --- | --- |
| S1 · reproducible native build and target ABI | Source selection and compilation use Cargo-owned outputs and target ABI; Rust 1.85-compatible dependency candidate | Sys build.rs/manifest, safe Cargo.toml/lock and toolkit.rs. B01/B02/B04/B05/B06/R09 |
| S2 · guarded native lifecycle | Safe calls have bounded native failure and ownership, with per-handle Humdrum | After S1 and native decision. Sys overlay/build/FFI, safe toolkit.rs/error.rs. C01/C02/C04/C05 |
| S3 · reliable input and output | Checked lengths/ranges and truthful file outcomes | After S2 for native output changes. Safe toolkit/render and overlay native file sinks. R01/R03/C03/R08 |
| S4 · effective options and queries | Correct native MEI controls, escaped queries and explicit unsupported behavior | S2 guard and approved option policy. Safe options/render/query/toolkit and native consumers as needed. R05/R06/R12 |
| S5 · resources and PNG | Feature bytes and reporting agree, PNG dimensions are checked | S1 dependency candidate, S2 native safety and numeric decision where required. Data/safe manifests, data/lib.rs, render.rs. R07/R11 |
| S6 · consumer and delivery gates | Supported feature matrix, candidate package and prebuilt contracts, independent tests and truthful documentation | S1–S5, licensing decision for final package signoff. Manifests, Makefile, CI/prebuilt workflows, tests, examples and READMEs. B03/B07/B08/B09/B10/R10 |
| Arc03 · local 0.4.0 preparation | Versioned, locally checked candidate with exact SHA and publication packet | Accepted Arc02 and composition. Version/lock/docs/release notes and package evidence; no external actions |

## Root map

Priorities retain the accepted audit severity. Blockers are C01/C03/C05/R01. High priority covers C02/C04, B01–B08 and R03/R05/R06/R07/R08/R09/R11/R12. B09/B10/R10 are medium. Delivery order follows dependencies and useful increments, not severity alone.

Each row owns one root. Compatibility terms mean local refactor when observable
behavior is preserved, compatibility layer when old forms coexist with corrected
behavior, and behavior change when previously accepted inputs or effects change.
The recipe sections specify shared prerequisites and independent checks. Owners
are the respective source areas within CC's assignment, with CDC review.

| Root | Owner and source | Smallest move and preservation | Class, slice, prerequisite and oracle |
| --- | --- | --- | --- |
| C01 | Native `verovio/src/vrv.cpp` logging and `src/toolkit.cpp:1590–1617` | Guard every wrapper entry and remove host std::cerr buffer replacement; preserve ordinary log retrieval. | Behavior change, S2 after native policy. Concurrent independent calls and toggles, isolated host stream observer. |
| C02 | Native `src/toolkit.cpp:1285,2353–2365` SetLocale/ResetLocale | Reject true before option mutation, eliminate process-global locale changes; preserve default-off behavior. | Behavior change, S2 after policy. Interleaved handles and independent locale observer. |
| C03 | Native `src/toolkit.cpp` RenderTo*File and safe `toolkit.rs` file methods | Validate output before opening; check writes, flush and close, propagate failure. Preserve valid file formats. | Behavior change, S3 after guard. Sentinel invalid SVG, missing MIDI parent, valid byte comparison and write failure. |
| C04 | Sys native wrapper and `crates/verovioxide-sys/src/lib.rs`, safe error handling | Translate native exceptions to explicit status before C return; clean partial construction and poison uncertain handles. | Compatibility layer and failure behavior change, S2 after policy. Controlled throw at construction/call/destruction boundary in isolated native tests. |
| C05 | Native `include/vrv/toolkit.h:848` and `src/toolkit.cpp` Humdrum methods | Move shared buffer to instance ownership with deterministic invalidation. Preserve returned-string copy contract. | Internal refactor, S2 after guard. Two distinct loaded handles, conversion, getter, create/load/drop interleavings. |
| R01 | Safe `toolkit.rs:675–690` load_zip_data_buffer | Checked conversion to c_int before FFI, existing LoadError on excess; preserve valid ZIP inputs. | Behavior change, S3 after S2. INT_MAX boundary helper and small valid/invalid archives. |
| R03 | Safe `render.rs:184–213,784–809` SvgPages/PngPages | Validate inclusive endpoints against page count before allocation or directory creation. Preserve valid ordering and names. | Behavior change, S3. Reversed/zero/oversized ranges leave destination untouched; late I/O error reports partial output. |
| R05 | Safe `options.rs` Options/OptionsBuilder, `toolkit.rs::set_options`; native `options.cpp` | Preserve public fields and JSON; project verified aliases to actual native controls and reject unsupported requests under approved policy. | Compatibility layer/behavior change, S4 after policy. Native effective values and output with nondefaults, invalid values rejected. |
| R06 | Safe `render.rs:499–545` MeiOptionsBuilder, native GetMEI | Emit scoreBased for the native score/page choice; define precedence when both legacy builder setters occur. | Behavior change, S4 after native schema review. Compare actual pages/score structure using native scoreBased, both setter orders. |
| R07 | Safe `render.rs:913–1000` svg_to_png/calculate_png_dimensions | Validate finite positive scale/dimensions, checked pixel count before allocation. Preserve aspect fit and background. | Behavior change, S5 after numeric policy. Decode small known-size pixels, reject zero, negative, NaN, infinity and oversized inputs. |
| R08 | Safe `toolkit.rs` render_all_pages, get_mei_with_options, ptr_to_string and getters | Distinguish native error, invalid UTF-8 and documented empty sentinels. Keep legacy empty vector and infallible defaults where documented. | Compatibility layer, S3 after guard. Unloaded, missing ID, legitimate empty and valid document checked separately. |
| R09 | Safe `toolkit.rs:2791` ptr_to_string and sys `src/lib.rs` declarations | Use std::ffi::c_char at the pointer boundary, preserving host behavior. | Local refactor, S1. Compile AArch64 Linux target with native toolchain and host; no i8 cast. |
| R10 | Safe `toolkit.rs:3847`, `options.rs` tests, data `src/lib.rs:329–351`, integration_test.rs | Replace vacuous assertions with feature/compile-fail/native and decoded-pixel checks. Preserve real font content and existing PNG decoder tests. | Local test refactor, S6 plus tests in S2–S5. Negative controls must fail old implementation. |
| R11 | Data `src/lib.rs` include_dir/extraction/font functions and safe/data manifests | Select actual font bytes, keep Bravura and native-required baseline, forward features and align reporting/defaults. | Behavior change/additive features, S5 after S1. Inspect isolated feature trees and render fixture with each advertised font. |
| R12 | Safe `query.rs:456–486` FeaturesOptionsBuilder::to_json | Serialize key/value strings using serde_json, preserving order/duplicate semantics as documented by current builder. | Behavior correction for special characters, S4. Quotes, backslashes and controls parsed independently and passed to native query. |
| B01 | Sys `build.rs::should_use_cache/get_cache_dir` | Remove existence-only persistent library cache; rely on Cargo OUT_DIR reuse and optional compiler cache. Preserve force-rebuild intent. | Behavior change, S1. Different source/target inputs cannot reuse wrong archive; repeat unchanged build reuses Cargo output. |
| B02 | Sys `build.rs::emit_link_directives` and compile flags | Select target OS/env/arch from Cargo target properties; let cc select compiler and flags. | Local refactor/portability, S1. Host and cross target compile/link with expected runtime and archive names. |
| B03 | Sys `build.rs::download_prebuilt` and prebuilt workflow | Require candidate version/ABI/target manifest and matching hashes; fail prebuilt-only, fall back only with bundled. | Compatibility layer, S6 after S2 guard and S1 artifact output. Reject stale ABI, wrong target/hash and absent assets; accept locally staged matching artifact. |
| B04 | Sys `build.rs::download_file/verify_sha256/discover_verovio_source` | Stream bounded downloads and hashes, verify before extraction, reject corrupt archives and unverified cached sources. | Behavior change, S1. Local oversized/corrupt inputs fail without consuming unbounded memory or touching source. |
| B05 | Sys `build.rs::main/discover_verovio_source` | Put generated files, extraction and outputs under OUT_DIR; track consumed directories, headers, patches and environment. | Local refactor/behavior change, S1 then S2 overlay. Read-only source and changed header/override cause correct rebuild. |
| B06 | Workspace `Cargo.toml/Cargo.lock` and safe manifest | Select compatible resvg candidate 0.45.1 and constrain resolution as needed, limit image dev features to PNG. Preserve Rust 1.85. | Dependency compatibility, S1. Actual locked 1.85 check and tests plus downstream resolution; metadata alone insufficient. |
| B07 | All crate manifests, packaged fixtures and LICENSE/NOTICE | Package owned fixtures within crate, adjust includes, include required notices and native license files after owner review. | Packaging behavior change, S6 after license decision. Unpack and test outside ancestry; sibling versions resolve in workspace dry run or justified local staging. |
| B08 | Safe/data/sys manifests, tests/examples and CI | Forward advertised font/sys features explicitly, gate resource-dependent tests/examples or supply explicit paths; test supported combinations. | Additive features, S5/S6. No-default all-targets and individual font/PNG configurations compile and run. |
| B09 | Makefile and `.github/workflows/{ci,prebuilt}.yml` | Replace list-only readiness and failure-masking recipes; use exact target build output and fail on missing artifacts. Keep destructive actions explicit. | Behavior change, S6 with S1 output contract. Failing local stubs fail gates; event and artifact selection checks never publish. |
| B10 | Root/sys/data README and public doc comments, examples | Correct feature, path, option, runtime and coverage promises alongside actual behavior. Preserve valid path-first render_to_as and example argument order. | Documentation compatibility, S3–S6 with final S6 pass. Run examples on local fixtures; check documented features and real output files. |

## S1 · Build and ABI foundations

1. In `crates/verovioxide-sys/build.rs` split source discovery from output
   publication. Keep precedence explicit `VEROVIO_SOURCE_DIR`, submodule,
   verified downloaded source. Reject an invalid explicit override with its
   path. Do not let a cached archive bypass it. Use `OUT_DIR` for extracted
   source, generated `git_commit.h`, native objects and archive. Never write
   into the override or submodule. Download to a temporary file using
   `ureq::Body::into_reader` and bounded copy while hashing, check the pinned
   SHA256 before extraction, reject unsafe archive paths, and publish only
   complete verified outputs. Do not trust an extracted directory by
   existence alone. Track consumed source/header directories, overlay inputs,
   override environment and relevant toolchain inputs with Cargo rerun
   directives. Preserve explicit force-rebuild by bypassing reusable generated
   outputs. Cargo owns reuse and concurrent build directories.
2. Replace host `cfg!` decisions in `get_cached_library_path`,
   `emit_link_directives` and compiler setup with Cargo `TARGET` and
   `CARGO_CFG_TARGET_OS/ENV/ARCH`. Let `cc::Build` choose the target compiler;
   use target-specific flags and C++ runtime linkage, including MSVC naming.
   Enable cc's `parallel` feature and jobserver support. Preserve the current
   source list and definitions, including Humdrum and platform differences.
   Emit a deterministic identity record next to the archive in OUT_DIR,
   containing target, native source/overlay ABI identity, archive name and
   digest. Later CI consumes Cargo's JSON `build-script-executed` output for
   the matching sys package ID and its `out_dir`. Require exactly one
   matching output for the requested build; never use `find | head` or the
   old shared cache. Keep source and target selection identical for local and
   workflow builds.
3. In `toolkit.rs::ptr_to_string` replace `*const i8` with
   `*const std::ffi::c_char`. Keep CStr's validity requirements and copy while
   the owner lives. Compile the AArch64 Linux target with the matching native
   compiler and linker when available, as well as the host.
4. In the safe manifest propose `resvg = "0.45.1"`, maintaining the existing
   optional feature. The versioned API has `usvg::Tree::from_str`, `size`
   and resvg's reexports. Check `render` and tiny-skia integration against
   the actual resolved source. Restrict dev `image` to `default-features =
   false, features = ["png"]` where all test uses permit it. Resolve the lock
   with Rust 1.85 compatibility and remove yanked unused codec dependencies
   through normal resolution. Test both the workspace lock and a fresh
   downstream consumer. If any dependency still requires a newer compiler,
   choose a compatible version/feature after source inspection. Escalate
   an MSRV change instead of silently raising it.

Proof includes invalid override even after a previous build, source/header
change invalidation, read-only override, independent target output and corrupt
local archive. Use a bounded local response for download-size tests. Native
compiler/platform runs require their actual toolchains. A local host pass
cannot certify foreign targets. Preserve existing ignored cache outputs during
migration. No new persistent cache or custom build framework is needed.

## S2 · Native ownership and failure boundary

After the native decision, add a narrow checked overlay under
`crates/verovioxide-sys/native/` and materialize it under OUT_DIR. Verify
expected upstream file digests or unique anchors before applying each change.
Use one consistent copied native source/header tree for compilation and
include search, including quoted includes from source directories. Generate
`git_commit.h` there. No writes to upstream or override. A nonmatching source
override fails with an actionable identity error. Package the overlay inputs
with the sys crate. Check both submodule and verified tarball paths.

1. Change `toolkit.h` and `toolkit.cpp` together. Replace static Humdrum
   storage with per-Toolkit owned storage, including constructor, destructor,
   `ClearHumdrumBuffer`, `SetHumdrumBuffer` and `GetHumdrumBuffer`. Use a
   string or RAII allocation with checked length. Invalidate on the same
   instance's load/conversion/destruction only. Return a pointer valid until
   the next invalidating call on that instance. Do not return another
   document's buffer. Preserve native feature-disabled behavior explicitly.
2. Put one native guard around every exported C wrapper, including static
   logging, constructors and destruction. Keep original C signatures and
   forward to private implementations under a single process-wide mutex.
   Use a nonthrowing, thread-local status slot with fixed storage. A guard
   catches std::exception and all other C++ exceptions before returning a
   sentinel and records status without allocation. Status retrieval must not
   clear the status. Reset it at the next guarded entry. Protect all wrapper
   readers/writers of native log globals, including log reset and destructor.
   Do not acquire the guard in a status accessor. Explicitly verify no
   wrapper-to-wrapper reentry; use private impl calls for nested work.
   Native operations may return ordinary failure with status clear.
3. A constructor keeps ownership in RAII until complete. On failure return
   null and leave no partially published handle. Mark an existing handle
   unusable after an exception unless the operation proves its state remains
   valid. Permit destruction of poisoned handles. Ensure destruction and
   cleanup cannot throw. A noexcept destructor that throws terminates before
   an outer catch can help, so inspect the actual cleanup paths. Inject a
   controlled throw in an isolated native test of the shared guard and test
   cleanup/poison transitions without unwinding through Rust.
4. Remove the process-wide locale changes in `SetLocale/ResetLocale`.
   Under the recommended policy reject `setLocale:true` before `SetOptions`
   changes any state, including through raw JSON `render_data`. Use explicit
   classic locale on local streams where required; inspect numeric formatting
   and parsing independently under a nonclassic host locale. Do not call
   `std::locale::global`. Remove `std::cerr.rdbuf` replacement at all
   `LogRedirectStart/Stop` sites, including load, conversion and getter
   paths. Invoke converters directly, retain explicit native warnings and
   failure status, and document any uncaptured third-party stderr. A binding
   mutex cannot protect unrelated host stream or locale use. An RAII
   restoration alone cannot solve concurrent host access. Confirm exception
   paths leave the host stream buffer and locale unchanged.
5. Add guarded status and ABI identity declarations to sys `src/lib.rs`.
   In safe `toolkit.rs` centralize call/status conversion and copy returned
   strings before releasing their owner. Map native failures to existing
   InitializationError/LoadError/RenderError/OptionsError as appropriate.
   Distinguish invalid UTF-8 from null and legitimate empty values. Keep
   infallible signatures and documented sentinels; supply fallible alternatives
   where the old form cannot report the error, and document the legacy
   fallback. The decision on this compatibility behavior is held with native
   policy. Do not claim success on a caught exception. Reassess `Send` with
   every entry, pointer lifetime and thread-local native state; preserve
   !Sync and safe exclusive ownership. Test moving a loaded handle across
   threads and ID uniqueness within its document. Raw sys callers retain
   unsafe pointer/lifetime obligations. Do not claim safety for direct
   non-wrapper C++ access.

Use the accepted C05 two-handle witness with distinct conversions and compare
A's result to A's own document after B converts. Add interleaved constructor,
load and drop checks. Test log toggles and independent calls, with native race
sanitization where supported. Observe host stream/locale before and after
normal and injected failure in an isolated process. Never deliberately
execute known UB. If the chosen source overlay cannot establish the stated
invariants, hold safe concurrency and report the precise remaining boundary
to CDC. Do not silently remove Send or publish an unguarded archive.

## S3 · Loading, files and failure contracts

1. In `Toolkit::load_zip_data_buffer` convert length with
   `std::ffi::c_int::try_from` before passing the pointer; map overflow to
   LoadError. Unit-test the conversion helper at INT_MAX and INT_MAX+1
   without a giant allocation. Exercise a small valid and invalid archive
   through the real loaders.
2. Add one private inclusive page-range validation shared by SvgPages and
   PngPages in `render.rs`. Require start >= 1, end >= start, end <=
   page_count and representable capacity before allocation or filesystem
   effects. Use checked arithmetic. Keep valid page names and order.
   All-pages APIs use their existing unloaded semantics. For file ranges,
   report the failed page/path and keep already written files on late I/O
   failure. Document partial output; do not delete or replace pre-existing
   caller files as rollback. Test reversed, zero, maximum and one-past-end
   with an existing sentinel and an absent directory.
3. In the native overlay check page validity before rendering or opening
   output. For each RenderTo*File and save path check actual write and
   close/flush status, including MIDI's write return. Return false on failure
   through the guarded wrapper. Safe file methods propagate errors. Test
   missing parent, invalid page preserving sentinel bytes, valid output
   content and a controlled write failure. Native raw file functions need
   the same truthful result.
4. Preserve `render_all_pages()` empty success on an unloaded document and
   the typed all-pages error. For documented fallible exports such as
   `get_mei_with_options`, use native status and document state to distinguish
   failure from a legitimate empty result. Keep documented legacy sentinels
   and infallible getters; use explicit fallible paths for UTF-8/native
   errors. Any change to a legacy sentinel needs separate compatibility
   approval. Verify unknown ID, no document, malformed input, embedded NUL
   and valid fixture separately.

## S4 · Native option semantics and JSON

1. Preserve `Options` fields, builder methods, serde spelling and round-trip
   representation. Add a private projection used by `set_options`. Map
   minMeasureWidth to native `measureMinWidth` only within its actual 1–30
   range and expansion to `expand` only for its native ID semantics. Native
   `midiTempoAdjustment` is a factor, so do not map an absolute tempo to it.
   Native `midiVelocity` and `svgFontFaceInclude` lack equivalent option keys.
   `svgXmlDeclaration` is a render argument, not a SetOptions key. Under the
   proposed conservative policy reject unsupported effective requests with
   specific OptionsError before mutation. Do not silently discard them.
   Whether to implement additional SVG/MIDI semantics or change this policy
   remains Duncan's decision. Validate nonfinite and out-of-range values
   before serialization, including raw JSON paths where applicable.
2. Inspect native `SetOptions` and `Sync` because unknown keys and invalid
   values can log and return true. Validate supported typed values before
   the native call, and return a meaningful error on rejection. Keep raw
   JSON compatibility where safe while enforcing the native global-state
   policy. Test each mapped key and enum value against actual native
   effective options and a nondefault output effect. A Rust JSON round trip
   alone cannot establish native effect. Keep independent defaults.
3. In `MeiOptionsBuilder` emit native `scoreBased`. Translate
   `page_based(v)` to `scoreBased: !v` and `scorebased_mei(v)` to
   `scoreBased: v`. For both setters, recommend last setter wins, retaining
   signatures with private state. This precedence is a behavior choice
   within the pending API decision. Test both setter orders using output
   structure: page-based contains a pages element, score-based has the
   score form. Do not use a score substring alone.
4. In `FeaturesOptionsBuilder::to_json` serialize each key and value with
   serde_json, preserving insertion order and duplicate entries in the
   emitted object. A private SerializeMap wrapper can serialize entries in
   order without collecting into a map that drops duplicates. Propagate
   serialization failure as OptionsError through `query`. Test quotes,
   backslashes, control characters and duplicate keys using an independent
   JSON parser and the real native query. Retain normal unescaped output
   semantics for existing callers.

## S5 · Resource selection and PNG

1. In data `src/lib.rs` retain baseline Bravura glyph data and mandatory
   Times text resources. Native `Resources::InitFonts` also loads Leipzig
   and initializes it as the default, so retain Leipzig unless the native
   default is deliberately changed. Select optional font files and their
   directories at compile time using separate include_dir trees, then
   expose an assembled view or equivalent access through the existing
   `resource_dir() -> &Dir` contract. A single unconditional include_dir
   retains all bytes. If preserving that exact return type prevents selected
   embedding, retain the complete directory and clearly document the
   limitation until an approved compatible design is selected. Do not
   silently change the public return type. The recommended implementation
   is a build-time selected data tree under OUT_DIR with include_dir pointing
   there, using a small data build script that copies the selected paths and
   declares feature/source rerun inputs. This preserves the Dir return type.
2. In the data manifest and safe manifest forward font features with
   dependency feature forwarding and keep default selection consistent.
   Align `has_*`, `available_fonts` and `default_font` with actual selected
   files and native initialization. Define Bravura as baseline, and retain
   existing feature names as additive compatibility. Copy/extract selected
   paths with existing TempDir ownership and cleanup. Test no-default and
   each single font and all fonts by enumerating embedded and extracted
   paths, checking absence as well as presence, rendering a known fixture,
   and checking cleanup. Preserve existing Bravura XML and Times content
   assertions. Include resource licences in package work.
3. In `calculate_png_dimensions` return Result of dimensions and scales.
   Reject nonfinite/nonpositive scale and zero explicit width/height before
   casts; preserve the current scale precedence and aspect fit. Reject
   dimensions outside representable pixmap bounds and use checked
   multiplication for byte size before allocation. A finite allocation
   ceiling is an explicit policy decision. Recommend 64 MiB RGBA
   (16,777,216 pixels) with a clear RenderError, subject to CDC/Duncan
   acceptance. This permits ordinary page renders while bounding one pixmap;
   it is not a bound on all renderer memory. Hold ceiling enforcement until
   the numeric decision is recorded. Preserve the transparent default and
   background fill. Decode a small independently sized SVG/PNG and check
   dimensions and selected pixels. Exercise NaN, infinities, negative,
   zero, very large values and width/height combinations without allocating
   the large image. Test the disabled png feature separately.

## S6 · Distribution, test population and documentation

1. Expose safe-crate forwarding features for the advertised fonts and sys
   prebuilt/force-rebuild choices. Keep sys's default bundled source enabled
   for the safe crate, including its no-default-features configuration.
   Document that safe prebuilt can fall back to bundled, and that sys users
   can independently select prebuilt-only with defaults disabled. Gate the
   three examples with required-features where they call Toolkit::new.
   Gate bundled-only tests individually or the corresponding module, and add
   no-default tests using without_resources for operations that need no fonts.
   Adapt doctests to feature availability or explicit resource paths. Keep
   valid default and all-feature use. Test default, no defaults, png alone,
   bundled-data alone, each advertised font and all features. Never hide
   applicable tests to make a failing configuration pass.
2. In sys build.rs replace the hardcoded 0.1.0 release with the package
   version and a single documented tag convention. The manifest identifies
   crate version, Verovio version, target, native ABI/overlay identity,
   archive name and SHA256. Parse as JSON with serde_json and validate all
   fields before linking. Stream and hash to OUT_DIR; do not accept an old
   ABI even when the archive hash matches. A bundled+prebuilt failure
   reports fallback; prebuilt-only returns a clear error. Reject neither
   backend explicitly. Existing 0.3.0 releases remain untouched. The 0.4.0
   assets do not yet exist, so exercise a locally staged matching producer
   output and malformed alternatives; future remote availability is unknown.
3. In prebuilt.yml obtain the exact sys build-script output for each
   requested target from Cargo JSON. S1's identity record supplies the
   archive location and target; verify digest and expected ABI before
   naming it. Generate hashes and manifest from those exact artifacts and
   fail on missing/duplicate targets. Publish/upload remains separately
   authorised. Recommend a manually dispatched upload step with an explicit
   tag, removing automatic release-created uploads after review of the
   workflow contract. Build-only validation must never upload to a release.
   Do not claim Intel macOS prebuilt until a verified target artifact exists.
   Keep source builds available there. CI adds Rust 1.85, no-default and
   affected feature checks, docs with warnings denied and target-specific
   native builds where toolchains exist. Record any unrun platform checks.
4. Move the three canonical test fixtures into the safe crate's
   `test-fixtures/` directory and update include_str and `fixture_path`.
   Update repository examples/CI/docs to the new paths. Preserve fixture
   contents and example argument order. Include the files in package
   selection. Include verified license/NOTICE and upstream LGPL texts in
   each applicable package after the licensing decision. Compare generated
   archive members and test unpacked packages outside source ancestry.
   Preserve source override and the verified download path for sys packages.
   Start with `cargo package --workspace --locked` and
   `cargo publish --workspace --dry-run --locked` where supported.
   Workspace dry-run cannot prove remote availability of unpublished
   siblings. Use Cargo's local workspace package verification and a
   temporary consumer of unpacked packages with local path patches if
   sufficient to prove exact packaged contents and version resolution.
   If registry resolution still cannot be demonstrated that way, use
   temporary local staging and record the remaining registry limit. Do
   not invent a permanent registry service.
5. Replace vacuous data tests at 329–351 with feature-sensitive assertions
   against actual selected paths; preserve Bravura/Times content checks.
   Replace the commented Sync assertion with a compile-fail doctest and
   keep a positive Send compile check after S2 proves it. Extend PNG
   decoding at integration_test.rs:1651 with independently computed small
   dimensions and pixels, preserving the existing decoder. Keep serial
   native tests and add independent native option/output assertions.
6. Make publish-dry-run invoke real nonpublishing workspace verification
   and report sibling-resolution limits. Make failure propagation explicit
   for every command and push loop, and use POSIX syntax or explicitly
   select the shell for interactive recipes. Keep destructive clean,
   publish and push targets visibly separate from validation. Do not run
   them. check-tools must fail on missing required tools. Test recipes
   with failing local stubs in a disposable directory. Do not call
   make check or check-all as harmless gates while build depends on clean.
7. Update root/sys/data README and relevant rustdoc/examples with real
   feature names, paths, options, selected font behavior, target and
   prebuilt limits. Correct load("score.mei") to a Path for file input,
   retain path-first render_to_as and input-then-output example arguments.
   Replace unsupported options and out-of-range lyric_size(0.8) examples
   with verified values. Explain prefix versus directory for all pages.
   Document no separately installed Verovio for bundled builds and actual
   platform C++ runtime linkage. Remove unverified complete-API and coverage
   claims. Check snippets and output contents, not mere file existence.

## Arc03 · Local candidate preparation

After accepted Arc02, update workspace and sibling versions to 0.4.0 in
manifests and lock, align native manifest/tag convention and release notes,
and inspect generated packages and candidate metadata. Use clean candidate
SHA for every check. Run workspace package verification, local consumer
outside ancestry and nonpublishing dry run as in S6. Record which sibling
versions were locally staged and which crates.io/remote assets remain
unverified. Prepare proposed tag name, exact SHA and commands for later
Operator approval. Do not create a tag, push, merge, dispatch a workflow,
publish or mutate a release. Native prebuilt production on foreign targets
requires actual supported runners/toolchains and separately authorised
external actions for uploads. A local archive is no proof of a remote asset.

## Design guidance applied

US-16/20/21 and C++ I.2/R.1/CP.2 support the explicit ownership and ABI boundary in S2. Rust ID-13/18/30/39 support clear names, valid models and one owner for shared rules. CG-BS-08–11 and CG-PUB-01–03/10–12 inform Cargo-owned outputs and real packaging checks. Testing 01/03 requires independent observations: a serialized key, success return, or file existence alone cannot establish the promised behavior.

## Validation and composition

For each code slice start with `make help`, inspect existing tests, run
`make format` and inspect the diff, then `make lint`, `make test` and
`make coverage`. Use the affected feature, native and MSRV checks alongside
these gates. The baseline 94.64% is below the required 95% included line
coverage. Inspect the real report and close gaps with meaningful tests.
The filename exclusion removes sys and native C++ is outside Rust coverage.
Report included numerator/denominator and remaining module gaps. Do not
treat an exit-zero coverage target as threshold enforcement.

Use `cargo +1.85.0 check --workspace --locked` and corresponding tests
where supported, plus no-default/all-targets and advertised features.
Compile the AArch64 Linux target with the correct cross C++ toolchain and
inspect target output. Run native Windows/macOS/Linux checks on actual
supported environments, with native sanitizer checks where available.
Miri cannot execute the C++ engine. Never count an unavailable target or
skipped native path as passed. Keep source tests, feature tests, package
tests and release artifact identity distinct. Reconcile each root's
regression and the cross-crate consumer at Arc02 composition.

The native guard and overlay are a recommended design, not a compiled
implementation. S2 must demonstrate the actual guarded call graph and
cleanup before claiming safe concurrency. The option and numeric policies
are recommendations pending the decisions above. If an owner rejects a
recommendation, revise affected recipes before issuing dependent work.
No project scope or acceptance criterion is weakened by these holds.
