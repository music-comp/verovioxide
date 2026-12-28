# Slice 03 · Examples, CI and documentation

[Arc 01](../arc-plan.md) · [Step register](ledger.md) · [Shared checks](../ledger.md)

Expose the safe API through examples, documentation and CI. `6cd496d`
(2026-01-31) adds the three phase 6 programs, the CI workflow and README.
The earlier tree sketch lists render_mei. The detailed steps and landed
examples use render_all_pages instead. License files and NOTICE were already
present from `ea4789e`. Later evidence includes screenshots (`3897610`),
documentation changes (`5623d61`) and the Bach example (`ba3f627`).
The [audit](../../artifacts/documentation-audit.md) covers all three crates.
The original nested README sample below contains paths relative to the
implementation checkout.

The source is the 2026-02-02 Final revision of 0001 at `ae4d85a`.
No separate exit gate or assignment was recovered. The shared checklist
belongs to the arc. The implementation sketches below describe the proposal.

## Version History

- 2026-12-28 · v1.0 · Historical reconstruction from 0001 at `4ed1710`.
  The original record below is preserved as evidence, including its terminology.

<details>
<summary>Historical source · crates/design/docs/06-final/0001-verovioxide-implementation-plan.md · lines 675–1113</summary>

````text
<!-- original crates/design/docs/06-final/0001-verovioxide-implementation-plan.md 675-1113 -->
### Phase 6: Examples

1. **Create `crates/verovioxide/examples/render_musicxml.rs`**

   ```rust
   //! Render a MusicXML file to SVG
   //!
   //! Usage: cargo run --example render_musicxml <input.musicxml> [output.svg]

   use std::fs;
   use verovioxide::{Toolkit, Options};

   fn main() -> verovioxide::Result<()> {
       let args: Vec<String> = std::env::args().collect();

       if args.len() < 2 {
           eprintln!("Usage: {} <input.musicxml> [output.svg]", args[0]);
           std::process::exit(1);
       }

       let input_file = &args[1];
       let output_file = args.get(2).map(String::as_str).unwrap_or("output.svg");

       println!("Initializing Verovio toolkit...");
       let mut toolkit = Toolkit::new()?;
       println!("Verovio version: {}", toolkit.version());

       let options = Options::new()
           .scale(40)
           .adjust_page_height(true);
       toolkit.set_options(&options)?;

       println!("Loading {}...", input_file);
       let musicxml = fs::read_to_string(input_file)?;
       toolkit.load_data(&musicxml)?;

       let page_count = toolkit.page_count();
       println!("Loaded {} page(s)", page_count);

       println!("Rendering page 1...");
       let svg = toolkit.render_to_svg(1)?;
       fs::write(output_file, &svg)?;

       println!("Written to {}", output_file);
       Ok(())
   }
   ```

2. **Create `crates/verovioxide/examples/render_all_pages.rs`**

   ```rust
   //! Render all pages of a music file to separate SVGs
   //!
   //! Usage: cargo run --example render_all_pages <input> <output_prefix>

   use std::fs;
   use verovioxide::{Toolkit, Options};

   fn main() -> verovioxide::Result<()> {
       let args: Vec<String> = std::env::args().collect();

       if args.len() < 2 {
           eprintln!("Usage: {} <input> [output_prefix]", args[0]);
           std::process::exit(1);
       }

       let input_file = &args[1];
       let output_prefix = args.get(2).map(String::as_str).unwrap_or("page");

       let mut toolkit = Toolkit::new()?;
       println!("Verovio version: {}", toolkit.version());

       let options = Options::new()
           .scale(40)
           .page_width(2100)
           .page_height(2970);  // A4-ish proportions
       toolkit.set_options(&options)?;

       let data = fs::read_to_string(input_file)?;
       toolkit.load_data(&data)?;

       let page_count = toolkit.page_count();
       println!("Rendering {} pages...", page_count);

       for page in 1..=page_count {
           let svg = toolkit.render_to_svg(page)?;
           let filename = format!("{}-{:03}.svg", output_prefix, page);
           fs::write(&filename, &svg)?;
           println!("  Written: {}", filename);
       }

       println!("Done!");
       Ok(())
   }
   ```

