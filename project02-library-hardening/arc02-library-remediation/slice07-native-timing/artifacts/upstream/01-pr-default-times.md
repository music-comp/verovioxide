> **Local PR draft for operator review.** File the issue first and add its
> link under What changed. Attach the minimal MEI and direct driver from
> the workbench. Topic `fix/toolkit-default-times` is based on
> `7b81177915645a8fc1e95d16a323e716c81c2d06` and locally committed as
> `11bbf635f64a4259fbe253fb6e43d15db854d46d`. Confirm the base is still
> current before filing. Verify CLA status with the contributor and maintainers.
> No public issue, PR or companion test-suite change has been made.

---

## What changed

Look up the element in the MIDI document in `GetTimesForElement`.
Default expansion can create a separate document. The timing calculation
uses that document, so the lookup should use it too.

## Affected stage

- [x] Verovio rendering (SVG, MIDI, timemap, etc.)
- [ ] MusicXML import
- [ ] Other (specify)

## Minimal example

Attach `timing-query-001.mei` and `timing.cpp`. The second quarter note
has ID `target`. Load with default options at 120 BPM and query
`GetTimeForElement` and `GetTimesForElement` for that ID.

## Before and after

- **Before** on `7b81177915645a8fc1e95d16a323e716c81c2d06` — scalar
  `500` ms, detailed `tstampOn:[0.0]` and `tstampOff:[0.0]`, with
  zero onset and duration quarter fractions.
- **After** on `11bbf635f64a4259fbe253fb6e43d15db854d46d` — scalar
  `500` ms, detailed `tstampOn:[500.0]` and `tstampOff:[1000.0]`,
  `qfracOn:[[1,1]]`, `qfracOff:[[2,1]]`, `qfracDuration:[[1,1]]`.

The SVG, MIDI and timemap outputs match before and after for the tested
fixtures. Explicit `expandNever` and `expandAlways` controls already
returned the expected timing on the base.

## Verification and test suite

From a disposable checkout, build the base and topic separately with
`cmake -S cmake -B build -DBUILD_AS_LIBRARY=ON -DCMAKE_BUILD_TYPE=Debug
-DCMAKE_CXX_STANDARD=20 -DCMAKE_OSX_DEPLOYMENT_TARGET=13.3` and
`cmake --build build --parallel 4`. Compile the attached C++ driver
against each matching library, headers and `data` directory using the
commands in the issue. Run with `default`, `never` and `always`, and
both `scalar-first` and `detailed-first`. The direct checks also cover
a repeat, missing IDs and reloading. The repeated note at `target-rend2`
has onset 1500 ms and offset 2000 ms with default expansion.

The minimal MEI is a candidate for the test suite's `_midi/` directory.
A companion test-suite PR and its filename remain to be reviewed.

## CLA

The contributor's CLA status needs confirmation. The contribution is a
small focused change. Please advise if a CLA is required.

The code was prepared with OpenAI Codex using the operator-selected
Luna 6 High model. The API model version was not exposed to the coding
session. The installed Codex CLI reports 0.171.0. The Codex Apps search
service was used to read upstream guidance and related public reports.
