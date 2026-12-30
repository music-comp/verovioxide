#!/usr/bin/env python3
"""Verify or regenerate the reviewed portable Verovio inputs from the pinned fork."""
import argparse
import hashlib
from pathlib import Path
import subprocess
import os
import tempfile

ROOT = Path(__file__).resolve().parents[1]
VENDOR = ROOT / "crates/verovioxide-sys/vendor/verovio"
PIN = "1bd63c49c5fbb148af60a26f964b7e63ad30bbd5"
FULL = "4ab06cbda2afc3f3d606fd80ecdf1ade7179a8c01b8c69dc62ad054866308d28"
PORTABLE = "7453088d51a08acdc5964db1f076cc611e9cc3bc6ed53b2fd7a4592a5900fb52"
DIRS = ("src", "include", "libmei/dist", "libmei/addons", "tools", "external")
OMIT = {
    "tools/main.cpp", "tools/get_git_commit.sh", "tools/python_metadata.py",
    "external/brotli/c/common/dictionary.bin",
    "external/brotli/c/common/dictionary.bin.br",
}
NOTICES = {
    "COPYING": "8b1ba204bb69a0ade2bfcf65ef294a920f6bb361b317dba43c7ef29d96332b9b",
    "COPYING.LESSER": "a5681bf9b05db14d86776930017c647ad9e6e56ff6bbcfdf21e5848288dfaf1b",
    "THIRD_PARTY_NOTICES.md": "465f441d32d716027add54adf630bd00d420244c2db2ce0bb120bdbc38f166b2",
}


def git(source, *args):
    return subprocess.check_output(["git", "-C", str(source), *args])


def require(condition, message):
    if not condition:
        raise SystemExit(message)


def identity(files):
    h = hashlib.sha256()
    for name in sorted(files, key=lambda n: Path(n).parts):
        h.update(name.encode() + b"/\0" + files[name] + b"\0")
    return h.hexdigest()


def inputs(source):
    require(git(source, "rev-parse", "HEAD").decode().strip() == PIN, "native pin mismatch")
    files = {}
    entries = git(source, "ls-tree", "-rz", "HEAD", "--", *DIRS, *NOTICES)
    for entry in entries.split(b"\0"):
        if not entry:
            continue
        header, name = entry.split(b"\t", 1)
        mode, kind, blob = header.split()
        name = name.decode()
        require(mode in (b"100644", b"100755") and kind == b"blob", f"non-regular Git input: {name}")
        path = source / name
        require(path.is_file() and not any(p.is_symlink() for p in (path, *path.parents)
                                           if p != source and source in p.parents), f"non-regular input: {name}")
        data = path.read_bytes()
        require(hashlib.sha1(b"blob " + str(len(data)).encode() + b"\0" + data).hexdigest().encode() == blob,
                f"native input differs from Git: {name}")
        files[name] = data
    notices = {name: files.pop(name) for name in NOTICES}
    require(len(files) == 995 and identity(files) == FULL, "full source inventory changed")
    require(OMIT <= files.keys(), "omission inventory changed")
    for name in OMIT:
        del files[name]
    require(len(files) == 990 and identity(files) == PORTABLE, "portable inventory changed")
    for name, data in notices.items():
        require(hashlib.sha256(data).hexdigest() == NOTICES[name], f"notice changed: {name}")
    return files | notices


def check_vendor(files, vendor, write=False):
    require(not any(p.is_symlink() for p in (vendor, *vendor.parents)), "vendor path contains a symlink")
    existing = set()
    if vendor.exists():
        require(not vendor.is_symlink(), "vendor root is a symlink")
        for path in vendor.rglob("*"):
            require(not path.is_symlink(), f"vendor symlink: {path}")
            if path.is_file():
                existing.add(path.relative_to(vendor).as_posix())
            else:
                require(path.is_dir(), f"non-regular vendor input: {path}")
    require(existing <= files.keys(), f"unknown vendor files: {sorted(existing - files.keys())}")
    for name, data in files.items():
        path = vendor / name
        if write:
            path.parent.mkdir(parents=True, exist_ok=True)
            if not path.exists() or path.read_bytes() != data:
                with tempfile.NamedTemporaryFile(dir=path.parent, delete=False) as temporary:
                    temporary.write(data)
                    name_tmp = temporary.name
                try:
                    os.chmod(name_tmp, 0o644)
                    os.replace(name_tmp, path)
                finally:
                    if os.path.exists(name_tmp):
                        os.unlink(name_tmp)
        else:
            require(name in existing and path.read_bytes() == data, f"missing or changed vendor input: {name}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, default=ROOT / "verovio")
    parser.add_argument("--write", action="store_true", help="write verified inputs; refuse unknown files")
    args = parser.parse_args()
    files = inputs(args.source.resolve())
    check_vendor(files, VENDOR, args.write)
    print(f"Verified {len(files)} portable inputs for {PIN}, digest {PORTABLE}")


if __name__ == "__main__":
    main()
