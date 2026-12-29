# Native timing reproduction

The four JSON files contain the direct Toolkit results for both pinned bases
and their focused fixes. Each has 24 cases covering the original fixture,
the minimal score, and a repeated score. The driver uses the matching native
headers, library and data directory. It fixes the XML ID seed to 1357.
Default means no SetOptions call. The explicit controls set only
`{"expandNever":true}` or `{"expandAlways":true}` before loading.
Both scalar-first and detailed-first orders are checked. Each case also
checks a missing ID and reloads a one-note score.

The repeat control queries both `target` and `target-rend2`. Its timemap
has five events under default/always and three under never. The JSON includes
the events, output lengths and SHA256 hashes for SVG, MIDI base64 and timemap.
`compare.py` checks that these outputs and scalar times agree before and after
within each base. The baseline assertions record the observed defect. The
fixed assertions require the expected times and quarter fractions.

## Rebuild

Use the native repository containing all four commits. On macOS with CMake,
Clang and Python 3 available, run from this directory. The build directory
must be new. The script archives each base, builds it, applies only the
committed toolkit.cpp change, and rebuilds that object and library.

```bash
NATIVE_REPO=/absolute/path/to/verovio
WORK=$(mktemp -d)
JOBS=4 ./build.sh "$NATIVE_REPO" "$WORK/build"
```

The script uses CMake `BUILD_AS_LIBRARY=ON`, Debug, C++20 and macOS
deployment target 13.3. It performs no fetch or remote write. The source
archives generate their own git_commit.h during configuration. The output
uses separate library directories for each revision. The driver reads
`minimal.mei`, `repeat.mei`, `original.mei` and `reload.mei` from this directory.

The minimal and repeat scores were serialized by the native CLI with
`-f mei -t mei --output-indent 3 --remove-ids --xml-id-seed 1357`.
The queried ID was restored after removing unreferenced IDs, and the version
was set to 5.0. The resulting files were rechecked against all four revisions.
The original fixture is retained unchanged from the Verovioxide test input.
The `_midi/` file is a proposed external-corpus candidate. Its filename
availability and a companion corpus PR remain for a future review.
