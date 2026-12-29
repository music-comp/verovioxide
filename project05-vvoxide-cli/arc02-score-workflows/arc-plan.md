# Arc 02 · Convert, interrogate and publish scores

[Project](../project-plan.md) · [Composition ledger](ledger.md)

Planned after Arc 01. Reuse one configured safe Toolkit per score. Keep
file handling, output validation and diagnostics shared across commands.

## Order of work

1. **Composer exports.** Convert between supported notation formats, write binary MIDI and provide MIDI events, timing and expansion JSON. Demonstrate stdin and stdout round trips.
2. **Reviewer tools.** Implement inspect, check, element/time queries and discoverable options. Use stable JSON keys with documented units, and useful text output.
3. **Book assets.** Build a local bundle of pages, playback and manifest from the same loaded score. Keep IDs aligned through the rendering, timing and MIDI exports. No upload.

Open or refresh the assignment against the actual input revision before dispatch.
Luna proposes closure, Sol verifies each slice and records its retrospective.
Sofie checks the combined result against the ledger and records any remaining
limitations. Preserve named evidence and decisions in planning.

## Version history

2026-12-29 · v1.0 · Ordered work and dependencies for the 0.4.0 release.
