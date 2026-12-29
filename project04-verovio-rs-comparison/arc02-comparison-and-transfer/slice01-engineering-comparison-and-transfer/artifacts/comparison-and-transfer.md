# Engineering comparison and transfer · 2026-12-29

## Verdict for Duncan

**Keep Verovioxide’s direct Toolkit design.** Verovio-rs is particularly good at
making a read/play workflow approachable. Its owned results, typed time models,
deterministic styling and pure cached lookup are useful ideas. Its thin bridge
also leaves important native state and error contracts exposed. The timing and
unloaded-query failures and shared-state risks reach the boundary itself.
The MIDI policy defects are local to its optional rewriting layer.

Verovioxide has the broader safe/raw Toolkit contract and more explicit resource,
file and option handling. Its binding-wide coordination still cannot protect
arbitrary foreign clients. The accepted native fixes and safe-host policy need
actual S12 integration before those guarantees can be claimed. Keep ordinary
native MIDI export and use feature-gated midly for Rust interpretation in S14.
Duncan explicitly excludes synthesis output from Verovioxide and vvoxide.
Native MIDI files and event interpretation remain in scope. Live MIDI ports
are a separate, unapproved capability. A second policy editor or geometry model
is also outside 0.4.0. The useful transfer is stronger contracts and
independent oracles in the work already planned. This synthesis exclusion is a
firm product boundary, not a deferred 0.4.0 feature.

## Comparison basis

Comparator eaa3c2512c44b323441edf86882cb99073eec3f1, consumed native
8d42439dc9231f6c87779287b542febcb3d609b3 (6.2.1). [Accepted audit](../../../arc01-comparative-audit/closing-report.md)
and its [27-root register](../../../arc01-comparative-audit/slice01-full-audit/artifacts/workbench/2026.12.29-audit-index.md)
are the diagnosis. Verovioxide hardening ae19c51c44283a820a60c7e64378eb087e71624e
uses tracked stock 7b6b58d8201a1f42245a09f20c024806bd9ae6ec (6.5.0).
The isolated native checkout is detached 86695068bf53dd6f4335b9f8020a0011c14b593a,
an unstaged gitlink change. S7/S10/S11 accepted native support work has yet to
be integrated into Rust. CI/release bdb2176b7dd11317de024bc142845fb9e37c0008
is a separate 5.7 branch rooted in Paul Schuegraf’s upstream
edadb30f006e8c9b964368ea483151f689f70d87. Neither branch is a released 0.4.0.
Paths below are relative to the named source tree. Evidence is source inspection
and the existing pinned receipts, with no new native execution or speed study.

## Capability and provider matrix

