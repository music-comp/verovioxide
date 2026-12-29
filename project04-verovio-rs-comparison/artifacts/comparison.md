# What should we learn from verovio-rs?

Duncan wants an engineering judgement. Lead with what is well made, where the
contracts fail, how far the failures reach and what we should do differently.
Write the short answer first. Support it with the maps and decisions below.
The CLI project owns musician and publisher workflows.

## How to reach a verdict

Use collaboration-framework for handoffs, code-auditing for the full source,
concept and concern passes, software-design for responsibilities and promises,
and engineering-methods for component boundaries and delivery evidence.
Follow the relevant Rust and C++ guides at each language boundary.

| Question | Required evidence |
| --- | --- |
| Which capabilities exist and who supplies them? | Map public entry points by family to native Toolkit, bridge, raw-only access, safe Rust, derived algorithm or external dependency. Compare formats, resources/fonts, layout, rendering, queries, timing/repeats, editing, MIDI, audio and graphics. Include gates and intentional omissions. Distinguish partial, absent and unverified. |
| What does the API promise? | Trace representative signatures through return values, ownership, invalidation, threading, allocation, errors and I/O. Check units, identity, valid states, defaults, typed models, sentinels and JSON escape hatches against both ends. |
| Where does the knowledge live? | Draw crate/module dependencies separately from runtime data and control flow. Identify policy owners, repeated decisions, coupling and state shared across calls or handles. For each significant design claim, trace a plausible change through affected components and tests. |
| Does engineering support those promises? | Check native inputs and rebuilds, dependency features, ABI, exceptions, test oracles and isolation, release archives and clean consumers. Reuse [CI evidence](../arc01-comparative-audit/slice01-full-audit/artifacts/sofie-ci-timing.md). No new timing study. |

Pin both sides. Distinguish published Verovioxide, hardening ae19c51 with its
tracked 6.5.0, support-only changes at 86695068 and CI at bdb2176. Compare
verovio-rs eaa3c25 against its consumed Verovio 6.2.1. Attribute differences
to an engine only with evidence. Use fixtures as probes of individual contracts.
An equivalent output alone cannot establish sound organisation.

For every consequential criticism identify the failed promise, evidence,
counterexample or alternative explanation, callers affected and repair scope.
Distinguish local defects, repeated design failures, explicit scope choices,
engineering trade-offs and unverified risks. Show strengths under the same
scrutiny. Explain whether correcting a defect needs a local fix, a change to a
shared abstraction or an incompatible redesign. Neither authorship nor API
counts decide quality.

## A concrete boundary to examine · MIDI

Duncan named midir and asked whether midly better fits the existing work.
See [MIDI responsibilities and the 6.5.0 file check](midi.md). Evaluate
midly for tests and midir for optional live port output only if that capability
is wanted. No playback feature or new production dependency is approved.

* Trace Verovio's score-to-MIDI conversion separately from base64 transport,
  binary output, event interpretation, transformation policy and playback.
  Check where verovio-rs depends on midly and what its own policy adds.
* At ae19c51, verovioxide/src/render.rs returns a base64 String for Midi.
  verovioxide/src/toolkit.rs:2113 decodes and checks the MThd prefix on the
  file route. Four bytes cannot establish a playable score. Evaluate exposing
  owned bytes and sharing one conversion across file, writer and CLI paths.
  Preserve ordinary native exports, timing queries and MIDI JSON by default.
* Evaluate midly with std and strict as a test dependency first. Parse real rendered bytes,
  assert expected pitches and note durations, account for velocity-zero note
  endings, and compare file and memory results. Include a truncated header
  as a negative control. Keep transport errors separate from invalid SMF data.
* Assess a default-off feature only if there is a useful public contract beyond
  handing bytes to midly. A parsed Smf borrows the source buffer. Keep ownership
  explicit, avoid a second event model and account for public dependency versions.
  Verify dependency graphs without defaults and with the feature enabled.
  Live MIDI ports and audio synthesis are separate decisions.

## What changes in our plans?

For each recommendation give an ID, source on both sides, expected engineering
benefit, cost, compatibility, confidence, decision, owner and verification case.
Record what to adopt, adapt, avoid or defer with a trigger. Trace accepted work
both ways into Project 02 plans and ledgers, including the bridge and release
gates. Update Project 05 for CLI effects. Route new compatibility decisions to
Duncan. Report the result before resuming the paused work.
