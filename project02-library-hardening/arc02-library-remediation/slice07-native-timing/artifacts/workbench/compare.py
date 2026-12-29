#!/usr/bin/env python3
"""Check that timing repairs leave SVG, MIDI and timemap output unchanged."""
import json
from pathlib import Path
import sys

root = Path(sys.argv[1])
for name in ("support", "topic"):
    before = json.loads((root / f"{name}-base-results.json").read_text())["results"]
    after = json.loads((root / f"{name}-fixed-results.json").read_text())["results"]
    assert before.keys() == after.keys()
    for case in before:
        assert before[case]["smoke"] == after[case]["smoke"], (name, case)
        assert before[case]["scalar"] == after[case]["scalar"], (name, case)
    print(f"{name}: {len(before)} cases with identical SVG, MIDI and timemap")
