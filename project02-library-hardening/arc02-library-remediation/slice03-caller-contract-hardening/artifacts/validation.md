# S3 validation · caller contracts

## Intake

Planning `695b5c86a38d703ad9eb0cafba23ec810790317b` on planning.
Source `hardening/0.4.0` `dc50036ee974cc348f47eebb617b58900e6bddeb`,
native `7135340c3cbcdf3980e1c11c5311dab59fc17094` (5.7.0), both clean.
Sofie owns dispatch and higher-scale composition. CC owns both indexes and
hardening build outputs for this slice. Main and archive refs are preserved.
Darwin arm64, rustc/cargo 1.95.0, Rust 1.85 installed. No VEROVIO override or
CARGO_TARGET_DIR set. Existing hardening target and native cache inspected;
reuse rather than clean. `make help` inspected.

Read root/planning/Project 02 AGENTS, governing plans/ledgers, S3 prompt and
eight-row ledger, S2 accepted roadmap and CDC verification/retrospective.
Read safe caller implementations and tests in toolkit.rs, render.rs, query.rs,
error.rs, manifest and integration tests, plus native 5.7 load/output/MEI
consumers. The target 6.5 roadmap is planning evidence only. S3 executes 5.7.
Reuse loaded collaboration, project-management, work-verification, Rust,
testing and software-design guidance. Apply US-02/03/05 to checked FFI
length and lifetimes, names-as-promises to file output and MEI, and units
guidance to the RGBA budget. Test independent effects and real failure
paths with existing native serial markers. No native or build-system edits.

The native ZIP parser may throw on arbitrary corrupt input. Use a valid ZIP
without an MXL container for a benign failure, and keep C04 open. Native raw
file methods can report success on short writes. Generate owned output before
checked Rust writes, preserving MIDI binary encoding and MEI options. Late
write errors can leave partial files. Native global state and raw IO remain
held. Check PNG numeric values before allocation or directory creation.

## Candidate and observed behavior

Source `ff76903f60121ce3a0b3b7e1e278fc80a2f66390`, native
`7135340c3cbcdf3980e1c11c5311dab59fc17094`. Source tree and submodule clean.
Paul’s `edadb30` remains an ancestor. His option implementation and test
remain intact. The sole change in options.rs is rustfmt’s formatting of his
existing test assertion, required by the current formatter.

- ZIP length is checked with `c_int::try_from` after rejecting empty input.
  Pure tests cover zero, one, INT_MAX, INT_MAX+1 and usize::MAX. The owned
  MXL fixture loads directly and through `ZipBuffer`; the valid ZIP lacking
  container metadata returns a load error. Arbitrary corrupt ZIPs can still
  throw in native code, which remains C04.
- Inclusive page ranges are validated before arithmetic, allocation or
  directory creation. SVG/PNG tests cover zero, reversed, excessive and
  u32::MAX ranges, no document, valid endpoints and preserved destinations.
  Named SVG checks page bounds and includes the native file’s XML declaration.
- All seven named file methods generate owned output and use checked Rust
  writes. MIDI is decoded to binary and checked for `MThd`. MEI save follows
  native `SaveFile` and its options. Typed and inferred routes use the same
  checks. Tests inspect real content and missing-parent/directory errors.
  The Unix subprocess sets a one-byte file-size limit only after loading,
  ignores SIGXFSZ there, and tests all named and typed/inferred writes plus
  PNG. Its LLVM profile goes to /dev/null to protect coverage files.
  The parent checks the one-byte partial files. Rust write errors can leave
  partial files. Atomic replacement, durability and close-error recovery are
  outside this contract.
- PNG validates supplied values and source dimensions, computes in f64,
  checks conversion and multiplication before allocation, and limits each
  RGBA pixmap to 268,435,456 bytes. Tests cover 8192², 8192×8193, integer
  overflow, nonfinite/negative/zero scale and dimensions, and transform
  overflow. A normal PNG is decoded and its dimensions and background checked.
- The MEI setters share one effective `scoreBased` value, with inverse
  `page_based` and last setter winning. Tests parse real XML in memory
  and from files. Page-based MEI can still contain a `score` milestone,
  so the distinguishing structures are `section` and `pages`.
- Feature options serialize ordered entries through serde. A literal JSON
  oracle checks escaping, Unicode and repeated keys. A real feature query
  also executes. The native version can ignore options, so the query result
  alone is not evidence of correct serialization.
- The 16-measure fixture uses width 1100, height 5000 and automatic breaks.
  Actual 5.7 limits 0/1/2 yielded 1/3/2 pages with systems
  [3]/[1,1,1]/[2,1]. Parsed SVG retains all 16 distinct measure IDs.
  These are 5.7 observations. Stock 6.5’s separately supplied 1/4/2 result
  must be rechecked during migration.

## Executed checks

Darwin arm64, stable Rust 1.95.0 and Rust 1.85.0. All commands used the
existing hardening target/cache without a forced clean. Build jobs were
bounded to eight. Local logs are in /private/tmp with prefix
`verovioxide-s3-`.

| Check | Result and evidence |
| --- | --- |
| `make format`, diff inspection, `git diff --check` | Pass. Only the named source, tests, manifests/lock and owned fixtures changed. |
| `make lint` | Pass on committed source, `committed-lint.log`. |
| `make test` | Pass on final candidate, 513 tests including 85 doctests, `final-test.log`. |
| `make coverage` | Pass, `final-coverage.log`. 4,012/4,153 included lines, 96.60%. render.rs 95.18%, toolkit.rs 95.58%, query.rs 100%. The Make filename exclusion removes verovioxide-sys. Native code is outside the Rust percentage. |
| `cargo +1.85.0 check --workspace --locked` | Pass, `msrv-check.log`. |
| `cargo +1.85.0 test --workspace --locked` | Pass, `msrv-test.log`. |
| `cargo check --locked -p verovioxide --lib --no-default-features` | Pass, `nodefault.log`. |
| `cargo check --locked -p verovioxide --lib --features png` and `--no-default-features --features png` | Pass, `png.log` and `nodefault-png.log`. |

The short-write subprocess and pagination witnesses were also run as focused
tests. The first MEI oracle incorrectly assumed page-based output lacks
`score`; inspecting the actual XML corrected the test to distinguish
`section` and `pages`. No test was ignored. No other platform, 6.5 runtime,
native failure barrier or packaged consumer was verified in this slice.

## Correction 1 · native path bytes

Source `ca6faa1f3373fdfd2873d3cc209fd053151e0516`, native unchanged
`7135340`. Generic MEI routes now use the shared generation and checked-write
helper directly. Named save_file retains UTF-8, NUL path and option checks.
Unix tests compare actual non-UTF8 filesystem writes with typed and inferred
MEI, SVG and PNG outputs, parse MEI options, and verify no-document sentinel
preservation and named unloaded NUL validation. Filesystem rejection must
surface as an I/O error. Both native-path tests passed on Darwin arm64.

Make format/diff, lint, test and coverage passed. Coverage measured
4,013/4,154 included lines (96.61%), excluding sys and native code.
Rust 1.85 locked workspace tests and no-default and no-default+PNG library
checks passed. Logs are /private/tmp/s3-c1-{lint,test,cov,msrv,nodefault,png}.log.
Other platforms and 6.5 remain unverified.
