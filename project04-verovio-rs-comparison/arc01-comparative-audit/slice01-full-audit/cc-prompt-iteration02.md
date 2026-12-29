# CC correction02 · reconcile the full engineering audit

Luna, complete this same Arc01 diagnosis after Sofie's handoff. Independent CDC
review returned planning 021d0d700262171e5a1e6d85e85bcc2337e28d54 with R01–R06
in [cdc-verification.md](cdc-verification.md). No source repair or Arc02 work is
assigned. Preserve both prior issued prompts and all earlier observations at
their actual pins. All eight P04-A01-S01 rows remain open pending independent
review. This is one correction round; no new timing study or finding quota.

## Required intake

Required-full, in this order: this prompt, slice-plan.md, ledger.md,
cdc-verification.md, cc-prompt-iteration01.md and cc-prompt.md (the latter two
retain full scope/boundaries), and ../../artifacts/comparison.md. Read current
code-auditing/SKILL.md and guides 01–08 plus its record template in full before
report corrections. Required-section: work-verification guides 02–05, and
engineering-methods guide07 “Required reading and CC intake”, “Review readiness”
and “Corrective iterations”; software-design guides03/04/05/06/08 for promises,
identity, units, shared ownership and boundaries. Use the same installed skill
root and relevant Rust/C++/testing chapters from the original assignment. Recover
truncated reads; record exact selected extents and a short source-cited contract
readback in the existing verification receipt. A reading list alone is not proof.

Required-data: reconcile every one of the 69 tracked entries against the retained
inventory and source map; enumerate every root heading, severity, index/synthesis
reference, witness/negative-evidence link and disposition, with zero unexplained
set differences. Inspect full applicable source bodies, not only query hits.
Existing reports/maps/receipts are required-full corrective inputs. No need to
reread unaffected whole native subsystems or repeat unchanged expensive builds.

Immutable source eaa3c2512c44b323441edf86882cb99073eec3f1 and consumed native
8d42439dc9231f6c87779287b542febcb3d609b3 remain the only candidate baseline.
Original /private/tmp/verovioxide-ci.p6IPf7/candidate and every implementation/
fork ref, index, config, lockfile and source stay untouched. Use isolated scratch
only. Prior scratch /private/tmp/verovio-rs-audit.gdKHBU and fresh CDC observations
/private/tmp/p04-cdc-review.eqzgkc9z can be reused with explicit provenance.

## Corrections and concrete method

**R01 · severity, evidence and root reconciliation (all reports/index/synthesis).**
Apply audit-v2's Blocker/High/Medium/Low exactly, justifying consequence and
exposure per finding. Do not mechanically relabel serious as High or uncertainty
as lower severity. In particular reconcile V24's demonstrated process abort with
the guide's unrecoverable-failure definition. Order each report by severity;
link every finding to its actual durable witness source/output or bounded
source trace, and give locations, scale/category, trigger/consequence, plausible
alternative/disconfirming check and repair scope. Source-only risks stay labelled
as such. Recompute root/report/severity counts. Keep stable IDs with explicit
withdrawn/split/cross-reference dispositions when evidence changes; 27 is not a
required total. Explain systemic versus local causes rather than counting files.

**R02 · dependency and delivery claims (V15/V25/V26 and all “optional policy” text).**
Read actual Cargo.toml and lib.rs: midly and pub mod midi are unconditional.
Distinguish optional API invocation from Cargo-gated png/pdf/audio/live-audio.
Basic native MIDI export bypasses rewriting but does not remove the dependency.
Keep declared1.85 versus optional resvg/usvg1.87 evidence; separately describe
successful fresh fallback default-library compilation and modern-lock cxx1.88
rejection. Do not call all valid default1.85 resolution broken. Reclassify V26 as
an evidenced delivery burden or limitation unless a violated promise is proved.
For V15 distinguish missing Intel/runtime evidence from an actual platform bug;
our audit not running a target cannot by itself establish it is unsupported.
Retain concrete host/target selection defects under their own root. No dependency
pinning, manifest change or manufactured pass. Reuse unchanged logs honestly.

**R03 · discriminating MIDI and lookup witnesses (V04–V06/V12/V23/V27).**
The active main/extra handwritten SMF builders select Format0 for single tracks,
but apply_track_policy promises Verovio or Format1 input. Replace runnable SMF
chunk/byte construction with midly::Smf/Header/Format/Timing/TrackEvent APIs and
write_std. Use a real parallel Format1 meta track plus a note track on channel5,
program40 policy on that note track; compare note channel against inserted
program/CC channel. For EndOfTrack, place lyrics on the actual meta track at and
after its original end, inspect absolute ticks and tail ordering independently.
Retain ordinary channel0 and valid two-staff/long-track solo positive controls.
Use explicit expected pitches/ticks/channels/text, not candidate helpers as
oracles. Midly decoding is transport evidence, not proof of playback behavior.
Preserve original code via exact021d0d7 provenance and retained original output;
new output/source must identify the new witness revision/resolution.

