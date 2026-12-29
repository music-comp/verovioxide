# CC implementation · Arc02 Slice03 · caller-contract hardening

Luna (approved Luna 6 High), implement this independent caller increment and
return to Sol (approved Sol 6.1 High) for review; Sofie dispatches and owns
higher-scale composition. **Sofie's sequencing** under Duncan's existing full
Project 02 authority puts this before migration. No new approval gate applies
to these ready fixes. No agents, bridge/engine/C++/sys change, private patch,
resource or feature migration, licence change, unsupported-field removal,
release/tag/push/merge/publication or external mutation.

Prompt relative to project02: `arc02-library-remediation/slice03-caller-contract-hardening/cc-prompt.md`.
Receive source+planning mutation/index ownership explicitly from Sofie. Confirm
planning HEAD and source `.worktrees/hardening`, `hardening/0.4.0`,
**dc50036ee974cc348f47eebb617b58900e6bddeb**, native 5.7.0
**7135340c3cbcdf3980e1c11c5311dab59fc17094** clean. Preserve ignored outputs,
main checkout, Paul's original ancestry/control and archive/project02-s1-5.7.0.
Stock 6.5 is the later target; this slice runs 5.7 and carries its regressions
forward. Do not claim 6.5 execution or fix held global/locale/exception/raw IO.

**Binding:** preserve public signatures, valid outputs, legacy getters/sentinels
and supported behavior while correcting invalid requests and false file success.
Use existing Error variants. **Recommended:** share small private checked
length/range/output/dimension helpers, use native in-memory output then standard
checked Rust writes. Alternative private mechanics may preserve the same contract
and must be explained. **Local discretion:** helper/test organization.
**Held:** bridge choice, native policy, new 6.5 API/removed-option/font design.
They are not dependencies of this caller slice.

## Reading and intake

Skills root `/Users/oubiwann/Library/Application Support/ChatGPT-Profiles/personal/codex-home/skills`.
Reuse loaded reliable material; recover missing source in bounded full reads.
Read root/planning/Project 02 AGENTS; current project/arc/slice plans+ledgers;
accepted S2 roadmap and CDC verification/retro; source README, safe manifest,
all affected production methods/tests and their native consumers. Use current
collaboration/project-management/work-verification, Rust anti-patterns/core,
09-unsafe-ffi US-02/03/05, applicable checked-conversion/error/ownership guides,
Cargo dependency/feature guidance and testing 01–03. Apply software-design
names-as-promises and units/valid-model guidance: validate before FFI/side effects,
owned bytes preserve format, independent expected values and real failure paths.
Use prior prompt-authoring/row-close rules. No C++ code is assigned.
Record concise source-cited intake, path/readback, actual pin/runtime/target and
output ownership in `artifacts/validation.md` before edits. No separate receipt.

## Concrete recipe and independent oracles

1. **R01 ZIP.** `toolkit.rs::load_zip_data_buffer` currently casts len to c_int.
   Check `c_int::try_from` before native call, with LoadError on overflow and
   accurate safety comment. Pure helper tests at 0/INT_MAX/INT_MAX+1 avoid giant
   allocations; reject empty buffers before native parsing. Exercise direct and
   LoadSource byte routes using a small MXL
   archive built from existing user-owned MusicXML+container metadata; a structurally
   valid ZIP without the MXL container gives a benign LoadError. Arbitrary corrupt
   ZIP can throw uncaught native "bad zip" (filereader.cpp:81, zip_file.hpp:9848);
   that remains C04, not a parser/engine rewrite here. Do not claim that R01
   fixes exception containment. Preserve bytes for duration of call.
2. **R03 ranges.** `SvgPages` and `PngPages` subtract unsigned bounds and file
   variants mkdir before validation. Validate loaded count, 1<=start<=end<=count
   and checked count before reserve/loop/mkdir/writes; cover all-pages too.
   Existing single-page checks must protect named SVG file output too, including
   u32::MAX. Invalid requests preserve sentinel destinations and absent dirs.
   Preserve inclusive endpoints, page-NNN names/declaration flags and valid
   empty-free outputs. No memory/file range panic or wrapped reservation.
3. **C03 safe outputs.** Seven named Toolkit file methods currently trust native
   true after failed writes. Generate owned output before touching destinations,
   then use checked Rust writes, including typed/inferred forwarding routes.
   Preserve legacy UTF8/NUL validation on named paths/options. Keep SVG named
   file's XML declaration and typed builder's explicit choice; SaveFile is
   actually MEI-only in native, so use GetMEI(options) and correct affected docs.
   MIDI in-memory is Base64: decode to binary (base64 0.22.1 is already resolved,
   MSRV 1.48) and assert MThd/file structure, never write Base64 to .mid. Use actual
   PAE/JSON/MEI output, reject empty/failed generation and no-document where the
   file contract requires it. Humdrum conversion can be valid with zero document
   pages: use owned get_humdrum, reject uninitialized empty/[empty] file result,
   retain successful conversion output. Do not change legacy in-memory sentinels.
   Test every named family and affected generic route with real content, missing
   parent/directory errors and a Unix child-only one-byte RLIMIT_FSIZE control
   (ignore SIGXFSZ only in child after loading/resources). Parent controls stay
   untouched; isolate coverage output from capped files. A small libc test-only
   dependency is acceptable if needed. No fake writer substitutes for real file
   evidence. Standard Rust checked-write semantics suffice; no atomic replacement,
   guaranteed durability/close-error recovery or native fix is claimed. Late OS
   errors may leave partial files; document this. Raw C03 remains S7.
