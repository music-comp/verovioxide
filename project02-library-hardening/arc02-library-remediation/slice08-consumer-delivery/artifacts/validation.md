# S8a validation · independent consumer delivery

Source candidate `a58eb784078c7a4c08771202dcea07569d61fbf7` on `hardening/0.4.0`, native stock
`7b6b58d8201a1f42245a09f20c024806bd9ae6ec`. Intake `2264938`.
No native edits, version bump, tag, remote operation or publication.

## Changes and evidence

- Safe no-default all-target tests use explicit extracted resources with
  retained ownership; bundled resource lifetime is separately checked.
  `Toolkit::new()` without bundled data returns a clear initialization
  error. The explicit-resource example also supports PNG-only consumers.
- Raw no-default selects source; prebuilt-only reports unavailable pending
  S8b. Source feature tests, safe no-default/doc, bundled-data and PNG
  all-target tests passed. No test is ignored to satisfy a feature gate.
- The lock updates only yanked pin-project-lite 0.2.16 to 0.2.19. Fresh
  Rust 1.85 resolution with Cargo's incompatible-version fallback was
  checked in an isolated workspace and external consumers. Unused optional
  lock entries may declare newer MSRVs; actual selected builds passed.
- Fresh `cargo package --workspace --no-verify --locked
  --offline --target-dir /private/tmp/p02-s8-package-committed` produced
  28 safe, 36 sys and 27 data files. All source payload bytes match the
  workspace except normalized Cargo.toml and three generated metadata files.
  Bridge, compatibility and build support, notices and fixtures are included.
  The canonical fixtures are checked by `scripts/check-fixtures.sh`.
- Rust 1.85 external raw consumer has no CXX in its dependency tree and
  rendered 33,553 SVG bytes. The safe no-default+PNG consumer rendered
  SVG and 6,974 PNG bytes with explicit resources, with both local source
  override and verified downloaded source. Local sibling patches select
  these unpublished packages. Unchanged fallback repeats as Cargo Fresh in 0.07s.
  The final committed package differs from the exercised payload only in
  README, test-only error/options code, a toolkit comment and generated
  metadata. Unpatched registry resolution of =0.3.0
  selects the existing published crates, not this candidate.
- Native macOS defaults to 13.3; explicit 12.0 fails before native source
  compilation with guidance. Exact Cargo JSON output identified the
  archive whose crc.o reports LC_BUILD_VERSION minos 13.3, sdk 26.2.
  The compiler arguments contain the SDK-derived 26.2 flag followed by
  the overriding 13.3 flag. Full consumer uses MACOSX_DEPLOYMENT_TARGET=13.3.
  The final safe executable reports minos 13.3 and links libc++/libSystem
  and libiconv. Earlier macOS and other platform runtimes are untested here.
- Ordinary CI covers locked stable/1.85, feature matrix, fresh MSRV,
  examples, inventory and quality. `actionlint` and shellcheck passed
  locally. No workflow was dispatched. The legacy prebuilt workflow still
  targets 5.7 and release uploads and was held for S8b.
- Source freshness checks enforce reviewed native header/implementation
  hashes, exact bridge method inventory, raw names, stock resources and
  notice hashes even under Python -O. The check is an inventory signal;
  signature and behavioral parity require the documented review and tests.
  Documentation records 69 documented members, three environment functions,
  16 nodoc classifications and 34 typed controls. Native global state,
  raw failure and timing limitations remain open.

## Verification

| Check | Result |
| --- | --- |
| make format, git diff --check, make lint | Passed; Clippy denies warnings. |
| RUST_TEST_THREADS=1 make test | 518 unique tests, 433 runtime and 85 doctests. One isolated child repeats a test. |
| RUST_TEST_THREADS=1 make coverage | 4,994/5,192 included lines, 96.19%. Toolkit 2,927/3,050, 95.97%. Sys and native code excluded. |
| cargo +1.85.0 test --workspace --locked | Passed. |
| cargo +1.85.0 check --locked --workspace --all-targets | Passed with a fresh independently resolved lock and explicit stock source; the final test-only lint changes also passed the locked 1.85 test. |
| cargo clippy --workspace --all-targets --all-features --locked -- -D warnings | Passed after correcting five test-only lints. |
| RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps --locked | Passed. |
| cargo test --workspace --locked --all-features | Passed, 518 unique tests. |
| Feature tests and examples | Safe no-default all-targets/doc, bundled-data and PNG all-targets, raw no-default and bundled all-targets passed. MusicXML, explicit resources, all-pages and ABC examples produced nonempty SVG files. |
| Native profile | Explicit 12.0 rejection and native default 13.3 inspected. Full 1.85 consumer runs at explicit 13.3. |
| Static checks | actionlint on ci.yml, shellcheck on fixture script, fixture parity and python -O surface check passed. |

