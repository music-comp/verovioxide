# Verovioxide

[![][build-badge]][build]
[![][crate-badge]][crate]
[![][tag-badge]][tag]
[![][docs-badge]][docs]

[![][logo]][logo-large]

*Safe Rust bindings to the [Verovio](https://www.verovio.org/) music notation engraving library*

## Features

- **Multi-format input**: Load MusicXML, MEI, ABC, Humdrum, and Plaine & Easie notation
- **Multi-format output**: Render to SVG, export to MEI/Humdrum/PAE, generate MIDI
- **Bundled fonts**: Leipzig and Bravura (SMuFL-compliant)
- **Type-safe API**: Builder pattern for options with serde serialization
- **Zero runtime dependencies**: Verovio statically linked
- **Complete API coverage**: 100% of the Verovio C++ API wrapped in safe Rust
- **Tested Rust API**: Workspace coverage is reported by `make coverage`, excluding sys and native code
- **PNG support**: Verovioxide extends beyond the Verovio C++ API with PNG output (in-memory and to-file)

## Installation

```bash
cargo add verovioxide
```

The first build compiles the Verovio C++ library from source, which takes several minutes. Subsequent builds use cached artifacts and are fast.

### Prebuilt binaries

No verified Verovio 6.5.0 prebuilt is available yet. The default bundled
build compiles from source. See the sys crate for feature selection.

## Quick Start

```rust
use verovioxide::{Toolkit, Options, Result, Svg};
use std::path::Path;

fn main() -> Result<()> {
    // Create a Verovio toolkit with bundled resources
    let mut voxide = Toolkit::new()?;

    // Load notation (format auto-detected)
    voxide.load(Path::new("score.musicxml"))?;

    // Configure rendering
    let options = Options::builder()
        .scale(100)
        .adjust_page_height(true)
        .build();
    voxide.set_options(&options)?;
    voxide.render_to("score.svg")?;
    Ok(())
}
```

## Rendering

Verovioxide provides a unified render API with builder pattern for type-safe, consistent output.

### In-Memory Rendering

Use `render()` with format builders:

```rust
use verovioxide::{Svg, Midi, Mei, Timemap, Humdrum, Pae, ExpansionMap};

// SVG rendering
let svg: String = voxide.render(Svg::page(1))?;           // Single page
let svg: String = voxide.render(Svg::page(1).with_declaration())?;
let pages: Vec<String> = voxide.render(Svg::all_pages())?; // All pages
let pages: Vec<String> = voxide.render(Svg::pages(2, 5))?; // Page range

// Other formats
let midi: String = voxide.render(Midi)?;          // Base64-encoded MIDI
let mei: String = voxide.render(Mei)?;            // MEI XML
let humdrum: String = voxide.render(Humdrum)?;    // Humdrum/Kern
let pae: String = voxide.render(Pae)?;            // Plaine & Easie
let timemap: String = voxide.render(Timemap)?;    // JSON timing data
let expansion: String = voxide.render(ExpansionMap)?;
```

### File Rendering

Use `render_to()` for simple cases (format inferred from extension):

```rust
voxide.render_to("output.svg")?;    // SVG page 1
voxide.render_to("output.mid")?;    // MIDI
voxide.render_to("output.mei")?;    // MEI
```

Use `render_to_as()` for explicit control:

```rust
voxide.render_to_as("output.svg", Svg::page(3))?;        // Specific page
voxide.render_to_as("output.svg", Svg::all_pages())?;    // Creates output/ directory
voxide.render_to_as("output.json", Timemap)?;            // Disambiguate .json
```

### Format-Specific Options

Timemap and MEI support typed options:

```rust
// Timemap with options
let timemap = voxide.render(
    Timemap::with_options()
        .include_measures(true)
        .include_rests(false)
)?;

// MEI with options
let mei = voxide.render(
    Mei::with_options()
        .remove_ids(true)
        .page_based(false)
)?;
```

### Page Information

```rust
let count = voxide.page_count();
println!("Document has {} pages", count);
```

### Legacy Methods

The original render methods remain available for backwards compatibility:

```rust
let svg = voxide.render_to_svg(1)?;
let pages = voxide.render_all_pages()?;
let mei = voxide.get_mei()?;
let humdrum = voxide.get_humdrum()?;
let midi = voxide.render_to_midi()?;
let timemap = voxide.render_to_timemap()?;
```

## Querying Elements

Verovioxide provides a unified query API with type-safe return values.

### Element Queries

Use `get()` with query types for type-safe element information:

```rust
use verovioxide::{Toolkit, Page, Attrs, Time, Times};
use std::path::Path;

let mut voxide = Toolkit::new()?;
voxide.load(Path::new("score.mei"))?;

// Get page containing an element
let page: u32 = voxide.get(Page::of("note-001"))?;

// Get element attributes as JSON
let attrs: String = voxide.get(Attrs::of("note-001"))?;

// Get timing information
let time: f64 = voxide.get(Time::of("note-001"))?;
let times: String = voxide.get(Times::of("note-001"))?;
```

### Time-Based Queries

```rust
use verovioxide::{Toolkit, Elements};

// Get elements sounding at 5000ms
let elements: String = voxide.get(Elements::at(5000))?;
```

### Descriptive Features

```rust
use verovioxide::{Toolkit, Features};

let features: String = voxide.get(Features)?;
```

### Legacy Methods

The original query methods remain available for backwards compatibility:

```rust
let page = voxide.get_page_with_element("note-001")?;
let attrs = voxide.get_element_attr("note-001")?;
let time = voxide.get_time_for_element("note-001")?;
let elements = voxide.get_elements_at_time(5000)?;
```

## Configuration

### Options Builder

The `Options` builder provides type-safe configuration:

```rust
use verovioxide::{Options, BreakMode, HeaderMode, FooterMode};

let options = Options::builder()
    // Page dimensions (MEI units, 10 units = 1mm)
    .page_width(2100)      // A4 width
    .page_height(2970)     // A4 height
    .adjust_page_height(true)

    // Margins
    .page_margin(50)
    .page_margin_top(100)

    // Scale and spacing
    .scale(100)            // Percentage
    .spacing_staff(12)
    .spacing_system(6)

    // Font
    .font("Leipzig")       // or "Bravura"
    .lyric_size(4.5)

    // Layout
    .breaks(BreakMode::Auto)
    .header(HeaderMode::None)
    .footer(FooterMode::None)

    // SVG output
    .svg_view_box(true)
    .svg_remove_xlink(true)
    .svg_css("svg { background: white; }")

    // Transposition
    .transpose("M2")       // Up a major second

    .build();

voxide.set_options(&options)?;
```

### Available Options

| Category | Options |
|----------|---------|
| **Page** | `page_width`, `page_height`, `adjust_page_height`, `page_margin`, `page_margin_top`, `page_margin_bottom`, `page_margin_left`, `page_margin_right` |
| **Scale/Spacing** | `scale`, `spacing_staff`, `spacing_system`, `spacing_linear`, `spacing_non_linear`, `even_note_spacing`, `min_measure_width` |
| **Font** | `font`, `lyric_size` |
| **Layout** | `breaks`, `condense`, `condense_first_page`, `condense_tempo_pages`, `header`, `footer` |
| **SVG** | `svg_bounding_boxes`, `svg_view_box`, `svg_remove_xlink`, `svg_css`, `svg_format_raw` |
| **Input** | `input_from`, `mdiv_x_path_query`, `expansion` |
| **Transposition** | `transpose`, `transpose_selected_only`, `transpose_to_sounding_pitch` |

### 0.4 migration notes

The safe toolkit uses direct C++ bindings and returns owned outputs.
The four unsupported fields and builders `svg_xml_declaration`,
`svg_font_face_include`, `midi_tempo` and `midi_velocity` were removed.
Use `render_to_svg_with_declaration` for XML declarations. Configure MIDI
tempo and dynamics in the score. Font embedding is controlled by the
supported native SVG text options when appropriate.

Use `set_options_json` for additional native options and
`register_text_font` / `register_music_font` or their Base64/file variants
for runtime fonts. The safe API rejects `setLocale` except when explicitly
false. It changes process-global locale and can outlive a call. The native
and raw interfaces retain their own contracts.

Legacy infallible getters and controls keep their fallback values. Prefer
`try_*` methods to receive errors directly. A native exception poisons the
handle. Retrieve the first error with `take_native_error`, then discard the
handle. Retrieving the error does not restore the handle. Global legacy
control errors are available through `take_control_error` on the calling
thread. Native assertions, noexcept failures and allocation exhaustion are
outside the exception barrier's recovery guarantees.

Stock 6.5 default timing can disagree between scalar time and the detailed
Times response. Explicit `{"expandNever":true}` before loading is a
workaround for the documented fixture. The default is unchanged and the
native timing issue remains open for release review.

### Option Modes

```rust
// Break modes
BreakMode::Auto     // Automatic page/system breaks
BreakMode::None     // No automatic breaks
BreakMode::Encoded  // Use breaks from input file
BreakMode::Line     // Break at each line
BreakMode::Smart    // Smart break placement

// Condense modes
CondenseMode::None
CondenseMode::Auto
CondenseMode::Encoded

// Header/Footer modes
HeaderMode::None | HeaderMode::Auto | HeaderMode::Encoded
FooterMode::None | FooterMode::Auto | FooterMode::Encoded | FooterMode::Always
```

### JSON Serialization

Options can be serialized/deserialized:

```rust
let json = options.to_json()?;
let options = Options::from_json(&json)?;
```

## Supported Input Formats

| Format | Extensions | Description |
|--------|------------|-------------|
| MusicXML | `.musicxml`, `.xml`, `.mxl` | Standard music interchange format |
| MEI | `.mei` | Music Encoding Initiative XML |
| ABC | `.abc` | Text-based notation format |
| Humdrum | `.krn`, `.hmd` | Kern and other Humdrum formats |
| PAE | — | Plaine & Easie Code (RISM) |

Format detection is automatic based on file content.

## Supported Output Formats

| Format | Unified API | Description |
|--------|-------------|-------------|
| SVG | `render(Svg::page(1))` | Scalable vector graphics for display |
| MEI | `render(Mei)` | Music Encoding Initiative XML |
| Humdrum | `render(Humdrum)` | Humdrum/Kern format |
| PAE | `render(Pae)` | Plaine & Easie Code |
| MIDI | `render(Midi)` | Base64-encoded MIDI for playback |
| Timemap | `render(Timemap)` | JSON timing data for synchronization |
| Expansion Map | `render(ExpansionMap)` | JSON expansion/repeat data |
| PNG | `render(Png::page(1))` | Raster image for display/printing |

## PNG Rendering

PNG support is enabled by default via the `png` feature. It uses [resvg](https://github.com/linebender/resvg) for high-quality SVG-to-PNG conversion.

### In-Memory PNG

```rust
use verovioxide::Png;

// Basic rendering (returns Vec<u8>)
let png_bytes: Vec<u8> = voxide.render(Png::page(1))?;

// With options
let png_bytes = voxide.render(
    Png::page(1)
        .width(800)           // Scale to 800px width
        .height(600)          // Or scale to fit height
        .scale(2.0)           // Or use zoom factor
        .white_background()   // White instead of transparent
)?;

// Custom background color
let png_bytes = voxide.render(
    Png::page(1).background(240, 240, 240, 255)  // Light gray
)?;

// Render all pages
let all_pngs: Vec<Vec<u8>> = voxide.render(Png::all_pages())?;

// Render page range
let pngs: Vec<Vec<u8>> = voxide.render(Png::pages(2, 5))?;
```

### File Rendering

```rust
// Format inferred from extension
voxide.render_to("output.png")?;

// Explicit control
voxide.render_to_as("output.png", Png::page(3))?;
voxide.render_to_as("output.png", Png::all_pages())?;  // Creates output/ directory
```

### Terminal Display with viuer

The PNG bytes are compatible with the `image` crate for terminal display:

```rust
use verovioxide::Png;
use image::load_from_memory;
use viuer::Config;

let png_bytes = voxide.render(Png::page(1).width(800))?;
let img = load_from_memory(&png_bytes)?;
viuer::print(&img, &Config::default())?;
```

### Disabling PNG

To disable PNG support (reduces compile time and binary size):

```toml
[dependencies]
verovioxide = { version = "0.3", default-features = false, features = ["bundled-data"] }
```

## Feature Flags

### verovioxide

| Feature | Default | Description |
|---------|---------|-------------|
| `bundled-data` | Yes | Include bundled SMuFL fonts and resources |
| `png` | Yes | PNG rendering support via resvg |

### verovioxide-sys

| Feature | Default | Description |
|---------|---------|-------------|
| `bundled` | Yes | Compile Verovio from source |
| `prebuilt` | No | Select a verified prebuilt when available |
| `force-rebuild` | No | Select bundled compilation; Cargo may reuse unchanged outputs |

No verified 6.5.0 prebuilt is available yet. With `bundled` enabled the
build falls back to source. A prebuilt-only build reports an error.

### Fonts

Leipzig and Bravura are bundled together. Other fonts can be supplied
through the stock native registration functions in `verovioxide-sys`.
See the [raw registration example](crates/verovioxide-sys/examples/register_fonts.rs)
for bytes, Base64 and files with matching SMuFL metadata.

### Custom Resource Path

To use your own Verovio resources instead of bundled data:

```toml
[dependencies]
verovioxide = { version = "0.3", default-features = false }
```

```rust
let voxide = Toolkit::with_resource_path(Path::new("/path/to/verovio/data"))?;
```

## Building from Source

Clone with submodules:

```bash
git clone --recursive https://github.com/oxur/verovioxide.git
cd verovioxide
```

Build and test:

```bash
cargo build
cargo test
```

### Build Caching

Cargo stores native build outputs in the sys crate's OUT_DIR and reuses them
when inputs are unchanged. The output includes a build identity record with
the target, source and archive hashes. Source and header changes trigger a
rebuild. The workspace requires Rust 1.85 or newer.

To select a bundled build even when prebuilt is enabled, use the feature below.
Cargo still reuses unchanged outputs. A new CARGO_TARGET_DIR requests a fresh build.

```bash
cargo build --features force-rebuild
```

### Corporate/Restricted Networks

If your network blocks GitHub downloads, you can provide a local Verovio source:

```bash
VEROVIO_SOURCE_DIR=/path/to/verovio cargo build
```

## Examples

### Render MusicXML to SVG

```bash
cargo run --example render_musicxml -- \
  test-fixtures/musicxml/simple.musicxml \
  simple.svg
```

[![][simple-screenshot]][simple-screenshot]

### Render ABC Notation

```bash
cargo run --example render_abc
```

[![][twinkle-screenshot]][twinkle-screenshot]

### Render All Pages

```bash
mkdir output-dir
cargo run --example render_all_pages -- \
  "examples/Goldberg-Variationen-1-and-2.musicxml" \
  output-dir/
```

```
Creating Verovio toolkit with bundled resources...
Verovio version: 6.5.0
Setting page dimensions: width=2100, height=2970 (A4-like)
Loading file: examples/Goldberg-Variationen-1-and-2.musicxml (format auto-detected)
[Warning] MusicXML import: Dangling ending tag skipped
Document loaded successfully. Total pages: 3
Rendering 3 pages...
  Page 1/3: output-dir/-001.svg (380226 bytes)
  Page 2/3: output-dir/-002.svg (424047 bytes)
  Page 3/3: output-dir/-003.svg (121350 bytes)
Done! Rendered 3 pages.
```

## Crate Structure

| Crate | Description |
|-------|-------------|
| **verovioxide** | High-level safe Rust API |
| **verovioxide-sys** | Low-level FFI bindings to Verovio C API |
| **verovioxide-data** | Bundled SMuFL fonts and resources |

## Technical Notes

### Thread Safety

`Toolkit` implements `Send` but not `Sync`. The safe binding serializes its native calls, including construction and destruction. Raw or foreign callers do not participate in this lock. Native logging is process-global and Humdrum buffer isolation remains limited. See the 0.4 migration notes.

### Verovio Version

This release uses Verovio 6.5.0.

### Logging

```rust
// Enable logging to stderr
Toolkit::enable_log(true);

// Or capture to buffer
Toolkit::enable_log_to_buffer(true);
// ... operations ...
let log = voxide.get_log();
```

## License

First-party code is licensed under MIT OR Apache-2.0. See LICENSE-MIT, LICENSE-APACHE and NOTICE.

**Dependencies:**

- [Verovio](https://www.verovio.org/) is licensed under the LGPL-3.0
- SMuFL fonts have their own licenses (see the respective font directories)

[//]: ---Named-Links---

[logo]: assets/images/logo/v1-x250.png
[logo-large]: assets/images/logo/v1.png
[build]: https://github.com/oxur/verovioxide/actions/workflows/ci.yml
[build-badge]: https://github.com/oxur/verovioxide/actions/workflows/ci.yml/badge.svg
[crate]: https://crates.io/crates/verovioxide
[crate-badge]: https://img.shields.io/crates/v/verovioxide.svg
[docs]: https://docs.rs/verovioxide/
[docs-badge]: https://img.shields.io/badge/rust-documentation-blue.svg
[tag-badge]: https://img.shields.io/github/tag/oxur/verovioxide.svg
[tag]: https://github.com/oxur/verovioxide/tags

[simple-screenshot]: assets/images/screenshots/simple-example.png
[twinkle-screenshot]: assets/images/screenshots/twinkle-example.png