4. **R07 PNG.** Make dimension calculation fallible before Pixmap::new. Reject
   nonpositive/nonfinite source/scale, zero supplied dimensions, rounded overflow
   and checked width*height*4>268435456 bytes (256 MiB, 67108864 RGBA pixels).
   Keep scale priority, proportional width/height and fit-within-box behavior for
   valid input; use sufficient precision before checked conversion. Validate
   invalid supplied numeric values before file effects, keep per-image budget
   distinct from total memory. Pure tests exact 8192² and 8192x8193, NaN,+/-inf,
   negative/zero/huge scale and overflow must not allocate big images. Decode
   normal PNG dimensions/background pixels; cover memory and file/range routes.
5. **R06 MEI.** Keep page_based(bool)/scorebased_mei(bool), store one effective
   score_based option: page_based(v)=>!v, scorebased_mei(v)=>v, last setter wins.
   Emit native `scoreBased`, not pageBasedMei/scoreBasedMei; retain removeIds and
   defaults. Parse actual XML for score/section vs pages/page/system for both
   true/false and both setter orders, retain note/measure content and file parity.
   roxmltree 0.20 is already resolved, MSRV 1.60; a focused dev dependency is fine.
6. **R12 feature JSON.** FeaturesOptionsBuilder owns ordered key/value pairs.
   Serialize using serde rather than interpolation, preserving insertion and
   duplicate-key semantics (a sorted/deduplicating Map changes the contract).
   A SerializeMap over entries is suitable. Test quotes, backslashes, controls,
   Unicode and duplicate ordering; independently parse values and execute a
   real query. Current native feature extraction ignores options, so equality
   of native features alone cannot prove escaping. Keep ID/NUL/sentinel APIs.
7. **Paul and preservation.** Stock 5.7 options.cpp1525–1527 already has
   systemMaxPerPage 0..24. Add a reusable simple 16-measure unique-ID fixture,
   derived from query-ids.mei; width 1100, height 5000, breaks auto. Parse SVG systems
   and measures, assert limit 1 gives exactly one system per page, limit 2 at most
   two, all 16 measure IDs survive. Sofie's 6.5 stock witness gives 0/1/2=>1/4/2
   pages, [4]/[1,1,1,1]/[2,2] systems. Verify current-engine observations honestly
   rather than forcing foreign metrics. Keep this fixture/check for 6.5 migration,
   Paul's original test and contribution. Preserve all useful existing tests and
   serial native markers. A shared OnceLock<TempDir> test resource fixture with
   with_resource_path may reduce repeated extraction for unrelated tests; retain
   direct new()/independent extraction/resource tests and actual coverage. No
   production resource/lifecycle policy change is delegated.

## Paths, gates and return

Allowed source: safe `src/{toolkit.rs,render.rs,query.rs,error.rs}` (error docs/
existing variants only), safe Cargo.toml plus Cargo.lock for minimal Base64/XML/
Unix-test deps; existing integration tests or focused caller test module; owned
fixtures under test-fixtures/{mei,musicxml}; root README and affected safe API
examples/docs only. Do not alter options.rs production/Paul's commit, sys build,
Make coverage selection, native submodule/data or unrelated features/licences.
No test ignore/gate hiding. Keep all changes scoped to this result.

Start make help, inspect cache/native override/output roots. Run make format and
inspect diff, make lint, make test, make coverage. Establish >=95% actual included
line count (historical S1 report 3850/4046, 95.16%; rederive this candidate);
report population/module gaps/sys+native
exclusions. Execute locked 1.85 workspace check/test and affected library checks
without default features and with PNG (existing all-target/no-default issue is
B08, not silently fixed here). Preserve S1 build reuse; no forced native clean.
Use real fixtures/content and isolated failure evidence, no new validator tool
product or unrelated sanitiser campaign. Record not-run platform limits plainly.

Commit source paths explicitly with both AGENTS trailers, then planning
slice-plan/ledger/closing-report/artifacts/validation.md and factual governing
links/status separately. Preserve issued prompts and prior evidence. Return
exact source/native/planning pins, all eight proposed row dispositions, checks/
coverage and remaining raw/native/6.5 owners, then release ownership through
Sofie. CDC independently verifies and writes retrospective. Five corrections
maximum; no publication or next migration dispatch.