| Family | verovio-rs at eaa3c25 | Verovioxide at ae19c51 |
| --- | --- | --- |
| Input and export | Safe Toolkit load_data/file/ZIP, native auto-detection; native MEI/PAE export exposed through CXX. Dedicated Humdrum helpers/conversion calls are omitted; input-mode selection can still reach native Humdrum shared state. ZIP magic and length/exception boundaries are incomplete (V03/V30). | Safe load(source), load_data/file/ZIP buffer/base64, native conversion via CXX; file and data are distinct. CString/path checks and Result expose ordinary errors. MusicXML export and file output are safe routes at 3072–3088 in toolkit.rs. Raw C names remain separate. |
| SVG and images | Native SVG, Rust page/range and writer helpers. PNG via optional resvg; PDF via optional svg2pdf (single page) and svg2pdf/pdf-writer (multi-page assembly). Recorded 96px input gives a 96pt MediaBox in both controls; this is a bounded observation, not general physical-size or geometry proof. | Native SVG, typed page/range specs and file routes; PNG via default-on resvg feature, checked dimensions and bounded pixmap. PDF is absent in this pin. No reason to promise it in 0.4.0. |
| MIDI and timing | Native RenderToMIDI returns base64; Rust render_to_midi_bytes decodes it to Vec<u8>. Optional *invocation* of policy parses/rewrites with unconditional midly. Native timemap/expansion/element results and Rust typed models. Default detailed times disagree with timemap on the 6.2.1 control (V28). | Native base64 String, MIDI JSON, timemap, expansion map and element queries; Rust decodes base64 on the file route, which checks MThd at toolkit.rs:2119. A shared public byte route, removal of that signature check and optional midly interpretation are PLANNED S14 work, absent at this pin; stock 6.5 default timing is a distinct P02-D01 obligation. |
| Score and queries | Native JSON plus Rust typed timemap, tempo, cached lookup/cursor, SVG staff/bbox and metadata helpers. Native missing-ID zero collides with real onset; unloaded expansion aborts. SVG geometry approximate and staff ordinals need care. | Native query results through Result and typed query selectors with JSON for structured results. get_time_for_element returns Result<f64> and retains the native zero sentinel; callers must understand absence. Native loaded checks and safe/raw boundary are separate. No equivalent derived bbox/tempo/cursor promise. |
| Edit and layout | Read/play scope; native editing deliberately omitted. redo_layout_with_options forwards JSON but native only consumes resetCache (V09). | Safe edit/action, edit response/status and redo_layout; legacy and typed query routes coexist. Native feature limits still apply. No claim that arbitrary edit JSON is validated or all layout keys work as overlays. |
| Options and help | Typed options and raw JSON use native SetOptions; bool can report success after unknown keys (V08). Available/default options are JSON. | Typed Options/builders plus checked set_options_json, native default/available JSON and option_usage/write_option_usage. Typed fields are a subset, with four unsupported controls removed and migration documented. Checked validation and raw forwarding have different promises. |
| Resources and fonts | Embedded data extracted to a process-lifetime directory; native resources and paths. No equivalent safe runtime font registration in the inspected surface. | bundled-data default, per-Toolkit temporary owner or explicit with_resource_path, plus without_resources. Safe byte/base64/file font registration with aliases and SMuFL metadata; native 15-file set and notices retained. Path conversion has UTF-8 constraints. |
| Audio and playback | Optional audio uses caller SF2 and rustysynth for PCM/WAV; live-audio adds cpal and device requirements. No positive SF2 or hardware proof in audit. | No audio synthesis/device API at this pin. Duncan excludes synthesis output from both library and CLI. Native MIDI export can feed an external player; midly parses files. Live MIDI ports are a separate unapproved capability. |

The CXX bridge is the comparator’s safe transport; its native C wrapper is
excluded from its build. Verovioxide uses direct CXX with narrow adapters and
retains an unsafe raw C interface in verovioxide-sys. The raw surface has
caller-owned pointer/lifetime and coordination obligations. Public raw access
does not imply a safe wrapper guarantee. The accepted map covers documented Toolkit routes and classifies undocumented
members separately; wider C++ engine parity remains staged. Neither method counts nor differing engine versions establish quality.

## API contracts and organisation

**Compile dependencies.** Comparator verovio depends on sys and data, plus
unconditional midly and optional raster/audio/device crates. Sys compiles
native/CXX; data embeds resources. Verovioxide safe depends on sys/bridge and
optional data, tempfile and resvg. Sys owns native producer and raw bindings.
At ae19c51 there is no midly feature yet. S14 adds it default-off, preserving
the existing native export surface. Cargo feature unification requires separate
outside consumers for meaningful disabled-feature proof.

**Runtime flow.** Both load a score into a native document and return owned
strings through the bridge. For SMF bytes, Rust decodes the native base64 result;
no native binary-return bridge is implied. Comparator Toolkit::new returns Self
and can panic during resource setup; from_data/file are fallible. Mutable
queries can populate native MIDI state. Its Send assertion rests on a
partial global-state argument. Ordinary native calls clear a global vector
and touch static Humdrum state. The setter mutex does not cover all readers.
Native locale and stderr capture have process scope, while resource defaults
and XML IDs have thread-local scope. CXX calls without Result cannot translate
escaping C++ exceptions. See accepted V01/V02/V03/V20/V22/V24/V29/V30.

Verovioxide Toolkit::new returns Result, owns a native UniquePtr and optional
TempDir, and uses RefCell/Cell for native access and error state. It is Send
and deliberately !Sync. Methods such as render<R>(&self), get<Q>(&self) and
get_time_for_element(&self) still mutate native state through the adapter;
load/set_options/edit require &mut self. native.rs serializes binding calls
and destruction. The current stock adapter’s catch/poison and fallible
alternatives are useful, with legacy fallback/sticky errors for older
infallible getters. They cannot establish the chosen safe-host stderr/locale
contract on stock. S12 must integrate the accepted fork and guarded raw path
with matching ABI and truthful limits. Foreign clients, invalid pointers,
noexcept termination and process OOM remain outside that proof.

### Change propagation

