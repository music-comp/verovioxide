> **Local issue draft for operator review.** Suggested title
> *Toolkit Humdrum cache crosses instance boundaries*. Label `bug`.
> Tested develop base `7b81177915645a8fc1e95d16a323e716c81c2d06`.
> Attach `witness.cpp` and the four pitched MEI files from the workbench.
> Review the current base and link the eventual PR before filing.

---

Two Toolkit instances can read each other's cached Humdrum conversion.
The buffer is static, and construction, clearing and destruction also
change the shared pointer. This can be reproduced sequentially.

With distinct converted scores, A's first read after converting B returns
B's text. Creating C or clearing or dropping B can also change A's result.
Each handle should retain its own conversion until that handle is cleared
or destroyed. Clearing should regenerate from that handle's loaded score.

The witness uses distinct loaded and converted scores so regeneration cannot
look like a retained conversion. It also checks Humdrum-to-Humdrum filtering
and both C++ and C entry points. The fixed-only `life-fixed` mode checks a
saved pointer while other handles change. Use `life` for the base, where
that pointer can be freed by another handle.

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
"$WORK/witness" life "$PWD/data" cpp loaded-a.mei loaded-b.mei \
   converted-a.mei converted-b.mei
"$WORK/witness" life "$PWD/data" raw loaded-a.mei loaded-b.mei \
   converted-a.mei converted-b.mei
```

On the tested develop base, the result includes
```json
{"aGotB":true,"aAfterB":false,"aAfterCreateC":false,"aAfterClearB":false,"aAfterDropB":false,"filterRetainsA":false}
```
The expected result is `aGotB:false` and the five retention checks true.
