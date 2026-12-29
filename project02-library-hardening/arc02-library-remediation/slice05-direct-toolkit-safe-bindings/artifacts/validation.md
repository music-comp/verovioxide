# S5 validation · direct Toolkit bindings

## Scope and evidence

Source intake `8de13a6455ca9a04b1f8ca2a329fc4455e7e1941`, hardening/0.4.0.
Native stock `7b6b58d8201a1f42245a09f20c024806bd9ae6ec`. Proposed source
`a6969c4aef457c50250883c7aea216f7c7801c37` on hardening/0.4.0. Planning intake `deb8e5c695f040999e58b9609cac74847f99bfc3`.
Source and planning commits are separate. Both attribution trailers are required.
No native patch, release, version bump, remote operation or publication.

The safe facade owns a CXX UniquePtr to a narrow adapter around vrv::Toolkit.
RefCell provides scoped mutable access even for legacy &self methods. A
binding-wide mutex serializes native creation, use, destruction and controls.
A thread-local entry guard rejects reentry. Native exceptions poison the
individual handle and retain the first unconsumed error. Fallible methods
return errors, legacy getters retain their fallback and expose the error.
Resource ownership outlives native destruction. Send is retained for the
owned serialized handle, with !Sync and transfer tests. Raw callers and
foreign native callers do not participate in the guard. The exception barrier
covers C++ exceptions, including injected nonstandard exceptions and
bad_alloc where reporting succeeds. Native assertions, noexcept termination,
actual allocation exhaustion and damaged native invariants remain outside
that guarantee. The stream guard restores cerr on unwinding.

## Readback and implementation boundaries

The stock declarations in `include/vrv/toolkit.h` and namespace declarations
in `include/vrv/toolkitdef.h` were reconciled with `src/toolkit.cpp`,
`tools/c_wrapper.{h,cpp}`, the existing safe/raw facade and the S4 accepted
validation. The Rust ownership and error paths live in `native.rs` and
`toolkit.rs`. The typed CXX declarations and narrow native adapters are in
`verovioxide-sys/src/bridge.rs`, `bridge.h` and `bridge.cpp`. CXX
1.0.198's generated Result boundary uses the custom catch in bridge.h.
Build tracking and target configuration remain in the existing build.rs.

Stock `resources.cpp:33` and `resources.h` store the default path in
thread-local owned string storage. `object.h` and `object.cpp:68–69`
declare thread-local counters. The owned Toolkit does not borrow those
thread-local values across calls. The transfer test moves a loaded handle,
renders and queries on the destination thread, reloads, returns and drops it
with its extracted resources still alive. It provides a bounded behavioral
witness for Send. The compile-fail Sync doctest and competing-call tests
exercise the binding boundary. Stock global logging, locale and Humdrum
storage retain the limitations in C01/C02/C05.

## Documented capability map

Native line numbers refer to stock include/vrv/toolkit.h. The 69 member
declarations below are followed by three separate namespace functions.
Witness keys identify concrete test families in the source.

