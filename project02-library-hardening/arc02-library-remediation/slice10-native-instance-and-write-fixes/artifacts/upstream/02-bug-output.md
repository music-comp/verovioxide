> **Local issue draft for operator review.** Suggested title
> *Toolkit file exports report success after a short write*. Label `bug`.
> Tested develop base `7b81177915645a8fc1e95d16a323e716c81c2d06`.
> Attach `witness.cpp` and `loaded-a.mei` from the workbench. Review the
> current base and link the eventual PR before filing.

---

Several Toolkit file methods return true when a write fails after opening.
With a one-byte file limit, MEI, SVG, Humdrum, PAE, MIDI, MIDI JSON,
timemap and expansion-map exports report success. MusicXML already
reports failure. The resulting files contain one byte.

The MIDI method can also report success when the parent directory is absent.
An invalid SVG page can replace an existing file with an empty SVG shell.
The caller needs a false result for failed writes and invalid pages.

### Minimal example

Use the attached complete MEI. The witness applies the file limit inside
the process that performs the export. Its result is returned over a pipe
when invoked by the regression runner.

### Build the witness

Place the attached witness.cpp and MEI files in a disposable native checkout.
On macOS with CMake, Clang and Python 3:

```bash
WORK=$(mktemp -d)
cmake -G "Unix Makefiles" -S cmake -B "$WORK/build" \
   -DBUILD_AS_LIBRARY=ON -DCMAKE_BUILD_TYPE=Debug \
   -DCMAKE_CXX_STANDARD=20 -DCMAKE_OSX_DEPLOYMENT_TARGET=13.3
cmake --build "$WORK/build" --parallel 4
python3 - "$PWD" "$WORK" <<'PY'
from pathlib import Path
import shlex, subprocess, sys
src, work = map(Path, sys.argv[1:])
build = work / "build"
flags = []
for line in (build / "CMakeFiles/verovio.dir/flags.make").read_text().splitlines():
    if line.startswith(("CXX_DEFINES = ", "CXX_INCLUDES = ", "CXX_FLAGS = ")):
        flags.extend(shlex.split(line.split(" = ", 1)[1]))
subprocess.run(["clang++", *flags, "-I", str(src / "tools"),
                str(src / "witness.cpp"), "-L", str(build), "-lverovio",
                f"-Wl,-rpath,{build}", "-o", str(work / "witness")], check=True)
PY
```

The witness prints a JSON result after any Humlib diagnostics. Its child
file-limit mode ignores SIGXFSZ and uses a one-byte limit only in that process.

### Run

```bash
"$WORK/witness" file "$PWD/data" cpp loaded-a.mei svg "$WORK/out.svg" cap 1
printf sentinel > "$WORK/sentinel.svg"
"$WORK/witness" file "$PWD/data" cpp loaded-a.mei svg "$WORK/sentinel.svg" invalid 99
cat "$WORK/sentinel.svg"
"$WORK/witness" file "$PWD/data" raw loaded-a.mei midi "$WORK/missing/out.mid" missing 1
```

The first result currently reports `{"ok":true}` for the one-byte SVG.
The invalid page should return false and leave `sentinel` intact.
The missing-parent MIDI result should also be false. A failed write may
leave a partial file.
