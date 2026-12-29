# CDC verification · Slice10 · 2026-12-29

Sol independently reviewed planning 0b36dd4850e80b5c045f02ba929c8671c6f59788,
support 9ddc23b→72bf02d8c7b1cdadca28e2684c3ec6d7518bc930→
852c28e1946f9695ecb5b97c023982080df40d48 and isolated topics
5355dc18a821067cecf6197445d9e1fdecf3bc96/d35ab706735752d88c31d4480d82bb3feacaf5ff.
**Accepted: all eight rows at native C05/C03 scope.** Verovioxide remains
ae19c51/native 7b6b58d; its integration has not happened. No Arc02 acceptance.

## Independent source and state checks

Exact support parents are9ddc23b and72bf02d8; each topic's sole parent is
7b81177915645a8fc1e95d16a323e716c81c2d06. C05 changes only toolkit.h/
toolkit.cpp, replacing the static pointer with an instance member and removing
the global definition while retaining existing initialize/free/clear behavior.
C03 changes only toolkit.cpp. Its helper checks write, flush and close;
MIDI uses binary ostream plus builder.Write(stream); SVG validates after
font-layout refresh before opening; MusicXML's correct path is unchanged.
Normal formats and meaningful diagnostic paths remain intact. No vendor,
global-policy, C-wrapper API or Verovioxide source was changed.

The synthetic states were checked independently of CC's static-pointer string
replacement. Stock/develop Toolkit source is identical before the timing fix.
Applying the isolated timing patch to develop C03 derives support C03-only;
reversing it from support composition derives develop composition. Both exact
SHA256 values match the proposed native-states.json. This proof is at
/private/tmp/p02-cdc-s10-composition-w35hpduv. All other states map directly to
the named commits; header identities match their own C05 status.

## Fresh eight-state execution

Independently ran the checked-in build.py and run.py from scratch into
/private/tmp/p02-cdc-s10-native.kzmJac. Two clean base builds and incremental
state rebuilds produced all eight libraries and separate witnesses. Results
and the source-state manifest exactly equal the committed machine evidence.
No old CC binary or result was substituted for this execution.

Each driver used its actual state header and complete CMake CXX definitions,
includes and flags. NO_RUNTIME, NO_DARMS_SUPPORT, DEBUG, BROTLI_STATIC,
RESOURCE_DIR and verovio_EXPORTS were verified in actual flags.make. The
runner's dladdr assertion confirmed every loaded state library. C05 changes
class layout, so no shared old-layout witness was used.

Both bases reproduce C05 loss on base/C03-only and retain distinct caches on
C05/both. Create/convert/get/clear/drop, saved-pointer fixed-only checks,
loaded-versus-converted content and repeated construction run through C++ and
raw C. The raw clear control reloads because there is no separate C clear
export; C++ calls ClearHumdrumBuffer directly. No baseline freed pointer is
dereferenced. Interleaved Humdrum file output independently exposes/fixes the
same ownership error. This establishes sequential instance isolation, not
whole-engine concurrency.

All144 normal,144 capped and144 missing-parent file cases pass expected
oracles through both APIs. Base/C05-only falsely report eight capped successes;
C03/both report zero; MusicXML remains correctly false throughout. Valid bytes
match the memory route and all four states within each base, with binary MIDI
decode, JSON parse and format markers. All64 invalid/unloaded controls,16
lifecycle runs,16 interaction runs and8 timing runs pass. Support retains
D01 timing/fractions/reload, while independent develop topics retain their
original default detailed-timing defect. SVG/MIDI/timemap smoke stays unchanged.

Six supplementary C++/raw cases at diagnostics.json retain actual MEI error and
invalid-SVG warning text, preserve the invalid-page sentinel and report capped
failure. Parent RLIMIT_FSIZE was measured before/after and remains unchanged;
caps/signals apply only to the subprocess performing the write. Failed valid
writes can leave partial files; atomic replacement is not promised.

Changed-line clang-format22.1.8 checks pass on native files. The workbench
witness passes with the explicitly selected native .clang-format; a default
planning-directory style is not the relevant configuration. Diff checks pass.
Full external corpus, matching Python, foreign runtimes and sanitizers remain
unrun; no visual equivalence or native-wide safety claim follows.

## Eight-row walk and drafts

| Row | Disposition |
| --- | --- |
| 01 | Done. Exact chain/two pristine-develop parents and scoped independent diffs verified; both trailers parse on all four commits. |
| 02 | Done. Actual direct/raw lifecycle/cache/filter/regeneration/pointer oracles pass only on C05-fixed states, including independent C05. |
| 03 | Done. Nine normal/cap/missing families, sentinels/unloaded output, binary MIDI and preserved MusicXML control pass only with the write fix. |
| 04 | Done. All eight states freshly built/executed; source composition independently derived and hashes/results exactly match. |
| 05 | Done. Per-state actual CMake ABI flags/current header and loaded library verified; no stale-layout witness. |
| 06 | Done at local-draft scope. Two separate issues/PRs use actual template, correct non-import stages, minimal examples/commands/pins and truthful AI/CLA/corpus notes. |
| 07 | Done. Normal byte/format/diagnostic and timing regression controls pass, scope leaves vendor/global/default policies unchanged and limits explicit. |
| 08 | Done. Eight rows, clean scoped source/refs, preserved evidence and exact handoff; integration/parent composition remain later. |

Drafts remain for Duncan review: recheck current base/attachments/CLA and
public links before filing. The write fix exceeds the small-change line count;
the draft correctly does not assert a CLA exemption. The Humdrum draft's saved
pointer claim is scoped to an unchanged owning handle. No public filing is
performed by CC/CDC.

After CDC acceptance Sofie reports an authorized atomic push of support 852c28e1
and topics 5355dc18/d35ab706, remote heads confirmed, both develop refs still
7b81177. This is attributed parent action. No other external write is reported.

Next S11 is a support-only safe-host capture opt-out with defaults preserved.
S12 later wires the chosen safe stderr/locale/FFI behavior and coherent fork/
header/producer/prebuilt provenance into Verovioxide. No upstream-policy
rewrite, source integration, asset/version change or release is accepted here.