| Line | Native member | Safe route | Witness |
| --- | --- | --- | --- |
| 51 | `Toolkit` | new / without_resources / with_resource_path | L |
| 52 | `~Toolkit` | Drop | L |
| 70 | `GetID` | get_id / try_get_id | L |
| 79 | `GetResourcePath` | get_resource_path / try_get_resource_path | L |
| 92 | `SetResourcePath` | set_resource_path | L |
| 99 | `GetLog` | get_log / try_get_log | L |
| 106 | `GetVersion` | version / try_version | L |
| 116 | `ResetXmlIdSeed` | reset_xml_id_seed / try_reset_xml_id_seed | L |
| 137 | `LoadFile` | load_file / load(Path) | L |
| 147 | `LoadData` | load_data / load(str) | L |
| 155 | `LoadZipDataBase64` | load_zip_data_base64 / ZipBase64 | L |
| 164 | `LoadZipDataBuffer` | load_zip_data_buffer / ZipBuffer | L |
| 174 | `RegisterTextFont` | register_text_font | F |
| 185 | `RegisterMusicFont` | register_music_font | F |
| 195 | `RegisterTextFontBase64` | register_text_font_base64 | F |
| 205 | `RegisterMusicFontBase64` | register_music_font_base64 | F |
| 217 | `RegisterTextFontFile` | register_text_font_file | F |
| 229 | `RegisterMusicFontFile` | register_music_font_file | F |
| 242 | `ValidatePAEFile` | validate_pae_file | O |
| 255 | `ValidatePAE` | validate_pae | O |
| 264 | `GetPageCount` | page_count / try_page_count | O |
| 280 | `GetOptions` | get_options / try_get_options | O |
| 287 | `GetDefaultOptions` | get_default_options / try_get_default_options | O |
| 296 | `GetAvailableOptions` | get_available_options / try_get_available_options | O |
| 306 | `SetOptions` | set_options_json / set_options | O |
| 311 | `ResetOptions` | reset_options / try_reset_options | O |
| 316 | `PrintOptionUsage` | option_usage / write_option_usage | O |
| 321 | `GetOptionUsageString` | get_option_usage_string / try_get_option_usage_string | O |
| 331 | `SetScale` | set_scale | O |
| 340 | `GetScale` | get_scale / try_get_scale | O |
| 350 | `SetInputFrom` | set_input_from | O |
| 360 | `SetOutputTo` | set_output_to | O |
| 372 | `Select` | select | E |
| 389 | `Edit` | edit | E |
| 396 | `EditResponse` | edit_response / edit_info (compatibility) | E |
| 403 | `EditStatus` | edit_status | E |
| 424 | `RenderData` | render_data | R |
| 433 | `RenderToSVG` | render_to_svg / render_to_svg_with_declaration / render(Svg) | R |
| 444 | `RenderToSVGFile` | render_to_svg_file / render_to_as | R |
| 451 | `RenderToMIDI` | render_to_midi / render(Midi) | R |
| 461 | `RenderToMIDIFile` | render_to_midi_file | R |
| 471 | `RenderToMIDIJson` | render_to_midi_json / render(MidiJson) | R |
| 481 | `RenderToMIDIJsonFile` | render_to_midi_json_file | R |
| 488 | `ExportToMusicXML` | export_to_musicxml / render(MusicXml) | R |
| 498 | `ExportToMusicXMLFile` | export_to_musicxml_file | R |
| 507 | `RenderToPAE` | render_to_pae / render(Pae) | R |
| 519 | `RenderToPAEFile` | render_to_pae_file | R |
| 527 | `RenderToTimemap` | render_to_timemap_with_options / render(Timemap) | R |
| 534 | `RenderToExpansionMap` | render_to_expansion_map / render(ExpansionMap) | R |
| 545 | `RenderToTimemapFile` | render_to_timemap_file | R |
| 554 | `RenderToExpansionMapFile` | render_to_expansion_map_file | R |
| 570 | `GetHumdrum` | get_humdrum | R |
| 577 | `ConvertMEIToHumdrum` | convert_mei_to_humdrum | R |
| 584 | `ConvertHumdrumToHumdrum` | convert_humdrum_to_humdrum | R |
| 591 | `ConvertHumdrumToMIDI` | convert_humdrum_to_midi | R |
| 601 | `GetHumdrumFile` | save_humdrum_to_file | R |
| 621 | `GetMEI` | get_mei / get_mei_with_options / render(Mei) | R |
| 632 | `SaveFile` | save_file | R |
| 651 | `GetDescriptiveFeatures` | get_descriptive_features / get(Features) | Q |
| 659 | `GetElementsAtTime` | get_elements_at_time / get(Elements) | Q |
| 669 | `GetPageWithElement` | get_page_with_element / get(Page) | Q |
| 679 | `GetElementAttr` | get_element_attr / get(Attrs) | Q |
| 687 | `GetNotatedIdForElement` | get_notated_id_for_element / get(NotatedId) | Q |
| 695 | `GetExpansionIdsForElement` | get_expansion_ids_for_element / get(ExpansionIds) | Q |
| 705 | `GetTimeForElement` | get_time_for_element / get(Time) | Q |
| 716 | `GetMIDIValuesForElement` | get_midi_values_for_element / get(MidiValues) | Q |
| 727 | `GetTimesForElement` | get_times_for_element / get(Times) | Q |
| 745 | `RedoLayout` | redo_layout | Q |
| 753 | `RedoPagePitchPosLayout` | redo_page_pitch_pos_layout / try_redo_page_pitch_pos_layout | Q |

