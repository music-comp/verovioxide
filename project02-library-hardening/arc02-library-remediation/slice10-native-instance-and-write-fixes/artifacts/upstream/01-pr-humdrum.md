> **Local PR draft for operator review.** Add the issue link after filing.
> Topic `fix/humdrum-instance-buffer` is based on
> `7b81177915645a8fc1e95d16a323e716c81c2d06` and locally committed as
> `5355dc18a821067cecf6197445d9e1fdecf3bc96`. Check the current base,
> attachment names and CLA status before filing.

---

## What changed

Keep the Humdrum conversion buffer on each Toolkit. The previous static
buffer allowed one instance's construction, conversion, clear or destruction
to affect another instance's cached result.

## Affected stage

- [ ] Verovio rendering (SVG, MIDI, timemap, etc.)
- [ ] MusicXML import
- [x] Other (Toolkit Humdrum conversion and buffer lifetime)

## Minimal example

Attach `witness.cpp` and the four pitched MEI files. Load different scores
in A and B and convert different scores into their Humdrum buffers. Read A
after B's conversion. The witness also creates C, clears and drops B, and
checks each handle's regenerated loaded score and Humdrum filtering.

## Before and after

- **Before** on `7b81177915645a8fc1e95d16a323e716c81c2d06` — A returns
  B's cached conversion. Creating C and clearing or dropping B can replace
  A's cached result.
- **After** on `5355dc18a821067cecf6197445d9e1fdecf3bc96` — A and B retain
  their own conversions. Clearing regenerates from the owning score.
  A saved pointer remains valid across operations on other handles.

## Verification and test suite

Build the base and topic separately using the commands in the issue draft.
Run the witness in `life` mode on both and `life-fixed` on the topic only.
Run both `cpp` and `raw` entry points. The fixed-only mode reads the saved
pointer while its owning handle remains unchanged. Repeated creation and
destruction and Humdrum-to-Humdrum filtering also pass.

The separate test-suite repository has not been changed. The attached MEI
files are candidates for a focused companion test after review.

## CLA

Contributor CLA status is unconfirmed. Please advise whether a CLA is needed
for this small change.

The change was prepared with OpenAI Codex using the operator-selected
Luna 6 High model. The API model version was not exposed to the coding
session. The installed Codex CLI reports 0.171.0. The Codex Apps search
service was used to read upstream guidance and related public reports.
