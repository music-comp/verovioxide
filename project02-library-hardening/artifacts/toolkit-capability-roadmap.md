# Toolkit capability roadmap

Planning baseline 2026-12-28. This is the living design and inventory for
Rust access to `vrv::Toolkit`. The target is ordinary public Toolkit use in
0.4.0, with staged access to the wider engine over time. This document grants
no implementation or publication authority. Proposed APIs and checks below
remain proposals until the owning slice executes and independent review accepts
them.

Start with [user outcomes and stages](#proposed-stages-and-user-outcomes),
[the upgrade check](#freshness-and-published-claims), or
[the bridge comparison](#bridge-choice). The detailed declaration inventory
is a reference; it is not a claim of working Rust parity.

CDC review accepted the planning result with the
[governing verification qualifications](../arc02-library-remediation/slice02-toolkit-capability-roadmap/cdc-verification.md).
Sofie's sequencing under Duncan's existing authority puts an independent caller-contract increment
before bridge/engine migration. All existing supported public functionality
must remain available through migration; a small bridge proof is not permission
to ship a temporary subset. Only expressly approved unsupported controls and
obsolete font flags have removal authority.

## Current handoff · 2026-12-29

S9 is [independently accepted](../arc02-library-remediation/slice09-local-prebuilt-contract/cdc-verification.md)
at ae19c51 on unchanged stock 6.5 commit7b6b58d. S1–S5/S8a/S9 have accepted
bounded results; S6's caller/consumer residuals are delivered. All25 roots and
extra P02-D01 remain tracked; the unresolved native subset is below.
Current 521 workspace/513 local-prebuilt tests and96.19% included Rust lines
do not close native safety or higher-scale composition.

**No implementation assignment is open. Duncan's S7 choice is next.**
The [decision point](#s7-native-policy-decision-point) gives options/limits.
Final native-dependent revalidation,0.4.0 bump, assets and Arc02/Arc03 acceptance
remain open. The declaration table farther down is the historical S2 baseline;
use the linked current route map and accepted slice evidence for delivery claims.

## Evidence and boundaries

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

## Current implementation increment

S4 accepted 8de13a6 on exact stock 6.5, raw 72+editInfo 73, exact 15 resources,
all six raw font routes and own/third-party notice boundaries. Current 498
tests and 96.90% included lines do not certify native safety. The detailed
inventory below retains its historical baseline until the S5 route map lands.

[Assigned S5](../arc02-library-remediation/slice05-direct-toolkit-safe-bindings/slice-plan.md)
moves safe calls to direct Toolkit CXX+narrow adapters, preserving receivers,
Send/!Sync only with TLS/transfer proof, owned resources and raw independence.
Binding-wide serialization includes constructor/drop/logging, but raw/foreign
clients cannot be assumed to cooperate. Legacy infallible fallbacks remain
observable through sticky error/try_* access; no new getter panic or custom
cache is assigned. Native policy remains a separate unresolved obligation.

**P02-D01 is an additional open release blocker**: default Times can return 0/0
while scalar Time is 500; explicit expandNever gives 500/1000. The positive
explicit-mode test is not a correct-default proof. Preserve defaults and both
witnesses; native policy/Operator must resolve repair. This is beyond the 25
original roots and must remain in upgrade/composition accounting.

S5 is independently accepted at2264938 on stock 6.5 after correction01.
The [current route/witness map](../arc02-library-remediation/slice05-direct-toolkit-safe-bindings/artifacts/validation.md)
and [CDC review](../arc02-library-remediation/slice05-direct-toolkit-safe-bindings/cdc-verification.md)
record69+3 documented routes and16 nodoc treatments. Supported typed JSON and
legacy forwarding forms are preserved; new checked setter is distinct.
518 stable/1.85 tests and96.19% included lines do not establish native soundness.
C01/C02/C04/C05/rawC03 and P02-D01 remain open. Safe locale containment is
Sofie's provisional engineering direction pending Duncan's policy review.
Feature/package/CI/docs and freshness checks follow in S8a; local prebuilt
identity/consumer contract follows in S8b. Final assets await actual native policy.
The declaration table below is explicitly the historical S2 baseline; use the
linked current map for delivered routes.

## Public declaration inventory

Clang AST and source count 85 explicit public declarations. The 69 main
declarations include constructor and destructor, leaving 67 methods. Sixteen
further declarations are marked nodoc. Of the 67 methods, 66 have a named
upstream C counterpart. The missing method is the category/ostream
`PrintOptionUsage`. The 72 C exports comprise three constructors, destructor,
66 methods and two environment exports. The third constructor is a C
convenience. The old Rust raw set has 61 names including legacy `editInfo`.
Of the main declarations, 56 have current raw name routes and 57 nominal safe
routes including the legacy edit route. Eleven methods are C-only relative
to the current Rust raw surface. Name routes do not prove equal behavior,
error handling or complete typed access. `EditResponse` and `EditStatus`
are distinct from the old `editInfo` route. Environment functions and options
have separate denominators.

The C suffix below omits `vrvToolkit_`. Raw “yes” means the current Rust
binding declares a corresponding route, and safe names identify the current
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
remain held policy questions under C01/C02.

### Public nodoc members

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
| 848, 849 | Locale set/reset | Global side effects. Hold exposed control pending C02; use scoped native restoration only if host process semantics are agreed. |
| 858–861 | Clock init/reset/elapsed/log | Native timing may be disabled by `NO_RUNTIME`. Prefer a Rust-owned `Instant` for elapsed time; native logging is global. Defer native-equivalent logging pending C01. |

### Beyond Toolkit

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

The integrated Rust `Options` has 38 fields, including Paul’s
`system_max_per_page`. The supplied native schema has 227
entries in 9 groups. That is a schema count, including command-only entries,
not 227 independently verified settable Toolkit controls. Thirty-two Rust keys
match native names directly, two need mapping and four have no equivalent.
The proposed 0.4.0 projection therefore has 34 supported typed controls.
The table gives native schema types, defaults and numeric ranges. It describes
the target schema, not proof that today's Rust serialization changes output.
Rust fields are in `crates/verovioxide/src/options.rs:134–312`.

| Current Rust field | Native key | 6.5 schema type, default and range | 0.4.0 direction |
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

## Bridge choice

| Approach | Fit and costs |
| --- | --- |
| Direct CXX with narrow adapters | Recommended for evaluation in the migration. Opaque `UniquePtr` owns Toolkit with C++ destruction; direct methods preserve the actual C++ contract. Small factory, stream/category, result and byte-slice adapters handle unsupported signatures. CXX validates supported type shapes but is not a general C++ parser. Explicit wrappers are needed for native enums, overloaded streams, custom virtual devices and status conversion. |
| Hand-written C++ adapter | A narrow C ABI can control status layouts, catch-all translation and allocation-free error reporting, with explicit ownership and toolchain tests. It entails maintaining the ABI, destruction, buffers and duplicated forwarding code. Direct Toolkit calls inside the adapter still avoid the upstream C export gaps. A viable fallback if CXX cannot meet a supported target or failure contract. |
| Upstream C | Existing path with familiar symbols, but omits category/stream usage, exposes only two environment functions, returns transient C strings, and has no independent exception barrier. The C export surface is not the complete Toolkit. Extending it locally introduces a separate upstream overlay decision. Useful as a comparison baseline during migration. |

Sofie’s supplied static and shared CXX proofs establish direct linking and
ordinary `std::runtime_error` → `Err` for the tested targets. They do not
establish all signatures or safe exception containment. The official
[CXX result documentation](https://cxx.rs/binding/result.html) describes
exception translation and termination for undeclared exceptions.
[UniquePtr](https://cxx.rs/binding/uniqueptr.html) uses the default deleter.
[Cargo integration](https://cxx.rs/build/cargo.html) uses cxx-build for
generated C++ compilation. Keep fallible calls declared as `Result` and
audit the generated exception handler for the selected CXX version.
The supplied generated CXX 1.0.198 `trycatch` is `noexcept` and catches
`std::exception` only. An uncaught non-standard throw terminates. Even a
standard exception may fail during error-message allocation. Test
`std::exception`, non-standard throws, `bad_alloc`, destruction and
failure while translating an error in isolated subprocesses. Do not assume
an ordinary CXX `Result` catches every exception. A narrow C++ boundary
must contain all exceptions without a second allocating failure path; prove
its behavior and its own no-throw cleanup. Rust panics must not unwind into
C++; a panic in a CXX callback can terminate the process.

Supplemental independent feasibility evidence supplied during CDC review:
`upstream650/isolated/{bridge.h,src/main.rs,check.log}` uses a custom
`rust::behavior::trycatch` with CXX 1.0.198, Rust 1.85 and static stock Verovio.
Sofie reports standard exception, thrown integer and injected `bad_alloc` all
return `Err`. This improves the catch-all feasibility evidence; it does not
prove actual OOM recovery, error-report allocation safety, cleanup or global
isolation. Defined fail-stop versus recoverable-error behavior still needs a
precise boundary contract; do not require recoverable actual OOM merely from an
injected exception result. No native overlay approval follows.

The native category method accepts an `ostream`; a small C++ adapter can
capture it and return owned text, then Rust can write to a fallible sink.
Test MIDI and layout category output against the all-category method.
Keep byte vectors as bytes, check lengths before narrowing, and copy
transient native strings before reuse. CXX cannot make borrowed engine pointers
stable or make callbacks reentrant. See the nodoc and DeviceContext plans.

The source producer must use the target C++ compiler and matching standard
library, honor Rust 1.85 and build from pinned inputs into OUT_DIR. Validate
all headers, external sources and generated artifacts in Cargo dependencies.
Check host/target flags, native runtime linkage and debug/release consumers.
Static Verovio still needs the appropriate C++ runtime unless deliberately
linked otherwise. A prebuilt must carry the bridge ABI, target, compiler/runtime
compatibility and source/build identity; test a packaged consumer outside the
workspace. The supplied CMake object archive proves a link, not a Cargo
producer or downloadable release. Compare source and matching prebuilt on each
supported target before asserting parity.

Direct CXX does not isolate native globals. Log level, buffering, stream
redirection, locale and static Humdrum storage remain shared. A Rust lock
only protects cooperating binding callers, not another native client in the
same process. The native overlay decision is held for Duncan through Sofie.
Evaluate upstream fixes, a separately approved private overlay, or explicit
restricted behavior with honest safety guarantees. No private patch or blanket
Send/Sync implementation is approved. Test concurrent and interleaved handles,
host locale/logging preservation, partial construction and cleanup. A private
engine overlay would also require maintained source identity, rebuilds,
distribution notices and target-specific matching prebuilts.

## Reconciliation of the 25 accepted roots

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
| C01 | Retained. Native global log level/buffer and stream capture remain in `src/vrv.cpp` and Toolkit logging paths. The C bool cannot express all levels. | S7 native-policy owner, held for Duncan. Interleave handles and host logging, exercise concurrent calls and cleanup; a binding mutex alone does not protect other clients. |
| C02 | Retained. `SetOptions` calls `SetLocale` when applicable; `SetLocale`/ `ResetLocale` use `std::locale::global` (toolkit.cpp:2535–2550). A stored previous locale does not isolate handles. | S7 held policy. Establish host locale, interleave option changes/drop and verify restoration and numeric output. No global isolation claim from a sequential happy path. |
| C03 | Changed. Supplied one-byte-limit probe reports success for MEI, SVG, MIDI, PAE, timemap, expansion map, Humdrum and new MIDI JSON. MusicXML returns false correctly. | S3 safe, S7 raw. Check open, write, flush and close failures in subprocesses and preserve valid files; avoid reporting success for partial output. Native repair policy remains held. |
| C04 | Retained. C wrappers do not contain C++ exceptions. CXX Result handles ordinary standard exceptions, with termination and allocation-failure risks remaining. | S5 bridge proof, S7 native policy. Inject standard/non-standard exceptions and allocation failures in isolated processes; verify cleanup and no unwind into Rust. |
| C05 | Retained. Static `m_humdrumBuffer` in toolkit.h and toolkit.cpp crosses instances, including construction/destruction. This is observable even without threads. | S7 held policy. Convert A and B, interleave reads/clear/drop, compare independent contents and run concurrent cases. Preserve owned public results while correcting defective cross-handle behavior. |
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

## Proposed stages and user outcomes

These stages propose work. Their sequence reflects dependencies, and independent
checks can proceed when their inputs are ready. No later stage is assigned by
this document.

| Stage | User outcome and scope | Independent acceptance evidence |
| --- | --- | --- |
| S3 · Caller contracts | On integrated `dc50036` / native 5.7.0, fix checked ZIP lengths, page ranges, honest safe outputs, bounded PNG, MEI options and query JSON; test Paul's real system pagination. Preserve raw/native and public behavior boundaries. | Real fixtures and sentinels, open/write errors, decoded PNG and pure budget boundaries, parsed MEI/JSON, unchanged valid paths and required Make/1.85/coverage checks. Carry these regressions into 6.5. |
| S4 · Stock 6.5 producer/raw/resources | Migrate exact stock engine/data and target-aware producer, all 72 C exports+editInfo alias, truthful font bundle/flags, raw registration and dual first-party/exact third-party notices. Keep existing safe C routes working. | Exact source/resource hashes, full raw ABI linkage/runtime probes, six registration forms, preserved S3/Paul witnesses, Make/MSRV/package/input-tracking controls. Separate S5 CXX; no engine patch. |
| S5 · Direct CXX and safe Toolkit | Direct Toolkit transport with narrow adapters preserving receiver/raw/public behavior, new ordinary safe 6.5 APIs and ergonomic runtime fonts, supported option mappings/removals and migration. | Real owned results, category/response/status/outputs/fonts, error/cleanup/aliasing proof and preserved existing behavior; native global policy remains distinct. |
| S6 · Behavior follow-through | Remaining typed-option/sentinel/feature/resource/PNG composition after actual S4/S5 results. | Reuse caller contracts and close only actual remaining roots with independent witnesses; no redundant stage is required. |
| S7 · Native state | Resolve P02-D01 timing and remaining raw IO, log, locale, exception and Humdrum ownership policy. Scope and implementation require Duncan’s native decision through Sofie. | Two handles, host state, concurrent and sequential tests, native subprocess failures and cleanup. Any approved native change needs exact provenance and matching binaries. |
| S8 · Consumer composition | Validate release-shaped packages, features, target artifacts, docs and coverage. | Unpack outside workspace, test source/prebuilt and MSRV, run supported target checks, examples and Make gates. No publication without separate authority. |

### Next slice proposal

Sofie's sequencing decision under Duncan's existing authority is to execute
**S3 caller contracts first**, at integrated `dc50036` with unchanged 5.7 native.
ZIP narrowing, range validation, honest safe file writes, PNG bounds, MEI output
options and escaped query JSON do not require a bridge or engine decision.
Preserve working legacy public APIs/sentinels and raw IO as a later obligation.
Test Paul's `systemMaxPerPage` through actual pagination on this engine and
carry the same witness into 6.5. No bridge/private patch/engine change belongs
in this increment. The [owning issued slice](../arc02-library-remediation/slice03-caller-contract-hardening/slice-plan.md),
rather than this roadmap, specifies exact paths and checks.

S3 is now accepted at ca6faa1 (515 tests, 96.61% included lines). The
[next assigned S4](../arc02-library-remediation/slice04-stock-650-producer/slice-plan.md)
implements stock 6.5 producer/raw/resources/licences first while preserving
existing safe callers on C. S5 then introduces direct CXX+narrow adapters and
ordinary new safe capabilities, including ergonomic runtime font registration.
Raw all-six registration proof is useful in S4 and does not claim the S5 safe
route exists. No private native source change is approved by either stage.

S5 must preserve current &self ownership conventions with scoped interior
borrowing, handle old editInfo alongside response/status, avoid new unsound
Send assertions, and account for every existing supported route. Native policy,
actual cleanup/global isolation and raw failure obligations remain separately
held. Runtime/alias and new engine behavior must be revalidated, not inferred
from the old full-C-coverage claim or a limited bridge prototype.

### Medium and longer term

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
through `SetOptions`. The 34 supported current typed controls are the
0.4.0 repair target. Full practical option access is a separate continuing
goal. A checked JSON interface provides an initial route for native keys
without a Rust builder, with schema-aware diagnostics and explicit exceptions.
Classify command-only, read-only, derived and context-dependent keys from
native callers. Add typed controls or generated types where the schema and
observed behavior support them. For each new native key, decide its route,
test acceptance and effect or record the reason for exclusion. Version
enum values, units and ranges as well as names. Publish the typed projection,
checked JSON coverage and outstanding exclusions separately.

## Freshness and published claims

Propose a weekly read-only CI check of upstream GitHub’s latest stable
Verovio release/tag against the pinned version, plus the same check before
each release candidate. Exclude prereleases and verify the tag resolves to
the recorded upstream commit. A mismatch opens a triage item for the
maintainer through Sofie. Review within one week, record the decision and
schedule the delta inventory before the next candidate. Do not auto-update
the pin or publish. This is a proposed check and response target. No
automation was installed or run in this slice.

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

At this baseline, 69 main declarations, 16 nodoc declarations and 3
environment functions are inventoried. The current raw routes cover 56 main
declarations by name and safe routes 57 including legacy edit information;
the 38 typed fields have only 34 proposed supported mappings. These are
inventory figures, not measured behavioral coverage. Report verified
declarations, per-operation witnesses, excluded and unresolved capabilities
against those denominators for the exact release. Replace the README’s
unqualified 100% claim with the verified scope and exclusions. Only claim
complete documented Toolkit coverage after every main declaration and
environment requirement has a working, tested route. A published exclusion
keeps that capability incomplete even when the limitation is documented. The >=95% included Rust line threshold is
a separate metric, excluding sys by filename. Report native test scope and
do not infer completeness from that percentage.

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
  The supplied generated CXX 1.0.198 handler catches `std::exception` in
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

Current delivery handoff:
[Slice08 S8a](../arc02-library-remediation/slice08-consumer-delivery/slice-plan.md)
owns remaining feature/package/MSRV/CI/docs and practical upgrade freshness.
S8b local prebuilt contract follows separately; S7 native/global/rawIO/default
timing policy remains held. Broader engine stages remain roadmap proposals.

S8a proposes the independent consumer-delivery increment at `a58eb784078c7a4c08771202dcea07569d61fbf7`. Its [validation](../arc02-library-remediation/slice08-consumer-delivery/artifacts/validation.md) records the verified feature and package scope. Native policy and the local prebuilt contract remain open.

S8a accepteda58eb78: current feature/package/MSRV/CI/docs and measured native
mac13.3 profile are recorded in its
[CDC review](../arc02-library-remediation/slice08-consumer-delivery/cdc-verification.md).
S9 (S8b follow-through) owns verified local prebuilt/workflow/Make composition;
no native policy or final release readiness follows from S8a acceptance.

[Assigned S9](../arc02-library-remediation/slice09-local-prebuilt-contract/slice-plan.md)
is the S8b local prebuilt/workflow/Make follow-through after S8a acceptance.
It must preserve actual raw and CXX reach with matching native/header/runtime
identity; stock native policy and final 0.4.0 assets/version remain held.

S9 delivered verified caller-selected local prebuilt production and raw/CXX
consumption with matching headers, runtime and profile. Its
[validation](../arc02-library-remediation/slice09-local-prebuilt-contract/artifacts/validation.md)
records local artifact identities and limits. S7 native policy and P02-D01
remain open. Final policy-dependent revalidation and 0.4.0 release assets
remain held for later policy-dependent independent review and authorization.

## S7 native-policy decision point

Status: **Duncan's choice pending; no native execution or CC assignment.**
This section is a source-grounded engineering recommendation, not Operator
approval of a private overlay or a new capability commitment. It concerns only
the remaining 0.4 hardening roots and native default timing, not the later engine
traversal/device/subsystem roadmap. Stock 6.5 submodule7b6b58d stays unchanged.

| Choice | Benefit | Cost and acceptance implication |
| --- | --- | --- |
| **Recommended: narrow checked build copy** | Copy only required upstream inputs into owned OUT_DIR, verify exact baseline hashes, apply versioned reviewed transformations with exact match/failure checks, compile native core and direct bridge against the same resulting headers. Upstream gitlink stays untouched. | We own a small source change set and its upgrade review. Native/header/C-wrapper identity changes; stock S9 manifests/assets must not be reused. Behavior changes below need explicit policy approval and tests. |
| Keep stock and wait for upstream repairs | Retains exact upstream implementation and avoids a private change set. | Existing Rust guards cannot close raw failures, global interactions or default timing. The present full-hardening0.4/Arc02 criteria remain unsatisfied; shipping would require Duncan to change scope explicitly. No upstream message/PR is authorized here. |
| Maintained fork/submodule change | Gives a conventional independently versioned native patch history if changes outgrow a small checked set. | Larger maintenance/provenance/update obligation and a changed gitlink; not the recommended narrow approach and not authorized. |

The checked-copy option should be visible in shipped notices/build identity,
not silently described as an unmodified stock binary. Preserve stock version
provenance plus a distinct local hardening/ABI identity, both source/header
hashes and change-set/recipe hashes. Fail closed when an upgrade no longer
matches; do not edit the vendored checkout or weaken Cargo input tracking.
Runtime resources/notices remain the exact approved stock set unless separately
reviewed. Refresh raw73, CXX headers, packages and local prebuilt tests after
actual native changes. Additional raw diagnostics, if needed, are separate
extensions rather than pretending the stock denominator changed.

| Remaining root | Bounded intended repair and meaningful witness |
| --- | --- |
| C01 global logging/diagnostics | Give buffers/ownership and controls a real native synchronization/isolation contract, including construction, reset, retrieval and raw entries; safe Rust locking cannot enlist foreign callers. Eliminate host-wide std::cerr.rdbuf replacement. Preserve useful diagnostics through explicit sinks/adapters where feasible; third-party stderr may remain stderr instead of being captured in get_log. Verify two handles, logging toggles and an unrelated host stream observer. The diagnostic channel/compatibility choice is explicit, not a hidden loss. |
| C02 process locale | Recommend no process-global locale mutation/restoration. Reject effective setLocale:true before partial option mutation with a clear raw/safe diagnostic, preserving false/absent and ordinary options. Verify both effective SetOptions routes and destructor interleavings against a host locale observer. redo_layout only reads resetCache and must retain its forwarding behavior. The provisional safe guard was Sofie's containment, not Duncan's final policy. Audit actual parsing/formatting needs before claiming ambient-locale independence. |
| C03 remaining raw output | Preserve valid file formats and all nine output families; generate/validate before opening and check writes, flush and close. MIDI needs a binary stream with checked final state; builder/write(path) success alone is insufficient. Preserve MusicXML's already-correct limited-write failure. Repeat missing-parent/sentinel/limited-write child tests and compare normal outputs, through raw and safe consumers. |
| C04 native/raw errors | Preserve existing raw names/signatures and useful sentinel behavior, add an unambiguous checked error channel as needed, and prevent exceptions crossing C ABI entries including partial constructors/global controls. Retain current safe CXX catch-all, poison and try/sticky error contract. A failure must not look like a successful empty result. Review cleanup/ownership, and test controlled standard/nonstandard failures in isolated children. No claim that assertions, noexcept/destructor termination, actual OOM reporting or damaged native invariants become recoverable merely by adding catch blocks. |
| C05 shared Humdrum | Move static buffer ownership to the actual Toolkit instance, including create/convert/get/clear/drop. Preserve supported conversion APIs and returned-copy behavior. Two handles must retain their own distinct scores through create/load/convert/drop interleavings. This changes private C++ layout, so native core and direct headers/bridge must stay matched. |
| P02-D01 default timing | Repair consistent timing document/element use without changing production defaults or silently selecting expandNever. GetTimeForElement uses m_midiDoc but GetTimesForElement finds its element in m_doc (stock toolkit.cpp:2224–2331). Verify default fixture scalar500ms and detailed500/1000ms, explicit-mode controls, IDs/sentinels/reload/expansion cases against the chosen native semantics. Existing explicit-mode19-file parity is not a correct-default proof. |

These are goals for an approved design/implementation increment, not a promise
that a mechanical one-line patch closes every root. No further supported API
removal is assumed. Specify synchronization/ownership for supported entry points;
arbitrary foreign mutation of undocumented globals is not made safe by a Rust
mutex. Changes to captured diagnostics, locale controls, raw error visibility,
private C++ layout and corrected failure/timing behavior need clear migration
notes. Retain Send/!Sync transfer/resource witnesses and explicit native limits.

Independent delivery checks have no known separate implementation correction
at this handoff. Remaining work is the held S7 decision/repair and its affected
profile/feature/raw/CXX/package/prebuilt revalidation, followed by Sofie's fresh
Arc02 composition and Arc03's actual 0.4 sibling versions, release notes, tag/
crates.io readiness and publication pause. No acceptance is granted above the
child slices.

Arc03 must inspect the **actual final** assets for member timestamps/UID/GID,
build-path/privacy metadata and deterministic-export policy, then bind trusted
digests to each produced bundle. Independent 43,591,224-byte release libraries
had different hashes (Sofie e8b4f0d7..., CC core replayed by CDC f3a819aa...)
despite19 matching outputs. Sofie's observed ar timestamp/UID/GID is a plausible
contributor, not a complete difference analysis; her no-home/tmp-path scan is
attributed. Byte reproducibility is unproven. Existing S9 local trust/integrity
does not authorize remote assets or remove final policy-dependent checks.
