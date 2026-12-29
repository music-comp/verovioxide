# verovioxide-sys

Raw C bindings to [Verovio](https://www.verovio.org/). Most applications
should use the safe [verovioxide](https://crates.io/crates/verovioxide) crate.

```toml
[dependencies]
verovioxide-sys = "0.3"
```

The build compiles stock Verovio 6.5.0. A C/C++ toolchain is required.
Set `VEROVIO_SOURCE_DIR` to a matching local source tree to avoid downloading
the pinned source archive. On macOS set `MACOSX_DEPLOYMENT_TARGET=13.3`
for the entire consumer build.

The default `bundled` feature selects source compilation. No-default builds
also select source unless `prebuilt` alone is enabled, which currently
reports an error because no verified 6.5.0 prebuilt is available. The
`bridge` feature enables the typed CXX transport used by the safe crate.
`force-rebuild` selects bundled source when prebuilt is also enabled.
Cargo can reuse unchanged outputs. Use a new `CARGO_TARGET_DIR` for a
fresh build.

Raw functions require the caller to uphold their documented safety and
lifetime requirements. They do not participate in the safe crate's
native-call lock. Logging and other native state can be process-global.

The [font registration example](examples/register_fonts.rs) exercises the
raw interface. First-party code is MIT OR Apache-2.0. Third-party notices
are in `third-party/`.
