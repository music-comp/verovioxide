# verovioxide-sys

Unsafe C bindings to stock Verovio 6.5.0, plus the legacy editInfo alias.
See verovioxide for the safe Rust interface. The native C API has shared
global state and no exception barrier. Copy returned strings before
subsequent calls and serialize operations involving shared state.

## Build

The default `bundled` feature compiles the C++ and C sources. Supply a
C++20 compiler and C compiler. A checkout with the Verovio submodule is
preferred. Without it, the build downloads the pinned, hash-verified
source archive into OUT_DIR. For offline builds set
`VEROVIO_SOURCE_DIR=/path/to/verovio` to a 6.5.0 source tree.

`prebuilt` selects a verified release archive when one exists. No 6.5.0
prebuilt is available yet, so bundled builds fall back to source and
prebuilt-only builds fail explicitly. `force-rebuild` selects bundled
compilation. Cargo reuses unchanged outputs; a fresh CARGO_TARGET_DIR
requests a fresh compilation.

OUT_DIR contains verovio-build-identity.json, recording source, compiler
configuration and archive hashes. The native ABI remains unguarded.

## Font registration

Run `cargo run -p verovioxide-sys --example register_fonts` in the workspace.
The example registers text and music fonts from bytes, Base64 and files.
Supply your own font data and matching SMuFL metadata for music fonts.
The returned family is canonical and can differ from the alias. Copy
returned strings immediately. Check lengths and NUL termination.

## License

First-party code is MIT OR Apache-2.0. Verovio is LGPL-3.0 and the native
components retain their own terms. See NOTICE and third-party/.
