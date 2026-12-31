# Local native prebuilts

Rebuild local bundles for 0.4.2. The manifest checks the crate version even though the native source is unchanged from 0.4.1. The current source pin is [1bd63c49](https://github.com/music-comp/verovio/tree/1bd63c49c5fbb148af60a26f964b7e63ad30bbd5).
Regenerate the core and manifest for this pin. Earlier bundles, including 0.4.0,
are incompatible even though both builds report engine version 6.5.0.

The prebuilt feature accepts a caller-selected **trusted local** manifest.
The caller must establish the provenance of that manifest and archive.
SHA256 detects a mismatch with the selected manifest. It does not
authenticate an arbitrary download. There is no remote prebuilt lookup.

## Produce and consume

The following commands use a fresh local directory and the host-native
release profile. On macOS export `MACOSX_DEPLOYMENT_TARGET=13.3` for both
producer and consumer. Use the same Rust profile, C/C++ toolchain and native
runtime for both.

```bash
work=$(mktemp -d)
export CARGO_TARGET_DIR="$work/producer"
cargo build -p verovioxide-sys --no-default-features --release --locked \
  --message-format=json > "$work/build.json"
target=$(rustc -vV | sed -n 's/^host: //p')
scripts/export-prebuilt.py --cargo-json "$work/build.json" \
  --target "$target" --output "$work/core"
export VEROVIOXIDE_PREBUILT_MANIFEST="$work/core/manifest.json"
export VEROVIOXIDE_HEADER_DIR="$PWD/verovio"
export CARGO_TARGET_DIR="$work/consumer"
cargo test -p verovioxide-sys --no-default-features --features prebuilt --release --locked
cargo test -p verovioxide --features prebuilt --release --locked
```

Raw-only consumption needs no engine source or headers and does not use the
Rust cxx transport. Both modes probe the default C and C++ compilers, including
the C++ standard <string> header and runtime ABI macros. Install the matching
compiler toolchain, standard headers and runtime used by the producer. The safe crate
compiles its CXX bridge locally using the bundled verified headers by default.
`VEROVIOXIDE_HEADER_DIR` can select a matching full pinned source tree. A supplied `VEROVIO_SOURCE_DIR`
is also checked against the fork input identity. The selected bundle is
read only. Cargo owns its copied archive under OUT_DIR.

With the prebuilt feature enabled, an explicit manifest is required for
prebuilt-only builds. An invalid selected manifest or archive fails the
build even when bundled source is available. With bundled source enabled
and no manifest selected, the build compiles source. `force-rebuild`
always selects source and ignores the manifest. Cargo can reuse unchanged
outputs. A fresh target directory requests a fresh compilation.

## Contract

Schema 1 uses `manifest.json` and the fixed name `libverovio.a`. The
manifest is limited to 64 KiB and the archive to 2 GiB. It records the
archive length and SHA256 separately from the portable identity. The
identity binds the crate version, Verovio pin and consumed-input/header
hash, raw ABI and shim/recipe hashes, target, profile, deployment target,
compiler versions and effective flags, and C++ runtime ABI macros.
The manifest retains the producer build hash. Cargo's original
`verovio-build-identity.json` in the producer OUT_DIR holds the full build inputs
and unnormalized compiler arguments. Use `--diagnostics <new-local-file>` with
the exporter to retain a separate copy before removing the Cargo target.
This local diagnostic can contain absolute paths. Keep it out of distributed
assets. Absolute build paths are excluded from portable identity.

The supported contract is deliberately limited to host-native macOS and
GNU/Linux with default toolchain selection, C++ exceptions and RTTI,
libc++ ABI 1 or the libstdc++ C++11 ABI. Custom compiler flags, runtime
overrides and cross builds are rejected for prebuilt use. Matching a
fingerprint does not establish native exception safety or isolate global
state. Native assertions, invalid pointers, termination and allocation exhaustion remain outside the recovery guarantees. Foreign clients and process-global logging require separate coordination.

A future authorised 0.4.2 release may package verified bundles under
`music-comp/verovioxide`'s unprefixed `0.4.2` tag. A proposed asset name is
`verovio-6.5.0-<target>-cabi-fork-guarded-v1-bindings-<bindings-sha256>-<profile>-<identity-sha256>.tar.gz`.
The binding digest is the schema's `src/bindings.rs` recipe hash. The identity
digest is SHA256 of the portable object serialized as UTF-8 JSON with sorted
keys and compact separators. This distinguishes runtime, toolchain and
configuration variants. The future download path is
`https://github.com/music-comp/verovioxide/releases/download/0.4.2/<asset-name>`.
Each asset would contain the schema-1 manifest and archive. Keep the optional
local diagnostic file outside the asset. Assets require
independent policy-dependent verification and trusted digest distribution.
No such asset is assumed or downloaded by the build.
