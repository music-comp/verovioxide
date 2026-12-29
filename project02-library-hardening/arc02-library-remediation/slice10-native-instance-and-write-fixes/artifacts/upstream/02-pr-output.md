> **Local PR draft for operator review.** Add the issue link after filing.
> Topic `fix/checked-output-writes` is based on
> `7b81177915645a8fc1e95d16a323e716c81c2d06` and locally committed as
> `d35ab706735752d88c31d4480d82bb3feacaf5ff`. Check the current base,
> attachment names and CLA status before filing.

---

## What changed

Check file writes, flush and close before reporting success. Generate text
before opening the destination and reject invalid SVG pages. Write MIDI
through a checked binary stream. Preserve the existing MusicXML failure
behavior.

## Affected stage

- [ ] Verovio rendering (SVG, MIDI, timemap, etc.)
- [ ] MusicXML import
- [x] Other (Toolkit file export status and destination handling)

## Minimal example

Attach `witness.cpp` and `loaded-a.mei`. Run a file export with a one-byte
file-size limit in the witness process. Also request SVG page 99 with an
existing sentinel file and try a MIDI path with a missing parent.

## Before and after

- **Before** on `7b81177915645a8fc1e95d16a323e716c81c2d06` — eight export
  families report success after writing one byte. MusicXML reports failure.
  MIDI also reports success with a missing parent. Invalid SVG replaces
  the sentinel with an SVG shell.
- **After** on `d35ab706735752d88c31d4480d82bb3feacaf5ff` — all nine
  families report the capped failure. The invalid SVG and missing-parent
  requests return false, and the SVG sentinel remains intact.

## Verification and test suite

Build the base and topic separately using the commands in the issue draft.
Run the file commands there with both `cpp` and `raw`. The regression
runner also checks successful output against the corresponding in-memory
API, decodes MIDI to compare binary bytes, and parses JSON outputs. Empty
expansion maps remain valid JSON. The one-byte limit applies only to the
child performing the write.

The separate test-suite repository has not been changed. This is a file
failure test and needs a process-level limit in the test harness.

## CLA

Contributor CLA status is unconfirmed. Please advise whether a CLA is needed
for this change.

The change was prepared with OpenAI Codex using the operator-selected
Luna 6 High model. The API model version was not exposed to the coding
session. The installed Codex CLI reports 0.171.0. The Codex Apps search
service was used to read upstream guidance and related public reports.
