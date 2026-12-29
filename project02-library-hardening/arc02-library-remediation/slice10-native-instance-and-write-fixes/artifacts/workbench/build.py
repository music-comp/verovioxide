#!/usr/bin/env python3
"""Build the eight pinned native states with matching CMake-ABI witnesses on macOS."""
import argparse
import hashlib
import json
from pathlib import Path
import shlex
import shutil
import subprocess

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("repo", type=Path, help="native repository containing all four fix commits")
parser.add_argument("output", type=Path, help="new, nonexistent build directory")
args = parser.parse_args()
repo, out = args.repo.resolve(), args.output.resolve()
out.mkdir()
here = Path(__file__).resolve().parent
pins = {
    "support": ("9ddc23bffd6f9ef5924e902a99bf65c21d4de22e",
                "72bf02d8c7b1cdadca28e2684c3ec6d7518bc930",
                "852c28e1946f9695ecb5b97c023982080df40d48"),
    "develop": ("7b81177915645a8fc1e95d16a323e716c81c2d06",
                 "5355dc18a821067cecf6197445d9e1fdecf3bc96",
                 "d35ab706735752d88c31d4480d82bb3feacaf5ff"),
}

def git(*arguments):
    return subprocess.check_output(["git", "-C", str(repo), *arguments])

def blob(pin, path):
    return git("show", f"{pin}:{path}")

def run(*command):
    subprocess.run(list(map(str, command)), check=True)

manifest = {}
for pair, (base, c05, c03) in pins.items():
    src, build = out / f"{pair}-src", out / f"{pair}-build"
    src.mkdir()
    archive = out / f"{pair}.tar"
    with archive.open("wb") as f:
        subprocess.run(["git", "-C", str(repo), "archive", base], stdout=f, check=True)
    run("tar", "-xf", archive, "-C", src)
    archive.unlink()
    run("cmake", "-G", "Unix Makefiles", "-S", src / "cmake", "-B", build,
        "-DBUILD_AS_LIBRARY=ON", "-DCMAKE_BUILD_TYPE=Debug",
        "-DCMAKE_CXX_STANDARD=20", "-DCMAKE_OSX_DEPLOYMENT_TARGET=13.3")
    run("cmake", "--build", build, "--parallel", "4")
    cpp, header = src / "src/toolkit.cpp", src / "include/vrv/toolkit.h"
    original_cpp, original_header = cpp.read_bytes(), header.read_bytes()
    c05_cpp, c05_header = blob(c05, "src/toolkit.cpp"), blob(c05, "include/vrv/toolkit.h")
    c03_cpp = blob(c03, "src/toolkit.cpp")
    static = b"char *Toolkit::m_humdrumBuffer = NULL;\n\n"
    if pair == "support":
        assert static not in c03_cpp
        marker = b"Toolkit::Toolkit(bool initFont)"
        assert c03_cpp.count(marker) == 1
        only_c03 = c03_cpp.replace(marker, static + marker, 1)
        both = c03_cpp
    else:
        assert c03_cpp.count(static) == 1
        only_c03 = c03_cpp
        both = c03_cpp.replace(static, b"", 1)
    states = {
        "base": (original_cpp, original_header),
        "c05": (c05_cpp, c05_header),
        "both": (both, c05_header),
        "c03": (only_c03, original_header),
    }
    for state, (cpp_bytes, header_bytes) in states.items():
        if state != "base":
            cpp.write_bytes(cpp_bytes)
            header.write_bytes(header_bytes)
            run("cmake", "--build", build, "--parallel", "4")
        lib = out / f"{pair}-{state}-lib"
        lib.mkdir()
        shutil.copy2(build / "libverovio.dylib", lib)
        flags = []
        for line in (build / "CMakeFiles/verovio.dir/flags.make").read_text().splitlines():
            if line.startswith(("CXX_DEFINES = ", "CXX_INCLUDES = ", "CXX_FLAGS = ")):
                flags.extend(shlex.split(line.split(" = ", 1)[1]))
        assert "-DNO_RUNTIME" in flags
        run("clang++", *flags, "-I", src / "tools", here / "witness.cpp",
            "-L", build, "-lverovio", f"-Wl,-rpath,{build}", "-o", out / f"{pair}-{state}-driver")
        manifest[f"{pair}/{state}"] = {
            "toolkit.cpp": hashlib.sha256(cpp_bytes).hexdigest(),
            "toolkit.h": hashlib.sha256(header_bytes).hexdigest(),
        }
        print(pair, state, "ready", flush=True)
(out / "native-states.json").write_text(json.dumps(manifest, indent=2, sort_keys=True) + "\n")
