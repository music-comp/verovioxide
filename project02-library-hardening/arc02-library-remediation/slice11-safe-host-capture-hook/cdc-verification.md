# CDC verification · Slice11 · 2026-12-29

Sol independently reviewed planning c82eeeabdb7c81a9ea548454d6f7da9789182965
and support 86695068bf53dd6f4335b9f8020a0011c14b593a, whose exact parent is
852c28e1946f9695ecb5b97c023982080df40d48. **Accepted: all six rows at
support-only native-enabler scope.** Verovioxide remains ae19c51 with stock
7b6b58d. Safe Rust integration and Arc02 composition are not accepted here.

## Source, ABI and independent execution

The complete native diff is 13 additions in toolkit.h/toolkit.cpp only. One
protected virtual const/noexcept predicate defaults true. Both redirect
methods check it first, before capture-buffer inspection, allocation/logging
or stream access. Their prior true-path bodies are unchanged. The documented
stable-per-instance override avoids mismatched start/stop policy. No public
option, constructor, upstream topic or default-policy change is introduced.
The new vtable contract requires matching rebuilt headers and core.

Independently ran the checked-in build.py and verify.py from scratch in
/private/tmp/p02-cdc-s11-native.QTKWI9. The baseline is a clean Git archive of
852c28e1; only the two exact hook blobs replace it for 86695068. Separate
libraries and drivers use each revision's matching header before switching
source state. Actual CMake definitions/includes/flags include NO_RUNTIME,
NO_DARMS_SUPPORT, DEBUG, BROTLI_STATIC, RESOURCE_DIR and verovio_EXPORTS;
C++20 Debug/BUILD_AS_LIBRARY and macOS 13.3 are preserved. CMake 4.2.3 and Apple
Clang 17 on the local Apple Silicon host were used. Loaded-library paths are
asserted with dladdr. Fresh results exactly equal CC's committed results.json.
No CC binary or prior result substituted for this reproduction.

Default capture traces match exactly: the host buffer is replaced during
capture, captured text enters the native warning log and stop restores the
host. Opt-out preserves host identity during start/stop and actual public
conversion/cache-miss calls, with two observed library predicate hits each.
All host writes see the test-owned buffer, captured log is empty and normal
conversion/SVG/MIDI/timemap bytes match both defaults and raw C controls.

Actual malformed XML is independently rejected by pugixml; native conversion
returns empty and emits its diagnostic to the host without throwing. This is
not an exception witness. Separate controlled exceptions after start prove
one predicate hit without stop and two with stop during unwind; host identity
survives catch and destruction in both. Those are simulated bracket failures,
not injected engine parser exceptions. Third-party warning channel differences
are intentional under Duncan's safe-host decision.

Both revisions also freshly pass the S10 direct-C++/raw-C regression driver:
all nine normal, capped and missing-parent file families, binary MIDI/format
checks, invalid-page sentinel and MEI diagnostics, distinct Humdrum caches,
clear/drop/regeneration/filter/interleaved output and S7 timing. Default
500/1000ms, repeated 1500/2000ms, fractional timing, missing ID and reload are
retained. Normal byte digests and entire regression results match baseline.
One-byte limits/signals remain child-only. This verifies sequential composition,
not whole-engine concurrency, corpus/visual equivalence or sanitizer safety.

## Six-row walk and scope

| Row | Independent disposition |
| --- | --- |
| 01 | Done. Exact two-file, default-true const/noexcept hook and first guards verified. |
| 02 | Done. In-call identity/host markers, real conversion/cache miss, malformed input and separately labelled no-stop/unwind controls pass. |
| 03 | Done. Default capture trace and ordinary raw/direct output bytes match; opted-out musical outputs match. |
| 04 | Done. Fresh per-revision matching-header/actual-ABI builds and S7/S10 regressions pass. |
| 05 | Done. Only native support changed; safe wiring, locale, all FFI routes and producer/prebuilt identities remain S12. |
| 06 | Done. Both source trailers parse; native and planning intake were clean, develop/topic refs preserved, scoped evidence and handoff retained. |

Native clang-format22.1.8 dry-run and diff checks pass. Foreign runtimes,
external corpus and sanitizers are unrun. No Rust changed, so no unchanged
Rust Make/coverage rerun was needed. Prior 521/513/96.19% numbers remain
historical stock-hardening evidence, not evidence for integrated fork Rust.
The observed stale-header manual failure in CC's report is preserved; the
fresh reproducer compiles each baseline driver before replacing its header.

After acceptance Sofie reports support 86695068 pushed and verified, both
develop refs still 7b81177. This is attributed parent action. The immutable
fork archive SHA256 is971c3f017749583bd826d20496cc1ecf23a78bc8619faee9975ee04a5985e50a;
Sofie independently compared its extracted tree with Git archive and found no
difference. CDC performed no remote write. S12 integrates this exact source,
true safe-host behavior, complete Rust-facing exception containment and new
matching producer/prebuilt identities; no release/version/whole-arc gate closes.