V12's current repeated sequence returns correct first (0,100) and does not prove
ordinary repeats break the documented single-lifespan API. Trace producer/order/
public preconditions and either supply a valid counterexample with independent
expected pairing or narrow/withdraw it. Do not invent a new occurrence-list
requirement. Re-evaluate distribution channel9/wrap criticism against explicitly
documented wrap semantics before calling an intentional policy a bug. The five
Box::leak sites are real local retained allocations; distinguish their API-call
reach from ordinary byte export and from midly library behavior.

**R04 · omitted consumed-native observations (timing and default globals).**
Fresh main output shows n1/n2 ElementTimes all zero while timemap n2 onset is
500ms. Build a small clean, well-formed four-quarter-note explicit-ID MEI witness at
120BPM: independently expect onsets 0/500/1000/1500ms and 500ms durations.
Assert loaded IDs/pitches and these independently expected onset/duration values.
Compare times_for_element before/after explicit timemap, default versus
expandNever=true on fresh handles, and the matching direct native Toolkit query
on exact6.2.1. Inspect GetTimesForElement's m_doc lookup versus m_midiDoc timing;
trace the real cause and scope. Reuse the existing native archive/build if
faithful; new files/outputs only in scratch. Keep direct C++ ABI defines/headers
matched to the actual archive. Classify proven failure or bounded uncertainty;
do not import our6.5 P02-D01 identity/cause without this version's evidence.

Trace Toolkit::ResetLogBuffer at toolkit.cpp:1569–1571 and every consumed caller:
ordinary load/render/query clears global logBuffer even with buffering off.
Account for this in the shared-state diagnosis independently of the opt-in log
setter. Keep thread-local resource/ID state distinct from process globals.
No races, fault/crash campaign or sanitizer run is required to prove source
reach. Preserve the prior isolated unloaded abort evidence; no repeated abort
is needed merely to repair severity/reporting.

**R05 · structural design and useful negative evidence.**
In existing maps/synthesis separate crate/module compile dependencies from
runtime data/control flow. For significant strengths and criticisms trace the
responsibility owner, caller promise, representation boundary and a plausible
change through affected modules/tests. Make decomposition/coupling/changeability
judgement source-grounded, not a generic thin-bridge compliment or bug count.
Reconcile V11's staff ordinal identity versus curve/bbox approximation as distinct
causes or justify a genuine shared root; respect disclosed approximation.
Protect passing pure lookup/styling/native-export behavior. Arc01 gives grounded
inputs and proposed directions; completed adoption matrix/transfer belongs later.
Duncan's separate P02 decision keeps native MIDI export and reserves midly for
Rust-side interpretation behind an optional feature (P02-A02-S14); it does not
change the candidate's actual structure or authorize implementation here.

**R06 · complete, bounded method and close packet.**
Repair the existing verification receipt with actual command cwd/env/toolchain/
resolution, source/package paths, meaningful outputs and accessible links.
Distinguish inferred build configuration from inspected effective native macros/
headers, especially actual ABI definitions; retain unproved platform limits.
Give source/concept/concern pass bounds and applicable exact guidance, missing
specialist questions and next owner; do not retroactively invent reading receipts.
Reconcile all original runtime concern headings and scales, including explicit
not-applicable reasons where needed. Preserve 69-entry population and useful
packaging/attribution evidence. No unnecessary new files or broad reruns.

In closing-report.md preserve continuation01 as history and add correction02:
exact candidate/native/planning input pins; eight-ID row walk and evidence;
artifact inventory; actual checks/retained evidence/limits; scope-as-specified
versus delivered and bubble-up to Arc01. Reports stay diagnosis only, and CC
proposes closure without authoring CDC acceptance or changing parent policy.

## Return and author readiness

Only this slice's reports/maps/witness evidence/receipt/ledger/closing report and
factual assignment status may change. Preserve Sofie's CI note and prior prompts.
Commit named paths with both contiguous trailers and verify both parse. No
source/fork edits, timing programme, downloads of protected music/fonts, hardware,
external writes, new requirements, P02/P05 changes or later-stage activation.
Return exact commits, root/severity reconciliation, all eight row dispositions,
changed witness outputs and remaining limits to Sofie for independent review.

CDC checked these requests against actual manifests, lookup/MIDI contracts and
pinned logging/timing source, reran existing witnesses, and matched source bytes.
The controls above distinguish a supported-input defect from a scope choice or
passing example. This is completion of the already-authorised full diagnosis;
no new API, engine policy or adoption decision is delegated to CC.