3. **Create `crates/verovioxide/examples/render_abc.rs`**

   ```rust
   //! Render ABC notation to SVG
   //!
   //! Usage: cargo run --example render_abc

   use std::fs;
   use verovioxide::{Toolkit, Options};

   fn main() -> verovioxide::Result<()> {
       let mut toolkit = Toolkit::new()?;
       println!("Verovio version: {}", toolkit.version());

       let options = Options::new()
           .scale(40)
           .adjust_page_height(true);
       toolkit.set_options(&options)?;

       // Simple ABC tune
       let abc = r#"
   X:1
   T:Twinkle Twinkle Little Star
   C:Traditional
   M:4/4
   L:1/4
   K:C
   CC GG|AA G2|FF EE|DD C2|
   GG FF|EE D2|GG FF|EE D2|
   CC GG|AA G2|FF EE|DD C2|
   "#;

       println!("Loading ABC notation...");
       toolkit.load_data(abc)?;

       let svg = toolkit.render_to_svg(1)?;
       fs::write("twinkle.svg", &svg)?;

       println!("Written to twinkle.svg");
       Ok(())
   }
   ```

---

### Phase 7: CI Setup

**Create `.github/workflows/ci.yml`**

```yaml
name: CI

on:
  push:
    branches: [main]
  pull_request:
    branches: [main]

env:
  CARGO_TERM_COLOR: always
  RUST_BACKTRACE: 1

jobs:
  test:
    name: Test (${{ matrix.os }}, ${{ matrix.rust }})
    runs-on: ${{ matrix.os }}
    strategy:
      fail-fast: false
      matrix:
        os: [ubuntu-latest, macos-latest]
        rust: [stable, beta]

    steps:
      - name: Checkout
        uses: actions/checkout@v4
        with:
          submodules: recursive

      - name: Install Rust
        uses: dtolnay/rust-toolchain@master
        with:
          toolchain: ${{ matrix.rust }}

      - name: Cache cargo
        uses: Swatinem/rust-cache@v2

      - name: Install dependencies (Ubuntu)
        if: matrix.os == 'ubuntu-latest'
        run: |
          sudo apt-get update
          sudo apt-get install -y cmake build-essential pkg-config

      - name: Install dependencies (macOS)
        if: matrix.os == 'macos-latest'
        run: |
          brew install cmake

      - name: Build
        run: cargo build --workspace --all-features

      - name: Run tests
        run: cargo test --workspace --all-features

      - name: Run examples
        run: |
          cargo run --example render_musicxml -- test-fixtures/musicxml/simple.musicxml /tmp/test-output.svg
          test -f /tmp/test-output.svg
          echo "SVG file created successfully"

  fmt:
    name: Formatting
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt
      - run: cargo fmt --all -- --check

  clippy:
    name: Clippy
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
        with:
          submodules: recursive
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: clippy
      - name: Install dependencies
        run: |
          sudo apt-get update
          sudo apt-get install -y cmake build-essential pkg-config
      - run: cargo clippy --workspace --all-features -- -D warnings

  docs:
    name: Documentation
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v4
        with:
          submodules: recursive
      - uses: dtolnay/rust-toolchain@stable
      - name: Install dependencies
        run: |
          sudo apt-get update
          sudo apt-get install -y cmake build-essential pkg-config
      - run: cargo doc --workspace --all-features --no-deps
        env:
          RUSTDOCFLAGS: -D warnings
```

---

### Phase 8: Documentation

