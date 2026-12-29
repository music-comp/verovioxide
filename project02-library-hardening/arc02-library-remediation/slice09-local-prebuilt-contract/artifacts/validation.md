# S9 · local prebuilt validation

## Scope and pins

Proposed source `ae19c51c44283a820a60c7e64378eb087e71624e` on
`hardening/0.4.0` follows implementation `942511a15e8a9576a106151854d80c47a0fb6cec`.
Follow-up commits document compiler prerequisites and future asset naming,
and retain optional local-only producer diagnostics. Stock native gitlink
`7b6b58d8201a1f42245a09f20c024806bd9ae6ec` remains unchanged. Crate version
is 0.3.0. No native overlay, version bump, release asset or external write.
All claims below are local and profile-specific. Independent CDC review is pending.

## Contract

Cargo JSON selects exactly one sys library package and its build-script output
from a successful build. `scripts/export-prebuilt.py` checks the build identity
and archive digest while copying to a new directory. Schema 1 separates the
fixed `libverovio.a` archive size/digest from portable identity and producer
diagnostics. Identity binds crate/engine/pin, the consumed source/header digest,
raw ABI and compat shim/build recipe hashes, target, runtime, profile,
deployment, compiler versions, effective flags and C++ ABI macros. Only
`-mno-omit-leaf-frame-pointer` is normalized as a non-ABI codegen difference.
Absolute paths do not enter portable identity. The optional `--diagnostics`
retains the original Cargo identity in an exclusive local file outside the
bundle. The diagnostic build-inputs digest was checked against the producer build hash. The manifest
contains only the producer mode/hash, with no local paths. Diagnostic overwrite
and in-bundle destinations were rejected without damaging existing files.

The caller selects an absolute trusted local `manifest.json`. The digest
checks integrity against that trust anchor and does not authenticate arbitrary
remote bytes. Manifest reads are limited to 64 KiB, archive copies to 2 GiB and
the declared length. A rejected copy removes the partial output. Explicit
invalid selection fails even with bundled enabled. No selection uses bundled
source if available, otherwise fails. Force-rebuild selects source and ignores
the manifest. Cargo still reuses unchanged outputs.

Raw links the verified core with the platform C++ runtime and needs no engine
source, headers or Rust cxx transport. Both modes probe the default C/C++
compiler versions and C++ standard headers/runtime macros. Safe use requires
matching local stock source for header verification and compiles the private
CXX transport locally. A supplied source override is checked too. The supported
prebuilt contract is host-native macOS/libc++ ABI 1 or GNU/Linux/libstdc++ C++11
ABI, with exceptions and RTTI. Unmodeled toolchain flags, runtime overrides and
cross targets fail closed. Native assertions, OOM, raw false-write status,
global logging/locale/Humdrum and default timing retain their earlier limits.

## Local artifacts and execution

On Apple ARM64, Apple clang 17.0.0 (clang-1700.6.4.2), macOS deployment 13.3,
Rust 1.85, the debug archive is 696957672 bytes,
SHA256 `bc65080b6caea4ac626f61b2151cf83d56b321252dca533f6506d23f565086a3`.
Manifest SHA256 `59b437399afbe041590f6ead271cf6cf9cfc6660e24fa05eb98a9096b85474be`.
The release workflow-equivalent archive is 43591224 bytes,
SHA256 `f3a819aacbda590226aaffe6539ab7e1cb610a76554d3c2daceef1900f8876a9`.
Manifest SHA256 `837e6ed29e17724e070ecb6f547106be374d8b154eaf4cbd5ad61bba83436fa7`.
These are local test artifacts and are not release assets. Source/header
identity `2449bb147563888ed74f78dc2f782bc2db09d1d34067ba6a3947444b89a3d131`.

A clean outside-ancestry Rust 1.85 consumer used the final packaged sys crate
and linked all 73 symbols. The raw build has no cxx dependency or engine
compilation. The safe consumer used packaged crates with local sibling patches,
compiled the bridge against verified stock headers and rendered SVG/PNG,
registered text/music fonts and checked invalid options/resources. Its 19
outputs match the independent stock C++ witness byte for byte, including
MIDI/MIDI JSON, MusicXML, category help, options, timing and queries. The source
route produced the same 19 outputs. The fixture uses seed 1357 and explicit
expandNever before loading. The default timing defect P02-D01 remains open.

