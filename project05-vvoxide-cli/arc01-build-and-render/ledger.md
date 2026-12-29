# Build and engrave · composition ledger

All rows remain open. Record the exact revision, evidence path, observed result and reviewer when each is resolved.

| ID | Criterion | Verify | Significance | Origin | Status | Evidence | Notes |
| --- | --- | --- | --- | --- | --- | --- | --- |
| P05-A01-01 | Built file matches this invocation | Test debug and release, custom CARGO_TARGET_DIR, target triple, executable suffix, stale binary, other bin files and failed compile. Check git check-ignore and run the resulting file. | correctness-grade | Duncan · 2026-12-29 | open | | |
| P05-A01-02 | Rendering matches the library | Use known fixtures to verify SVG structure, PNG dimensions, page count/order, resources and fonts. Check isolated no-default dependency features, a native-only JSON key plus flag precedence, error codes, unwritable destinations and page bounds. | correctness-grade | Duncan · 2026-12-29 | open | | |
