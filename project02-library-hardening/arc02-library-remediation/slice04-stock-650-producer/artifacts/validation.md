# S4 validation · stock 6.5 producer and resources

## Intake and boundaries

Planning intake `ebb07e47cbcdbaf217a156ced6fcac298b453806`.
Source intake `ca6faa1f3373fdfd2873d3cc209fd053151e0516` on
`hardening/0.4.0`, native 7135340 (5.7.0). Source and native were clean
before the authorized detached switch to stock
`7b6b58d8201a1f42245a09f20c024806bd9ae6ec` (version-6.5.0).
The root checkout, historical refs and ignored outputs were preserved.
Paul's `edadb30` remains an ancestor and his system_max_per_page test
and behavior remain intact.

Read the governing AGENTS, Project 01 historical plan/ledger, Project 02
plan/ledger, Arc02 plan/ledger and S4 contract, S3 accepted review and
living Toolkit roadmap. Reused the loaded collaboration-framework,
project-management and work-verification guidance, Rust anti-patterns,
core idioms, US-02/03/05 and Cargo CG-BS-08–11, C++ anti-patterns and
API/ownership/error/toolchain guides, testing 01–03 and design boundary,
units and names lessons. The stock CMake lists, C wrapper, version macros,
resource/font initialization and relevant callers were inspected. This
is a producer and caller audit, not a full engine audit.

## Producer and ABI

`crates/verovioxide-sys/build.rs` validates 6.5.0 in
`include/vrv/vrvdef.h`, hashes source and external inputs and tracks the
external source directories. C++ core, HarfBuzz, WOFF2 and C Brotli
are compiled separately and archived together. The first-party
`compat.cpp` aliases editInfo to editResponse. The source archive is
bounded and hash-verified before extraction under OUT_DIR. No source
checkout is generated into. The identity records target, source,
per-component compiler arguments, shim/build hashes and archive digest.
The ABI remains unguarded. The stock CMake source groups and definitions
were checked against the producer. The only remaining upstream warning
on this host is `src/editortoolkit_cmn.cpp:756` NULL-to-bool.

The pinned archive SHA256 is
`9a95980411f71cbf13e6a6f96bbd799768445819c4f17e33708158d16c19b52a`.
The 72 header declarations were compared with the Rust parameter types.
Sofie independently checked 72/72 Clang AST signatures and the alias,
verified 15/15 stock files (1,375,221 bytes), and checked exact source
8de13a6 on aarch64-unknown-linux-gnu and x86_64-unknown-linux-gnu using
Rust 1.95 and Zig. Locked library check, render_musicxml example build
and workspace test --no-run passed on both. ELF files were inspected;
Linux runtime execution remains unverified. Evidence directories
/private/tmp/verovioxide-p02-cross.PIRjQV/s4-ZXR2iP and s4-q1gc6d.
`stock_abi` links all 72+1 symbols. `stock_outputs` executes MusicXML
and MIDI JSON memory/file routes, edit response/status and legacy alias,
and missing mandatory font failures. Returned strings are copied before
another call. No native exception containment is claimed.

## Resources, fonts and notices

The exact 15-file stock tree is compared by relative path and SHA256 in
the data tests, including extraction and TempDir cleanup. It totals
1,375,221 bytes. The native loader requires Leipzig and Bravura font and
metadata plus four Tinos faces. Subsets are included even though native
loading permits their absence. Both bundled music fonts and default
Leipzig are reported accurately; obsolete font features are retired.
The `register_fonts` example executed all six bytes/Base64/file routes,
checked canonical family returns and bad path, selected aliases and
compared actual SVG path geometry with canonical names and Leipzig.
SVG retains requested font-family spelling, so whole-string equality is
not a valid alias oracle.

Own metadata and text use MIT OR Apache-2.0. Native and font notices
remain separate. The stock Tinos-OFL.txt names Abel and is unchanged.
The separate googlefonts/tinos 4106aab notice has SHA256
`cb3382d4643e8b02c12e322c220a3c76a5020d667e4fd4e7c75e744cca6caa6b`;
Tinos metadata and font names credit Tinos Project Authors. Leipzig and
Bravura notices derive from upstream OpenType name records. Sys package
notices include native component licences, Humlib and miniz-cpp inline
notices and provenance. See package inventory below.

## Behavior and limitations

