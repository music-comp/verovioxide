# What can Verovioxide learn from verovio-rs?

**Project 04 · 2026-12-29 · Engineering review complete, awaiting Duncan’s acceptance.**

[Full audit](arc01-comparative-audit/slice01-full-audit/artifacts/workbench/2026.12.29-audit-index.md) ·
[Capability and API comparison](arc02-comparison-and-transfer/slice01-engineering-comparison-and-transfer/artifacts/comparison-and-transfer.md) ·
[MIDI decision](artifacts/midi.md) · [Ledger](ledger.md)

## My judgement

**The library has good ideas and deep flaws at the Rust/C++ boundary.**
I would keep our direct CXX approach and narrow adapters. The strongest idea
to borrow is the way their Rust code works on an owned timeline. It can
answer repeated queries without calling back into a mutable C++ object.
The weakest assumption is that owning a Toolkit also isolates its state.

* **One ordinary safe call terminated the process.** Asking for the notated
  ID before loading a score hit a native assertion in an isolated process.
  Our corresponding wrapper at ae19c51 checks for a loaded document first.
* **Independent handles can still share state.** I traced the log threshold,
  log buffer and Humdrum storage. Locking the setter leaves readers and even
  ordinary loads outside the lock. These three concurrency findings come
  from source inspection. We did not observe three runtime crashes.
* **Typed results can faithfully represent the wrong answer.** Four quarter
  notes at 120 BPM produced onsets of 0, 500, 1000 and 1500 ms in the timemap.
  The detailed query returned zeros. With expansion disabled the two routes
  agreed. The 6.2.1 source looks up the note in one document and can compute
  the times in another. Suppressing expansion would change musical semantics.
* **The MIDI editing problems are local.** The optional call to rewrite
  tracks leaks text allocations and can leave supposedly muted tracks audible.
  A Format 1 check put a program change on channel 0 while the notes stayed
  on channel 5. Ordinary byte export bypasses this code. Their midly
  dependency is unconditional.

I checked the [source map](arc01-comparative-audit/slice01-full-audit/artifacts/workbench/2026.12.29-source-map.md)
against all 69 tracked entries. The 27 active findings comprise 4 Blocker,
16 High, 5 Medium and 2 Low. Five additional IDs retain withdrawn or narrowed
claims. On ARM macOS, 252 default tests passed and six were ignored. With PNG,
PDF and audio enabled, 268 passed and seven were ignored. The music and
lifecycle checks explain why those results alone cannot establish correctness.
The acknowledgement of Verovioxide supports credit for prior work. Neither
authorship nor that acknowledgement determines the engineering judgement.

## What changes for 0.4.0

| Decision | Owner and evidence to require |
| --- | --- |
| Retain direct CXX and check the native contract across handles | [Library Slice 12](../project02-library-hardening/arc02-library-remediation/slice12-fork-and-ffi-integration/slice-plan.md) · T01, T03, T05. Verify empty and reloaded scores, default and repeated timing, actual layout effects, resources, host state and exception handling. |
| Keep native MIDI export available in every build | [Library Slice 14](../project02-library-hardening/arc02-library-remediation/slice14-optional-midly/slice-plan.md) · T02. Return owned bytes, remove the hand-written signature check and use optional midly APIs and types directly whenever Rust interprets MIDI. Test notes and releases as well as file equality. |
| Recheck the actual delivered packages | [Release preparation](../project02-library-hardening/arc03-local-release-preparation/ledger.md) · T04. Verify header invalidation, target and feature combinations, Rust 1.85, package consumption and release ancestry. |
| Keep the CLI a caller of the library | [vvoxide commands](../project05-vvoxide-cli/artifacts/commands.md) · T07. Exercise the six example workflows, output errors, minimal features and bundles. |
| Exclude synthesis output from Verovioxide and vvoxide | [Roadmap](../project02-library-hardening/artifacts/toolkit-capability-roadmap.md) · T06. Live MIDI ports are a separate unapproved capability. PDF and typed timeline or metadata APIs are possible future work. |

For a future timeline API I would start with an owned snapshot of a score
and a cursor borrowing it. Before promising equivalence with Toolkit, check a
repeat, two occurrences of one notated ID, a backward seek and a score reload.
The snapshot must remain identifiable as belonging to the original score.

## Independent composition

I accepted the [audit](arc01-comparative-audit/closing-report.md) against
ee1a973 and the [comparison](arc02-comparison-and-transfer/closing-report.md)
against 1237588 after Sol’s independent slice reviews. I reconciled all eight
audit and six comparison rows, the 32 dispositions and seven recommendations.
I checked the actual receiving plans and ledgers, including the P02-P07
feature decision, the synthesis exclusion and the original 25 remediation
items plus P02-D01. The [retrospective](cdc-retrospective.md) records the
review corrections. P04-01 through P04-03 are satisfied for planning.

The comparator was eaa3c25 with Verovio 6.2.1 at 8d42439. Hardening ae19c51
still tracks stock 6.5.0 at 7b6b58d. Its isolated checkout is detached at
86695068 and unstaged. I verified the separate CI integration at bdb2176
descends from Paul Schuegraf’s contribution at edadb30.

**Limits.** Automatic approval review rejected a standalone C++ musical
timing check and a separate command including a fresh native two-staff check.
Neither was retried. The first was classified as a timing study. The completed
Rust controls and native source trace stand separately. The old two-staff
suite remains historical evidence. Sanitizers, full native ABI verification,
other platform runtimes, positive SoundFont playback, hardware and a
registry-only consumer remain unverified.

**Handoff.** Project 02 remains paused for Duncan’s acceptance of Project 04.
Then reconcile the CI changes with hardening, integrate the fork in Slice 12,
deliver Slice 14 and complete the library gates before merging locally into
`release/0.4.x`. Project 05 follows. Four-crate release preparation comes
last. No implementation, tag, publication or remote change follows from
this planning record alone.

## Operator acceptance and resumption · 2026-12-29

Duncan explicitly accepted Project04 as reviewed at planning
df296c55a7f43c063b062d5836e0f25f6a1bdbf7 and resumed Project02 in Autonomous
Mode, relayed by Sofie. All three project criteria and the bounded source/data/
comparison scope above are accepted. This supersedes the earlier pending and
paused handoff statements. It does not turn the rejected checks or retained
runtime/ABI limits into passes, authorise synthesis, or accept implementation.

The next authorised work is staged S12: reconcile accepted Project03 CI into
hardening with both histories preserved, then actual fork/FFI integration and
current-candidate checks. S14 follows; P05 waits for accepted library integration.
Source versions, release/tag/publication and external-action boundaries remain.
