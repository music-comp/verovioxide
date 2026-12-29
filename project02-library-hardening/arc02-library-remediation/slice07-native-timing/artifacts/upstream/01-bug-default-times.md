> **Paste-ready GitHub issue for operator review.** Suggested title
> *Toolkit: GetTimesForElement reads zero timestamps with default expansion*
>
> Suggested label `bug`. Recheck against current develop before filing.
> Attach `_midi/timing-query-001.mei` and `timing.cpp` from the workbench.
> The tested develop base is `7b81177915645a8fc1e95d16a323e716c81c2d06`.
> Review the proposed corpus filename and whether to link a PR after filing.

---

Thanks for maintaining Verovio. I found that `GetTimesForElement` can return
zero timestamps for a note when the default expansion path creates a
separate MIDI document.

### What's going on

For the attached one-measure MEI, the second quarter note has
`GetTimeForElement("target") == 500` at 120 BPM. The detailed query returns
`tstampOn: [0]`, `tstampOff: [0]` and zero quarter fractions. The expected
values are 500 and 1000 ms, with quarter positions 1 and 2.

In `src/toolkit.cpp`, `GetTimesForElement` looks up the note in `m_doc`.
The timing calculation runs on `m_midiDoc`, which can be a separate expanded
document. Looking up the note in the MIDI document gives the same first
onset as the scalar query. Setting `expandNever` before loading also gives
the expected result, as a control.

This differs from [#4551](https://github.com/rism-digital/verovio/issues/4551)
and [#4555](https://github.com/rism-digital/verovio/pull/4555), which concern
timemap calculation in `GetMIDIValuesForElement`.

### Minimal MEI

Save as `timing-query-001.mei`.


```xml
<?xml version="1.0" encoding="UTF-8"?>
<mei xmlns="http://www.music-encoding.org/ns/mei" meiversion="5.0">
   <meiHead>
      <fileDesc>
         <titleStmt>
            <title>Timing query</title>
         </titleStmt>
         <pubStmt />
      </fileDesc>
   </meiHead>
   <music>
      <body>
         <mdiv>
            <score>
               <scoreDef key.sig="0" meter.count="2" meter.unit="4">
                  <staffGrp>
                     <staffDef n="1" lines="5" clef.shape="G" clef.line="2" />
                  </staffGrp>
               </scoreDef>
               <section>
                  <measure n="1">
                     <staff n="1">
                        <layer n="1">
                           <note dur="4" oct="4" pname="c" />
                           <note xml:id="target" dur="4" oct="4" pname="d" />
                        </layer>
                     </staff>
                     <tempo tstamp="1" midi.bpm="120">Allegro</tempo>
                  </measure>
               </section>
            </score>
         </mdiv>
      </body>
   </music>
</mei>
```

### Reproduce

Build the matching native library and compile the attached driver from a
disposable checkout. The following commands use macOS and C++20. CMake
generates a git-commit header in the checkout.

```bash
WORK=$(mktemp -d)
cmake -S cmake -B "$WORK/build" -DBUILD_AS_LIBRARY=ON \
   -DCMAKE_BUILD_TYPE=Debug -DCMAKE_CXX_STANDARD=20 \
   -DCMAKE_OSX_DEPLOYMENT_TARGET=13.3
cmake --build "$WORK/build" --parallel 4
clang++ -std=c++20 -mmacosx-version-min=13.3 \
   -DBROTLI_STATIC -DDEBUG -DNO_DARMS_SUPPORT -DNO_RUNTIME \
   -I "$PWD/include" -I "$PWD/include/vrv" -I "$PWD/include/hum" \
   -I "$PWD/libmei/dist" -I "$PWD/libmei/addons" -I "$PWD/external/json" \
   -I "$PWD/external/pugixml/src" -I "$PWD/external/midifile/include" \
   -I "$PWD/external/tuning-library/include" timing.cpp \
   -L "$WORK/build" -lverovio -Wl,-rpath,"$WORK/build" -o "$WORK/timing"
"$WORK/timing" timing-query-001.mei timing-query-001.mei "$PWD/data" \
   default scalar-first "$WORK/render" target
```

The driver also writes SVG, MIDI and timemap outputs. Replace `default`
with `never` to set `expandNever` before loading. Swap `scalar-first`
for `detailed-first` to reverse the queries. The printed result includes
the missing-ID and reload controls.

The default detailed result contains `"tstampOn":[0.0]` and
`"tstampOff":[0.0]` on the tested develop base. The scalar result is
`500`. With `expandNever`, the detailed result has `[500.0]` and
`[1000.0]`, with `qfracOn:[[1,1]]` and `qfracOff:[[2,1]]`.

A reduced excerpt of the actual default result follows.

```json
{
  "scalar": 500,
  "detailed": {
    "tstampOn": [0.0],
    "tstampOff": [0.0],
    "qfracOn": [[0, 1]],
    "qfracOff": [[0, 1]],
    "qfracDuration": [[0, 1]]
  }
}
```
