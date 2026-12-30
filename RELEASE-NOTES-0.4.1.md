# Verovioxide 0.4.1

This patch keeps the 0.4 Rust API and the `vvoxide` commands compatible
with 0.4.0. It targets Verovio 6.5.0 and requires Rust 1.85 or later.

## Changes

- The neume editor checks for a source layer before looking up its staff
  in `changeStaff` and `changeStaffTo`. A missing layer now follows the
  existing failure path. The editor also checks the destination layer
  directly, without asserting a constant enum value.
- The sys build script skips C++ compilation in the docs.rs environment.
  This addresses the memory exhaustion seen while documenting the safe
  library and the CLI. Normal builds still compile the verified, bundled
  source. CI generates documentation from unpacked crates and then links
  and runs a consumer in the same target directory.
- The example MEI scores declare their version so Verovio can interpret
  them without falling back to a development schema.
- The README maps the documented C++ Toolkit to Rust and identifies the
  unwrapped helpers. CI now keeps separate native caches for stable and
  beta, reports per-job cache use and runs checkout and cache on Node 24.

## Upgrading

The four workspace crates move together to 0.4.1. A Cargo dependency on
`verovioxide = "0.4"` already permits this update. To update the CLI, use
`cargo install --locked --version '=0.4.1' verovioxide-cli`. On macOS,
set `MACOSX_DEPLOYMENT_TARGET=13.3` for the full build.

If you supply a native checkout or a trusted local prebuilt, use
[the new fork commit](https://github.com/music-comp/verovio/commit/1bd63c49c5fbb148af60a26f964b7e63ad30bbd5)
and regenerate the manifest and archive. A 0.4.0 prebuilt is incompatible.
The default Cargo build needs no separate native download.
