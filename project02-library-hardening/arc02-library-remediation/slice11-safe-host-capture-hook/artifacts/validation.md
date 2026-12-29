# Slice11 native capture verification · proposed

## Source and ABI

Support base `852c28e1946f9695ecb5b97c023982080df40d48` and repair
`86695068bf53dd6f4335b9f8020a0011c14b593a`. Only
`include/vrv/toolkit.h` and `src/toolkit.cpp` change. One protected
`const noexcept` virtual predicate returns true by default. Both redirect
methods return immediately when it is false, before examining capture
state, logging or accessing the stream buffer. The existing true-path
bodies are unchanged. The override must remain stable for the instance.

This adds a virtual C++ contract. A matching header, library and compiler
configuration are required even if object size is unchanged. No binary
compatibility with prior builds is claimed. No constructor, option, global
flag, locale or exception policy changed.

## Build identity

The reused S10 build finished in C03-only state. We restored toolkit.cpp
and toolkit.h from the exact support base and checked all 1,241 tracked
blobs against its Git tree. All matched before the baseline build.
The two changed files were then replaced with the hook sources and the
native library rebuilt. Baseline and fixed libraries were saved separately.
The build used CMake 4.2.3, Apple Clang 17.0.0
(clang-1700.6.4.2), C++20, Debug, BUILD_AS_LIBRARY=ON and macOS
deployment target 13.3 on Apple Silicon macOS 15.8.4.

Both driver builds used the actual CMake CXX_DEFINES, CXX_INCLUDES and
CXX_FLAGS, including NO_RUNTIME, NO_DARMS_SUPPORT, DEBUG and
BROTLI_STATIC. Each used the matching Toolkit header. The runner checked
`dladdr` against the selected library. The [clean build script](workbench/build.py)
recreates both revisions from archives in a new directory and keeps
generated git_commit.h in the disposable source. See the
[workbench](workbench/README.md) and [results](workbench/results.json).

## Capture observations

| Check | Base and fixed default | Fixed opt-out |
| --- | --- | --- |
| Start / stop | Host buffer replaced during capture, restored after stop | Host identity intact during both calls |
| Marker | Captured in native warning log | Written to host, capture log empty |
| Public conversion and cache miss | Normal output, raw C agrees | Two predicate hits per operation, same output |
| Real invalid MEI conversion | Not used as a throwing control | Empty result, two predicate hits, diagnostic reaches host |
| Simulated failure after Start | No unsafe baseline test | Host survives no-Stop path and unwind-Stop path |

The test subclass always returns false. Its predicate records entry counts
and host identity. Host writes during the actual conversion are observed
by a test-owned stream buffer. The no-Stop failure has one predicate hit
and the unwind-Stop failure has two. Both retain the host buffer through
catch and object destruction. The malformed XML is rejected by pugixml in a separate parse check.
The real native conversion then returns an empty result without a C++ throw. Third-party diagnostic text can reach host stderr
on opt-out. This is intentional.

The default baseline and fixed traces match exactly. Raw C conversion and
SVG, MIDI and timemap output agree across revisions and with the opt-out
route. MEI-to-Humdrum conversion and cache-miss output were compared
byte for byte. The test observes C++ stream-buffer identity, not all
possible process-level stderr writes.

## Existing native repairs

The matching S10 driver passed on both revisions for C++ and raw C.
It checks per-handle Humdrum retention, clear/drop and filtering,
interleaved Humdrum file writes, all nine normal output bytes, one-byte
limited writes, missing parents and invalid SVG sentinel preservation
with diagnostics. The S7 default timing check retains 500/1000 and
1500/2000 ms, quarter fractions, missing ID and reload. SVG, MIDI and
timemap smoke outputs match. File limits are child-only.

Changed native lines and the standalone probe were checked with
clang-format 22.1.8. The external corpus, visual review, sanitizers,
other platforms and whole-engine concurrency were not run. No Rust,
producer, prebuilt, resource, vendor or locale changes were made. Safe
Rust does not yet select this hook. S12 owns that wiring, stream-guard
removal, locale verification, raw exception containment and coherent
native identities.

The clean-archive build and final verification both passed. The final
results were identical to the reused-build results. During an extra
manual probe recompilation, the clean baseline driver was accidentally
compiled with the fixed header and aborted. Recompiling with the exact
baseline header resolved it. The build script compiles each driver
before switching the source to the next revision.
