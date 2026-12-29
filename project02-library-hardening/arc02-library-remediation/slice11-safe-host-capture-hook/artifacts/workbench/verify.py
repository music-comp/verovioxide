#!/usr/bin/env python3
"""Check capture policy and accepted native regressions in isolated subprocesses."""
import argparse
import base64
import hashlib
import json
import os
from pathlib import Path
import subprocess
import tempfile

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("root", type=Path, help="directory produced by build.py")
parser.add_argument("output", type=Path)
args = parser.parse_args()
root = args.root.resolve()
s10 = Path(__file__).resolve().parents[3] / "slice10-native-instance-and-write-fixes/artifacts/workbench"
fixtures = s10 / "fixtures"
data = root / "src/data"
families = ("mei", "svg", "humdrum", "pae", "midi", "midi-json", "timemap", "expansion", "musicxml")


def digest(value):
    if isinstance(value, str):
        value = value.encode()
    return {"bytes": len(value), "sha256": hashlib.sha256(value).hexdigest()}


def invoke(state, driver, *arguments):
    env = os.environ.copy()
    library = root / f"{state}-lib"
    env["DYLD_LIBRARY_PATH"] = str(library)
    proc = subprocess.run([str(root / f"{state}-{driver}"), *map(str, arguments)],
                          env=env, capture_output=True, text=True, check=True)
    if driver == "probe":
        value = json.loads(proc.stdout.rsplit("P02_RESULT=", 1)[1])
    else:
        value = json.loads(proc.stdout[proc.stdout.index('{"'):])
    assert Path(value.pop("library")).resolve() == (library / "libverovio.dylib").resolve()
    return value, proc.stderr


results = {}
probes = {}
probe_stderr = {}
for state, mode in (("base", "default"), ("fixed", "default"), ("base", "raw"),
                    ("fixed", "raw"), ("fixed", "optout")):
    value, stderr = invoke(state, "probe", mode, data, fixtures / "loaded-a.mei", fixtures / "converted-a.mei")
    assert value["hostIntact"] and value["hostAfterCall"] and value["hostWrongBuffer"] == 0
    probes[f"{state}/{mode}"] = value
    probe_stderr[f"{state}/{mode}"] = digest(stderr)

base, default, opt = probes["base/default"], probes["fixed/default"], probes["fixed/optout"]
assert base == default, (base.keys(), default.keys())
assert default["redirectedDuring"] and default["restoredAfter"]
assert "captured-marker|" in default["capturedLog"]
assert default["hostText"] == "host-before|host-after|"
assert probes["base/raw"] == probes["fixed/raw"]
for value in probes.values():
    for key in ("converted", "cacheConversion", "svg", "midi", "timemap"):
        assert value[key] == default[key] and len(value[key]) > 1, key
assert opt["preservedDuring"] and opt["preservedAfter"] and opt["afterDestruction"]
assert opt["capturedLog"] == "" and opt["conversionHits"] == 2 and opt["cacheHits"] == 2 and opt["invalidHits"] == 2
assert not opt["invalidXmlParsed"] and opt["invalidConversion"] == "" and opt["wrongAtPredicate"] == 0
assert "Cannot find score" in opt["hostText"]
for key, marker, hits in (("noStop", "failure-no-stop|", 1), ("unwindStop", "failure-with-stop|", 2)):
    failure = opt["failure"][key]
    assert failure == {"hostIntact": True, "startHits": 1, "totalHits": hits, "wrongBeforeUnwind": 0}
    assert marker in opt["hostText"]
for name, value in probes.items():
    results[name] = {key: digest(value[key]) for key in ("converted", "cacheConversion", "svg", "midi", "timemap")}
    results[name]["trace"] = {key: item for key, item in value.items()
                              if key not in ("converted", "cacheConversion", "svg", "midi", "timemap")}

results["probeStderr"] = probe_stderr

with tempfile.TemporaryDirectory(prefix="p02-s11-") as temp:
    temp = Path(temp)
    for state in ("base", "fixed"):
        regression = results[f"{state}/regression"] = {}
        for api in ("cpp", "raw"):
            def call(mode, *arguments):
                return invoke(state, "regression", mode, data, api, *arguments)
            life, _ = call("life-fixed", *(fixtures / (n + ".mei") for n in
                           ("loaded-a", "loaded-b", "converted-a", "converted-b")))
            assert life["aAfterB"] and life["aAfterCreateC"] and life["aAfterClearB"] and life["aAfterDropB"]
            assert life["savedPointerValid"] and life["clearMatchesLoadedA"] and life["clearMatchesLoadedB"]
            assert life["filterRetainsA"] and life["filterRetainsB"] and life["repeated"]
            interaction, _ = call("interaction", fixtures / "converted-a.mei", fixtures / "converted-b.mei", temp)
            assert interaction == {"aOwn": True, "aGotB": False, "bOwn": True, "writtenA": True, "writtenB": True}
            files = {}
            for family in families:
                path = temp / "output"
                path.unlink(missing_ok=True)
                normal, _ = call("file", fixtures / "loaded-a.mei", family, path, "normal", 1)
                expected = normal["expected"]
                expected = base64.b64decode(expected) if family == "midi" else expected.encode()
                actual = path.read_bytes()
                assert normal["ok"] and actual == expected and len(actual) > 1, (state, api, family)
                path.unlink()
                cap, _ = call("file", fixtures / "loaded-a.mei", family, path, "cap", 1)
                assert not cap["ok"] and path.stat().st_size == 1, (state, api, family)
                missing, stderr = call("file", fixtures / "loaded-a.mei", family, temp / "missing/out", "missing", 1)
                assert not missing["ok"], (state, api, family)
                if family == "mei":
                    assert "Unable to write MEI to" in stderr
                files[family] = {"normal": digest(actual), "capOk": cap["ok"], "missingOk": missing["ok"]}
            sentinel = temp / "sentinel"
            sentinel.write_bytes(b"sentinel")
            invalid, stderr = call("file", fixtures / "loaded-a.mei", "svg", sentinel, "invalid", 99)
            assert not invalid["ok"] and sentinel.read_bytes() == b"sentinel" and "Page 99 does not exist" in stderr
            regression[api] = {"life": life, "interaction": interaction, "files": files, "invalidSvg": invalid}
        timing, _ = invoke(state, "regression", "timing", data, "cpp", fixtures / "repeat.mei", fixtures / "reload.mei")
        assert timing["target"]["scalar"] == 500 and timing["target-rend2"]["scalar"] == 1500
        for key, onset, quarter in (("target", 500, 1), ("target-rend2", 1500, 3)):
            detail = timing[key]["detailed"]
            assert detail["tstampOn"] == [onset] and detail["tstampOff"] == [onset + 500]
            assert detail["qfracOn"] == [[quarter, 1]] and detail["qfracOff"] == [[quarter + 1, 1]]
            assert detail["qfracDuration"] == [[1, 1]]
        assert timing["missing-id"] == {"scalar": 0, "detailed": {}}
        assert timing["reload"]["tstampOff"] == [500] and timing["reload"]["qfracDuration"] == [[1, 1]]
        regression["timing"] = {key: digest(timing.pop(key)) for key in ("svg", "midi")}
        regression["timing"]["queries"] = timing
assert results["base/regression"] == results["fixed/regression"]
args.output.write_text(json.dumps(results, indent=2, sort_keys=True) + "\n")
print("Capture, raw C and native regression checks passed for both revisions.")
