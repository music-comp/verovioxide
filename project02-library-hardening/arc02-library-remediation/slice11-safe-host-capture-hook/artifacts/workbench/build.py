#!/usr/bin/env python3
"""Build the pinned native baseline and capture hook in a fresh macOS directory."""
import argparse
from pathlib import Path
import shlex
import shutil
import subprocess

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("repo", type=Path)
parser.add_argument("output", type=Path)
args = parser.parse_args()
repo, out = args.repo.resolve(), args.output.resolve()
out.mkdir()
here = Path(__file__).resolve().parent
s10 = here.parents[2] / "slice10-native-instance-and-write-fixes/artifacts/workbench"
base = "852c28e1946f9695ecb5b97c023982080df40d48"
fixed = "86695068bf53dd6f4335b9f8020a0011c14b593a"


def run(*command):
    subprocess.run(list(map(str, command)), check=True)


def git(*command):
    return subprocess.check_output(["git", "-C", str(repo), *command])


src, build = out / "src", out / "build"
src.mkdir()
archive = out / "base.tar"
archive.write_bytes(git("archive", base))
run("tar", "-xf", archive, "-C", src)
archive.unlink()
run("cmake", "-G", "Unix Makefiles", "-S", src / "cmake", "-B", build,
    "-DBUILD_AS_LIBRARY=ON", "-DCMAKE_BUILD_TYPE=Debug",
    "-DCMAKE_CXX_STANDARD=20", "-DCMAKE_OSX_DEPLOYMENT_TARGET=13.3")
run("cmake", "--build", build, "--parallel", "4")
flags = []
for line in (build / "CMakeFiles/verovio.dir/flags.make").read_text().splitlines():
    if line.startswith(("CXX_DEFINES = ", "CXX_INCLUDES = ", "CXX_FLAGS = ")):
        flags.extend(shlex.split(line.split(" = ", 1)[1]))
assert "-DNO_RUNTIME" in flags
assert git("diff", "--name-only", base, fixed).decode().splitlines() == [
    "include/vrv/toolkit.h", "src/toolkit.cpp"
]
for state in ("base", "fixed"):
    if state == "fixed":
        for path in ("include/vrv/toolkit.h", "src/toolkit.cpp"):
            (src / path).write_bytes(git("show", f"{fixed}:{path}"))
        run("cmake", "--build", build, "--parallel", "4")
    library = out / f"{state}-lib"
    library.mkdir()
    shutil.copy2(build / "libverovio.dylib", library)
    for name, driver in (("probe", here / "probe.cpp"), ("regression", s10 / "witness.cpp")):
        define = ["-DHAS_CAPTURE_HOOK=1"] if state == "fixed" and name == "probe" else []
        run("clang++", *flags, *define, "-I", src / "tools", driver,
            "-L", build, "-lverovio", f"-Wl,-rpath,{build}", "-o", out / f"{state}-{name}")
    print(state, "ready", flush=True)