The preserved pagination witness parses SVG for limits 0/1/2, asserting
pages 1/4/2, systems [4]/[1,1,1,1]/[2,2], and all 16 measures.
Existing ZIP, checked file, MEI, PNG and query witnesses pass. All 11
stock SetMidiDoc callers were traced. Safe MIDI query/render routes
check for a loaded score before native initialization. ID and option
NUL validation precedes the guard; scalar missing/unloaded time retains
zero. The raw routes retain stock preconditions.

**P02-D01 · open, native timing.** Stock 6.5 default loading of the
query-ids fixture produces scalar time 500 for p02-d while
GetTimesForElement returns tstampOn/Off [0.0]/[0.0] and zero fractions.
`src/toolkit.cpp:2224–2326` reads the scalar from m_midiDoc and the
array from m_doc after SetMidiDoc. The positive safe witness uses
render_data with explicit `{"expandNever":true}` before loading,
verifies the option and obtains [500.0]/[1000.0], qfracOn [[1,1]],
qfracOff [[2,1]], qfracDuration [[1,1]]. Sofie independently verified
expandAlways also works. Default behavior remains unchanged. Native
policy/bridge owner and Duncan must decide the repair and compatibility
contract before release. This finding is outside the original 25 roots.

## Checks and limits

Darwin ARM64, Rust 1.95 and 1.85. Local logs use
`/private/tmp/p02-s4-*.log`. No native source checkout was edited.
`make help`, format, lint and test passed. The final test population
is 498 including 84 doctests. The old data suite's 23 tests and four
doctests were consolidated into five tests and three doctests, replacing
obsolete XML/font-feature checks with exact file hashes, extraction,
cleanup and errors. No tests were ignored. The sys link/output tests
and resource example add coverage. The Make coverage report is
4030/4159 lines, 96.90%, excluding sys by filename and all native code.
The 5.7 S3 coverage is historical.

Invalid override, a 5.7-shaped version header, and prebuilt-only each
failed with the intended message. The real archive fallback downloaded,
verified, built and then reported Fresh on the next unchanged invocation.
An isolated native copy is used for the external-header change probe;
results are recorded below. No old prebuilt asset was used.

Actual `cargo package --workspace --no-verify --allow-dirty --locked
--offline` archives were unpacked outside ancestry. Final inventories
contain data 27, sys 33 and safe 25 files. The safe package carries its
owned test fixtures, and sys carries its shim, build support, fixture,
example and notices. The outside consumer built and rendered 33,593 SVG
bytes using locally patched unpacked sibling crates and an explicit
stock source path. A second run used the verified source fallback.
This establishes local composition only. Registry publication and
unpatched sibling resolution remain unverified. Package creation warns
that locked pin-project-lite 0.2.16 is yanked. S8 owns refreshed lock and
fresh consumer resolution verification.

Canonical `test-fixtures/` remains intact. The packaged copies under
`crates/verovioxide/tests/fixtures` were compared with
`diff -rq test-fixtures crates/verovioxide/tests/fixtures` (equal).
S8 must repeat this comparison when either set changes and verify
packaged tests outside ancestry.

## Root delta

The original audit has 25 roots. Proposed dispositions below retain the
remaining owner and scope. CDC acceptance is pending.