Package SHA256 values from the clean committed workspace are
`5ceed18f76eb9030f9954bd55b4c020498df90810400461538816185c2a6625c`
for safe, `dd9197fe8c9ebf97f10a0251847a8bda4470928cae51604d89270544a6872517`
for sys and `2a9c7b44ed17f4e1dc0fdf401ce8de7880816bac3ad1028378d6757c70967db2`
for data. Package metadata includes generated lock and VCS information.
The tested raw output was 33,553 SVG bytes in the final explicit-source
run. The source fallback consumer produced 6,974 PNG bytes. These byte
lengths can vary with generated SVG IDs. Stock native compilation emits
the existing NULL-to-bool warning in editortoolkit_cmn.cpp:756.

Prior cross-link evidence is recorded in S5 validation at its actual
candidate pins. No foreign runtime execution is claimed for this candidate.
The local host is arm64 macOS with Rust 1.95 and 1.85.0. CI was inspected
and exercised locally where applicable, without a remote run.

## Root reconciliation

The original 25 roots retain distinct dispositions. R02 is tracked under C01
and R04 under C03. P02-D01 is an additional discovery.

| Root | 6.5 delta and next owner |
| --- | --- |
| C01 | Open. Safe calls serialize global logging; external callers still bypass the guard. Native policy owner. R02 cross-reference. |
| C02 | Open. Safe JSON rejects locale mutation. Stock process-global locale remains held. Native policy owner. |
| C03 | Safe writes remain checked. Raw file status remains open, including MIDI JSON. Native policy owner. R04 cross-reference. |
| C04 | CXX catches ordinary C++ exceptions and poisons the handle. Raw C and native assertion/termination limits remain open. Native policy owner. |
| C05 | Shared stock Humdrum buffer remains open. Serialization cannot isolate sequential handles. Native policy owner. |
| R01 | Checked ZIP length and valid/missing-container witnesses retained. Native corrupt-input failures remain C04. |
| R03 | Checked inclusive page ranges retained with actual 6.5 pagination. |
| R05 | 34 supported typed controls verified in S5; saved legacy keys and checked JSON retained. Broader option coverage remains incremental, with schema drift and migration checks. |
| R06 | Native scoreBased mapping and setter precedence retained, parsed XML checked. |
| R07 | Checked PNG dimensions and decoded output retained. |
| R08 | Owned results and loaded-score guards retained. Default timing discrepancy P02-D01 remains open for native policy. |
| R09 | Portable c_char retained. Host executed; S4/S5 cross-target link evidence applies to the earlier recorded pins. |
| R10 | Make gates and feature/package/MSRV checks recorded above. Sys/native excluded from coverage; native limitations remain separate. |
| R11 | Exact stock resources and notices packaged and checked. Six safe font routes and selection remain covered by S5; runtime registration documented. |
| R12 | Ordered escaped feature JSON retained with native query execution. |
| B01 | Cargo OUT_DIR and unchanged Fresh reuse retained. |
| B02 | Native target-specific source selection retained. Host execution and earlier cross-link evidence apply to their recorded pins; no foreign runtime claim. |
| B03 | Open for S8b. No verified 6.5 prebuilt exists; source remains default. Matching local prebuilt identity/consumer contract and final assets remain held. |
| B04 | Bounded verified source fallback and explicit source retained; final packaged source fallback executed. S8b owns prebuilt integrity/bounds and negative cases. |
| B05 | Bridge inputs and target configuration enter the build identity and rerun tracking. Existing Cargo reuse retained. |
| B06 | Rust 1.85 locked and fresh workspace/consumer resolution checked; external consumers ran from unpacked local packages. Unpatched registry resolves published 0.3.0 only. |
| B07 | All three packages inspected byte-for-byte except Cargo-normalized/generated metadata; notices, build support, bridge and fixtures present. Fixture parity check added. Local sibling patches required. |
| B08 | Raw no-default/bundled and safe default/no-default/bundled-data/PNG explicit feature tests passed. Raw consumer has no CXX dependency. Prebuilt-only fails explicitly until S8b. |
| B09 | Ordinary CI and macOS 13.3 native/full-consumer profile verified locally. Legacy prebuilt workflow still targets 5.7 and release upload; S8b owns correction and final release composition. No dispatch. |
| B10 | Repository metadata, user docs, migration, examples, font registration and capability limits updated. Upgrade inventory checks pin headers, bridge, resources and notices. Release-wide review remains later. |
| P02-D01 | Default Times discrepancy remains open for S7 native policy. Explicit expandNever before loading is a verified fixture workaround; the default is unchanged. |