| Change | Comparator owner and consequence | Verovioxide owner and check |
| --- | --- | --- |
| Native timing and shared state | toolkit.rs bootstraps render_to_timemap before get_times_for_element; bridge forwards into native m_doc/m_midiDoc paths. The four-note control shows default zero times, while expandNever changes semantics and gives expected times. A setter lock cannot cover load/query buffer writes. | native.rs + toolkit.rs + sys bridge/raw and native producer share responsibility. S12 must bind the accepted 86695068 source, headers and prebuilt identity, preserve host streams/locale and check true default, repeats, reload and independent handles. S7 native proof does not certify the Rust integration. |
| Metadata lifecycle | toolkit.rs caches parsed text separately from native load_file/ZIP and clears on replacement. metadata() can report no load for a loaded document; same-byte ownership is the repair boundary. | No equivalent cached ScoreMetadata promise at ae19c51. Native descriptive features remain a separate query. P05 inspect reports only available facts; a new typed metadata API would require a user contract and decision. |
| MIDI policy serialization | midi.rs:460–465 parses and writes within one call. Five Box::leak sites, track/channel mismatch and EndOfTrack ordering are local policy flaws. Native byte export bypasses them. | toolkit.rs:1935 returns native base64; Rust at 2113 decodes it and checks a prefix on the file route. Planned S14 removes that check and shares byte decoding and checked writes. midly borrows the owned bytes directly for interpretation. No editor or permanent string storage is needed. |

## Quality and delivery evidence

Comparator’s 252 default and 268 png/pdf/audio tests passed on ARM macOS
(Rust 1.95), with 6 and 7 ignored respectively. Its corrected Format-1 and
four-note controls expose gaps that normal two-staff and lookup tests miss.
The fresh 1.85 fallback default library passed; optional resvg/usvg need 1.87
and a modern-generated lock selected cxx requiring 1.88. Sys/data archives
were byte-compared, while the safe registry-only consumer remains unverified.
Host cfg in build.rs can misselect target behavior, and tracked .cpp files
omit header/addition invalidation. CI YAML expresses intent; no hosted run,
sanitizer, foreign runtime, live device or standalone native timing proof is
inferred. [Receipts](../../../arc01-comparative-audit/slice01-full-audit/artifacts/workbench/2026.12.29-verification.md)
retain the denied native/two-staff checks and scope.

Verovioxide S8a/S9 report 521 workspace and 513 prebuilt tests, 19 matching
source/prebuilt outputs and 4994/5192 included Rust lines (96.19%).
Sys/native are excluded from that coverage. S8a includes 1.85 outside
consumers, package inventories and distinct feature graphs; Rust1.85 all-target
checks pass. Attributed Linux ARM/x86 links are link-only, and Intel macOS
execution was under Rosetta. Native macOS deployment default 13.3 and explicit
lower-target rejection require matching Rust deployment settings. S9 bundle
integrity is per-produced artifact, not independently reproducible native bytes.
These proofs belong to stock 6.5 at ae19c51. Repeat the affected gates after
S12 and S14; retain Project03’s separate reviewed 5.7 CI integration and
reconcile its workflow changes without touching the detached native checkout.
[Consumer review](../../../../project02-library-hardening/arc02-library-remediation/slice08-consumer-delivery/cdc-verification.md)
· [Prebuilt review](../../../../project02-library-hardening/arc02-library-remediation/slice09-local-prebuilt-contract/cdc-verification.md)

## Recommendation register

