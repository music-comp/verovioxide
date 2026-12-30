#!/usr/bin/env python3
"""Check the actual selected host CLI against the workspace and native gitlink."""
import argparse
import json
from pathlib import Path
import re
import subprocess
import sys


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("executable", type=Path)
    parser.add_argument("--expected-native", help="Override the expected pin for a negative control")
    args = parser.parse_args()
    try:
        metadata = json.loads(subprocess.check_output(
            ["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"], text=True
        ))
        packages = [p for p in metadata["packages"] if p["name"] == "verovioxide-cli"
                    and p["id"] in metadata["workspace_members"]]
        if len(packages) != 1:
            raise ValueError("expected one workspace CLI package")
        entry = subprocess.check_output(
            ["git", "ls-tree", "HEAD", "--", "verovio"], text=True
        ).split()
        if len(entry) != 4 or entry[:2] != ["160000", "commit"] or entry[3] != "verovio":
            raise ValueError("expected a tracked verovio gitlink")
        native = args.expected_native or entry[2]
        if not re.fullmatch(r"[0-9a-f]{40}", native):
            raise ValueError("expected a full native commit SHA")
        version = subprocess.check_output([str(args.executable.resolve()), "--version"], text=True)
        pattern = rf"vvoxide {re.escape(packages[0]['version'])} \(Verovio [0-9]+\.[0-9]+\.[0-9]+\[{native}\]\)\n?"
        if not re.fullmatch(pattern, version):
            raise ValueError(f"selected CLI identity mismatch: {version.strip()!r}; "
                             f"expected package {packages[0]['version']} and native {native}")
        print(version.strip())
        return 0
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        print(f"check-cli-identity: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