| Environment function | Safe route | Witness |
| --- | --- | --- |
| SetDefaultResourcePath | set_default_resource_path / default_resource_path | L |
| EnableLog | set_log_level / try_enable_log / enable_log | L |
| EnableLogToBuffer | try_enable_log_to_buffer / enable_log_to_buffer | L |

L covers lifecycle, owned strings, transfer and competing calls in
`toolkit::direct_tests`, including test_loaded_toolkit_thread_transfer_and_resource_lifetime,
test_competing_native_calls_and_controls and test_reentrant_native_access_preserves_first_error.
F covers test_font_registration_routes_and_alias_geometry and
test_font_limits_and_failed_initialization_cleanup. O covers
test_all_supported_typed_options_match_native_state, test_typed_option_keys_reach_native,
test_checked_options_reject_invalid_before_native_mutation and
test_checked_json_native_object_and_format_options. E covers
test_edit_response_status_and_selection. R covers test_new_outputs_and_writer_failures
and stock_outputs integration tests. Q covers query tests and the timing
controls below. Existing caller and integration tests retain ZIP, byte paths,
page ranges, PNG, MEI and JSON evidence.

## Non-documentation declarations

These 16 declarations are classified separately. The owned stream equivalent
is available through Rust output routes where applicable.

| Native member | Treatment |
| --- | --- |
| `RenderToDeviceContext` | No safe device callback or ownership contract; wider engine work. |
| `GetOptionsObj` | Borrowed native pointer withheld. Owned JSON and checked setters cover ordinary options. |
| `SetCString` | Internal scratch storage withheld. Owned returned strings replace it. |
| `GetCString` | Borrowed scratch pointer withheld. Returned strings own their bytes. |
| `GetHumdrum(ostream)` | Owned get_humdrum plus Rust Write is possible; no native stream escapes. |
| `SetHumdrumBuffer` | Shared native buffer held under C05. |
| `GetHumdrumBuffer` | Shared borrowed pointer held under C05. |
| `ClearHumdrumBuffer` | Shared native buffer held under C05. |
| `GetInputFrom` | Enum getter withheld. String format setter and checked JSON provided. |
| `GetOutputTo` | Enum getter withheld. String format setter and checked JSON provided. |
| `SetLocale` | Process-global locale mutation held under C02. |
| `ResetLocale` | Process-global locale mutation held under C02. |
| `InitClock` | Internal clock control outside ordinary safe surface. |
| `ResetClock` | Internal clock control outside ordinary safe surface. |
| `GetRuntimeInSeconds` | Internal clock reading outside ordinary safe surface. |
| `LogRuntime` | Internal clock logging outside ordinary safe surface. |

## Root reconciliation

The original 25 roots retain distinct dispositions. R02 is tracked under C01 and R04 under C03. P02-D01 is an additional discovery.