| Root | 6.5 delta and next owner |
| --- | --- |
| C01 | Open. Global logging remains stock; native policy owner. |
| C02 | Open. Process locale remains stock; native policy owner. |
| C03 | Safe checked writes retained. Raw native file status remains open; native policy owner. |
| C04 | Open. C wrapper has no exception barrier; native policy/bridge owner. |
| C05 | Open. Shared Humdrum buffer remains stock; native policy owner. |
| R01 | Checked ZIP length and valid/missing-container witnesses retained. Native corrupt-input failures remain C04. |
| R03 | Checked inclusive page ranges retained with actual 6.5 pagination. |
| R05 | Open. Existing typed options remain unchanged; effective aliases and unsupported fields belong to the options slice. |
| R06 | Native scoreBased mapping and setter precedence retained, parsed XML checked. |
| R07 | Checked PNG dimensions and decoded output retained. |
| R08 | Owned strings and sentinels retained; safe MIDI routes guard unloaded scores. Default timing discrepancy P02-D01 remains open. |
| R09 | Portable c_char retained. Host executed; cross-target link evidence is attributed above. |
| R10 | Meaningful caller, font and resource tests pass. S8 retains full release test/coverage review. |
| R11 | Exact stock resources, truthful helpers and runtime raw registration delivered. S5 owns ergonomic safe registration. |
| R12 | Ordered escaped feature JSON retained with native query execution. |
| B01 | Cargo OUT_DIR and unchanged Fresh reuse retained. |
| B02 | Target C/C++ source groups, C Brotli and runtime selection updated. S8 owns target matrix. |
| B03 | Old prebuilts rejected; bundled fallback works. S8 owns matching 6.5 release artifacts and positive prebuilt contract. |
| B04 | Bounded hash-verified source download/extraction executed. S8 retains adversarial archive probes and prebuilt bounds. |
| B05 | External source/header tracking and generated OUT_DIR ownership checked. |
| B06 | Locked MSRV checks recorded below. S8 owns fresh consumer MSRV resolution. |
| B07 | Local unpacked packages, owned fixture copies and notices inspected. S8 owns unpatched resolution and package test matrix; yanked lock warning remains. |
| B08 | Obsolete font flags retired. S8 owns remaining feature and consumer matrix. |
| B09 | Release workflow and artifact selection remain with S8. No remote operation. |
| B10 | Root/sys/data docs and migration reflect 6.5 and runtime fonts. S8 owns final examples and documentation review. |

## Candidate and gate results

Source `8de13a6455ca9a04b1f8ca2a329fc4455e7e1941` on
`hardening/0.4.0`, native `7b6b58d8201a1f42245a09f20c024806bd9ae6ec`.
Both required commit trailers are present. Source and native status clean.
Build script SHA256 `6cbda6dfada623032c782877ebbc2f7feb2985412bff9964e467e41e554ddf86`.
Host source identity `2449bb147563888ed74f78dc2f782bc2db09d1d34067ba6a3947444b89a3d131`,
target aarch64-apple-darwin, ABI unguarded. Archive digests vary with
compiler/profile and output paths. Actual identity is written under Cargo
OUT_DIR. The stock data tree compared equal with `diff -rq`.

| Check | Result |
| --- | --- |
| `make help`, `make format`, scoped diff, `make lint` | Pass. Rust Clippy denies warnings. One stock C++ NULL-to-bool warning remains. |
| `RUST_TEST_THREADS=1 make test` | 498 passed, including 84 doctests. See test-final log. |
| `RUST_TEST_THREADS=1 make coverage` | 4030/4159 lines, 96.90%. Sys/native excluded. Render 95.18%, toolkit 95.59%, query 100%. |
| `cargo +1.85.0 check --workspace --locked` and `test --workspace --locked` | Both pass. See msrv-check and msrv-test logs. |
| `cargo run --locked -p verovioxide-sys --example register_fonts` | Pass, six routes and geometry checks. The first attempt compared whole SVG and failed on retained alias spelling. The corrected oracle compares path data. |
| `cargo check --locked -p verovioxide-sys --no-default-features --features prebuilt` | Expected failure, no verified 6.5 prebuilt. Invalid override and old version also fail as intended. |
| Packaged outside consumer | Executed against unpacked archives with local sibling patches. Explicit stock source and verified archive fallback each render SVG. Unchanged fallback rerun reports Fresh in 0.07s. |

Initial workspace testing exposed a stock assertion for unloaded MIDI
queries. The safe methods now check page count before calling the
stock SetMidiDoc paths, preserving the scalar zero sentinel. The raw
API retains the native preconditions. The first timing oracle also exposed
P02-D01. The explicit expandNever route preserves the positive timing
oracle without changing global defaults.

The external source probe copied stock into an isolated directory,
changed one header and rebuilt. Source identity changed from
`2449bb147563888ed74f78dc2f782bc2db09d1d34067ba6a3947444b89a3d131`
to `e3efac764a8a8de45bc2f6ef6ea376d2babec9e586491c314235811623c2d4f2`.
The next invocation was Fresh. A read-only source copy also built and
ran the packaged consumer. No modification was made to the gitlink.
The host library checks passed with no default features, with PNG,
with PNG alone, and with data defaults disabled. See the corresponding
`/private/tmp/p02-s4-*.log` files.
The sys `--features prebuilt` check also passed via bundled fallback.
