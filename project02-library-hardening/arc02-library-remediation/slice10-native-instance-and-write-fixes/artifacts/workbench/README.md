# Native instance and output regression workbench

The build uses two native bases and four states per base. Support includes
the accepted timing fix. Develop starts at the unchanged upstream base.
The [validation](../validation.md) maps the exact commits and synthetic
compositions. The native repository must contain all four fix commits.

On macOS with CMake, Clang, Git and Python 3:

```bash
NATIVE_REPO=/absolute/path/to/verovio
WORK=$(mktemp -d)
python3 build.py "$NATIVE_REPO" "$WORK/build"
python3 run.py "$WORK/build" "$WORK/results.json"
```

The builds use C++20, Debug, BUILD_AS_LIBRARY and deployment target 13.3.
The build script extracts the actual CMake compiler definitions, includes
and flags for each matching driver. The loaded dylib path is checked by
the runner. It archives the bases into disposable directories and changes
only toolkit.cpp and toolkit.h for the synthetic states. CMake generates
git_commit.h in those archives. The runner performs all file-size-limit
changes inside native child processes and collects results through pipes.

The four pitched scores distinguish loaded scores from cached conversions.
The repeated and reload scores also exercise the accepted timing repair.
Interleaved file writes also verify the owning cached Humdrum content.
The pointer check runs only on C05-fixed states. The baseline never
dereferences a pointer after another handle may have freed it. Loaded-score
comparisons use the musical spine because generated XML IDs can change on
reload. Normal file bytes are compared to the corresponding in-memory API,
with MIDI decoded from base64. Format markers and JSON parsing provide
additional checks. Each state exercises both C++ and the C wrapper.
