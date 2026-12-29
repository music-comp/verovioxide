#!/usr/bin/env python3
"""Exercise each matching native driver/library pair in isolated subprocesses."""
import argparse
import base64
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("root", type=Path)
parser.add_argument("output", type=Path)
args = parser.parse_args()
root = args.root.resolve()
fixtures = Path(__file__).resolve().parent / "fixtures"
families = ("mei", "svg", "humdrum", "pae", "midi", "midi-json", "timemap", "expansion", "musicxml")
states = ("base", "c05", "c03", "both")
results = {}

def invoke(pair, state, api, *arguments):
    library = root / f"{pair}-{state}-lib"
    env = os.environ.copy()
    env["DYLD_LIBRARY_PATH"] = str(library)
    command = [str(root / f"{pair}-{state}-driver"), arguments[0], str(root / f"{pair}-src/data"), api, *map(str, arguments[1:])]
    proc = subprocess.run(command, env=env, capture_output=True, text=True)
    if proc.returncode:
        raise AssertionError((command, proc.returncode, proc.stdout[-500:], proc.stderr[-1000:]))
    # Humlib emits diagnostics to stdout before the single JSON result.
    start = proc.stdout.find('{"')
    assert start >= 0, (command, proc.stdout[-500:], proc.stderr[-1000:])
    if arguments[0] == "file" and state in ("c03", "both"):
        family, condition = arguments[2], arguments[4]
        if family == "mei" and condition == "missing":
            assert "Unable to write MEI to" in proc.stderr, (command, proc.stderr)
        if family == "svg" and condition == "invalid":
            assert "Page 99 does not exist" in proc.stderr, (command, proc.stderr)
    value = json.loads(proc.stdout[start:])
    assert Path(value.pop("library")).resolve() == (library / "libverovio.dylib").resolve(), (pair, state)
    return value

