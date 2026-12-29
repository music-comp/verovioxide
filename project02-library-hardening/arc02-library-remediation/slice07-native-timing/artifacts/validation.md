# Slice07 verification · proposed

## Scope and revisions

P02-D01 only. The native default detailed query looked up an object in the
layout document while calculating its times using the MIDI document. Both
bases reproduce the defect. The patch looks up the ID in the MIDI document,
after SetMidiDoc and the existing non-null assertion. No options or public
signatures change.

| Build | Base | Repair | Source and output |
| --- | --- | --- | --- |
| Supported stock 6.5 | 7b6b58d8201a1f42245a09f20c024806bd9ae6ec | 9ddc23bffd6f9ef5924e902a99bf65c21d4de22e | [base](workbench/support-base-results.json), [fixed](workbench/support-fixed-results.json) |
| Upstream develop | 7b81177915645a8fc1e95d16a323e716c81c2d06 | 11bbf635f64a4259fbe253fb6e43d15db854d46d | [base](workbench/topic-base-results.json), [fixed](workbench/topic-fixed-results.json) |

The support repair is on verovioxide-support. The other repair is on
fix/toolkit-default-times, created from upstream/develop in a separate
worktree. Each diff contains only src/toolkit.cpp, 3 insertions and
2 deletions. The branches have 146 support-only and 22 develop-only commits
before these repairs. A support-to-develop PR would include unrelated
history. The topic contains only the focused develop repair.

Both origin/develop and upstream/develop remain at the develop base.
Verovioxide hardening remains ae19c51c44283a820a60c7e64378eb087e71624e
with gitlink 7b6b58d8201a1f42245a09f20c024806bd9ae6ec. No producer,
resources, Rust code, external corpus or release state changed.

## Executed checks

[Workbench](workbench/README.md) contains the exact build/run procedure,
driver, source fixtures, candidate _midi fixture and all four JSON outputs.
The builds used matching source archives, headers, library and data for
each base. CMake generated git_commit.h only in the disposable archives.
Full native builds used CMake 4.2.3, Apple Clang 17.0.0
(clang-1700.6.4.2), C++20, Debug, BUILD_AS_LIBRARY=ON and macOS
deployment target 13.3 on Apple Silicon macOS 15.8.4. The source-only
fix was applied after each base build and the affected object and library
were rebuilt. No Verovioxide build was needed for this native-only change.

| Revision | Default second-note scalar | Detailed onset / offset ms | Quarter onset / offset / duration |
| --- | --- | --- | --- |
| 6.5 base | 500 | 0 / 0 | 0 / 0 / 0 |
| 6.5 repaired | 500 | 500 / 1000 | 1 / 2 / 1 |
| Develop base | 500 | 0 / 0 | 0 / 0 / 0 |
| Develop repaired | 500 | 500 / 1000 | 1 / 2 / 1 |

The one-measure score has two quarter notes at 120 BPM. The driver sets
resource path to the corresponding source's data directory, resets XML ID
seed to 1357 and uses native defaults unless the control explicitly sets
expandNever or expandAlways before loading. Both scalar-first and
detailed-first produce identical results. The original fixture is retained
unchanged, alongside minimal, repeat and reload fixtures. The formatted
scores use native MEI output with three-space indentation and removed
unreferenced IDs, then restore the queried ID. Reproduction was checked
again after formatting.

Each revision passed 24 asserted cases. Explicit expansion controls already
returned correct times on both bases. In the repeat control the second
occurrence target-rend2 has 1500/2000 ms and quarter fractions 3/4 under
default and always. The never control has no such ID. Timemaps have five
events under default/always and three under never. Missing IDs return
scalar 0 and an empty object. Reload tests check that the new document's
timing replaces the prior document's timing. Within each base all 24
SVG, MIDI and timemap outputs matched before/after by size and SHA256,
and scalar results matched. This is an output comparison, not visual
inspection or a full corpus run.

The related upstream issue [4551](https://github.com/rism-digital/verovio/issues/4551)
and PR [4555](https://github.com/rism-digital/verovio/pull/4555) address
GetMIDIValuesForElement timemap calculation. This patch addresses the
separate GetTimesForElement object lookup. Neither public record is a
claim that the proposed patch is accepted.

Changed-line formatting used clang-format 22.1.8. Both native commits
passed git diff --check and contain both parsed attribution trailers.
The native full test corpus, matching Python bindings and visual checks
were not run. The candidate fixture has not been added to the separate
test suite. No public filing or push was made by CC.

## Filing and remaining work

The [issue](upstream/01-bug-default-times.md) and
[PR](upstream/01-pr-default-times.md) are local drafts for operator review.
The PR draft records the observed harness information and explicitly
marks the API model version and CLA status as unavailable/unconfirmed.
Review the current develop base, issue link, attachment names, CLA
requirements and companion corpus proposal before filing. The local
support commit is not a proposed broad upstream PR.

Independent CDC review and Sofie's authorized fork push remain separate.
C03 short writes, C05 Humdrum ownership, locale/logging/exception policy,
Verovioxide integration and Arc02 composition remain open.

The checked-in workbench build script was also run end to end from fresh
archives for both bases. All four regenerated JSON files were identical
to the recorded files. Both changed-line clang-format dry runs and the
driver formatting check passed.

Driver ABI parity was checked after the initial reproduction. CMake's
macOS CXX_DEFINES includes BROTLI_STATIC, DEBUG, NO_DARMS_SUPPORT and
NO_RUNTIME. The last changes Toolkit's class layout. The driver and
reproduction commands now use those definitions. PUGIXML_CHARCONV_FLOAT
is enabled only for non-Apple CMake builds and is absent here. Both drivers
were recompiled against the matching headers, and all 96 cases and 48
before/after smoke comparisons passed again. All four JSON outputs match
the recorded files exactly.
