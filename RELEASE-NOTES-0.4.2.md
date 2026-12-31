# Verovioxide 0.4.2

This patch fixes the Rustdoc errors that prevented docs.rs from building
the [0.4.1 safe library documentation](https://docs.rs/crate/verovioxide/0.4.1/builds/6300191).
The API docs now describe PNG feature requirements and version history
in plain text. The same feature flags still control which APIs are available.

CI checks both the docs.rs build environment and its Rustdoc configuration
with warnings denied. The offline package test also checks that a normal
build can link Verovio and render a score after generating documentation.

## Upgrading

All four crates move to 0.4.2. The Rust API, CLI commands, Rust 1.85 minimum
and [Verovio 6.5.0 source](https://github.com/music-comp/verovio/commit/1bd63c49c5fbb148af60a26f964b7e63ad30bbd5)
are unchanged from 0.4.1. A dependency on `verovioxide = "0.4"` already
allows this update. Regenerate any local prebuilt bundle for the new crate
version. The bundled source needs no extra steps.

To update the CLI, run `cargo install --locked --version '=0.4.2' verovioxide-cli`.
On macOS, first run `export MACOSX_DEPLOYMENT_TARGET=13.3`.