The real validator rejected 13 altered portable fields, corrupted, truncated
and oversized archives, malformed JSON and an oversized manifest. No partial
archive remained. Focused Rust tests also cover naming and boundaries. A
successful Cargo rerun was Fresh. Changed manifest/archive/header and compiler
environment inputs were exercised in the same target. Bundled fallback and
force-rebuild with an invalid selected manifest built from source. Prebuilt-only
without a manifest failed explicitly.

The local workflow-equivalent producer/export and raw/safe release tests passed.
`actionlint` passed both workflows, and fixture/surface checks verified 15 stock
resource files, 72 stock exports, 73 Rust bindings and 58 bridge methods. The
manual workflow has read-only permissions and no upload or release step.
`docs/local-prebuilt.md` records future unprefixed 0.4.0 tag asset naming and
trust requirements. No remote asset was requested or assumed.

Sofie independently checked source `942511a` in an isolated snapshot. Her
Rust 1.85 release workflow ran 513 raw/safe tests and matched 19/19 C++ outputs.
The x86-64 macOS Rosetta workspace run passed 521 unique tests. ARM64 and x86-64
GNU/Linux cross builds linked the example/test executables. Linux execution and
native Intel hardware were not tested. These observations apply to the recorded
snapshot and tools, not a general platform support claim.

## Quality and packages

`make format` and diff inspection, `make lint`, `make test`,
`make coverage` and warnings-denied documentation passed. The workspace test
population is 436 runtime and 85 documentation tests, 521 unique. The output
counts one isolated child test twice. Included line coverage is 4994/5192
(96.19%), with verovioxide-sys excluded. Native C++ is outside the Rust report.
The 95% floor is enforced by the Make target. The obsolete binary, cleanup,
push/publish and destructive font-copy targets were retired. The retained
setup target uses the pinned submodule, and tracked-files prints its list.
Injected Cargo exit 37 failed build, release, test, lint, coverage, package
and dry-run targets. Injected mktemp failure stopped package and dry-run
before Cargo ran.

The three packaged source payloads match the tested source. Cargo-generated
lock/VCS metadata differs with the package commit, including sibling package
checksums. Final no-verify package hashes are
`3fde00c2589d6c5d7cf746143fbf77018299e61630ef0c8af24797a00e245073`
(safe), `f34774a72aee9eec5f0e6b8733cfe72534e36c5457c4933a7e62ec51a0497ced`
(data), and `2d14119149de5eed3d726e6e9ef4a7f6e1ac25f65bebfd49ee21db264b7b7ebf`
(sys). Real workspace package verification passed. The real workspace publish dry run
passed with warnings that all 0.3.0 versions already exist on the registry.
Cargo aborted each upload due to dry-run mode. This establishes neither
publication permission nor availability of future sibling versions. The
future release must verify the staged 0.4.0 dependency graph. Rust 1.85
workspace tests and stable all-feature tests passed with 521 unique tests each.
`make check`, `make check-all` and `make build-release` passed on the final
implementation. The final two commits only adjust documentation and exporter
diagnostics. The exported final manifest passed both release consumer suites.

## Evidence locations

Local logs are under `/private/tmp/p02-s9-*.log`. The producer JSON is
`p02-s9-workflow-v4.json`. `workflow-raw-v4` and `workflow-safe-v4` record
the local release workflow. `final-raw` and `final-safe` rerun against the
final exporter output. `external-raw-v4` records the clean packaged 1.85
symbol test. `external-safe-v4-rerun` records the safe outputs and font/error
witness. The 19 files in `/private/tmp/p02-s9-external-witness-v4` and
`/private/tmp/p02-s9-parity-source` match the independent C++ files under
`/private/tmp/verovioxide-p02-cross.PIRjQV/upstream650/cpp-witness`.

