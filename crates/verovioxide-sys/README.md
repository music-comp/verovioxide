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

The default `bundled` feature selects source compilation. No-default
builds also select source unless `prebuilt` alone is enabled. Set
`VEROVIOXIDE_PREBUILT_MANIFEST` to an absolute, trusted local
`manifest.json` to use the verified archive. Invalid explicit selections
fail. With no manifest, bundled builds compile source and prebuilt-only
builds fail. `force-rebuild` always selects source. Cargo can reuse
unchanged outputs.

The `bridge` feature adds the typed transport used by the safe crate.
It also requires `VEROVIOXIDE_HEADER_DIR` when consuming a prebuilt.
See [local prebuilt instructions](https://github.com/music-comp/verovioxide/blob/main/docs/local-prebuilt.md)
for supported profiles and trust requirements.

Raw functions require the caller to uphold their documented safety and
lifetime requirements. They do not participate in the safe crate's
native-call lock. Logging and other native state can be process-global.

The [font registration example](examples/register_fonts.rs) exercises the
raw interface. First-party code is MIT OR Apache-2.0. Third-party notices
are in `third-party/`.
