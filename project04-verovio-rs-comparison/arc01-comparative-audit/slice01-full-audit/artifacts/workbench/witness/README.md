# Functional witness source

These standalone programs use synthetic scores and MIDI bytes. Copy this directory into isolated scratch as `witness/`, with the pinned candidate checkout as `../candidate/` and its native submodule initialized. The manifest deliberately points to that relative path. Run from a scratch directory because the main program writes two PDF files to its working directory.

```sh
cargo run --locked --bin verovio-audit-witness
cargo run --locked --bin extra
cargo run --locked --bin layout
# Optional isolated process, expected to abort on the pinned version
cargo run --locked --bin unloaded
```

The lock records the witness resolution. The candidate and fallback lock snapshots in the parent directory document separate workspace resolutions. The programs print observations, and the layout control asserts differing dimensions. The separate `unloaded` binary exercises an ordinary unloaded query and aborts on the pinned native assertion. Run it only as an isolated child. No hardware playback or sanitizer behavior was tested.
