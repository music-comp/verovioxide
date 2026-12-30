#!/usr/bin/env python3
"""Exercise an unpacked offline package consumer outside the workspace."""
import os
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile

ROOT = Path(__file__).resolve().parents[1]
NAMES = ("verovioxide", "verovioxide-cli", "verovioxide-data", "verovioxide-sys")


def run(args, cwd, env, **kwargs):
    return subprocess.run(args, cwd=cwd, env=env, check=True, **kwargs)


def unpack(archive, destination, prefix):
    with tarfile.open(archive) as tar:
        for item in tar:
            path = Path(item.name)
            if (path.is_absolute() or ".." in path.parts or not path.parts
                    or path.parts[0] != prefix or not (item.isfile() or item.isdir())):
                raise ValueError(f"unsafe package member: {item.name}")
            target = destination / path
            if item.isdir():
                target.mkdir(parents=True, exist_ok=True)
            else:
                target.parent.mkdir(parents=True, exist_ok=True)
                with tar.extractfile(item) as source, target.open("xb") as output:
                    shutil.copyfileobj(source, output)


def main():
    env = os.environ.copy()
    for key in ("VEROVIO_SOURCE_DIR", "VEROVIOXIDE_HEADER_DIR",
                "VEROVIOXIDE_PREBUILT_MANIFEST", "CARGO_TARGET_DIR"):
        env.pop(key, None)
    env["CARGO_NET_OFFLINE"] = "true"
    env["CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS"] = "fallback"
    with tempfile.TemporaryDirectory(prefix="verovioxide-package-") as tmp:
        tmp = Path(tmp).resolve()
        package_env = dict(env, CARGO_TARGET_DIR=str(tmp / "packages"))
        run(["cargo", "package", "--workspace", "--locked", "--no-verify", "--offline"],
            ROOT, package_env)
        for name in NAMES:
            prefix = f"{name}-0.4.0"
            unpack(tmp / "packages/package" / f"{prefix}.crate", tmp, prefix)
        consumer = tmp / "consumer"
        (consumer / "src").mkdir(parents=True)
        patches = "\n".join(f'{name} = {{ path = "{(tmp / (name + "-0.4.0")).as_posix()}" }}'
                            for name in ("verovioxide", "verovioxide-sys", "verovioxide-data"))
        (consumer / "Cargo.toml").write_text(
            '[package]\nname = "package-smoke"\nversion = "0.1.0"\nedition = "2024"\n'
            'rust-version = "1.85"\n[dependencies]\nverovioxide = "=0.4.0"\n'
            f'[patch.crates-io]\n{patches}\n')
        (consumer / "src/main.rs").write_text(
            'fn main() { let mut t = verovioxide::Toolkit::new().unwrap(); '
            'assert!(t.version().contains("b35e5a63fb611b1adfbd711997876a95496b45a8")); '
            't.load_data("<mei xmlns=\\"http://www.music-encoding.org/ns/mei\\"><music>'
            '<body><mdiv><score><section><measure><staff n=\\"1\\"><layer n=\\"1\\">'
            '<note pname=\\"c\\" oct=\\"4\\" dur=\\"4\\"/></layer></staff></measure>'
            '</section></score></mdiv></body></music></mei>").unwrap(); '
            'assert!(t.render_to_svg(1).unwrap().contains("<svg")); }')
        env["CARGO_TARGET_DIR"] = str(tmp / "consumer-target")
        run(["cargo", "generate-lockfile", "--offline"], consumer, env)
        run(["cargo", "run", "--locked", "--offline"], consumer, env)
        run(["cargo", "doc", "--locked", "--offline", "--no-deps", "-p", "verovioxide"],
            consumer, dict(env, DOCS_RS="1"))
    print("Unpacked offline package build and documentation passed")


if __name__ == "__main__":
    main()
