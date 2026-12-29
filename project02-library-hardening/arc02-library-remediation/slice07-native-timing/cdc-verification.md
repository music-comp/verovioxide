# CDC verification · Slice07 · 2026-12-29

Sol independently reviewed support9ddc23bffd6f9ef5924e902a99bf65c21d4de22e,
topic11bbf635f64a4259fbe253fb6e43d15db854d46d and proposed planning
9c5cd227ade79019a84cc7cbb588400d90baafb8, against the preserved assignment.
**Accepted: all six rows, native timing scope.** D01 is repaired on these
fork/topic commits; Verovioxide ae19c51 still uses stock7b6b58d and has not
integrated the repair. No whole Arc02 or release acceptance.

## Independent checks

Verified each parent exactly: support parent7b6b58d8201a1f42245a09f20c024806bd9ae6ec,
topic parent7b81177915645a8fc1e95d16a323e716c81c2d06. Each native diff changes
only src/toolkit.cpp, three insertions/two deletions, with identical patches.
SetMidiDoc owns/prepares the timing document; the detailed lookup now follows
the scalar/MIDI query's actual document rather than m_doc. The moved existing
assertion does not change public signatures/options/defaults. Both source
trailers parse contiguously. Both develop refs are unchanged.

Independently ran the archived build.sh end to end into
/private/tmp/p02-cdc-s7-native.hjjOud/build. Two clean CMake base builds and
two changed-object/library rebuilds produced four matching source/header/data/
library states. Each passed24 asserted cases:96 total. Within each base all24
smoke tuples (SVG/MIDI/timemap lengths+SHA256 and scalar) match before/after.
All four JSON files match the checked-in evidence exactly.

Then independently compiled both direct drivers using the complete actual
CMake CXX_DEFINES, CXX_INCLUDES and CXX_FLAGS from flags.make, including
BROTLI_STATIC, DEBUG, NO_DARMS_SUPPORT, NO_RUNTIME, RESOURCE_DIR and
verovio_EXPORTS. Preprocessor receipts also confirm libc++ ABI1 and deployment
macro130300. NO_RUNTIME affects Toolkit layout and cannot be omitted merely
because the executable links. Actual receipts/compile logs:
 /private/tmp/p02-cdc-s7-native.hjjOud/actual-abi-flags.json.
Reran the same96 cases with these drivers into actual-abi-results; every JSON
again exactly equals committed evidence. DYLD_PRINT_LIBRARIES observations
confirm the intended four saved dylib paths. These are96 repeated case identities,
not192 unique tests.

Both native parents give default scalar500ms but detailed0/0 and zero fractions.
Both repairs give500/1000ms and quarter onset1/offset2/duration1. The repeated
target-rend2 is1500/2000ms and3/4 quarters; it remains absent under never.
Both query orders agree, explicit expansion controls retain prior behavior,
missing IDs retain0/{} and reload replaces the prior timing state. The expanded
ID now has a meaningful detailed response under default, consistent with the
existing scalar route. No production expandNever was introduced.

Builds used local CMake4.2.3/Apple Clang17, Debug, C++20, mac13.3, four workers.
Clang-format22.1.8 changed-line checks and native diff checks independently pass.
Original/minimized/repeat/reload/corpus-candidate MEI and driver/commands were
read. Full external corpus, matching Python suite, visual review and foreign
runtime execution remain unrun. Byte-identical SVG/MIDI/timemap smoke is the
bounded non-timing regression evidence, not visual/general-engine certification.
No generated or vendor source entered either commit.

## Drafts and six-row disposition

The issue separates this lookup from4551/4555 and includes valid minimal MEI,
direct C++ commands with matching CMake macros and actual expected/observed JSON.
The PR uses the fork template and correct rendering/playback stage, both pins,
repeat/order/reload evidence and unchanged smoke. Both are local drafts.
Model/API version availability, observed CLI0.171.0/MCP use and unconfirmed CLA
are disclosed. Before filing, Duncan/Sofie must review current base, issue link,
attachments, available model metadata and CLA/corpus status; no agreement is
invented or signed here. A source fix below20 lines is not proof of a signed CLA.

| Row | Disposition |
| --- | --- |
| 01 | Done. Exact parents, one-file equivalent patches, isolated topic and unchanged develop/Verovioxide refs verified. |
| 02 | Done. Actual timing-document source ownership and default repair checked; signatures/defaults/sentinels preserved. |
| 03 | Done. Four independent builds/states and96 cases, plus actual-macro replay, query orders/repeat/reload/missing-ID controls executed. |
| 04 | Done. Complete minimal evidence/formatting and48 before/after smoke tuples checked; unrun corpus/Python/visual limits explicit. |
| 05 | Done at local-draft scope. Required template, stage, minimal evidence, related-work distinction and disclosure/CLA notes verified; public review remains. |
| 06 | Done. Six rows, original evidence and scoped commits/trailers preserved; other roots/integration/composition remain open. |

Sofie subsequently reports an authorized atomic push of accepted support9ddc23b
and topic11bbf635, remote heads confirmed and both develop refs still7b81177.
This is attributed parent action, not a CC/CDC push. No issue/PR filing or other
external write is reported.

Next local native work is C05 and C03 as independent focused topics/support
commits, with individual and combined verification. Duncan's new safe-host
stderr/locale and FFI exception decision is recorded in the living roadmap for
later binding-local integration; it does not broaden those native bug topics.
Verovioxide integration, actual native/header/prebuilt identities, final tests,
Arc02 composition and release remain open.
