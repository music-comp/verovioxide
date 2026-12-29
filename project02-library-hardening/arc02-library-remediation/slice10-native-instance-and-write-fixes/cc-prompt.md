# CC assignment · two independent native fixes, shared build setup

Luna, fix C05 Humdrum instance ownership and C03 short-write reporting after
Sofie hands over native/planning/index/build ownership. Read
[plan](slice-plan.md)/[eight rows](ledger.md), S7 independent verification and
actual fork AGENTS/CONTRIBUTING/PR template. Sol reviews; no self-acceptance.

Support .worktrees/verovio-support starts9ddc23bffd6f9ef5924e902a99bf65c21d4de22e.
Both develop refs stay7b81177915645a8fc1e95d16a323e716c81c2d06. Preserve the
accepted timing topic11bbf635 and support timing behavior. Create two separate
local develop-based topic/worktrees, e.g. fix/humdrum-instance-buffer and
fix/checked-output-writes in distinct .worktrees directories. Check collisions;
do not reset another branch. Support gets two separate scoped commits, C05
and C03, never one combined issue commit. Each develop topic contains only its
own fix, not timing, support history or the other topic.

**C05**
Make native Humdrum buffer ownership per Toolkit, covering initialization,
conversion/set, get, clear and destruction. Keep public names/signatures,
normal output and returned pointer/copy lifetimes; avoid broad storage/API
redesign. The existing static pointer and constructor/destructor affect other
handles. Minimal tests must reproduce sequential crossover and prove the fix:
A and B retain distinct cached conversions; creating C or clearing/dropping B
does not erase A. Use distinct loaded-score content versus cached conversion
content so regeneration cannot masquerade as retained ownership. Check explicit
clear regenerates only the owning loaded score, repeated create/drop and real
conversion routes. Never dereference a pointer after its own handle mutation/
destruction. Preserve allocation/cleanup correctness and prove each driver
uses the changed Toolkit layout. Do not claim global logging/whole-engine
thread safety from sequential buffer isolation.

**C03**
Repair the existing nine file families: MEI SaveFile, SVG, Humdrum, PAE, MIDI,
MIDI JSON, timemap, expansion map and MusicXML. Generate/validate before opening
when generation can fail; invalid SVG pages and empty failures must not truncate
an existing sentinel. Preserve valid native output and legitimate empty JSON
semantics, not blanket string blacklists. Report actual open/write/flush/close
status. MIDIBuilder::Write(std::ostream&) exists on both bases: use a binary
ofstream plus builder.Write(stream), checked flush and close. MidiFile's path
write or bool alone is insufficient. Do not modify external/midifile or other
vendor code. MusicXML already reports limited-write failure; preserve that.
Failed valid writes may leave partial files; atomic rollback is not required.

Use direct C++ and raw C witnesses where applicable, known valid score/data,
actual normal file bytes/format oracles, missing parent, invalid request and
controlled partial writes. Apply RLIMIT_FSIZE/SIGXFSZ changes only in a child;
parent limits/logs remain intact. Return results through a pipe/exit status so
the output cap cannot corrupt the evidence log. Prove all nine normal exports
succeed and all nine report the one-byte cap correctly, with the existing
MusicXML control. Include forced/real stream failure after opening, not just
an unopenable path. Do not weaken assertions to accept true on truncation.

**Individual and combined proof**
Use two valid native build roots for support and develop, reusing unaffected
objects. For each base execute baseline, C05-only, C03-only and both states.
Support composition includes the accepted D01 fix. C03-only support can be a
disposable base plus only the C03 commit patch; no third permanent upstream PR
is needed. The two develop topics stay independent; their combined state is
disposable verification only. Record exact commits/patches/hashes defining every
state. At minimum reproduce each bug on its real parent, prove each isolated
fix and test both together. No inference from isolated passes.

C05 changes private C++ layout: compile each driver with that state's matching
headers/library and the actual CMake CXX_DEFINES/INCLUDES/FLAGS, especially
NO_RUNTIME, rather than guessed flags. S7 provides the extraction example.
Observe the loaded library path where possible. CMake source is cmake/, C++20,
BUILD_AS_LIBRARY=ON, measured mac13.3 profile, modest parallelism. Keep generated
git_commit.h in disposable sources; never commit noise. Preserve source/data/
ABI identities. Re-run default/repeat/reload D01 controls on support; upstream
topics deliberately retain their base D01 behavior, so use unchanged baseline
expectations there rather than demanding an unassigned timing fix. Check normal
SVG/MIDI/timemap and C05/C03 interaction (especially Humdrum file output).

Use clang-format22.1.8 from
/private/tmp/verovioxide-p02-cross.PIRjQV/clangfmt22/clang_format/data/bin/clang-format
on changed hand-written lines/files only. No generated/vendor reformatting.
No Verovioxide Rust/producer/submodule change or redundant full Rust rebuild.

Store focused fixtures/drivers/commands/results under artifacts/workbench and
two separate issue/PR draft pairs under artifacts/upstream. Follow the actual
PR template, correct stage and minimal before/after examples. Describe the
sequential ownership defect separately from concurrent-instance reports; describe
raw writer success flags and partial files separately from output validity.
Both develop topics start on the pristine base and need actual witnesses.
Record factual AI model/harness/MCP and CLA information as in S7, no invented
agreement/version or issue numbers. Keep public/corpus drafts local for Duncan.
When public filing is later considered, note maintainers discourage more than
two open PRs from one user; do not open anything in this assignment.

Duncan's later-integration decision is: keep host stderr and locale intact in
safe Rust, document unsafe raw controls and contain C++ exceptions at FFI.
Some third-party warnings may remain stderr. This is not an instruction to
change upstream logging/locale/exception policy in these bug fixes. Do not
bundle C01/C02/C04 or a new binding error channel into this slice.

CC makes local commits only. Sofie owns already-authorized tested fork pushes
after independent acceptance. No push, public message, workflow trigger,
external corpus/vendor change, develop/timing ref modification, Verovioxide
integration, version bump, asset/tag/merge/publication or Arc02 acceptance.

Write artifacts/validation.md and closing-report.md with all state/commit/build
mapping, individual/composition results and honest corpus/platform/sanitizer
limits. Propose all eight rows; preserve S7 and this prompt. Commit native fixes
separately by issue and branch, planning evidence separately, both contiguous
trailers on every assistant commit and verify both parse. Return exact support
commit chain, two topic heads, planning pin/status/ownership through Sofie for
independent review.
