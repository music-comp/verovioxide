# verovioxide-sys

Raw C bindings to [Verovio](https://www.verovio.org/). Most applications
should use the safe [verovioxide](https://crates.io/crates/verovioxide) crate.

Add the raw bindings to your `Cargo.toml`.

```toml
[dependencies]
verovioxide-sys = "0.4"
```

For linked builds, Cargo compiles the [pinned music-comp Verovio 6.5.0 fork](https://github.com/music-comp/verovio/tree/1bd63c49c5fbb148af60a26f964b7e63ad30bbd5). A C/C++ toolchain is required.
The [docs.rs build environment](https://docs.rs/about/builds) sets
`DOCS_RS=1`. In that environment the build script skips native compilation
and linking so Rustdoc can document the Rust declarations within the memory
limit. Leave this variable unset for regular builds, tests and local docs.

The crate includes a verified portable subset of the pinned source and builds
without a native-source download. Set `VEROVIO_SOURCE_DIR` to select a
matching full local source tree instead. On macOS set `MACOSX_DEPLOYMENT_TARGET=13.3`
for the entire consumer build.

The default `bundled` feature selects source compilation. No-default
builds also select source unless `prebuilt` alone is enabled. Set
`VEROVIOXIDE_PREBUILT_MANIFEST` to an absolute, trusted local
`manifest.json` to use the verified archive. Invalid explicit selections
fail. With no manifest, bundled builds compile source and prebuilt-only
builds fail. `force-rebuild` always selects source. Cargo can reuse
unchanged outputs.

The `bridge` feature adds the typed transport used by the safe crate.
It uses the bundled headers by default. Set `VEROVIOXIDE_HEADER_DIR` to
select matching full-source headers for a prebuilt.
See [local prebuilt instructions](https://github.com/music-comp/verovioxide/blob/main/docs/local-prebuilt.md)
for supported profiles and trust requirements.

Raw functions require the caller to uphold their documented pointer and
lifetime requirements. Binding-owned raw and CXX calls share a native entry
lock. Foreign native clients must coordinate separately. Logging and other
native state can be process-global. After a caught exception, inspect the
thread-local diagnostic with `verovioxide_raw_take_error` and destroy the
affected handle. The raw default stderr capture policy remains active.

The [font registration example](examples/register_fonts.rs) exercises the
raw interface. First-party code is MIT OR Apache-2.0. Third-party notices
are in `third-party/`.
