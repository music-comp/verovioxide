#!/usr/bin/env python3
"""Check the local fork pin, raw exports, bridge calls, resources and notices."""
import hashlib
import re
import subprocess
from pathlib import Path

root = Path(__file__).resolve().parents[1]
native = root / "verovio"
sys = root / "crates/verovioxide-sys"
data = root / "crates/verovioxide-data"


def git(*args, cwd=root):
    return subprocess.check_output(["git", *args], cwd=cwd, text=True).strip()


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def inventory(directory):
    return {
        str(path.relative_to(directory)): digest(path)
        for path in directory.rglob("*")
        if path.is_file()
    }


def require(condition, message):
    if not condition:
        raise SystemExit(message)


# Reviewed fork 6.5.0 inputs. Updating these values requires a surface review.
reviewed = {
    "include/vrv/toolkit.h": "1d057b1264a348ff0c4e7bb9ac8589540c7e77a26e8fb04592e231b6f8397439",
    "include/vrv/toolkitdef.h": "6310361e148a910f4140bc621e9a1619802bb3b52e29fe9469cd9afe23f63685",
    "include/vrv/options.h": "31041ff6d5950562fa76ab2896260e09eaef329d8bca2f8c38d43ad9caece6a9",
    "tools/c_wrapper.h": "6778204b2c60fb95640bb323fdbb16fd2f3ccbdc7b03015d7d4fe97aedf6c112",
    "src/options.cpp": "841a00091d99ba5166f3cb2f5888a3e0329ca252d10cf40feae5d7b5f0b04f2c",
    "src/toolkit.cpp": "1a8e7ed3a113a35bf0ec8339bf0280aab1cc7f0beca8dfa4426b0ef5a0786ba1",
}
require(git("rev-parse", "HEAD", cwd=native) == git("rev-parse", "HEAD:verovio"), "native pin mismatch")
require(not git("status", "--porcelain", "--untracked-files=no", cwd=native), "native tracked tree is dirty")
for path, expected in reviewed.items():
    require(digest(native / path) == expected, f"review changed fork input: {path}")
header = (native / "tools/c_wrapper.h").read_text()
rust = (sys / "src/lib.rs").read_text()
exports = set(re.findall(r"\b(vrvToolkit_\w+|enableLog(?:ToBuffer)?)\s*\(", header))
bindings = set(re.findall(r"\bpub fn (vrvToolkit_\w+|enableLog(?:ToBuffer)?)\s*\(", rust))
require(bindings == exports | {"vrvToolkit_editInfo"}, f"raw inventory mismatch: {exports - bindings}, {bindings - exports}")
guarded = set(re.findall(r'extern "C" [^\n]*?verovioxide_guarded_(\w+)\(', (sys / "compat.cpp").read_text()))
require(guarded == bindings, f"guarded raw inventory mismatch: {bindings ^ guarded}")
links = set(re.findall(r'#\[link_name = "verovioxide_guarded_(\w+)"\]', rust))
require(links == bindings, f"raw link mapping mismatch: {bindings ^ links}")
toolkit = (native / "include/vrv/toolkit.h").read_text()
bridge = (sys / "bridge.cpp").read_text()
calls = set(re.findall(r"impl->toolkit\.(\w+)\s*\(", bridge))
require(all(re.search(r"\b" + name + r"\s*\(", toolkit) for name in calls), "unknown bridge method")
bridge_digest = hashlib.sha256("\n".join(sorted(calls)).encode()).hexdigest()
require(bridge_digest == "ee641c2005e72ba137cb19949b9fe3d141b42f0936c08a828cda3147ba610bca",
        f"review bridge method inventory: {sorted(calls)}")
require(inventory(native / "data") == inventory(data / "data"), "fork resource drift")
def inventory_digest(directory):
    rows = [f"{name}:{value}" for name, value in sorted(inventory(directory).items())]
    return hashlib.sha256("\n".join(rows).encode()).hexdigest()


require(inventory_digest(sys / "third-party") == "16271ab572c56700df52405d60d3c12521f46632251df6cb3a64a2b430477144",
        "review sys third-party notices")
require(inventory_digest(data / "third-party") == "1a008589605d03f1a5f3d3af4b567168b5e5375542ae0e9bace94bbf1011e366",
        "review data third-party notices")
for name in ("Verovio-COPYING", "Verovio-COPYING.LESSER", "humlib-BSD.txt",
             "miniz-cpp-notices.txt", "miniz-cpp-provenance.md"):
    require((sys / "third-party" / name).is_file(), f"missing notice: {name}")
for name in ("Bravura-OFL.txt", "Leipzig-OFL.txt", "Tinos-OFL.txt"):
    require((data / "third-party" / name).is_file(), f"missing notice: {name}")
print(f"{len(exports)} fork C exports, {len(bindings)} Rust bindings, {len(calls)} bridge methods")
for path in ("include/vrv/toolkit.h", "include/vrv/toolkitdef.h",
             "include/vrv/options.h", "src/options.cpp", "src/toolkit.cpp"):
    print(f"{digest(native / path)}  {path}")
print(f"{len(inventory(data / 'data'))} fork resource files match")