1. **Create `README.md`**

   ```markdown
   # verovioxide

   [![CI](https://github.com/oxur/verovioxide/actions/workflows/ci.yml/badge.svg)](https://github.com/oxur/verovioxide/actions/workflows/ci.yml)
   [![Crates.io](https://img.shields.io/crates/v/verovioxide.svg)](https://crates.io/crates/verovioxide)
   [![Documentation](https://docs.rs/verovioxide/badge.svg)](https://docs.rs/verovioxide)

   Safe Rust bindings to [Verovio](https://www.verovio.org/), the music notation
   engraving library.

   ## Features

   - 🎼 Render MusicXML, MEI, ABC, and Humdrum notation to SVG
   - 🎨 Bundled SMuFL fonts (Leipzig, Bravura, Gootville, Leland, Petaluma)
   - 🔒 Type-safe options API with serde serialization
   - 📦 No runtime dependencies (statically linked Verovio)
   - 🦀 Safe Rust wrapper over C FFI

   ## Installation

   Add to your `Cargo.toml`:

   ```toml
   [dependencies]
   verovioxide = "0.1"
   ```

   ## Quick Start

   ```rust
   use verovioxide::{Toolkit, Options};

   fn main() -> verovioxide::Result<()> {
       // Create toolkit with bundled fonts
       let mut toolkit = Toolkit::new()?;

       // Configure rendering options
       let options = Options::new()
           .scale(40)
           .adjust_page_height(true);
       toolkit.set_options(&options)?;

       // Load MusicXML (also supports MEI, ABC, Humdrum)
       let musicxml = std::fs::read_to_string("score.musicxml")?;
       toolkit.load_data(&musicxml)?;

       // Render each page to SVG
       for page in 1..=toolkit.page_count() {
           let svg = toolkit.render_to_svg(page)?;
           std::fs::write(format!("page-{}.svg", page), &svg)?;
       }

       Ok(())
   }
   ```

   ## Supported Input Formats

   | Format | Extensions | Notes |
   |--------|------------|-------|
   | MusicXML | `.musicxml`, `.xml`, `.mxl` | Most common interchange format |
   | MEI | `.mei` | Music Encoding Initiative |
   | ABC | `.abc` | Simple text-based notation |
   | Humdrum | `.krn` | Requires `humdrum` feature |

   ## Feature Flags

   | Feature | Default | Description |
   |---------|---------|-------------|
   | `bundled-data` | ✓ | Include Leipzig font |
   | `font-bravura` | | Include Bravura font |
   | `font-leland` | | Include Leland font |
   | `font-petaluma` | | Include Petaluma font |
   | `font-gootville` | | Include Gootville font |
   | `all-fonts` | | Include all available fonts |

   ## Building from Source

   ```bash
   # Clone with submodules
   git clone --recursive https://github.com/oxur/verovioxide.git
   cd verovioxide

   # Build
   cargo build --release

   # Run tests
   cargo test

   # Run example
   cargo run --example render_musicxml -- path/to/score.musicxml output.svg
   ```

   ## License

   This project is dual-licensed under MIT OR Apache-2.0, at your option.

   **Note:** This project links against [Verovio](https://github.com/rism-digital/verovio)
   (LGPL-2.1-or-later) and includes SMuFL fonts (SIL Open Font License 1.1).
   See [NOTICE](NOTICE) for full attribution.

   ## Acknowledgments

   - [Verovio](https://www.verovio.org/) by RISM Digital
   - [SMuFL](https://www.smufl.org/) Standard Music Font Layout

   ```

2. **Create `NOTICE`**

   ```
   verovioxide
   Copyright (c) 2024 oxur contributors

   This project is licensed under the MIT License or Apache License 2.0,
   at your option.

   ---

   This project includes or links to the following third-party components:

   Verovio - Music notation engraving library
   Copyright (c) RISM Digital Center and contributors
   Licensed under LGPL-2.1-or-later
   https://github.com/rism-digital/verovio

   Leipzig Font
   Copyright (c) 2018 RISM Digital Center
   Licensed under SIL Open Font License 1.1

   Bravura Font
   Copyright (c) Steinberg Media Technologies GmbH
   Licensed under SIL Open Font License 1.1

   Gootville Font
   Copyright (c) MuseScore BVBA
   Licensed under SIL Open Font License 1.1

   Leland Font
   Copyright (c) MuseScore BVBA
   Licensed under SIL Open Font License 1.1

   Petaluma Font
   Copyright (c) Steinberg Media Technologies GmbH
   Licensed under SIL Open Font License 1.1
   ```

3. **Create `LICENSE-MIT`**

   ```
   MIT License

   Copyright (c) 2024 oxur contributors

   Permission is hereby granted, free of charge, to any person obtaining a copy
   of this software and associated documentation files (the "Software"), to deal
   in the Software without restriction, including without limitation the rights
   to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
   copies of the Software, and to permit persons to whom the Software is
   furnished to do so, subject to the following conditions:

   The above copyright notice and this permission notice shall be included in all
   copies or substantial portions of the Software.

   THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
   IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
   FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
   AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
   LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
   OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
   SOFTWARE.
   ```

4. **Create `LICENSE-APACHE`**

   ```
                                    Apache License
                              Version 2.0, January 2004
                           http://www.apache.org/licenses/

      [Full Apache 2.0 license text - use standard template]
   ```

---

<!-- end original -->
````

</details>
