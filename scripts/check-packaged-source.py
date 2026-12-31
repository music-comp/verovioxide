#!/usr/bin/env python3
"""Exercise an unpacked offline package consumer outside the workspace."""
import json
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


def check_hosted_docs(consumer, env):
    """Exercise the docs.rs build script and final Rustdoc configuration."""
    docs_env = dict(env, DOCS_RS="1", RUSTDOCFLAGS="--cfg docsrs -D warnings")
    docs_env.pop("CARGO_ENCODED_RUSTDOCFLAGS", None)
    target = Path(env["CARGO_TARGET_DIR"])
    run(["cargo", "doc", "--locked", "--offline", "--no-deps", "--lib",
         "-p", "verovioxide", "-p", "verovioxide-cli"],
        consumer, docs_env)
    for page in ("verovioxide/struct.Toolkit.html", "verovioxide_cli/index.html"):
        if not (target / "doc" / page).is_file():
            raise SystemExit(f"missing Rustdoc page: {page}")
    for out in (target / "debug/build").glob("verovioxide-sys-*/out"):
        if any(p.suffix in (".a", ".lib", ".o", ".obj") for p in out.rglob("*")):
            raise SystemExit("docs.rs path compiled native Verovio objects")


def main():
    env = os.environ.copy()
    for key in ("DOCS_RS", "VEROVIO_SOURCE_DIR", "VEROVIOXIDE_HEADER_DIR",
                "VEROVIOXIDE_PREBUILT_MANIFEST", "CARGO_TARGET_DIR"):
        env.pop(key, None)
    env["CARGO_NET_OFFLINE"] = "true"
    env["CARGO_RESOLVER_INCOMPATIBLE_RUST_VERSIONS"] = "fallback"
    metadata = json.loads(run(["cargo", "metadata", "--locked", "--no-deps",
                               "--format-version", "1"], ROOT, env, stdout=subprocess.PIPE).stdout)
    versions = {p["version"] for p in metadata["packages"] if p["name"] in NAMES}
    if len(versions) != 1:
        raise SystemExit("expected a single workspace release version")
    version = versions.pop()
    with tempfile.TemporaryDirectory(prefix="verovioxide-package-") as tmp:
        tmp = Path(tmp).resolve()
        package_env = dict(env, CARGO_TARGET_DIR=str(tmp / "packages"))
        run(["cargo", "package", "--workspace", "--locked", "--no-verify", "--offline"],
            ROOT, package_env)
        for name in NAMES:
            prefix = f"{name}-{version}"
            unpack(tmp / "packages/package" / f"{prefix}.crate", tmp, prefix)
        consumer = tmp / "consumer"
        (consumer / "src").mkdir(parents=True)
        patches = "\n".join(
            f'{name} = {{ path = {json.dumps((tmp / f"{name}-{version}").as_posix())} }}'
            for name in NAMES)
        (consumer / "Cargo.toml").write_text(
            '[package]\nname = "package-smoke"\nversion = "0.1.0"\nedition = "2024"\n'
            f'rust-version = "1.85"\n[dependencies]\nverovioxide = "={version}"\n'
            f'verovioxide-cli = "={version}"\n'
            f'[patch.crates-io]\n{patches}\n')
        (consumer / "src/main.rs").write_text(
            'fn main() { let mut t = verovioxide::Toolkit::new().unwrap(); '
            'assert!(t.version().contains("1bd63c49c5fbb148af60a26f964b7e63ad30bbd5")); '
            'let score = std::env::args().nth(1).unwrap(); '
            't.load_file(std::path::Path::new(&score)).unwrap(); '
            'assert!(t.render_to_svg(1).unwrap().contains("<svg")); }')
        env["CARGO_TARGET_DIR"] = str(tmp / "consumer-target")
        run(["cargo", "generate-lockfile", "--offline"], consumer, env)
        check_hosted_docs(consumer, env)
        # Use the same target without DOCS_RS to verify that linking recovers.
        fixture = tmp / f"verovioxide-cli-{version}/tests/fixtures/mei/query-ids.mei"
        run(["cargo", "run", "--locked", "--offline", "--", str(fixture)], consumer, env)
        run(["cargo", "doc", "--locked", "--offline", "--no-deps", "-p", "verovioxide"],
            consumer, env)
    print("Unpacked offline package build and documentation passed")


if __name__ == "__main__":
    main()
