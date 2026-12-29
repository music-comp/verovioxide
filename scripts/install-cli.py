#!/usr/bin/env python3
"""Install the CLI artifact from one successful Cargo workspace build."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile


def package_id(metadata):
    matches = [
        p["id"] for p in metadata["packages"]
        if p["name"] == "verovioxide-cli"
        and p["id"] in metadata["workspace_members"]
        and any(t["name"] == "vvoxide" and t["kind"] == ["bin"] for t in p["targets"])
    ]
    if len(matches) != 1:
        raise ValueError(f"expected one workspace vvoxide package, found {len(matches)}")
    return matches[0]


def select_executable(records, expected):
    finished = []
    candidates = []
    for record in records:
        reason = record.get("reason")
        if reason == "build-finished":
            finished.append(record.get("success"))
        if (reason == "compiler-artifact" and record.get("package_id") == expected
                and record.get("target", {}).get("name") == "vvoxide"
                and record.get("target", {}).get("kind") == ["bin"]
                and record.get("executable")):
            candidates.append(Path(record["executable"]))
    if finished != [True]:
        raise ValueError("Cargo did not report a successful build")
    if len(candidates) != 1:
        raise ValueError(f"expected one vvoxide executable, found {len(candidates)}")
    return candidates[0]


def install(executable, directory):
    if not executable.is_file():
        raise ValueError(f"Cargo executable does not exist: {executable}")
    directory.mkdir(parents=True, exist_ok=True)
    destination = directory / ("vvoxide.exe" if executable.suffix.lower() == ".exe" else "vvoxide")
    temporary = None
    try:
        with tempfile.NamedTemporaryFile(dir=directory, delete=False) as file:
            temporary = Path(file.name)
        shutil.copy2(executable, temporary)
        os.replace(temporary, destination)
    finally:
        if temporary is not None:
            temporary.unlink(missing_ok=True)
    return destination


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--release", action="store_true")
    args = parser.parse_args()
    try:
        metadata = json.loads(subprocess.check_output(
            ["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"],
            text=True,
        ))
        expected = package_id(metadata)
        command = ["cargo", "build", "--workspace", "--locked", "--message-format=json"]
        if args.release:
            command.append("--release")
        records = []
        with subprocess.Popen(command, stdout=subprocess.PIPE, text=True) as process:
            for line in process.stdout:
                try:
                    record = json.loads(line)
                except json.JSONDecodeError:
                    print(line, file=sys.stderr, end="")
                    continue
                if record.get("reason") == "compiler-message":
                    rendered = record.get("message", {}).get("rendered")
                    if rendered:
                        print(rendered, file=sys.stderr, end="")
                records.append(record)
            status = process.wait()
        if status:
            return status if status > 0 else 1
        destination = install(select_executable(records, expected), Path("bin"))
        print(f"Installed {destination}", file=sys.stderr)
        return 0
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        print(f"install-cli: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
