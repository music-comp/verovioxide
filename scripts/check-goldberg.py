#!/usr/bin/env python3
"""Exercise the workspace's long Goldberg score using vvoxide on PATH."""
import os
from pathlib import Path
import struct
import subprocess
import tempfile
import xml.etree.ElementTree as ET

SCORE = Path(__file__).resolve().parents[1] / "examples/Goldberg-Variationen-1-and-2.musicxml"


def render(*args, success=True):
    result = subprocess.run(["vvoxide", "render", str(SCORE), *map(str, args)], capture_output=True)
    if (result.returncode == 0) != success or result.stdout:
        raise AssertionError(f"render status {result.returncode}: {result.stderr.decode(errors='replace')}")


def paths(path):
    root = ET.parse(path).getroot()
    assert root.tag == "{http://www.w3.org/2000/svg}svg"
    assert any(node.get("class") == "note" for node in root.iter())
    return [node.get("d") for node in root.iter() if node.tag.endswith("}path") and node.get("d")]


def png(path):
    data = path.read_bytes()
    assert data[:8] == b"\x89PNG\r\n\x1a\n" and data[12:16] == b"IHDR"
    width, height = struct.unpack(">II", data[16:24])
    assert width > 0 and height > 0
    return data


def main():
    with tempfile.TemporaryDirectory(prefix="vvoxide-goldberg-") as tmp:
        work = Path(tmp)
        pattern = work / "score-{page}.svg"
        first, second = work / "score-001.svg", work / "score-002.svg"
        second.write_bytes(b"sentinel")
        render("--all-pages", "-o", pattern, success=False)
        assert not first.exists() and second.read_bytes() == b"sentinel"
        render("--all-pages", "-o", pattern, "--force", "--scale", "30")
        pages = sorted(work.glob("score-*.svg"))
        assert len(pages) >= 2
        assert paths(first) != paths(second)
        for i, page in enumerate(pages, 1):
            assert page.name == f"score-{i:03}.svg"
            single = work / "single.svg"
            render("--page", i, "--scale", "30", "-o", single, "--force")
            assert paths(page) == paths(single)
        render("--all-pages", "-o", work / "book-{page}.png", "--scale", "15")
        assert png(work / "book-001.png") != png(work / "book-002.png")
        before = first.read_bytes()
        # A hard-linked destination aliases another output. The CLI must reject it.
        second.unlink()
        os.link(first, second)
        render("--all-pages", "-o", pattern, "--force", success=False)
        assert first.read_bytes() == before and second.read_bytes() == before
        print(f"Goldberg: {len(pages)} SVG pages and PNG book verified")


if __name__ == "__main__":
    main()
