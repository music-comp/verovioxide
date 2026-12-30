#!/usr/bin/env python3
"""Select the successfully built CLI from Cargo JSON and install it for CI."""
import argparse
import json
from pathlib import Path
import runpy
import subprocess
import sys


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    args = parser.parse_args()
    helpers = runpy.run_path(str(Path(__file__).with_name("install-cli.py")))
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--no-deps", "--format-version", "1"], text=True
    ))
    records = (json.loads(line) for line in sys.stdin if line.strip())
    executable = helpers["select_executable"](records, helpers["package_id"](metadata))
    print(helpers["install"](executable, args.directory))


if __name__ == "__main__":
    main()
