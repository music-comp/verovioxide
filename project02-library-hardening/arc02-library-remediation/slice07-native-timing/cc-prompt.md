# CC assignment · one native timing fix (P02-D01)

Luna, implement this single focused native fix after Sofie hands over code/
build ownership. Sol independently reviews your result. Read the
[plan](slice-plan.md)/[six rows](ledger.md), current living-roadmap fork decision
and local fork AGENTS.md, .github/CONTRIBUTING.md and PR template. Continue
using C++/testing/review/contribution skills. No unrelated native hardening.

Pins and worktrees:
- .worktrees/verovio-support: verovioxide-support at exact6.5
  7b6b58d8201a1f42245a09f20c024806bd9ae6ec. Local support commits are allowed.
- origin/develop and upstream/develop:
  7b81177915645a8fc1e95d16a323e716c81c2d06. Preserve both refs.
- Create your isolated local topic branch/worktree from that upstream/develop,
  e.g. fix/toolkit-default-times at .worktrees/verovio-timing-topic. Check for
  collisions; never reset another branch/worktree. Do not switch/commit develop.
  The histories diverge22 develop-only/146 support-only; upstream draft must
  describe only the focused topic diff, not a PR from the support branch.
- Verovioxide remains ae19c51, its submodule remains7b6b58d and producer/data/
  sys/CXX/packages remain unchanged. Planning intakea36f85b plus this packet;
  historical planning pins map through artifacts/planning-pin-map.md.

1. Reproduce with a minimal valid complete MEI and direct C++ Toolkit driver.
   P02-D01: stock default loading of query-ids.mei yields scalar
   GetTimeForElement(p02-d)=500ms but detailed timestamps0/0 for the same note;
   expected onset/end500/1000ms at120BPM. The current GetTimesForElement finds
   its element in m_doc while calculating timing on m_midiDoc. This lookup
   also exists in the pinned develop source, but confirm runtime separately.
   Minimize to one/two measures, needed staves/voices/IDs only. Record all
   options, resource path, query order, tools/profiles and base revisions.

2. Make the smallest source-grounded repair consistent with existing scalar/
   MIDI query behavior and actual timing-document lifetime. Preserve native
   options/defaults and unknown-ID semantics. No forcing expandNever, synthetic
   Rust timestamps or unrelated cleanup. Keep the default bug witness and
   explicit expandNever control distinct. Verify timestamp and relevant quarter-
   fraction fields, both scalar-first and detailed-first calls, a meaningful
   repeat/expansion control and reload/missing ID. Check a normal SVG/MIDI or
   timemap smoke for unintended playback/layout differences. Avoid expanding
   this into unrelated note/tie/repeat feature work.

3. Test four actual revisions: unmodified6.5, repaired support, unmodified
   develop7b81177 and isolated repaired topic. Apply only the equivalent small
   fix on the topic; do not merge/rebase all support commits onto develop.
   Match binaries/libraries/headers/resources to their own source trees.
   Compare before/after within each base with identical fixture/options.
   If develop does not reproduce, document that actual result and avoid an
   unjustified upstream patch/confirmed-bug draft; complete the supported6.5
   result and report the applicability difference through Sofie.

4. Use the actual native build layout: cmake source is cmake/, C++20;
   BUILD_AS_LIBRARY=ON is available for linking the direct driver. Use isolated
   owned builds/copies or appropriate existing outputs, modest parallelism and
   verified source pins. On macOS use the measured13.3 full build profile as
   appropriate; state exact flags. CMake can generate include/vrv/git_commit.h:
   do not commit generated noise or touch another build configuration. Reuse
   valid baseline evidence only with exact unchanged inputs and attribution;
   a newly built changed toolkit needs its own real runtime checks.
   No Verovioxide Make/Rust rebuild is required when its source is untouched.

5. Put evidence in this slice's artifacts/workbench: original/minimized MEI,
   direct timing.cpp, reproducible build/run commands and machine-readable
   before/after outputs for all four revisions with expected/actual assertions.
   Formatting guidance: one/two complete measures, three-space MEI indent,
   score-based output and remove unreferenced IDs; retain IDs used by the
   driver and recheck reproduction after formatting. Keep the original if
   serialization alters the bug. Provide a test-suite candidate under _midi/
   or the appropriate existing convention, without editing the separate corpus.
   Native code uses surrounding style; clang-format22 only changed hand-written
   files. Sofie supplied clang-format22.1.8 at
   /private/tmp/verovioxide-p02-cross.PIRjQV/clangfmt22/clang_format/data/bin/clang-format.
   Record unavailable full corpus/Python bindings/visual checks honestly,
   not as passing tests. No LibMEI/vendor generation.

6. Draft artifacts/upstream/01-bug-default-times.md and
   artifacts/upstream/01-pr-default-times.md locally. The issue uses a local
   operator header and --- paste boundary per contribution-style; the PR body
   follows the fork's actual template: What changed, Affected stage, Minimal
   example, Before and after, Verification/test suite, CLA. Classify correctly
   encoded MEI timing as Verovio rendering/API playback, not MusicXML import.
   Include actual develop base/topic pins, minimal attachments, copy-pasteable
   commands and JSON evidence; distinguish related4551/4555 MIDIValues work
   from this lookup. Do not invent issue/PR numbers or public URLs for unpushed
   commits. The maintainer-facing body should describe one problem without
   internal severity or Project02 bookkeeping.
   Follow https://book.verovio.org/contributing/guidelines.html and
   https://book.verovio.org/contributing/workflow.html, read on2026-12-29.
   AGENTS requires actual model/version, coding harness/version and MCP use
   disclosure in PR messages. Record observed details; never invent versions.
   If information is unavailable, say so in the local filing note for review.
   Record factual CLA status (unknown unless evidenced); do not sign/send a CLA
   for Duncan. CONTRIBUTING notes the small-contribution exception, while the
   PR template asks about CLA. Keep local work moving and leave public filing
   checks visible. Any test-suite companion PR remains a future reviewed step.

Current authority: Duncan approved fork direction and pushing tested fixes.
**Sofie handles fork pushes after independent acceptance. CC does not push.**
Issue/PR drafts are for Duncan's review before public messages. Do not open or
comment on issues/PRs, trigger workflows, edit external corpus, mutate develop/
remote refs, change Verovioxide gitlink/producer, create release assets/version/
tags or claim Arc02 acceptance. Preserve existing releases and unrelated edits.

C05 Humdrum ownership and C03 short writes are independent later focused
native fixes/topics. Locale/logging/exception compatibility policies are not
silently approved by this fork choice. Do not bundle any of them into D01.

Commit only named native code paths on support and the isolated develop topic,
with both contiguous trailers; commit this slice's evidence/drafts/planning
separately in planning with the same trailers. Do not add an extra blank line
between them; verify Git parses both. Write artifacts/validation.md with four
revision/build/evidence mapping and actual limits, propose all six ledger rows
and closing-report.md. Preserve every original prompt/evidence. Return support/
topic/planning pins, status and ownership via Sofie for CDC review; no self-
acceptance. Ask no new permission for this already authorized local timing work.
