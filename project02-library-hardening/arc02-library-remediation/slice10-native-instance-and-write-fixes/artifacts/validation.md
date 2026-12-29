# Slice10 native verification · proposed

## Revisions and composition

| Line | Base | C05 | C03 |
| --- | --- | --- | --- |
| Support | `9ddc23bffd6f9ef5924e902a99bf65c21d4de22e` | `72bf02d8c7b1cdadca28e2684c3ec6d7518bc930` | `852c28e1946f9695ecb5b97c023982080df40d48` |
| Develop | `7b81177915645a8fc1e95d16a323e716c81c2d06` | `5355dc18a821067cecf6197445d9e1fdecf3bc96` | `d35ab706735752d88c31d4480d82bb3feacaf5ff` |

Support is the linear base → C05 → C03 chain. Develop topics each have
the pristine develop base as parent. Support C03-only restores the original
static declaration and definition on the C03 source. Develop both combines
the C03 source with the C05 header and removes the old static definition.
These are disposable build states. [Source hashes](workbench/native-states.json)
identify toolkit.cpp and toolkit.h for all eight states. All other source
inputs come from the matching base archive. The only generated source
noise is CMake's git_commit.h in each disposable archive.

Each native commit has both parsed attribution trailers. The two develop
topics contain only their own issue. Both develop refs and the accepted
timing topic remain unchanged. Verovioxide stays at
`ae19c51c44283a820a60c7e64378eb087e71624e` with stock gitlink
`7b6b58d8201a1f42245a09f20c024806bd9ae6ec`.

## Build and runtime identity

Two clean base builds used Apple Clang 17.0.0 (clang-1700.6.4.2), CMake
4.2.3, C++20, Debug, BUILD_AS_LIBRARY=ON and macOS deployment target 13.3
on Apple Silicon macOS 15.8.4. Each base build was reused for C05,
both and C03-only, rebuilding changed dependencies. Each witness was compiled
against its state's matching Toolkit header and the actual CMake CXX
definitions, includes and flags, including NO_RUNTIME, NO_DARMS_SUPPORT,
DEBUG and BROTLI_STATIC. The runner checks dladdr's loaded dylib path.
The compiler flags include RESOURCE_DIR and verovio_EXPORTS as emitted by
CMake. Runtime resource paths point at the corresponding source archive.

The [workbench](workbench/README.md) contains the sources, fixtures,
build and run procedures, [machine results](workbench/results.json) and
source hashes. The clean-archive build script completed all eight states.
The final witnesses were also compiled against those fresh builds for a
second matrix run. The source hashes agree with the first eight-state run.

## C05 observations

On each base and C03-only state, A reads B's distinct cached MEI conversion.
Creating C and clearing or dropping B can also replace A's result. The
Humdrum-to-Humdrum route reproduces the crossover. Interleaved Humdrum
file writes also contain B’s conversion on A in the base and retain the
owning conversion on fixed states. On C05 and combined
states, A and B retain their own converted strings through those operations.
Clearing regenerates each owning loaded score. A saved pointer is checked
after other handles change only on fixed states. Repeated create/drop
cycles run through both C++ and raw C. Independent loaded-score comparisons
use the musical spine because generated XML IDs can differ on reload.

This proves the tested sequential instance isolation. It does not establish
whole-engine thread safety, global log isolation or sanitizer coverage.

## C03 observations

Each family is tested through C++ and raw C in every state. Normal output
matches the corresponding in-memory API byte for byte, with MIDI base64
decoded to binary. The runner checks format markers and parses JSON. The
same-base normal output hashes match across all four states.

| Family | Base / C05 at one-byte cap | C03 / both at one-byte cap |
| --- | --- | --- |
| MEI, SVG, Humdrum, PAE | true, 1 byte | false, 1 byte |
| MIDI, MIDI JSON, timemap, expansion map | true, 1 byte | false, 1 byte |
| MusicXML | false, 1 byte | false, 1 byte |

The cap and SIGXFSZ handling apply only to the child doing the write.
Results are collected through pipes. Missing parents return false for
all fixed methods. The original MIDI path also returned true for a missing
parent. An invalid SVG page and unloaded PAE leave an existing sentinel
intact on fixed states. MEI and MusicXML unloaded controls retain their
existing failure behavior. Empty expansion-map JSON `{}` is a legitimate
successful output. The MEI open-failure and invalid-SVG diagnostics were
checked in captured stderr. Failed valid writes can leave partial files.

## Composition and limits

The matrix executes 144 normal, 144 capped and 144 missing-parent file
cases, 64 invalid/unloaded controls, 16 lifecycle runs, 16 interleaved Humdrum
file-output runs and 8 timing runs.
The timing runs cover default repeated-note queries, missing IDs and reload.
Support retains 500/1000 and 1500/2000 ms and the expected quarter fractions.
Develop retains its original default detailed-query defect. SVG, MIDI and
timemap smoke outputs match within each base. These comparisons do not
constitute visual review.

Changed hand-written native files and the witness were checked with
clang-format 22.1.8. Native diff checks passed. The full external corpus,
matching Python bindings, other platforms and sanitizers were not run.
No vendor, generated, external-corpus, global-policy or Verovioxide
source changes were made. Public drafts remain local for operator review.
