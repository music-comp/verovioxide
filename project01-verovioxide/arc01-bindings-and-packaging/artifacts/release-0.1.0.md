# verovioxide 0.1.0 Release Notes

**Release Date:** January 31, 2026

We're excited to announce the first release of **verovioxide** - safe Rust bindings to the [Verovio](https://www.verovio.org/) music notation engraving library!

## Overview

verovioxide brings the power of Verovio to the Rust ecosystem, enabling high-quality music notation rendering from MEI, MusicXML, ABC notation, and other formats. This release provides a complete, idiomatic Rust API with bundled fonts and resources.

## Crates

This release includes three crates:

| Crate | Description | Size |
|-------|-------------|------|
| [`verovioxide`](https://crates.io/crates/verovioxide) | Safe, high-level Rust API | ~20 KB |
| [`verovioxide-sys`](https://crates.io/crates/verovioxide-sys) | Raw FFI bindings to Verovio C++ | ~17 KB |
| [`verovioxide-data`](https://crates.io/crates/verovioxide-data) | Bundled SMuFL fonts and resources | ~1 MB |

## Features

### Easy Installation

```bash
cargo add verovioxide
```

That's it! No system dependencies required. The first build downloads and compiles Verovio automatically.

### Multiple Input Formats

- **MEI** (Music Encoding Initiative)
- **MusicXML**
- **ABC notation**
- **Humdrum**
- **PAE** (Plaine & Easie)

### High-Quality SVG Output

```rust
use verovioxide::{Toolkit, Options};

let mut toolkit = Toolkit::new()?;
toolkit.load_file("score.mei")?;
let svg = toolkit.render_to_svg(1)?;
```

### Bundled SMuFL Fonts

All standard SMuFL music fonts are included:
- **Leipzig** (default)
- **Bravura**
- **Gootville**
- **Leland**
- **Petaluma**

### Flexible Options

```rust
let options = Options::builder()
    .scale(80)
    .page_width(2100)
    .page_height(2970)
    .font("Bravura")
    .breaks(BreakMode::Smart)
    .build();

toolkit.set_options(&options)?;
```

### Additional Output Formats

- **MIDI** rendering (base64-encoded)
- **MEI** export with transformations
- **Humdrum** export
- **Timemap** for audio synchronization

## Installation Notes

### Standard Installation

```bash
cargo add verovioxide
```

### Corporate/Restricted Networks

If your network blocks GitHub downloads, set the `VEROVIO_SOURCE_DIR` environment variable:

```bash
VEROVIO_SOURCE_DIR=/path/to/verovio cargo build
```

### Build Caching

The Verovio C++ library is compiled once and cached at `target/verovio-cache/`. Subsequent builds are fast (~1-2 seconds).

## Example

```rust
use verovioxide::{Toolkit, Options, BreakMode, Result};

fn main() -> Result<()> {
    // Create toolkit with bundled fonts
    let mut toolkit = Toolkit::new()?;

    // Configure rendering options
    let options = Options::builder()
        .scale(100)
        .page_width(2100)
        .page_height(2970)
        .breaks(BreakMode::Auto)
        .build();
    toolkit.set_options(&options)?;

    // Load and render
    toolkit.load_file("score.musicxml")?;

    println!("Rendering {} pages...", toolkit.page_count());

    for page in 1..=toolkit.page_count() {
        let svg = toolkit.render_to_svg(page)?;
        std::fs::write(format!("page-{}.svg", page), &svg)?;
    }

    Ok(())
}
```

## Supported Platforms

- **macOS** (x86_64, aarch64)
- **Linux** (x86_64, aarch64)
- **Windows** (x86_64, MSVC and GNU)

## Verovio Version

This release bundles **Verovio 5.7.0**.

## Test Coverage

- 256 tests covering the full API
- Unit tests, integration tests, and documentation tests
- CI testing on Linux, macOS, and Windows

## Acknowledgments

- [Verovio](https://www.verovio.org/) by RISM Digital - the underlying music engraving library
- [SMuFL](https://www.smufl.org/) - Standard Music Font Layout specification
- The music encoding community for MEI, MusicXML, and other formats

## Links

- [Documentation](https://docs.rs/verovioxide)
- [Repository](https://github.com/oxur/verovioxide)
- [Verovio Project](https://www.verovio.org/)

## License

Licensed under the Apache License 2.0.

Verovio is licensed under LGPL-3.0. SMuFL fonts have their respective licenses.

---

*This is the first release of verovioxide. We welcome feedback and contributions!*