| ID and disposition | Evidence on both sides and benefit | Smallest change, owner and dependency | Cost, compatibility, confidence and discriminating check |
| --- | --- | --- | --- |
| T01 · retain/adapt | Comparator toolkit.rs:60,1131 and native GetTimesForElement/ResetLogBuffer show limits of Send and bootstrap. Our native.rs lock and toolkit.rs:309,2707 already isolate binding calls, while stock still lacks selected host policy and correct default timing. | S12 integrates accepted 86695068 with matched source/core/header/bridge/raw/prebuilt identity, host stderr/locale preservation and exception barriers. Preserve raw unsafe contract and existing receivers. Depends on accepted fork. | High integration cost across ABI and native outputs, high confidence in need. Preserve ordinary defaults and compatibility. Check independent handles, host changes, failures, unload/reload, actual default/repeat/fraction timings, stock/stale rejection. No claim for foreign clients or termination. |
| T02 · retain/adapt | Comparator midi.rs:460,568–592,784–792 leaks policy labels and wrong routing/order is local; its midly dependency is unconditional. Our render.rs:295 and toolkit.rs:2113 expose native base64/file with an inadequate prefix check. | Planned S14 adds default-off midly directly, shared Rust base64 decode to owned bytes and checked writes; explicitly remove the MThd prefix check. Preserve native export/JSON/timing without parsing. P05 uses native bytes for conversion/bundle and midly directly only for interpretation. After S12. | Medium cost, high confidence. Preserve signatures and byte content. Check strict truncated input, real notes including repeated C5 and releases, metadata lifetime after Toolkit drop, file equality/failure, separate feature graphs. No second codec/editor. |
| T03 · retain | Comparator V08/V09/V16 show bool validation, ignored layout overlay and narrowing. Our toolkit.rs:1515,2771,2931,3038 and options.rs builders separate checked JSON and typed projection. | S12 rechecks supported keys, actual native effect and migrated fields; P05 passes native JSON plus explicit overrides through the supported route. Retain Paul’s systemMaxPerPage and existing typed choices. | Medium cost, high confidence on boundaries. Check actual layout and readback with breaksSmartSb/scale precedence and one-system-per-page, invalid values and unchanged legacy forwarding. No blanket claim all native keys are typed. |
| T04 · retain | Comparator V13/V14/V25 and package receipts expose host/target, invalidation and MSRV limits. Our sys build.rs, packaged data and S8a/S9 evidence cover source/target/recipe and real consumers. | S12 revalidates producer/fallback/local prebuilt against fork; reconcile Project03 CI. Arc03 repeats at final four-crate pin. Preserve Rust1.85, >=95% included Rust and separate native proof. | High cost due to native rebuilds and platform matrix, high confidence. Test stale/header/stock/digest/target/recipe negatives, fresh locked MSRV and outside consumers; distinguish link from runtime and bundle integrity from reproducibility. |
| T05 · retain | Comparator toolkit.rs:90,152,784 and packaging show process-lifetime extraction and divergent metadata cache. Our toolkit.rs:349,398 owns per-handle resources or explicit paths; registration is byte/base64/file and stock data has 15 files. | S12 preserve ownership, notices and real font glyph behavior, without adding a general geometry promise. P05 inspect reports available metadata only and tests explicit resources with bundled-data off. Arc03 checks package notices and resources. | Medium cost, high confidence. Keep MIT OR Apache-2.0 first-party and upstream notices. Verify drop order, explicit path, real font aliases/metadata and exact package bytes. No obsolete font flags. |
| T06 · exclude / avoid / defer | Comparator lookup.rs and types.rs provide useful pure cached lookup; staff_map and bbox approximate SVG identity. Our query.rs and toolkit.rs expose native queries and broader editing. No typed playback/metadata or geometry guarantee exists here. | Avoid importing approximate geometry or policy editor. Defer typed playback/metadata and PDF until a concrete use case and Duncan’s decision. Permanently exclude synthesis output from both products under Duncan’s firm decision; it is not a deferred feature. Live ports remain a separate unapproved capability. Keep longer-term Toolkit parity roadmap, not an extra 0.4 feature. | Low cost to retain scope, substantial maintenance/compatibility cost to add models. High confidence on current scope, unknown demand. Revisit only the deferred proposals with an explicit user contract and independent identity/unit oracle. Synthesis remains excluded unless Duncan explicitly changes that policy. |
| T07 · adapt within scope | Comparator examples and byte outputs show reusable rendering. examples/live_playback.rs:8 names audio while Cargo.toml requires live-audio; hardware proof is absent. Our render.rs specs and query.rs typed outputs support command orchestration; P05 commands.md already names all six examples. | P05 owns CLI, generated help, file/stream/exit policy and runnable examples after accepted library merge. Reuse safe API; do not add native logic. | Medium cost, high confidence. Run every documented command with actual fixtures, negative destinations, isolated minimal features and deterministic bundle checks. Preserve Rust examples/tests and all existing user workflows. |

### Decision boundary

Duncan’s synthesis decision is binding for the library and CLI beyond this release: synthesis output is excluded, not deferred for later demand or a future version. Native score-to-MIDI,
base64/bytes/files, MIDI JSON and timing remain supported. Feature-gated midly
is for Rust-side interpretation. A live MIDI port would require separate
scheduling/device ownership and has no approved scope. PDF, extra typed playback
and metadata models remain proposals only; no release gate is added for them.

## Accepted audit population and transfer

The following maps every active comparator root once. A lesson can reinforce
an existing obligation without creating a new feature. Source/evidence and
checks for each ID appear in the accepted audit and register above.

