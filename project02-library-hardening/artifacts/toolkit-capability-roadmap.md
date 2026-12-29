# Toolkit capability roadmap

**Local implementation · `hardening/0.4.0` at `ae19c51` · 2026-12-29**

The safe Rust API uses **direct CXX with narrow adapters** and the stock
Verovio 6.5.0 engine. The workspace version is still 0.3.0. This branch
has not been merged or released.

| Status | What it means for a Rust caller |
| --- | --- |
| **Implemented** | [Direct Toolkit calls](#bridge-choice), owned results, category help, MusicXML export, MIDI JSON, runtime font registration, checked options and the existing raw C API. [Delivered capabilities and tests](../arc02-library-remediation/slice05-direct-toolkit-safe-bindings/artifacts/validation.md#documented-capability-map) |
| **Verified locally** | [Packages and features](../arc02-library-remediation/slice08-consumer-delivery/cdc-verification.md) and [local prebuilt libraries](../arc02-library-remediation/slice09-local-prebuilt-contract/cdc-verification.md). The current test counts are 521 workspace and 513 prebuilt. Rust line coverage is 96.19% with sys and native code excluded. |
| **Fork ready; Rust integration resumed** | [S7 timing](../arc02-library-remediation/slice07-native-timing/cdc-verification.md), [S10 Humdrum/writes](../arc02-library-remediation/slice10-native-instance-and-write-fixes/cdc-verification.md) and [S11 capture hook](../arc02-library-remediation/slice11-safe-host-capture-hook/cdc-verification.md) are accepted; Sofie verified support 86695068 pushed. Verovioxide still uses stock 6.5. [S12 continuation01](../arc02-library-remediation/slice12-fork-and-ffi-integration/cc-prompt-iteration01.md) is active after Project04 acceptance at df296c55 and Duncan’s resumption. First reconcile Project03 CI history, then integrate the fork/FFI and current proof; no completed Rust integration is claimed. |
| **Waiting for integrated verification** | Repeat the affected checks, complete the library review, wait for all projects/blockers and four crates on release/0.4.x, then bump the integrated crates to0.4.0 and prepare release artifacts, notes and tag instructions. Publication requires Duncan’s separate go-ahead. |
| **Future proposals** | [Score traversal, structured edits, drawing devices, callbacks and wider engine access](#medium-and-longer-term), more typed options and [weekly upstream monitoring](#freshness-and-published-claims). |

The [stage table](#proposed-stages-and-user-outcomes) tracks implementation.
The [original inventory](#public-declaration-inventory) compares the **old**
Rust wrapper with the 6.5 header. Its missing methods describe the starting point.

## Bridge choice

**Chosen, implemented and reviewed in [Slice 05](../arc02-library-remediation/slice05-direct-toolkit-safe-bindings/cdc-verification.md) at `2264938`.**
The direct bridge remains in the current candidate. There is no pending bridge decision.

```text
Safe Rust Toolkit → cxx::bridge → narrow C++ adapters → vrv::Toolkit
Raw Rust sys API → upstream C exports + editInfo compatibility alias
```

For example, `Toolkit::option_usage("midi")` calls C++ `PrintOptionUsage`.
The adapter supplies the output stream and copies the text into Rust-owned
storage. The upstream C interface only offers the complete help string.
For SVG the adapter calls `RenderToSVG` directly. Neither operation requires
editing Verovio. See `crates/verovioxide-sys/bridge.cpp` and
`crates/verovioxide/src/native.rs` at the implementation revision above.

| Alternative considered | Disposition |
| --- | --- |
| Direct CXX with narrow adapters | **In use.** CXX checks the binding signatures. Small adapters handle construction, streams, byte slices and result conversion. |
| A separate hand-written C ABI for the safe crate | **Declined.** It would add a second ABI to maintain for ownership, destruction and error conversion. |
| Upstream C as the safe crate’s foundation | **Replaced.** Its narrower coverage motivated the change. Raw consumers keep all 72 stock exports plus the legacy alias. |

The current map accounts for 69 documented declarations including construction
and destruction, three environment functions and [16 separately classified undocumented members](../arc02-library-remediation/slice05-direct-toolkit-safe-bindings/artifacts/validation.md#non-documentation-declarations).
Some operations use Rust equivalents, such as checked file writes.
This count measures routes through Toolkit. It gives no completeness guarantee
for the entire C++ engine.

The Rust handle owns a `cxx::UniquePtr<Native>`. Its private implementation
owns the C++ Toolkit. Safe calls are serialized and the handle remains
`Send` and `!Sync`. The custom exception handler translates supported C++
throws into errors. Affected handles become unusable. Legacy getters have
fallible alternatives and a way to retrieve the first error. The raw C API
does not inherit these protections. See [the ownership and failure checks](../arc02-library-remediation/slice05-direct-toolkit-safe-bindings/artifacts/validation.md#readback-and-implementation-boundaries).

## Stock 6.5.0 behaviour and upstream reports

**The bridge works with unmodified 6.5.0.** The possible patch concerns
behaviour inside the engine and the raw C interface. Its scope depends on
the guarantees we want to make when applications host multiple scores.

On 2026-12-29 I repeated the first two examples in a standalone C++ program
linked to stock 6.5.0, bypassing both Rust and the C wrapper.

* **Independent scores (C05).** Create Toolkits A and B and load the same
  score into both. Convert a one-note Humdrum score containing C with A and
  read it back. Convert D with B. A’s next `GetHumdrum()` returns B’s D.
  This happens sequentially. A lock cannot separate a [single static buffer](https://github.com/rism-digital/verovio/blob/7b6b58d8201a1f42245a09f20c024806bd9ae6ec/src/toolkit.cpp#L66-L100).
  Upstream [PR #2253](https://github.com/rism-digital/verovio/pull/2253)
  discusses concurrent instances. I found no report of this exact crossover.
* **Playback timing (P02-D01).** Load `test-fixtures/mei/query-ids.mei` with
  default options. For the second quarter note, D4 at 120 BPM,
  `GetTimeForElement("p02-d")` returns 500 ms. The detailed
  `GetTimesForElement("p02-d")` reports onset and end both at 0 ms.
  [The first method looks up the note in the playback copy. The second looks it up in the displayed score while calculating timing on the playback copy.](https://github.com/rism-digital/verovio/blob/7b6b58d8201a1f42245a09f20c024806bd9ae6ec/src/toolkit.cpp#L2224-L2330)
  Setting `expandNever` before loading gives 500–1,000 ms for this score.
  That setting changes repeat handling, so it is a diagnostic control.
  The 19 matching Rust/C++ outputs used this explicit setting.
  See the [stock timing evidence](../arc02-library-remediation/slice04-stock-650-producer/artifacts/validation.md#behavior-and-limitations).

The closest upstream timing report is [issue #4551](https://github.com/rism-digital/verovio/issues/4551).
[Merged PR #4555](https://github.com/rism-digital/verovio/pull/4555/files)
corrected the timing calculation in `GetMIDIValuesForElement`. Our failure
is a different lookup in `GetTimesForElement`. [PR #4102](https://github.com/rism-digital/verovio/pull/4102)
addresses an earlier issue in the latter method. [Issue #4395](https://github.com/rism-digital/verovio/issues/4395)
concerns page numbers under default expansion. I found no exact ticket for
the zero-onset and zero-end result.

| Other concern | What we established | Upstream context |
| --- | --- | --- |
| C03 · raw file status | Under a one-byte output limit, eight of nine native writers reported success for incomplete files. MusicXML correctly reported failure. Safe Rust writers check the writes themselves. | [Example native SVG writer](https://github.com/rism-digital/verovio/blob/7b6b58d8201a1f42245a09f20c024806bd9ae6ec/src/toolkit.cpp#L1896-L1919). No matching short-write report found. |
| C01 · diagnostics | Verovio shares logging state and temporarily redirects the host’s C++ error stream during conversions. Host code runs outside our Rust lock. | [Issue #3766](https://github.com/rism-digital/verovio/issues/3766) and [PR #3767](https://github.com/rism-digital/verovio/pull/3767) describe intentional capture. Isolation is our additional requirement. |
| C02 · locale | With `setLocale: true` a host decimal comma changed to a dot until destruction. The default is false. Safe Rust currently blocks enabling it as a provisional precaution. | [PR #3630](https://github.com/rism-digital/verovio/pull/3630) explicitly describes this behaviour. [PR #4456](https://github.com/rism-digital/verovio/pull/4456) addressed formatting. [The global option remains in 6.5.0](https://github.com/rism-digital/verovio/blob/7b6b58d8201a1f42245a09f20c024806bd9ae6ec/src/toolkit.cpp#L2535-L2550). |
| C04 · raw exceptions | [The upstream C wrapper](https://github.com/rism-digital/verovio/blob/7b6b58d8201a1f42245a09f20c024806bd9ae6ec/tools/c_wrapper.cpp) has no general exception barrier. This is a boundary risk identified by inspection. | No exact upstream ticket found. Our safe bridge has its own handler. |

I searched public issues and pull requests, open and closed, on 2026-12-29.
At that check the [latest release](https://github.com/rism-digital/verovio/releases/tag/version-6.5.0)
and [develop at 7b81177](https://github.com/rism-digital/verovio/tree/7b81177915645a8fc1e95d16a323e716c81c2d06)
had identical Toolkit source, Toolkit header and C wrapper implementation.
Search results cannot rule out a differently worded report. No issue was filed.

## S7 native-policy decision point

**Fork choice made · 2026-12-29.** Duncan created
[music-comp/verovio](https://github.com/music-comp/verovio) and directed a
verovioxide-support branch, fixes there and focused upstream contributions.
This supersedes the proposed checked OUT_DIR patch copy. No build-time private
transformation is chosen. The direct CXX bridge remains the accepted design.

Sofie created and verified .worktrees/verovio-support at stock 6.5
7b6b58d8201a1f42245a09f20c024806bd9ae6ec. origin/develop and upstream/develop
both equal7b81177915645a8fc1e95d16a323e716c81c2d06; histories diverge22
develop-only/146 support-only commits. Keep develop clean and sync-only.
A PR must come from one focused topic based on upstream/develop, not from the
whole support branch. On upstream changes, refresh the clean develop line,
adapt/rebase individual topics and reverify their witnesses. Keep the6.5 support
line deliberate; do not import unrelated develop history into it.

**Timing delivered in the fork:** [Slice07 CDC review](../arc02-library-remediation/slice07-native-timing/cdc-verification.md)
accepts support 9ddc23b and focused develop topic 11bbf635. Independent fresh
four-state builds and 96 actual-ABI cases confirm default/repeat/reload/query
behavior, with unchanged output smoke. Sofie reports both heads pushed
atomically; both develop refs remain 7b81177. Verovioxide stays ae19c51/
stock 7b6b58d until later explicit integration.

**Native bugs delivered:** [S10 review](../arc02-library-remediation/slice10-native-instance-and-write-fixes/cdc-verification.md)
accepts support 72bf02d8→852c28e1 and isolated develop topics 5355dc18/d35ab706.
A fresh eight-state matrix independently proves each fix and composition through
direct C++/raw C, with matching ABI drivers, unchanged normal bytes and
preserved diagnostics. Sofie reports all accepted heads pushed atomically;
develop stays7b81177.

**Native enabler accepted:** [S11 CDC review](../arc02-library-remediation/slice11-safe-host-capture-hook/cdc-verification.md)
accepts support 86695068. The protected const/noexcept predicate defaults true;
first guards make both capture operations no-ops for an immutable false override.
Fresh baseline/fixed matching-header builds prove in-call host identity, default
preservation, controlled unwind and S7/S10 regressions. Sofie reports push
verified; both develop refs remain7b81177. No upstream topic/default change.

**Paused integration assignment:** [S12 fork/FFI integration](../arc02-library-remediation/slice12-fork-and-ffi-integration/slice-plan.md).
Select opt-out for the real private CXX object and remove safe StreamGuard;
retain locale protection, document unsafe raw controls, contain every Rust-
facing native route and update source/fallback/core/header/prebuilt identities
together. The exact fork archive and eight acceptance rows are in that plan.
Stock6.5 sources/assets cannot substitute for the accepted fork. Native changes
are accepted, but current Rust still uses stock and has not gained the hook.

**New Operator decision for later integration:** “Keep host stderr and locale
intact in safe Rust, document unsafe raw controls, and contain C++ exceptions
at the FFI boundary.” Some third-party warnings may reach stderr instead of
Toolkit log. This is bindings-local behavior; no broader upstream logging/
locale/exception-policy rewrite is intended. Required behavior is decided;
implementation and verification remain pending, separately from C05/C03.

Duncan authorized pushing tested fixes to the fork. **Sofie owns those pushes
after independent acceptance; CC does not push.** Issue/PR drafts remain local
for Duncan's review before public filing. The broader intent to contribute
upstream is approved; current public messages, external test-suite edits and
workflow/release actions are not part of this local assignment. Follow fork
AGENTS/CONTRIBUTING/the PR template and the official
[coding](https://book.verovio.org/contributing/guidelines.html) and
[workflow](https://book.verovio.org/contributing/workflow.html) guidance.

| Remaining area | Focus and authority |
| --- | --- |
| P02-D01 timing | Fixed and independently accepted on support 9ddc23b/topic 11bbf635 with default 500/1000ms, fractions, repeats/expanded IDs, reload and query-order witnesses. Stock Verovioxide integration remains pending. |
| C05 Humdrum | Fixed in support 72bf02d8 and topic 5355dc18; S10 independently verified individual/composed per-instance caches and lifetimes. Verovioxide integration pending. |
| C03 short writes | Fixed in support 852c28e1 and topicd35ab706; S10 verified all nine direct/raw file families, real caps/diagnostics and unchanged normal output. Verovioxide integration pending. |
| C01 diagnostics | Duncan requires safe Rust to keep host stderr intact; third-party warnings may stay on stderr instead of Toolkit log. Binding-local design/implementation pending. Document unsafe raw controls; do not silently rewrite upstream policy. |
| C02 locale | Duncan requires safe Rust to keep host locale intact. Preserve/document unsafe raw controls and verify safe effective routes plus destruction. Binding-local implementation/verification pending; no broad upstream option change. |
| C04 exceptions | Duncan requires containment at the FFI boundary. Current safe CXX catch-all/poison is delivered; remaining raw-boundary/error/cleanup work is binding-local and must retain truthful diagnostics/ABI limits. Assertions/noexcept/OOM limits remain explicit. |

S12 is planned from the accepted native commits; an upstream response is not
a prerequisite. Duncan has paused its execution until reviewed Project03 CI is integrated
into release/0.4.x and Project04 audit/recommendations are assessed/integrated. Integrate actual fork pin/provenance, matching native headers/
CXX core and fresh manifests/packages/profile checks. No stock prebuilt can
be assumed valid after native changes. Keep notices and Send/!Sync/resource/
failure witnesses. The native bug fixes do not themselves accept Arc02 or
authorize0.4.0 bump/assets/publication.

Arc03 must inspect the **actual final** assets for member timestamps/UID/GID,
build-path/privacy metadata and deterministic-export policy, then bind trusted
digests to each produced bundle. Two locally built 43,591,224-byte release libraries
had different hashes (Sofie e8b4f0d7..., CC core replayed by CDC f3a819aa...)
despite 19 matching outputs. Sofie's observed ar timestamp/UID/GID is a plausible
contributor, not a complete difference analysis; her no-home/tmp-path scan is
attributed. Byte reproducibility is unproven. Existing S9 local trust/integrity
does not authorize remote assets or remove final policy-dependent checks.

## Proposed stages and user outcomes

| Stage | Status | User outcome or remaining work |
| --- | --- | --- |
| S1–S2 | Reviewed | Build and ABI groundwork, then a baseline [Toolkit inventory and design assessment](../arc02-library-remediation/slice02-toolkit-capability-roadmap/cdc-verification.md). |
| S3 | [Implemented](../arc02-library-remediation/slice03-caller-contract-hardening/cdc-verification.md) | Checked ZIP sizes, pages, files, PNG limits, MEI and query JSON. Paul’s pagination control is preserved. |
| S4 | [Implemented](../arc02-library-remediation/slice04-stock-650-producer/cdc-verification.md) | Stock 6.5.0, raw bindings, 15 resource files, third-party notices and runtime fonts. |
| S5 | [Implemented](../arc02-library-remediation/slice05-direct-toolkit-safe-bindings/cdc-verification.md) | Direct CXX, category help, owned outputs, edit response and status, safe font registration, MusicXML, MIDI JSON, 34 typed controls and checked JSON. Legacy saved options remain readable. |
| S6 | Covered by S3–S5 and S8 | No additional caller implementation needed after testing those changes together. |
| S7 | [Timing accepted in fork](../arc02-library-remediation/slice07-native-timing/cdc-verification.md) | Fork and safe-host requirements are decided. S10 native bugs are accepted; S11 enabler is accepted; S12 integration is open. |
| S8–S9 | [Packages](../arc02-library-remediation/slice08-consumer-delivery/cdc-verification.md) and [local prebuilts](../arc02-library-remediation/slice09-local-prebuilt-contract/cdc-verification.md) implemented | These checks were independent of S7. They must run again against any changed native build. |
| S10–S11 | [S10 accepted](../arc02-library-remediation/slice10-native-instance-and-write-fixes/cdc-verification.md); [S11 accepted](../arc02-library-remediation/slice11-safe-host-capture-hook/cdc-verification.md) | Native bugs are fixed in the fork. The support-only capture hook preserves ordinary raw/upstream defaults; safe Rust integration is assigned in S12. |
| S12 | [Active continuation01](../arc02-library-remediation/slice12-fork-and-ffi-integration/slice-plan.md) | Genuine safe-host behavior, all Rust-facing exception barriers and accepted fork/core/header/fallback/local-prebuilt identity, with current consumer gates. |
| S13 | [Project04 accepted](../../project04-verovio-rs-comparison/arc01-comparative-audit/slice01-full-audit/slice-plan.md) | Project04 completed the immutable audit and transfer; Duncan accepted df296c55. No parallel P02 audit starts. |
| Release preparation | Waiting on Project03/04, accepted P02 library integration, Project05 CLI and all blockers | Prepare 0.4.0 versions, package validation, notes and release instructions. The dry run used the existing 0.3.0 versions. |

## Medium and longer term

**Proposed work beyond 0.4.0.**

After ordinary Toolkit coverage, prioritize owned score inspection and
validated editing for applications that need structure beyond element
queries. Then add rendering-device access through a recorded display list or
carefully scoped callbacks, followed by selected resource and subsystem
operations. Each expansion needs a concrete Rust user, a versioned native
boundary, ownership and failure witnesses. Raw C++ escape hatches, if offered,
must declare their unsafe invariants and cannot substitute for safe ownership.
Further engine parity is a continuing design goal with explicit omissions.

| Future stage | Concrete user task and witness | Planning / execution ownership |
| --- | --- | --- |
| Medium: owned score inspection and edits | Inspect descendants/attributes without native pointers; apply ordered edits and observe changed MEI. Reject stale handles after reload/delete and show partial-batch failure explicitly. | Sofie prioritises user cases, CDC defines ownership/error contracts; a separately assigned CC implements and independent review verifies. |
| Later: rendering devices | Render a page to an owned display list, then a scoped callback sink. Compare page primitives, fail a sink and contain a callback panic/reentrant request. | Same explicit assignment model; callback/device design must precede implementation. |
| Later: resources/subsystems | Inspect fonts/resources or expose another real engine task using a versioned boundary. Verify owned results and invalidation/drop against a concrete caller. | Maintainer through Sofie chooses the task; CDC scopes the bounded native surface, future CC executes only after assignment. |

These are staged planning responsibilities, not execution grants or deadlines.
The maintainer through Sofie owns freshness triage; CDC maintains the capability
contract and independent verification after each assigned upgrade.

### Option coverage after 0.4.0

The supplied schema contains 227 keys, including 9 marked `cmdOnly` and
218 others. Neither count alone establishes that every value is usable
through `SetOptions`. The candidate implements 34 typed controls. Full practical option access is a separate continuing
goal. A checked JSON interface provides an initial route for native keys
without a Rust builder, with schema-aware diagnostics and explicit exceptions.
Classify command-only, read-only, derived and context-dependent keys from
native callers. Add typed controls or generated types where the schema and
observed behavior support them. For each new native key, decide its route,
test acceptance and effect or record the reason for exclusion. Version
enum values, units and ranges as well as names. Publish the typed projection,
checked JSON coverage and outstanding exclusions separately.

## Freshness and published claims

**Implemented.** CI checks the local stock pin, reviewed source hashes, raw
exports, adapter inventory and resource files with `scripts/check-verovio-surface.py`.
See `docs/upgrading-verovio.md` on the implementation branch.

**Proposed.** Add a weekly read-only CI check of upstream GitHub’s latest stable
Verovio release/tag against the pinned version, plus the same check before
each release candidate. Exclude prereleases and verify the tag resolves to
the recorded upstream commit. A mismatch opens a triage item for the
maintainer through Sofie. Review within one week, record the decision and
schedule the delta inventory before the next candidate. Do not auto-update
the pin or publish. This is a proposed check and response target. The weekly check has not been scheduled.

For each upgrade, record the upstream commit and archive hash, native gitlink,
bridge version and toolchains. Generate the explicit public-declaration list
from Clang AST and reconcile Doxygen visibility in `toolkit.h`. Compare
signatures, overloads, defaults, constness, return and ownership semantics,
not just names. Review every added, removed and changed member, including
nodoc and the three namespace functions. Inspect native implementations and
C/Rust routes for changed behavior. Keep a task-level witness for every
supported capability and a reason for each exclusion.

Compare `GetAvailableOptions` schema by key, type, default, range, enumeration
and command-only status. Reconcile typed serialization and checked JSON with
native special cases, `GetOptions` and actual output. Compare resource
file paths and hashes, notices, formats and font registration behavior.
Run focused positive and negative tests for loading, outputs, edit/query,
options, fonts, handle interleaving and failure cleanup. Recheck native
state assumptions on every upgrade. Run the declared Make gates, Rust 1.85,
feature matrix, packaged consumer outside the workspace and matching
source/prebuilt target checks. Record executed targets separately from
linked-only targets and unavailable checks.

## Historical reference · Slice 02

**Read the following tables as the original migration assessment.** They
compare the 5.7-era Rust wrapper at `dc50036` with 6.5.0 declarations.
Words such as “current”, “retain” and “proposed” in this reference refer to
that assessment. For the implementation today use the
[delivered route map](../arc02-library-remediation/slice05-direct-toolkit-safe-bindings/artifacts/validation.md#documented-capability-map)
and the [current audit dispositions](../arc02-library-remediation/slice09-local-prebuilt-contract/artifacts/validation.md#root-reconciliation).
The original bridge experiments and stage proposals remain in the planning
history at `148d923`.

## Evidence and boundaries

**Historical feasibility evidence.**

S2 historical Rust baseline `hardening/0.4.0` at
`dc50036ee974cc348f47eebb617b58900e6bddeb`, native gitlink
`7135340c3cbcdf3980e1c11c5311dab59fc17094` (5.7.0). Stock target
6.5.0 is commit `7b6b58d8201a1f42245a09f20c024806bd9ae6ec`, archive
SHA256 `9a95980411f71cbf13e6a6f96bbd799768445819c4f17e33708158d16c19b52a`.
The supplied extracted archive is at
`/private/tmp/verovioxide-p02-cross.PIRjQV/upstream650/verovio`.
Generated `git_commit.h` in disposable CMake outputs is not a source change.
The accepted 5.7 S1 lives at `archive/project02-s1-5.7.0` / `b5d658f`.
Sofie integrated Paul’s original `edadb30` and replayed the two S1 patches
with equal range-diff. Preserve his authorship, ancestry and
`system_max_per_page` behavior.

Sources are `include/vrv/toolkit.h`, its implementation
`src/toolkit.cpp`, `tools/c_wrapper.{h,cpp}`, `include/vrv/toolkitdef.h`,
current `crates/verovioxide{,-sys}` exports, tests and examples, and the
supplied `options.json`, AST `cpp-api.tsv`, probe sources and logs under
`upstream650`. Source inspection and reconciliation are CC work. Sofie supplied
the compiled probes, AST, font and pagination runs, static CXX links and
limited-output tests. None were executed by CC in this planning slice.
Mac ARM64 static CXX proof uses 311 CMake objects, Rust 1.85 and
cxx/cxx-build 1.0.198. SVG is 33585 bytes; category output differs for MIDI
(420) and layout (9206), all categories 24471. An injected std::runtime_error
became Err. `otool -L` listed libc++ and libSystem, no Verovio dylib.
Sofie also linked an ARM Linux ELF with stock 6.5 objects archived by Zig.
No Linux execution, Cargo source producer, packaged consumer, all-target
support, catch-all or isolation proof follows from those links. The direct
proof references Toolkit C++ symbols without `vrvToolkit_` calls. External
C++ runtime libraries remain relevant even with static Verovio.

## Public declaration inventory

> Historical S2 assessment. [See the delivered routes](../arc02-library-remediation/slice05-direct-toolkit-safe-bindings/artifacts/validation.md#documented-capability-map).

Clang AST and source count 85 explicit public declarations. The 69 main
declarations include constructor and destructor, leaving 67 methods. Sixteen
further declarations are marked nodoc. Of the 67 methods, 66 have a named
upstream C counterpart. The missing method is the category/ostream
`PrintOptionUsage`. The 72 C exports comprise three constructors, destructor,
66 methods and two environment exports. The third constructor is a C
convenience. The old Rust raw set has 61 names including legacy `editInfo`.
Of the main declarations, 56 had raw name routes at S2 and 57 nominal safe
routes including the legacy edit route. Eleven methods are C-only relative
to the S2 Rust raw surface. Name routes do not prove equal behavior,
error handling or complete typed access. `EditResponse` and `EditStatus`
are distinct from the old `editInfo` route. Environment functions and options
have separate denominators.

The C suffix below omits `vrvToolkit_`. Raw “yes” means the S2 Rust
binding declares a corresponding route, and safe names identify the S2
nominal public route, including convenience methods. A dash marks no direct
route. Signatures are stock 6.5, so a yes does not imply the 5.7 implementation
already supports all 6.5 semantics. Exact line anchors refer to toolkit.h.
Default arguments and reference qualifiers matter.
| toolkit.h line | C++ declaration | C suffix | current raw | current safe route |
| --- | --- | --- | --- | --- |
| 51 | `Toolkit(bool initFont = true)` | `constructor / constructorResourcePath / constructorNoResource` | yes | `new / without_resources / with_resource_path` |
| 52 | `virtual ~Toolkit()` | `destructor` | yes | `Drop` |
| 70 | `std::string GetID()` | `getID` | yes | `get_id` |
| 79 | `std::string GetResourcePath() const` | `getResourcePath` | yes | `get_resource_path` |
| 92 | `bool SetResourcePath(const std::string &path)` | `setResourcePath` | yes | `set_resource_path` |
| 99 | `std::string GetLog()` | `getLog` | yes | `get_log` |
| 106 | `std::string GetVersion() const` | `getVersion` | yes | `version` |
| 116 | `void ResetXmlIdSeed(int seed)` | `resetXmlIdSeed` | yes | `reset_xml_id_seed` |
| 137 | `bool LoadFile(const std::string &filename)` | `loadFile` | yes | `load_file` |
| 147 | `bool LoadData(const std::string &data)` | `loadData` | yes | `load_data / load` |
| 155 | `bool LoadZipDataBase64(const std::string &data)` | `loadZipDataBase64` | yes | `load_zip_data_base64 / ZipBase64` |
| 164 | `bool LoadZipDataBuffer(const unsigned char *data, int length)` | `loadZipDataBuffer` | yes | `load_zip_data_buffer / ZipBuffer` |
| 174 | `std::string RegisterTextFont(const unsigned char *fontData, int fontLength, const std::string &alias = "")` | `registerTextFont` | C only | — |
| 185 | `std::string RegisterMusicFont(const unsigned char *fontData, int fontLength, const std::string &smuflMetadataJson, const std::string &alias = "")` | `registerMusicFont` | C only | — |
| 195 | `std::string RegisterTextFontBase64(const std::string &data, const std::string &alias = "")` | `registerTextFontBase64` | C only | — |
| 205 | `std::string RegisterMusicFontBase64( const std::string &data, const std::string &smuflMetadataJson, const std::string &alias = "")` | `registerMusicFontBase64` | C only | — |
| 217 | `std::string RegisterTextFontFile(const std::string &filename, const std::string &alias = "")` | `registerTextFontFile` | C only | — |
| 229 | `std::string RegisterMusicFontFile( const std::string &filename, const std::string &smuflMetadataFilename, const std::string &alias = "")` | `registerMusicFontFile` | C only | — |
| 242 | `std::string ValidatePAEFile(const std::string &filename)` | `validatePAEFile` | yes | `validate_pae_file` |
| 255 | `std::string ValidatePAE(const std::string &data)` | `validatePAE` | yes | `validate_pae` |
| 264 | `int GetPageCount()` | `getPageCount` | yes | `page_count` |
| 280 | `std::string GetOptions() const` | `getOptions` | yes | `get_options` |
| 287 | `std::string GetDefaultOptions() const` | `getDefaultOptions` | yes | `get_default_options` |
| 296 | `std::string GetAvailableOptions() const` | `getAvailableOptions` | yes | `get_available_options` |
| 306 | `bool SetOptions(const std::string &jsonOptions)` | `setOptions` | yes | `set_options (typed Options)` |
| 311 | `void ResetOptions()` | `resetOptions` | yes | `reset_options` |
| 316 | `void PrintOptionUsage(const std::string &category, std::ostream &output) const` | — | — | — |
| 321 | `std::string GetOptionUsageString() const` | `getOptionUsageString` | yes | `get_option_usage_string` |
| 331 | `bool SetScale(int scale)` | `setScale` | yes | `set_scale` |
| 340 | `int GetScale()` | `getScale` | yes | `get_scale` |
| 350 | `bool SetInputFrom(std::string const &inputFrom)` | `setInputFrom` | yes | `set_input_from` |
| 360 | `bool SetOutputTo(std::string const &outputTo)` | `setOutputTo` | yes | `set_output_to` |
| 372 | `bool Select(const std::string &selection)` | `select` | yes | `select` |
| 389 | `bool Edit(const std::string &editorAction)` | `edit` | yes | `edit` |
| 396 | `std::string EditResponse()` | `editResponse` | legacy editInfo only | `edit_info (legacy editInfo, verify semantics)` |
| 403 | `std::string EditStatus()` | `editStatus` | C only | — |
| 424 | `std::string RenderData(const std::string &data, const std::string &jsonOptions)` | `renderData` | yes | `render_data` |
| 433 | `std::string RenderToSVG(int pageNo = 1, bool xmlDeclaration = false)` | `renderToSVG` | yes | `render(Svg::page) / render_to_svg[_with_declaration]` |
| 444 | `bool RenderToSVGFile(const std::string &filename, int pageNo = 1)` | `renderToSVGFile` | yes | `render_to_svg_file / render_to_as` |
| 451 | `std::string RenderToMIDI()` | `renderToMIDI` | yes | `render(Midi) / render_to_midi` |
| 461 | `bool RenderToMIDIFile(const std::string &filename)` | `renderToMIDIFile` | yes | `render_to_midi_file` |
| 471 | `std::string RenderToMIDIJson()` | `renderToMIDIJson` | C only | — |
| 481 | `bool RenderToMIDIJsonFile(const std::string &filename)` | `renderToMIDIJsonFile` | C only | — |
| 488 | `std::string ExportToMusicXML()` | `exportToMusicXML` | C only | — |
| 498 | `bool ExportToMusicXMLFile(const std::string &filename)` | `exportToMusicXMLFile` | C only | — |
| 507 | `std::string RenderToPAE()` | `renderToPAE` | yes | `render(Pae) / render_to_pae` |
| 519 | `bool RenderToPAEFile(const std::string &filename)` | `renderToPAEFile` | yes | `render_to_pae_file` |
| 527 | `std::string RenderToTimemap(const std::string &jsonOptions = "")` | `renderToTimemap` | yes | `render(Timemap) / render_to_timemap_with_options` |
| 534 | `std::string RenderToExpansionMap()` | `renderToExpansionMap` | yes | `render(ExpansionMap) / render_to_expansion_map` |
| 545 | `bool RenderToTimemapFile(const std::string &filename, const std::string &jsonOptions = "")` | `renderToTimemapFile` | yes | `render_to_timemap_file` |
| 554 | `bool RenderToExpansionMapFile(const std::string &filename)` | `renderToExpansionMapFile` | yes | `render_to_expansion_map_file` |
| 570 | `std::string GetHumdrum()` | `getHumdrum` | yes | `get_humdrum` |
| 577 | `std::string ConvertMEIToHumdrum(const std::string &meiData)` | `convertMEIToHumdrum` | yes | `convert_mei_to_humdrum` |
| 584 | `std::string ConvertHumdrumToHumdrum(const std::string &humdrumData)` | `convertHumdrumToHumdrum` | yes | `convert_humdrum_to_humdrum` |
| 591 | `std::string ConvertHumdrumToMIDI(const std::string &humdrumData)` | `convertHumdrumToMIDI` | yes | `convert_humdrum_to_midi` |
| 601 | `bool GetHumdrumFile(const std::string &filename)` | `getHumdrumFile` | yes | `save_humdrum_to_file` |
| 621 | `std::string GetMEI(const std::string &jsonOptions = "")` | `getMEI` | yes | `get_mei[_with_options] / render(Mei)` |
| 632 | `bool SaveFile(const std::string &filename, const std::string &jsonOptions = "")` | `saveFile` | yes | `save_file` |
| 651 | `std::string GetDescriptiveFeatures(const std::string &jsonOptions)` | `getDescriptiveFeatures` | yes | `get_descriptive_features / get(Features)` |
| 659 | `std::string GetElementsAtTime(int millisec)` | `getElementsAtTime` | yes | `get_elements_at_time / get(Elements)` |
| 669 | `int GetPageWithElement(const std::string &xmlId)` | `getPageWithElement` | yes | `get_page_with_element / get(Page)` |
| 679 | `std::string GetElementAttr(const std::string &xmlId)` | `getElementAttr` | yes | `get_element_attr / get(Attrs)` |
| 687 | `std::string GetNotatedIdForElement(const std::string &xmlId)` | `getNotatedIdForElement` | yes | `get_notated_id_for_element / get(NotatedId)` |
| 695 | `std::string GetExpansionIdsForElement(const std::string &xmlId)` | `getExpansionIdsForElement` | yes | `get_expansion_ids_for_element / get(ExpansionIds)` |
| 705 | `int GetTimeForElement(const std::string &xmlId)` | `getTimeForElement` | yes | `get_time_for_element / get(Time)` |
| 716 | `std::string GetMIDIValuesForElement(const std::string &xmlId)` | `getMIDIValuesForElement` | yes | `get_midi_values_for_element / get(MidiValues)` |
| 727 | `std::string GetTimesForElement(const std::string &xmlId)` | `getTimesForElement` | yes | `get_times_for_element / get(Times)` |
| 745 | `void RedoLayout(const std::string &jsonOptions = "")` | `redoLayout` | yes | `redo_layout` |
| 753 | `void RedoPagePitchPosLayout()` | `redoPagePitchPosLayout` | yes | `redo_page_pitch_pos_layout` |
| 775 | `bool RenderToDeviceContext(int pageNo, DeviceContext *deviceContext)` | — | — | — |
| 782 | `Options *GetOptionsObj()` | — | — | — |
| 789 | `void SetCString(const std::string &data)` | — | — | — |
| 798 | `const char *GetCString()` | — | — | — |
| 805 | `void GetHumdrum(std::ostream &output)` | — | — | `— (copy get_humdrum() into Rust Write)` |
| 812 | `void SetHumdrumBuffer(const char *contents)` | — | — | — |
| 821 | `const char *GetHumdrumBuffer()` | — | — | — |
| 828 | `void ClearHumdrumBuffer()` | — | — | — |
| 837 | `FileFormat GetInputFrom()` | — | — | — |
| 842 | `FileFormat GetOutputTo()` | — | — | — |
| 848 | `void SetLocale()` | — | — | — |
| 849 | `void ResetLocale()` | — | — | — |
| 858 | `void InitClock()` | — | — | — |
| 859 | `void ResetClock()` | — | — | — |
| 860 | `double GetRuntimeInSeconds() const` | — | — | — |
| 861 | `void LogRuntime() const` | — | — | — |

### Use cases and behavioral contracts

> Historical S2 assessment. [See the delivered routes](../arc02-library-remediation/slice05-direct-toolkit-safe-bindings/artifacts/validation.md#documented-capability-map).

The line numbers in the inventory key these contracts to the declarations above.
All returned `std::string` values are owned C++ values. The upstream C wrapper
instead uses a toolkit-owned C string buffer for string results. Copy before
another string-returning call or destruction. The safe Rust surface should
return owned values and never expose that buffer. Check null and invalid UTF-8
at the boundary. Where native uses an empty string, false, zero or negative
sentinel, retain the raw value and document the operation-specific meaning.
Do not manufacture success from an empty result.

| Lines | User task and ordering | Planned Rust direction and independent witness |
| --- | --- | --- |
| 51–52, 70–106 | Construct, set instance resources, identify and inspect logs/version. Initialization may load fonts; destructor owns native cleanup. | Owned RAII Toolkit, fallible resource setup, owned strings. Start without resource initialization when supplying a path. Verify valid and missing paths, version and drop after partial initialization. Avoid C constructor helpers that change the process default. |
| 116–164 | Set XML ID seed before loading. Distinguish filename, notation text, Base64 ZIP and byte ZIP. Native takes an `int` byte count. | Separate `load_file`, `load_data`, and ZIP entry points. Check length before conversion and pointer lifetime through call. Compare fixture IDs and score contents for file/text/ZIP. Reject missing files, corrupt ZIP and overlarge length. `load("score.mei")` is notation text, not a file. |
| 174–229 | Register text/music fonts from bytes, Base64 or files before selecting font or rendering. Music additionally needs SMuFL metadata. Empty alias adds no alias. An empty result signals failure. | Expose owned Rust results for all six forms with checked byte length and explicit alias. Test bundled font bytes under another alias, select it and compare SVG geometry/embedded data. Reject malformed metadata/font and missing files without claiming registration. See resource contract below. |
| 242–264 | Validate PAE file or text, then count pages after loading/layout. Validation returns a result string. | Keep distinct validation methods and parse only documented response shapes. Compare valid/invalid PAE and known page counts; do not treat validation text as a Boolean. |
| 280–340 | Inspect current/default/available options, apply JSON or reset, request category usage, set/get scale. Category usage writes to a C++ stream. Scale has native range constraints. | Preserve owned JSON and typed options, add explicit JSON route and category usage as owned text with optional Rust writer. Verify category MIDI vs layout vs all, invalid JSON and effective scale. Unknown keys can be ignored with true return, so validate separately. |
| 350–403 | Set input/output format before load/conversion, select score, edit then obtain edit response and status. The old edit-info route is not the two new methods. | Keep existing compatibility form with documented meaning, expose distinct owned response/status and checked edit outcome. Use valid/invalid selection and edits, inspect changed MEI and status. Compare format conversion before and after setters. |
| 424–519 | Render notation data with JSON options, or render loaded score as SVG, MIDI, MIDI JSON, MusicXML and PAE. SVG pages are one-based. XML declaration is a call argument. File forms return bool. | Keep typed output requests plus direct named operations where needed. Test known score content, one-based page limits, XML declaration, MIDI/JSON/XML structure and real output failures. `RenderData` loads and changes options/state before rendering. File success requires open/write/flush/close evidence. |
| 527–554 | Generate timemap or expansion map, in memory or to file. Timemap accepts optional JSON. Layout/load state and expansion selection affect output. | Return owned JSON/text, retain options and file variants. Check event timing and expanded IDs against fixture. Malformed options and unwritable/full destination must fail honestly. |
| 570–601 | Convert MEI to Humdrum, Humdrum to Humdrum/MIDI, or retrieve/write the conversion buffer. Conversion state can outlive a call and is currently shared across handles. | Preserve owned results, isolate buffer ownership. Compare expected notes and file content. Interleave two independent toolkits and drop either one. Do not promise isolation while native static storage remains. |
| 621–651 | Serialize MEI with JSON output options, save the loaded format, or obtain descriptive features. MEI structure changes with score-based/page-based options. | Preserve explicit options, fix page-based inversion, inspect actual score/section structures. Test both forms and save failure, plus known descriptive feature fields. |
| 659–727 | Query elements at time, page/attributes, notated and expansion IDs, time, MIDI values and times. Queries require the relevant loaded score and rendering/timing state. Native time is an `int`, while the C wrapper declares `double`. | Preserve legacy sentinels with documented units and add fallible/optional typed queries where unambiguous. Use known IDs and events, unknown IDs and boundary times. Decode native JSON instead of constructing JSON with interpolated IDs. |
| 745–753 | Recompute full layout or page pitch positions after changing the score/options. Both mutate layout. | Preserve named operations and document invalidation. Check visible pagination and unchanged musical content, including Paul's system limit. |

These are behavior groups, not additional declarations. Native option changes can
require an explicit layout redo. In particular `Toolkit::RenderData` calls `SetOptions` before `LoadData` and
`RenderToSVG` (toolkit.cpp:1827–1830). `SetOptions` calls `SetLocale` at
1346 when applicable; locale-sensitive
formatting inside native calls is a separate process-state concern. See the
native-state root map before promising concurrent use.

### Operating environment

> Historical S2 assessment. [See the delivered routes](../arc02-library-remediation/slice05-direct-toolkit-safe-bindings/artifacts/validation.md#documented-capability-map).

The three documented namespace functions in `include/vrv/toolkitdef.h:49,55,56`
are separate from the 85 members. They are `SetDefaultResourcePath`,
`EnableLog` and `EnableLogToBuffer`. The [upstream environment reference](https://book.verovio.org/toolkit-reference/environment-functions.html)
describes these environment functions. Stock `resources.cpp:32` declares
`Resources::s_defaultPath` **thread_local**: changing the default affects later
construction on the current thread, not a process-wide resource default. The
logging controls and buffers are process-global. The C wrapper exposes two environment
functions, including `enableLog(bool)`, which can represent only off/error
rather than all native levels 0–4. Logging affects process-wide state. The
C constructor with a path also sets the current thread’s default
(`tools/c_wrapper.cpp:31–48`). Prefer constructing without initialization and
setting a resource path per instance. Decide any process-wide controls explicitly
and document interactions with other native users. Native logs and locale
follow the chosen safe-host stderr/locale requirement; mechanism and verification remain binding-local integration work.

### Public nodoc members

> Historical S2 assessment. [See the delivered routes](../arc02-library-remediation/slice05-direct-toolkit-safe-bindings/artifacts/validation.md#documented-capability-map).

These 16 declarations are publicly callable in C++, but are excluded from the
69 main declarations above. None has a direct current C/raw route. Classify
them individually before claiming C++ parity.

| Lines | Capability | Direction and reason |
| --- | --- | --- |
| 775 | DeviceContext rendering | Deferred extension. Native virtual device callbacks need a separate lifetime, thread-affinity and panic-containment contract. |
| 782 | Mutable Options pointer | Do not expose borrowed native storage. Return owned option snapshots and apply validated changes; pointer mutation can bypass invariants. |
| 789, 798 | C-string setter/getter | Internal transport only. Return owned Rust strings; pointer is invalidated by subsequent writes or destruction. |
| 805 | Humdrum ostream overload | Safe convenience after obtaining owned text. Write to a Rust `Write` and propagate its I/O error. |
| 812, 821, 828 | Set/get/clear Humdrum buffer | Internal native state today. A future owned copy can support advanced conversion, after C05 isolates instances. Never expose the borrowed pointer. |
| 837, 842 | Input/output format getters | Useful owned enum snapshots. Map unknown formats explicitly and test after setters and auto detection. |
| 848, 849 | Locale set/reset | Global side effects. Safe Rust must leave host locale intact; unsafe raw controls are documented. No process-global safe restoration policy is assumed. |
| 858–861 | Clock init/reset/elapsed/log | Native timing may be disabled by `NO_RUNTIME`. Prefer a Rust-owned `Instant` for elapsed time; native logging is global. Defer native-equivalent logging pending C01. |

### Beyond Toolkit

> Historical S2 assessment. [See the delivered routes](../arc02-library-remediation/slice05-direct-toolkit-safe-bindings/artifacts/validation.md#documented-capability-map).

A bounded source trace identifies extension points without treating every engine
class as a public Rust API. `Doc` derives from `Object`
(`include/vrv/doc.h:41`), whose child, parent and descendant traversal and
`Process` methods are in `include/vrv/object.h:350,358,415,534,760`.
`EditorToolkit` is in `include/vrv/editortoolkit.h:31` and
`Functor` traversal in `include/vrv/functor.h:101,151`. A medium-term
score API can return owned IDs, attributes and snapshots, then submit ordered
edit commands with per-command status. Native pointers become stale on edit,
layout, reload or drop. Use document generations for handles if handles are
needed, reject stale generations, and test deletion, reload and failed edits.
A batch needs an explicit partial-failure or rollback contract before it is
called transactional.

`View` (`include/vrv/view.h:109`) draws through the abstract
`DeviceContext` (`include/vrv/devicecontext.h:57`), including
`DrawLine`, `DrawMusicText` and `StartPage` at 208, 213 and 337.
A later rendering extension could first record an owned display list, then
consider callback adapters. Implement every required virtual method, define
callback lifetime and reentrancy, contain Rust panics before C++ sees them,
and test a failing sink and repeated pages. Never let callbacks outlive the
render call. Font storage and resources (`include/vrv/fontstore.h:105,120`,
`include/vrv/doc.h:92`) support later scoped resource inspection. Expose
stable task-level operations first. Direct access to arbitrary engine internals
requires a separate ownership and compatibility design. The long-term goal is
C++ capability access, with explicit safe or advanced boundaries, not a claim
that the entire engine has been inventoried.

## Options and resource contract

**Historical mapping.** The original Rust `Options` had 38 fields, including Paul’s
`system_max_per_page`. The supplied native schema has 227
entries in 9 groups. That is a schema count, including command-only entries,
not 227 independently verified settable Toolkit controls. Thirty-two Rust keys
match native names directly, two need mapping and four have no equivalent.
The accepted S5 implementation has 34 supported typed controls.
The table gives native schema types, defaults and numeric ranges. It describes
the target schema, not proof that today's Rust serialization changes output.
Rust fields are in `crates/verovioxide/src/options.rs:134–312`.

| Original Rust field | Native key | 6.5 schema type, default and range | Original migration plan |
| --- | --- | --- | --- |
| `scale` | `scale` | `int`, `100`, 1..1000 | Retain, verify effect |
| `page_width` | `pageWidth` | `int`, `2100`, 100..100000 | Retain, verify effect |
| `page_height` | `pageHeight` | `int`, `2970`, 100..60000 | Retain, verify effect |
| `adjust_page_height` | `adjustPageHeight` | `bool`, `false` | Retain, verify effect |
| `page_margin_top` | `pageMarginTop` | `int`, `50`, 0..500 | Retain, verify effect |
| `page_margin_bottom` | `pageMarginBottom` | `int`, `50`, 0..500 | Retain, verify effect |
| `page_margin_left` | `pageMarginLeft` | `int`, `50`, 0..500 | Retain, verify effect |
| `page_margin_right` | `pageMarginRight` | `int`, `50`, 0..500 | Retain, verify effect |
| `font` | `font` | `std::string`, `"Leipzig"` | Retain, verify effect |
| `lyric_size` | `lyricSize` | `double`, `4.5`, 2.0..8.0 | Retain, verify effect |
| `breaks` | `breaks` | `std::string-list`, `"auto"` | Retain, verify effect |
| `system_max_per_page` | `systemMaxPerPage` | `int`, `0`, 0..24 | Retain, verify effect |
| `condense` | `condense` | `std::string-list`, `"auto"` | Retain, verify effect |
| `condense_first_page` | `condenseFirstPage` | `bool`, `false` | Retain, verify effect |
| `condense_tempo_pages` | `condenseTempoPages` | `bool`, `false` | Retain, verify effect |
| `even_note_spacing` | `evenNoteSpacing` | `bool`, `false` | Retain, verify effect |
| `min_measure_width` | `measureMinWidth` | `int`, `15`, 1..30 | Serialize as `measureMinWidth` |
| `header` | `header` | `std::string-list`, `"auto"` | Retain, verify effect |
| `footer` | `footer` | `std::string-list`, `"auto"` | Retain, verify effect |
| `svg_xml_declaration` | — | — | Remove field/builder, use SVG call argument |
| `svg_bounding_boxes` | `svgBoundingBoxes` | `bool`, `false` | Retain, verify effect |
| `svg_view_box` | `svgViewBox` | `bool`, `false` | Retain, verify effect |
| `svg_remove_xlink` | `svgRemoveXlink` | `bool`, `false` | Retain, verify effect |
| `svg_css` | `svgCss` | `std::string`, `empty string` | Retain, verify effect |
| `svg_format_raw` | `svgFormatRaw` | `bool`, `false` | Retain, verify effect |
| `svg_font_face_include` | — | — | Remove field/builder, no equivalent |
| `midi_tempo` | — | — | Remove field/builder, absolute tempo unsupported |
| `midi_velocity` | — | — | Remove field/builder, no native option |
| `input_from` | `inputFrom` | `std::string`, `"mei"` | Retain, verify effect |
| `mdiv_x_path_query` | `mdivXPathQuery` | `std::string`, `empty string` | Retain, verify effect |
| `expansion` | `expand` | `std::string`, `empty string` | Serialize as `expand` (ID) |
| `transpose` | `transpose` | `std::string`, `empty string` | Retain, verify effect |
| `transpose_selected_only` | `transposeSelectedOnly` | `bool`, `false` | Retain, verify effect |
| `transpose_to_sounding_pitch` | `transposeToSoundingPitch` | `bool`, `false` | Retain, verify effect |
| `spacing_staff` | `spacingStaff` | `int`, `12`, 0..48 | Retain, verify effect |
| `spacing_system` | `spacingSystem` | `int`, `4`, 0..48 | Retain, verify effect |
| `spacing_linear` | `spacingLinear` | `double`, `0.25`, 0.0..1.0 | Retain, verify effect |
| `spacing_non_linear` | `spacingNonLinear` | `double`, `0.6`, 0.0..1.0 | Retain, verify effect |

The native `SetOptions` implementation (toolkit.cpp:1278–1365) rejects a
non-object parse but can log an unsupported key and still return true.
It dispatches by JSON type and may ignore inappropriate values. A successful
Boolean is not proof of application. Base keys `inputFrom`, `outputTo`,
`scale` and `xmlIdSeed` have special handling. Offer a raw JSON route for
forward compatibility and a checked route that reports unknown keys, invalid
types and ranges, with explicitly handled base keys and native schema version.
Check effective `GetOptions` and independent rendered behavior. Correct
`lyricSize` documentation to MEI units. The 6.5 `systemMaxPerPage` control
is 0..24, default 0. Sofie’s independent page probe reports 0/1/2 giving
1/4/2 pages and [4]/[1,1,1,1]/[2,2] systems, retaining all 16 measures.
Preserve Paul’s control, authorship and visible effect through migration.

Remove the four unsupported fields and builders in 0.4.0 as Duncan chose.
Document migration to the SVG declaration argument, supported embedding
controls where appropriate, and the distinction between absolute MIDI tempo
and `midiTempoAdjustment`. There is no equivalent for arbitrary MIDI velocity.
Do not silently substitute a different meaning. The renamed fields must emit
the actual native keys. Verify both builder and JSON forms by observable
effects, including negative controls.

Stock 6.5 `src/resources.cpp:65–118` loads Leipzig and Bravura music faces
and metadata and four Tinos text styles. The 15-file data tree comprises the
two full and two subset music WOFF2 files, two metadata JSON files, four
Tinos WOFF2 styles, `Tinos-METADATA.pb`, `Tinos-OFL.txt`, font README,
`footer.svg` and `tuning-glyphnames.json`. Subsets are optional for loading
but needed for the intended SVG embedding contract. Retire obsolete font
selection flags. Ship the actual bytes and retain applicable third-party
notices independently of the first-party MIT OR Apache-2.0 declaration.
Test missing mandatory files, selected face and embedding. Six native
registration methods accept bytes, Base64 or files for text and music;
music requires SMuFL metadata. Copy inputs for the call, check `int` length,
return the registered name or explicit failure, and invalidate layout as
required. Sofie’s supplied font probe registered Leland/Gootville and observed
different geometry. Use bundled Bravura/Tinos aliases in repository tests
so an external font is unnecessary. Check distinct handles and malformed
metadata as well as successful rendering.

## Reconciliation of the 25 accepted roots

**Historical S2 assessment.** [See the latest root dispositions](../arc02-library-remediation/slice09-local-prebuilt-contract/artifacts/validation.md#root-reconciliation).

“Retained” means the obligation survives, not that a fix is verified.
“Changed” identifies a changed target contract or evidence. “Focused proof”
marks a remaining unknown. S1’s 5.7 results remain historical. The accepted
CDC qualifications remain in the [Arc01 review](../arc01-audit-and-remediation-plan/slice02-remediation-roadmap/cdc-verification.md).
Stages below refer to the proposed implementation sequence, with Sofie owning
assignment and Sol independently checking each slice.

| Root | 6.5 disposition and evidence | Owner, stage and discriminating witness |
| --- | --- | --- |
| B01 | Retained. A build identity must cover stock source, external sources, compiler, target, flags and bridge. S1 fixed the 5.7 cache path only. 6.5 adds different native inputs. | S4 build owner. Change an external header and target flags independently, observe rebuild; repeat unchanged from source and archive without perpetual rebuild. |
| B02 | Retained. Target ABI and C++ flags must use Cargo target, including C++ runtime selection. 6.5 CXX does not remove native compilation. | S4/S8. Check signedness/ABI and link a consumer for each target; distinguish host execution from link-only cross checks. |
| B03 | Changed. Existing release assets cannot supply a 6.5 direct-Toolkit bridge ABI. A matching target/source/compiler identity is required. | S8 release owner. Reject wrong identity, checksum and target; compare packaged source and matching prebuilt. No old asset advertised as usable. |
| B04 | Retained. Download limits and integrity apply to remote material, not an unbounded locally compiled archive. S1 corrected the local 512 MiB confusion. | S4/S8. Test truncated, oversized and wrong-hash archives plus a valid pinned archive and offline local source; keep source and prebuilt limits separate. |
| B05 | Retained. Generated commit headers belong in OUT_DIR. 6.5’s external sources and native headers must be inputs; tracking generated files causes reruns. | S4. Read-only checkout, clean second build, source edit rebuild and archive fallback repeated without dirty loops. |
| B06 | Focused proof. S1 validated Rust 1.85 on 5.7. The new C++20 source and toolchain/standard-library requirements change the test. | S4/S8. Real 1.85 locked and fresh packaged consumers, supported target links, compatible dependency resolution and actual compiler checks. ARM Linux supplied static link is not runtime execution. |
| B07 | Retained. Packaging must include actual test fixtures and first-party and third-party notices. Duncan chose MIT OR Apache-2.0 for own code. | S4 notices, S8 composition. Unpack each published crate outside the workspace, inspect files/licences and run packaged tests against packaged inputs. Preserve native/font notices separately. |
| B08 | Changed. Retire obsolete font feature flags in favour of mandatory stock assets and runtime registration. Other feature paths still require real consumers. | S4/S5/S8. Build supported feature combinations and no-default consumers; verify bundled bytes and runtime selection, reject obsolete claims. |
| B09 | Retained. Native release assets must match the actual 6.5 bridge and target. Existing release automation cannot infer readiness from a successful local build. | S8. Identify Cargo artifact from structured output, verify manifest/hash and load a matching clean consumer. No publishing or remote action implied. |
| B10 | Retained. README’s complete coverage and feature claims exceed current routes. Filename-like `load` input is notation text. | S8 with each API change. Run examples and doctests, verify documented option and feature effects, state measured coverage and exclusions. |
| C01 | Retained. Native global log level/buffer and stream capture remain in `src/vrv.cpp` and Toolkit logging paths. The C bool cannot express all levels. | Later binding-local integration under the chosen safe-host policy. Interleave handles and host logging, exercise concurrent calls and cleanup; a binding mutex alone does not protect other clients. |
| C02 | Retained. `SetOptions` calls `SetLocale` when applicable; `SetLocale`/ `ResetLocale` use `std::locale::global` (toolkit.cpp:2535–2550). A stored previous locale does not isolate handles. | Later binding-local integration under the chosen safe-host policy. Establish host locale, interleave option changes/drop and verify the safe route leaves host locale intact and preserves numeric output. No global isolation claim from a sequential happy path. |
| C03 | Changed. Supplied one-byte-limit probe reports success for MEI, SVG, MIDI, PAE, timemap, expansion map, Humdrum and new MIDI JSON. MusicXML returns false correctly. | S3 safe; S10 native fix accepted on 852c28e1/d35ab706, integration pending. Check open, write, flush and close failures in subprocesses and preserve valid files; avoid reporting success for partial output. Native repair is verified in the fork; integration remains later. |
| C04 | Retained. C wrappers do not contain C++ exceptions. The safe bridge has a custom catch-all and poison contract, with actual OOM/termination limits. | S5 delivered; remaining binding-local FFI containment follows the Operator decision. Inject standard/non-standard exceptions and allocation failures in isolated processes; verify cleanup and no unwind into Rust. |
| C05 | Retained. Static `m_humdrumBuffer` in toolkit.h and toolkit.cpp crosses instances, including construction/destruction. This is observable even without threads. | S10 native fix accepted on 72bf02d8/5355dc18, integration pending. Convert A and B, interleave reads/clear/drop, compare independent contents without claiming whole-engine concurrency. Preserve owned public results while correcting defective cross-handle behavior. |
| R01 | Retained. Native ZIP length is signed int; Rust slice length must not narrow unchecked. | S3. Valid/corrupt ZIP and pure length conversion tests at INT_MAX and INT_MAX+1 without allocating a huge buffer. |
| R03 | Retained. Inclusive page ranges must be checked before arithmetic or output side effects. | S3. First/last/single page, reversed and out-of-range requests leave destinations untouched on validation failure. |
| R05 | Changed. 38 typed fields project to 32 direct names, two mapped names and four unsupported controls. 6.5 schema is not evidence of effect. | S5. Map measureMinWidth/expand, remove four chosen fields/builders with migration, verify native state and actual output for typed and JSON forms. |
| R06 | Retained. MEI scoreBased and Rust page_based require inversion, including the last setter’s effect. | S3. Parse real MEI for score/section and page/system structures under both forms; verify nonidentical structure and valid content. |
| R07 | Retained. PNG dimensions must be positive and checked before allocation. Budget is 256 MiB per RGBA pixmap, 67,108,864 pixels, not total renderer memory. | S3, then S6 revalidation. Check zero, overflow, exact boundary and over-budget dimensions without large allocation; decode a normal PNG and verify dimensions. |
| R08 | Retained. Empty strings and numeric sentinels are operation-specific, especially without a document. | S3. Preserve legacy raw sentinel behavior and add fallible/optional routes where meaningful. Verify no-document and unknown-ID against valid fixture results. |
| R09 | Changed. S1 corrected target C char for 5.7. Direct CXX removes some pointer casts, while native build/target ABI still needs verification. | S4/S8. Compile and link on signed- and unsigned-char targets; supplied ARM Linux CXX link is not runtime proof. |
| R10 | Retained. S1 raised meaningful 5.7 coverage, but 6.5 adds outputs, fonts and state boundaries. | S3–S8. Test public outcomes, failures and native probes alongside fixes. Run make format/lint/test/coverage and require at least 95% included lines, excluding sys by filename. Report native and platform limits. |
| R11 | Changed. Obsolete font selection flags do not describe 6.5’s required 15-file data and runtime registration. | S4 bundle/raw routes, S5 safe routes. Verify byte manifest, notices, missing required resources, actual SVG font selection/embedding and six registration forms; retire flags with migration. |
| R12 | Retained. Interpolating feature-option keys/values into JSON breaks escaping. Distinct from MEI option inversion. | S3. Use serializer for quotes, backslashes and control characters; independently parse keys/values and verify ordering/duplicates plus real query execution. |

### Boundary design checks

The C++ guidance on ownership and exception safety (I.11, I.13, R.1, R.21,
E.6, E.12, E.16) supports a single owning Toolkit, checked slices and
non-throwing cleanup. Verify destruction after failed initialization and
conversion failure. CP.2, CP.3, CP.9 and CP.20 require shared-state analysis,
scoped locking where effective and actual interleaving checks. A mutex
cannot protect uncooperating native clients. I.30 and CPL.3 support
localising ABI adaptation. Rust FFI soundness and Cargo input tracking
remain independent checks. For unit-bearing values, preserve native units
and validate conversions at the boundary, including SVG dimensions and
integer lengths. These checks inform the proposed design and do not certify
the present implementation.

## Trace anchors for review

The accepted [build](../arc01-audit-and-remediation-plan/slice01-full-library-audit/artifacts/workbench/2026.12.28-audit-results-build-tooling.md),
[native](../arc01-audit-and-remediation-plan/slice01-full-library-audit/artifacts/workbench/2026.12.28-audit-results-cpp-boundary.md)
and [Rust](../arc01-audit-and-remediation-plan/slice01-full-library-audit/artifacts/workbench/2026.12.28-audit-results-rust.md)
reports remain the source of the root IDs. Their 5.7 witnesses are historical.
For 6.5, the following are particularly important source traces.

- Build roots B01–B06 and R09 cross `crates/verovioxide-sys/build.rs`,
  `build_support.rs`, the target compiler and stock `CMakeLists.txt` and
  `external/` inputs. The supplied static CXX link used CMake objects.
  Migration must establish the Cargo producer and runtime linkage separately.
- C01 follows native `src/vrv.cpp:69–77` globals and log methods into
  Toolkit log-buffer and stream capture calls. C02 follows
  `RenderData` (1827–1830) through `SetOptions` (1278–1365) to
  `SetLocale` (2535–2549). The last calls `std::locale::global`;
  destruction also calls `ResetLocale`. Interleaved instances can
  restore a locale different from the host’s original one.
- C03 follows the file methods in `src/toolkit.cpp`, including
  `RenderToMIDIJsonFile` at 2158 and `ExportToMusicXMLFile` at 1972.
  The supplied `limited9.log` reports the eight false successes and the
  MusicXML failure. Opening a file successfully does not prove its writes
  completed. Test failures in a subprocess so file limits do not alter
  unrelated tests.
- C04 follows `tools/c_wrapper.cpp` into C++ calls without a catch barrier.
  The default generated CXX 1.0.198 handler catches `std::exception` in
  a `noexcept` function. A CXX Result declaration alone therefore does
  not contain every throw or allocation failure.
- C05 follows `include/vrv/toolkit.h:988` and
  `src/toolkit.cpp:66–72, 98–100, 2373–2390, 2448–2450`.
  A constructor clears the shared pointer and a destructor can free it.
  Conversion and retrieval share this storage across handles. A successful
  owned-copy return does not prevent another handle from reading or clearing
  the native buffer.
- R01/R03/R07/R08 follow the safe `toolkit.rs` and `render.rs` boundaries
  into the native count, page and output behavior. R05/R06/R12 follow
  `options.rs`, `query.rs` and the actual native JSON consumers.
  R11 follows `src/resources.cpp:65–118` and the font registration methods
  in `src/toolkit.cpp`. Inspect effective output and filesystem effects
  independently of Rust serialization and native success flags.

- 2026-12-29 · Fork decision supersedes OUT_DIR-copy proposal. Opened focused
  Slice07 P02-D01 at support 7b6b58d with separate develop 7b81177 topic.
  Tested fork pushes are authorized for Sofie after CDC acceptance; CC local
  only and issue/PR drafts await Duncan's review. Other native bug topics and
  unsettled locale/log/exception policy remain explicitly separated.

- 2026-12-29 · [S7 timing proposed](../arc02-library-remediation/slice07-native-timing/closing-report.md).
  Support `9ddc23b` and separate develop topic `11bbf63` fix P02-D01 in
  four-revision native tests. CDC review remains pending. C03/C05, other
  native policies and Verovioxide integration remain open.

- 2026-12-29 · S7 independently accepted and Sofie reports both focused fork
  heads pushed; D01 integration into Verovioxide remains pending. Opened S10
  for independent Humdrum/write fixes with shared builds and separate topics.
  Duncan chose safe-host stderr/locale preservation, unsafe raw documentation
  and FFI exception containment for later binding-local integration. This does
  not broaden the native bug topics into upstream-policy changes.

- 2026-12-29 · [S10 proposed](../arc02-library-remediation/slice10-native-instance-and-write-fixes/closing-report.md).
  Separate C05 and C03 support commits and develop topics pass the eight-state
  native matrix. CDC review and authorized fork pushes remain pending.
  Binding-local host-policy work and final integration remain open.

- 2026-12-29 · S10 accepted after independent fresh eight-state/actual-ABI
  checks. Sofie reports support 852c28e1 and both topics pushed, develop unchanged.
  S11 opens only the support-side default-preserving capture predicate; no
  upstream topic/default change. S12 later owns coherent Rust/FFI/provenance
  integration and all affected package/prebuilt verification.

- 2026-12-29 · [S11 proposed](../arc02-library-remediation/slice11-safe-host-capture-hook/closing-report.md).
  Support `8669506` provides the protected default-true capture predicate.
  Native default and immutable opt-out controls pass on matching builds.
  CDC review and support push remain pending. S12 owns safe Rust selection,
  stream-guard removal, locale/FFI verification and native integration.

- 2026-12-29 · S11 independently accepted on 86695068 with fresh matching-header
  default/opt-out/unwind and S7/S10 native regressions. Sofie reports accepted
  support push verified. Opened S12 actual Rust/FFI/fork producer and matching
  local-prebuilt integration at ae19c51/stock 7b6b58d. Higher-scale acceptance,
  final release/version/assets and public issue/PR filing remain separate.

- 2026-12-29 · Duncan paused S12/builds and requested full independent
  comparative audit of ro-ag/verovio-rs eaa3c251, consumed native 8d42439.
  Opened S13 diagnosis only, all 69 tracked entries, source/test/build/CI/package
  and precise acknowledgement provenance. Sofie owns timing/primary research/
  CI recommendations. No fixes, external writes or added 0.4 requirements.

- 2026-12-29 · Ordered route: all plans first; Project03 CI on feature/ci-reuse
  off release/0.4.x (origin/main edadb30), reviewed CI integrates first, Project04
  comparison next, recommendation disposition then P02 resumption/CI reconciliation
  and S12. Preserve unstaged native gitlink. Merge accepted library before
  Project05 CLI; Arc03 waits for all projects/blockers and four crates locally.
  Native6.5.0 badge consistency belongs to P02; CLI/examples/install/Make to P05.

## Current transfer and scope · 2026-12-29

[comparison T01–T07](../../project04-verovio-rs-comparison/arc02-comparison-and-transfer/slice01-engineering-comparison-and-transfer/artifacts/comparison-and-transfer.md) reinforces S12
native safety, resource and option contracts and S14 optional MIDI
interpretation. All 25 original roots and P02-D01 remain tracked. The accepted
native support pin is 86695068, while Rust still uses stock 7b6b58d.
T06 records Duncan’s explicit exclusion of synthesis output from Verovioxide and vvoxide;
this is a firm product boundary, not deferred work for a later release.
Native MIDI export and event interpretation remain supported. Live MIDI ports
are a separate unapproved capability. Typed playback/metadata and PDF require
a concrete future decision. Existing longer-term Toolkit parity remains staged.

## Resumed S12 · 2026-12-29

Duncan accepted Project04 and resumed Project02 Autonomous Mode. Stage the
history-preserving CI reconciliation before the coherent producer/FFI changes.
Current intake remains ae19c51/tracked7b6b58d/working866 unstaged; release stays
bdb2176. All original25+D01, T01–T07, safe-host/raw/exception and warning/ABI
limits remain. S14 follows; synthesis stays excluded and P05/release stay later.