`negative-v4` records the identity and archive matrix. `fresh-v4-repeat`,
`env-CPATH`, `env-HOST_CXXFLAGS`, `invalidation-bad-v4`,
`invalidation-archive-v4`, `header-mismatch-v4` and
`source-mismatch-v4` record same-target invalidation and rejection.
`format`, `lint`, `test`, `coverage`, `doc`, `msrv`, `package` and
`publish-dry-run` record the individual gates. `check-final`,
`build-release` and `all-features` record the composite gates.
The final package source payloads were compared with the tested packages
while excluding generated Cargo.lock and VCS metadata.

## Root reconciliation

The original 25 roots remain individually accounted for. R02 is tracked under
C01 and R04 under C03. P02-D01 is additional.

| Root | Disposition and next owner |
| --- | --- |
| C01 | Open. Safe calls serialize global logging. External callers still bypass the guard. Native policy owner. R02 cross-reference. |
| C02 | Open. Safe JSON rejects locale mutation. Stock process-global locale remains held. Native policy owner. |
| C03 | Safe writes remain checked. Raw file status remains open, including MIDI JSON. Native policy owner. R04 cross-reference. |
| C04 | CXX catches ordinary C++ exceptions and poisons the handle. Raw C and native assertion/termination limits remain open. Native policy owner. |
| C05 | Shared stock Humdrum buffer remains open. Serialization cannot isolate sequential handles. Native policy owner. |
| R01 | Checked ZIP length and valid/missing-container witnesses retained. Native corrupt-input failures remain C04. |
| R03 | Checked inclusive page ranges retained with actual 6.5 pagination. |
| R05 | 34 supported typed controls verified in S5. Saved legacy keys and checked JSON retained. Broader option coverage remains incremental, with schema drift and migration checks. |
| R06 | Native scoreBased mapping and setter precedence retained, parsed XML checked. |
| R07 | Checked PNG dimensions and decoded output retained. |
| R08 | Owned results and loaded-score guards retained. Default timing discrepancy P02-D01 remains open for native policy. |
| R09 | Portable c_char retained. Sofie linked current ARM64/x86-64 Linux and executed Intel macOS under Rosetta. No Linux runtime or native Intel hardware claim. |
| R10 | Make gates and 4994/5192 included lines verified. Sys/native excluded. Native limitations remain separate. |
| R11 | Exact stock resources and notices packaged and checked. Six safe font routes and selection remain covered by S5. Runtime registration documented. |
| R12 | Ordered escaped feature JSON retained with native query execution. |
| B01 | Cargo OUT_DIR and Fresh reuse retained. Selected manifest/archive/header and compiler-environment changes invalidate the build. |
| B02 | Host-native macOS/GNU Linux prebuilt contract checks target, runtime and profile. Linux source cross links do not establish prebuilt runtime execution. |
| B03 | Local verified producer/raw and safe consumers delivered. No remote assets are assumed. Policy-dependent final assets remain held. |
| B04 | Bounded verified source fallback and explicit source retained. Local prebuilt manifest/archive bounds, integrity and rejection tested. |
| B05 | Raw ABI, shim, recipe, stock headers and compiler configuration bound to identity. Local bridge compiles against matching headers and Cargo tracks inputs. |
| B06 | Rust 1.85 locked and fresh workspace/consumer resolution checked. External consumers ran from unpacked local packages. Unpatched registry resolves published 0.3.0 only. |
| B07 | All three package source payloads inspected. Generated lock/VCS metadata and sibling checksums vary by candidate commit. Local sibling patches required. |
| B08 | Raw-only prebuilt linked 73 symbols without Rust cxx or engine compilation. Safe prebuilt uses locally compiled CXX. Explicit selection and forced source tested. |
| B09 | Legacy workflow replaced by read-only manual local producer/consumer validation. Workflow commands ran locally and actionlint passed. No dispatch or upload. Final release assets remain held. |
| B10 | User docs describe trusted local selection, compiler/header requirements, limitations and future unprefixed 0.4.0 asset naming. Native policy and release-wide review remain held. |
| P02-D01 | Default Times discrepancy remains open for S7 native policy. Explicit expandNever before loading is a verified fixture workaround. The default is unchanged. |
