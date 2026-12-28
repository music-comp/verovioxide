# verovioxide 0.1.1 Release Notes

**Release Date:** February 1, 2026

This patch release adds faster build options and fixes Windows compatibility.

## What's New

### Prebuilt Binaries for Faster Builds

The first build of verovioxide compiles the Verovio C++ library from source, which takes several minutes. This release adds the `prebuilt` feature to download pre-compiled libraries instead:

```toml
[dependencies]
verovioxide = "0.1.1"
verovioxide-sys = { version = "0.1.1", features = ["prebuilt"] }
```

Prebuilt binaries are available for:
- macOS (x86_64, aarch64)
- Linux (x86_64, aarch64)
- Windows (x86_64 MSVC)

If prebuilt binaries aren't available for your platform, the build automatically falls back to compiling from source.

### Feature Flags (verovioxide-sys)

| Feature | Default | Description |
|---------|---------|-------------|
| `bundled` | Yes | Compile Verovio C++ library from source |
| `prebuilt` | No | Download pre-built library (faster) |
| `force-rebuild` | No | Force fresh compilation, bypassing cache |

## Bug Fixes

### Windows Build Fix

Fixed a build failure on Windows where MSVC's `cl.exe` couldn't handle the extended-length path prefix (`\\?\`) returned by `std::fs::canonicalize()`. Now uses the `dunce` crate for cross-platform path normalization.

## Documentation

- Added README files for all three crates on crates.io
- Documented prebuilt feature and build caching in main README
- Added `VEROVIO_SOURCE_DIR` documentation for corporate/restricted networks

## CI Updates

- Updated GitHub Actions workflow for retired macOS-13 runners
- Added workflow to build and publish prebuilt binaries on release

## Upgrade Guide

This is a drop-in replacement for 0.1.0:

```bash
cargo update -p verovioxide
```

Or to use prebuilt binaries:

```bash
cargo add verovioxide-sys --features prebuilt
```

## Links

- [Documentation](https://docs.rs/verovioxide)
- [Repository](https://github.com/oxur/verovioxide)
- [Changelog](https://github.com/oxur/verovioxide/releases)

## Full Changelog

- Add prebuilt feature for faster builds from crates.io
- Fix Windows build: use dunce to avoid `\\?\` path prefix
- Add README files for crates.io display
- Document prebuilt feature and build caching in README
- Update CI for retired macOS-13 runners