| Root | 6.5 delta and next owner |
| --- | --- |
| C01 | Open. Safe calls serialize global logging; external callers still bypass the guard. Native policy owner. R02 cross-reference. |
| C02 | Open. Safe JSON rejects locale mutation. Stock process-global locale remains held. Native policy owner. |
| C03 | Safe writes remain checked. Raw file status remains open, including MIDI JSON. Native policy owner. R04 cross-reference. |
| C04 | CXX catches ordinary C++ exceptions and poisons the handle. Raw C and native assertion/termination limits remain open. Native policy owner. |
| C05 | Shared stock Humdrum buffer remains open. Serialization cannot isolate sequential handles. Native policy owner. |
| R01 | Checked ZIP length and valid/missing-container witnesses retained. Native corrupt-input failures remain C04. |
| R03 | Checked inclusive page ranges retained with actual 6.5 pagination. |
| R05 | Typed keys repaired and four unsupported controls removed with migration. Checked JSON validates native types, bounds and formats. S6/S8 retain broader option parity and release checks. |
| R06 | Native scoreBased mapping and setter precedence retained, parsed XML checked. |
| R07 | Checked PNG dimensions and decoded output retained. |
| R08 | Owned results and loaded-score guards retained. Default timing discrepancy P02-D01 remains open for native policy. |
| R09 | Portable c_char retained. Host executed; cross-target link evidence is attributed above. |
| R10 | New lifecycle, concurrency, exception, output, font and option tests plus preserved caller checks. S8 owns final release gates. |
| R11 | All six safe font routes and selection/geometry exercised. S8 owns packaging and final docs. |
| R12 | Ordered escaped feature JSON retained with native query execution. |
| B01 | Cargo OUT_DIR and unchanged Fresh reuse retained. |
| B02 | Target C/C++ source groups, C Brotli and runtime selection updated. S8 owns target matrix. |
| B03 | Matching 6.5 prebuilt remains unavailable. S8 owns positive prebuilt release contract; source producer is retained. |
| B04 | Bounded hash-verified source download/extraction executed. S8 retains adversarial archive probes and prebuilt bounds. |
| B05 | Bridge inputs and target configuration enter the build identity and rerun tracking. Existing Cargo reuse retained. |
| B06 | Locked 1.85 checks and tests plus fresh local consumer recorded. S8 owns fresh registry resolution. |
| B07 | Unpacked local packages include bridge sources and notices; local patch consumer ran. S8 owns unpatched resolution, yanked lock and fixture drift. |
| B08 | Raw-only, safe no-default and PNG checks passed. S8 owns complete feature matrix. |
| B09 | Release workflows, deployment targets and prebuilt assets remain S8. No remote action. |
| B10 | Safe CXX, options migration and native limits documented. S8 owns final documentation and release review. |

P02-D01 remains open with the native policy owner and Operator. Stock 6.5
default loading gives scalar 500 ms while detailed Times does not report
the expected onset. test_stock_default_timing_discrepancy_p02_d01 records
the discrepancy. test_query_time_and_times separately uses render_data →
RenderData → SetOptions with expandNever true before load, then checks
500/1000 ms and quarter fractions. The default is unchanged. No native
repair or release acceptance is implied.

## Verification

| Gate | Result |
| --- | --- |
| make format, git diff --check, make lint | Pass. Clippy denies warnings. |
| RUST_TEST_THREADS=1 make test | 512 passed, 427 runtime and 85 doctests. The isolated child repeats one test and is not counted twice. |
| RUST_TEST_THREADS=1 make coverage | 4,834/5,028 lines, 96.14%. Sys/native excluded. Toolkit 95.90%. |
| cargo +1.85.0 check/test --workspace --locked | Both pass on the final source. |
| Raw-only sys and safe no-default/PNG | Library checks pass. Bridge/default and PNG covered by workspace gates. |
| Local packages and fresh consumer | See package evidence below. |

The native C++ and sys files are excluded from the line percentage. One
stock NULL-to-bool compiler warning remains in editortoolkit_cmn.cpp:756.
The generated bridge archive has 58 Toolkit references and no
vrvToolkit_ references under nm -u. Raw stock_abi independently links
73 symbols. Exception injection runs in an isolated child for standard,
nonstandard and bad_alloc exceptions. Real native assertions, destructor
termination, actual OOM and foreign/raw calls remain outside recovery.

Fresh cargo package --workspace --no-verify --locked
--offline produced 27 data, 36 sys and 26 safe files. Unpacked outside
ancestry with local sibling patches, Rust 1.85 built a consumer in a clean target using
explicit stock source and rendered 33,592 SVG bytes. Registry resolution
without patches remains unverified. Cargo warned about yanked
pin-project-lite 0.2.16. S8 owns fresh resolution and packaged fixture drift.