| Comparator IDs | Disposition |
| --- | --- |
| V01,V02,V03,V20,V22,V24,V29,V30 | T01 · native safety/lifecycle/FFI already scoped in S12; preserve default and raw limits. |
| V07,V28 | T01 · query sentinels and document identity; P02-D01 remains distinct, no expandNever workaround. |
| V04,V05,V06,V23 | T02 · avoid importing policy rewriting; use direct midly for interpretation. |
| V08,V09,V16 | T03 · checked options, native effects and numeric representability. |
| V10,V11,V27 | T05/T06 · metadata cache, SVG staff ordinal and pitch-name parser are comparator-local. Retain existing resource/identity checks; no new cache or pitch parser. |
| V13,V14,V25 | T04 · target inputs, feature-specific MSRV and rebuild proof. |
| V17,V18,V19,V32 | T04/T07 · release ancestry, feature gates and documentation; preserve actual release order and verify examples. |
| V12,V15,V21,V26,V31 | Withdrawn/narrowed in Arc01. Ordered lookup returned the correct first lifespan, missing platform proof is a limit, no valid-score restoration failure was demonstrated, lock resolution is consumer-owned, and bbox approximation is disclosed. No new requirement. |

## Destination walk

- T01/T03/T05 → [S12](../../../../project02-library-hardening/arc02-library-remediation/slice12-fork-and-ffi-integration/slice-plan.md), including existing root and native contracts. T02 → [S14](../../../../project02-library-hardening/arc02-library-remediation/slice14-optional-midly/slice-plan.md) and [MIDI decision](../../../artifacts/midi.md).
- T04 → [Arc03](../../../../project02-library-hardening/arc03-local-release-preparation/arc-plan.md) and [P02 project](../../../../project02-library-hardening/project-plan.md). T06 records avoided and deferred scope here and in the [living roadmap](../../../../project02-library-hardening/artifacts/toolkit-capability-roadmap.md). Synthesis is firmly excluded, not deferred.
- T02/T03/T05/T07 → [P05 commands](../../../../project05-vvoxide-cli/artifacts/commands.md) and [P05 plan](../../../../project05-vvoxide-cli/project-plan.md). The owning ledgers link back to these IDs.
- S12/S14 and P05 remain unimplemented. P02 resumes only after independent P04 comparison/transfer acceptance, higher-scale composition, Duncan’s Project04 acceptance and a distinct resumption handoff. Library review/merge into release/0.4.x precedes P05. Arc03 waits for all four crates, all blockers and independent composition. Publication needs Duncan’s separate decision.

## Inspection and guidance readback

Read the issued prompt, slice/arc/project plans and ledgers, accepted Arc01
close and CDC record, P02 S12/S14 and Arc03 contracts, P05 plan/ledger/commands,
P02 current decisions and living roadmap sections on bridge, S7, stages,
freshness and root reconciliation. Historical inventory was used only as
historical context. Source inspection covered both manifests, Toolkit
construction/load/drop, render/query dispatch, option validation, native
coordination, MIDI serialization and its tests, and resource registration.
No source, lock or native checkout was changed.

Software-design guides 03–08 distinguish promises, identity, units, shared
rules and boundary ownership. A track and a channel are different identities
in comparator midi.rs:604–648. The Rust timing query in toolkit.rs:1131
requires the correct document and millisecond units. A matching JSON key
alone cannot prove a layout effect. Engineering-methods guides 05–07 connect
those boundaries to their owners and to actual package/review gates.
Work-verification guides 02–05 require independent reproduction and a
complete row walk. The new planning evidence is CC-attested, and existing
runtime results retain their original reviewer, date and pin. Rust AP-17/AP-69
and C++ CP.2 inform the shared-state safety assessment, and C++ R.1 informs
resource ownership. A source-only trace cannot certify race freedom.

## CDC source and policy clarification · 2026-12-29

Sol checked candidate sys/src/lib.rs and safe lib.rs (omitted Humdrum helpers),
toolkit.rs:448–455 (Rust base64 decoding), raster.rs:90–198 (PDF composition),
and hardening toolkit.rs:1935/2113/2526 plus Cargo features. The matrix above
corrects capability versus native-state reachability, native base64 versus Rust
bytes, the actual Result<f64> signature and the limited PDF dimension observation.
S14's byte route, prefix-check removal and optional dependency remain planned.
No new execution or implementation claim is introduced by these editorial fixes.
