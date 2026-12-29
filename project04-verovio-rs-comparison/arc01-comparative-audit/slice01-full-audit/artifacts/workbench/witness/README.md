# Functional witness source

These programs use synthetic scores and MIDI. Copy this directory into isolated
scratch as `witness/`, with the pinned candidate checkout as `../candidate/`
and its native submodule initialized. Run from the witness directory.

```sh
cargo run --locked --bin extra
cargo run --locked --bin timing
cargo run --locked --bin layout
```

[Correction MIDI output](correction-midi.txt) and
[correction timing output](correction-timing.txt) are actual selected output
from the corrected sources. The original broad main source and output are
preserved at planning 021d0d7 and in [CDC output](../cdc-continuation01/main.log).
The current reduced main source was not rerun. The unloaded binary aborts on
the pinned native assertion and was previously run only as an isolated child.
No live audio, sanitizer or standalone native timing test was run. See the
[verification receipt](../2026.12.29-verification.md) for limits.