Sofie independently cross-linked the interim bridge snapshot on Linux
aarch64 and x86_64 with Rust 1.95/Zig, including example and workspace
test binaries. ELF inspection only, no Linux execution. Her independent
Rust 1.85 outside-ancestry consumer matched stock C++ on 19/19 output files
and verified all six font routes across Gootville, Leland and Petaluma.
These checks used the interim bridge.cpp SHA256
a7e43709ea58c5e29b3b971c3a24136d303e063d28adfa3eaa81eb759d605b8f;
the bridge was unchanged by subsequent Rust-only corrections.
Her macOS 13.3 deployment probe ran on the host with 1.85. Earlier
deployment targets 11/12/13.0 fail local to_chars compilation, with 13.3+
passing. B03/B09 retain release target policy under S8.

Native metadata contains 227 options, nine cmdOnly. Checked JSON admits
ordinary options and explicitly supported inputFrom/outputTo/scale/xmlIdSeed
routes, checks scalar types/ranges, and validates the two untyped object
options. These checks do not prove every option's effective behavior.
The 34 supported typed controls are tested against native state where
reported, with inputFrom tested by load. Removed fields and migration are
documented. Raw CXX transport is explicitly unsafe; safe code owns copies
and checks UTF-8. Ordinary unknown-ID sentinels remain distinct from
exceptions and unloaded-score guards.

## Correction01 · candidate `2264938c56de2781fbbb7fc5a1a56b5f9f471706`

The original proposal and CDC findings remain above. Correction01 changes
only `MIGRATION-0.4.md`, safe `options.rs` and `toolkit.rs`. Native stock,
bridge, manifests, lock, build inputs and resources remain at the original
candidate. The prior cross links and stock comparisons establish unchanged
native/bridge inputs, with the earlier safe candidate as their actual pin.
They were not repeated at this corrected SHA.

**S05-F01.** Direct Deserialize and from_json again ignore unknown fields.
Legacy minMeasureWidth and expansion read into the supported fields and
serialize as measureMinWidth and expand. The existing mdivXPathQuery spelling
is unchanged. Tests cover both readers, canonical serialization and native
state. Removed unsupported fields stay absent. Strict set_options_json remains
a separate checked interface.

**S05-F02.** render_data forwards native coercions, unknown keys and diagnostics.
Tests render scale 80.0 and 8e1, an unknown key, numeric bool and fractional
integer forms. The forwarding guard checks native int metadata plus scale and
xmlIdSeed before SetOptions, including exponent syntax. Finite representability
uses truncation toward zero and the i32 range. Pure boundary tests avoid
executing out-of-range native casts. Rejection tests verify unchanged options.
The provisional locale restriction applies to routes reaching SetOptions,
under Sofie's engineering direction pending Duncan's policy review. C02 stays open.

redo_layout forwards its native payload, including empty, resetCache false,
ignored keys and malformed JSON. The loaded-score test verifies unchanged
general options and valid rendering; NUL still rejects. Stock toolkit.cpp:1711–1740
reads only resetCache and passes it to the document layout path. The
pagination fixture with changed spacingLinear and spacingNonLinear
shows different SVG geometry for reset true/false. A dedicated test
compares geometric attributes. Other probed changes to spacingStaff,
font and pageWidth did not show a reset-dependent geometry difference.
The native cache branch is at castofffunctor.cpp:603.

### Correction gates

| Check | Result |
| --- | --- |
| make format, scoped diff check, make lint | Pass |
| RUST_TEST_THREADS=1 make test | 518 passed, 433 runtime and 85 doctests. The isolated child repeats one test. |
| RUST_TEST_THREADS=1 make coverage | 4,994/5,192 lines, 96.19%. Sys/native excluded. Toolkit 95.97%. |
| Rust 1.85 locked workspace check and test | Pass |
| Safe no-default and no-default + PNG library checks | Pass |
| Local package consumer | Rust 1.85 ran the corrected safe package against unchanged locally patched siblings and explicit stock source, rendering 33,552 SVG bytes. |

The package was created with `cargo package --workspace --no-verify
--locked --offline` after the source commit. Packaged
options.rs and toolkit.rs SHA256 match the committed files. The consumer
reused native build outputs with the explicit stock source. Registry
resolution without local patches and the yanked pin-project-lite lock
remain S8 work. The earlier native compiler warning remains.
