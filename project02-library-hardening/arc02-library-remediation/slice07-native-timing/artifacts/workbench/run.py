#!/usr/bin/env python3
"""Run the direct Toolkit timing matrix against one pinned native library."""
import argparse
import hashlib
import json
from pathlib import Path
import os
import subprocess
import tempfile

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("--driver", type=Path, required=True)
parser.add_argument("--library-dir", type=Path, required=True)
parser.add_argument("--data", type=Path, required=True)
parser.add_argument("--state", choices=("base", "fixed"), required=True)
parser.add_argument("--output", type=Path, required=True)
args = parser.parse_args()
here = Path(__file__).resolve().parent
env = os.environ.copy()
env["DYLD_LIBRARY_PATH"] = str(args.library_dir.resolve())
results = {}
with tempfile.TemporaryDirectory(prefix="timing-query-") as temporary:
    for fixture, ids in {
        "minimal": ["target"],
        "repeat": ["target", "target-rend2"],
        "original": ["p02-d"],
    }.items():
        for mode in ("default", "never", "always"):
            for element in ids:
                for order in ("scalar-first", "detailed-first"):
                    key = f"{fixture}/{mode}/{element}/{order}"
                    prefix = Path(temporary) / "render"
                    cmd = [
                        str(args.driver.resolve()), str(here / f"{fixture}.mei"),
                        str(here / "reload.mei"), str(args.data.resolve()), mode,
                        order, str(prefix), element,
                    ]
                    process = subprocess.run(cmd, env=env, text=True, capture_output=True, check=True)
                    observation = json.loads(process.stdout)
                    smoke = {}
                    for suffix in ("svg", "midi64", "timemap"):
                        content = prefix.with_suffix("." + suffix).read_bytes()
                        smoke[suffix] = {"bytes": len(content), "sha256": hashlib.sha256(content).hexdigest()}
                        if suffix == "timemap":
                            smoke["events"] = json.loads(content)
                    observation["smoke"] = smoke
                    observation["stderr"] = process.stderr.strip()
                    results[key] = observation

                    scalar = 1500 if element == "target-rend2" and mode != "never" else 500
                    if element == "target-rend2" and mode == "never":
                        scalar = 0
                    assert observation["scalar"] == scalar, (key, observation)
                    assert observation["missingScalar"] == 0 and observation["missingDetailed"] == {}, key
                    detail = observation["detailed"]
                    if scalar == 0:
                        assert detail == {}, (key, detail)
                    elif args.state == "base" and mode == "default":
                        if element == "target-rend2":
                            assert detail == {}, (key, detail)
                        else:
                            assert detail["tstampOn"] == [0] and detail["tstampOff"] == [0], (key, detail)
                            assert detail["qfracOn"] == [[0, 1]] and detail["qfracDuration"] == [[0, 1]], key
                    else:
                        onset = 3 if scalar == 1500 else 1
                        assert detail["tstampOn"] == [scalar] and detail["tstampOff"] == [scalar + 500], (key, detail)
                        assert detail["qfracOn"] == [[onset, 1]] and detail["qfracOff"] == [[onset + 1, 1]], key
                        assert detail["qfracDuration"] == [[1, 1]], key
                    if element.startswith("target") and element == "target":
                        assert observation["reloadScalar"] == 0, key
                        reload = observation["reloadDetailed"]
                        assert reload["tstampOn"] == [0], key
                        expected_end = 0 if args.state == "base" and mode == "default" else 500
                        assert reload["tstampOff"] == [expected_end], (key, reload)
                    else:
                        assert observation["reloadScalar"] == 0 and observation["reloadDetailed"] == {}, key
                    if fixture == "repeat":
                        expected_events = 3 if mode == "never" else 5
                        assert len(smoke["events"]) == expected_events, (key, smoke["events"])
                    assert smoke["svg"]["bytes"] > 100 and smoke["midi64"]["bytes"] > 20, key

for key, value in results.items():
    if key.endswith("/scalar-first"):
        other = results[key.removesuffix("scalar-first") + "detailed-first"]
        assert value == other, key
args.output.write_text(json.dumps({"state": args.state, "results": results}, indent=2, sort_keys=True) + "\n")
print(f"{len(results)} timing cases passed: {args.output}")