def digest(data):
    return {"bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()}

def format_check(family, data):
    assert len(data) > 1, family
    if family == "mei": assert b"<mei" in data
    elif family == "svg": assert b"<svg" in data
    elif family == "humdrum": assert b"**kern" in data
    elif family == "pae": assert b"@" in data
    elif family == "midi": assert data.startswith(b"MThd")
    elif family in ("midi-json", "timemap", "expansion"): json.loads(data)
    elif family == "musicxml": assert b"<score-partwise" in data or b"<score-timewise" in data

with tempfile.TemporaryDirectory(prefix="p02-s10-run-") as tmp:
    tmp = Path(tmp)
    for pair in ("support", "develop"):
        for state in states:
            label = f"{pair}/{state}"
            row = results[label] = {}
            for api in ("cpp", "raw"):
                life = invoke(pair, state, api, "life-fixed" if state in ("c05", "both") else "life", *(fixtures / (name + ".mei") for name in
                    ("loaded-a", "loaded-b", "converted-a", "converted-b")))
                fixed = state in ("c05", "both")
                assert life["distinct"] and life["clearRegeneratesLoaded"] and life["clearStable"] and life["repeated"], (label, api, life)
                assert all(life[key] == fixed for key in ("aAfterB", "aAfterCreateC", "aAfterClearB", "aAfterDropB")), (label, api, life)
                assert life["bAfterA"] and life["loadedScoresDistinct"] and life["filterDistinct"] and life["filterRetainsB"], (label, api, life)
                assert life["aGotB"] == (not fixed) and life["filterRetainsA"] == fixed, (label, api, life)
                if fixed:
                    assert life["savedPointerValid"] and life["clearMatchesLoadedA"] and life["clearMatchesLoadedB"], (label, api, life)
                interaction = invoke(pair, state, api, "interaction", fixtures / "converted-a.mei",
                                     fixtures / "converted-b.mei", tmp)
                assert interaction["writtenA"] and interaction["writtenB"] and interaction["bOwn"], (label, api, interaction)
                assert interaction["aOwn"] == fixed and interaction["aGotB"] == (not fixed), (label, api, interaction)
                row[api] = {"life": life, "interaction": interaction, "files": {}}
                for family in families:
                    path = tmp / "output"
                    path.unlink(missing_ok=True)
                    normal = invoke(pair, state, api, "file", fixtures / "loaded-a.mei", family, path, "normal", 1)
                    assert normal["ok"], (label, api, family, normal["ok"])
                    expected = normal["expected"]
                    expected = base64.b64decode(expected) if family == "midi" else expected.encode()
                    actual = path.read_bytes()
                    assert actual == expected, (label, api, family, digest(actual), digest(expected))
                    format_check(family, actual)
                    path.unlink()
                    capped = invoke(pair, state, api, "file", fixtures / "loaded-a.mei", family, path, "cap", 1)
                    cap_data = path.read_bytes()
                    assert len(cap_data) == 1, (label, api, family, len(cap_data))
                    expected_ok = state not in ("c03", "both") and family != "musicxml"
                    assert capped["ok"] == expected_ok, (label, api, family, capped, expected_ok)
                    missing = invoke(pair, state, api, "file", fixtures / "loaded-a.mei", family, tmp / "missing" / "output", "missing", 1)
                    expected_missing = family == "midi" and state not in ("c03", "both")
                    assert missing["ok"] == expected_missing, (label, api, family, missing)
                    row[api]["files"][family] = {"normal": digest(actual), "capOk": capped["ok"], "capBytes": len(cap_data), "missingOk": missing["ok"]}
                for family, condition, page in (("svg", "invalid", 99), ("pae", "unloaded", 1), ("musicxml", "unloaded", 1), ("mei", "unloaded", 1)):
                    path = tmp / "sentinel"
                    path.write_bytes(b"sentinel")
                    response = invoke(pair, state, api, "file", fixtures / "loaded-a.mei", family, path, condition, page)
                    preserved = path.read_bytes() == b"sentinel"
                    expected_ok = state not in ("c03", "both") and family in ("svg", "pae")
                    assert response["ok"] == expected_ok, (label, api, family, response, expected_ok)
                    assert preserved == (not expected_ok), (label, api, family, preserved)
                    row[api].setdefault("invalid", {})[family] = {"ok": response["ok"], "sentinelPreserved": preserved}
            timing = invoke(pair, state, "cpp", "timing", fixtures / "repeat.mei", fixtures / "reload.mei")
            for key, onset in (("target", 500), ("target-rend2", 1500)):
                assert timing[key]["scalar"] == onset, (label, key, timing[key])
                details = timing[key]["detailed"]
                if pair == "support":
                    quarter = onset // 500
                    assert details["tstampOn"] == [onset] and details["tstampOff"] == [onset + 500], (label, key, details)
                    assert details["qfracOn"] == [[quarter, 1]] and details["qfracOff"] == [[quarter + 1, 1]], (label, key, details)
                    assert details["qfracDuration"] == [[1, 1]], (label, key, details)
                else:
                    assert (details.get("tstampOn") == [0] and details.get("qfracOn") == [[0, 1]]
                            and details.get("qfracDuration") == [[0, 1]] if key == "target" else details == {}), (label, key, details)
            assert timing["missing-id"] == {"scalar": 0, "detailed": {}}, (label, timing)
            if pair == "support":
                reload = timing["reload"]
                assert reload["tstampOn"] == [0] and reload["tstampOff"] == [500], (label, reload)
                assert reload["qfracOn"] == [[0, 1]] and reload["qfracOff"] == [[1, 1]] and reload["qfracDuration"] == [[1, 1]], (label, reload)
            else:
                assert timing["reload"]["tstampOff"] == [0] and timing["reload"]["qfracDuration"] == [[0, 1]], (label, timing["reload"])
            smoke = {key: digest(timing[key].encode()) if isinstance(timing[key], str) else timing[key] for key in ("svg", "midi", "timemap")}
            row["timing"] = {key: timing[key] for key in ("target", "target-rend2", "missing-id", "reload")}
            row["smoke"] = smoke
            print(label, "passed", flush=True)
        for state in states[1:]:
            for key in ("smoke", "timing"):
                assert results[f"{pair}/base"][key] == results[f"{pair}/{state}"][key], (pair, state, key)
            for api in ("cpp", "raw"):
                for family in families:
                    assert results[f"{pair}/base"][api]["files"][family]["normal"] == results[f"{pair}/{state}"][api]["files"][family]["normal"], (pair, state, api, family)
args.output.write_text(json.dumps(results, indent=2, sort_keys=True) + "\n")
