#!/bin/sh
set -eu
# Package-owned fixtures must match the canonical workspace fixtures exactly.
diff -ru test-fixtures crates/verovioxide/tests/fixtures
diff -ru test-fixtures crates/verovioxide-cli/tests/fixtures
# The raw crate packages this same minimal score for its ABI output test.
cmp test-fixtures/mei/simple.mei crates/verovioxide-sys/tests/fixtures/simple.mei

# The raw importer control uses the canonical MusicXML score.
cmp test-fixtures/musicxml/simple.musicxml crates/verovioxide-sys/tests/fixtures/simple.musicxml

# Avoid silently interpreting the reference scores as Verovio's development MEI version.
python3 - <<'PY'
from pathlib import Path
import xml.etree.ElementTree as ET

for score in sorted(Path("test-fixtures/mei").glob("*.mei")):
    if not ET.parse(score).getroot().get("meiversion"):
        raise SystemExit(f"{score} requires an explicit meiversion")
PY
