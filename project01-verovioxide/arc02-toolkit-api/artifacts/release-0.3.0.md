# Verovioxide 0.3.0 Release Notes

## Overview

This release introduces a unified, ergonomic API for loading, rendering, and querying music notation documents. The new API follows Rust idioms with builder patterns, trait-based dispatch, and type-safe return values while maintaining full backwards compatibility with existing code.

## Highlights

- **Unified `load()` API** - Load from files, strings, or bytes with automatic format detection
- **Unified `render()` API** - Type-safe rendering to SVG, MIDI, MEI, and more with builder pattern
- **Unified `get()` API** - Type-safe element queries with compile-time return type checking
- **PNG rendering** - High-quality PNG output via resvg with options for scaling, dimensions, and background
- **95%+ test coverage** - Comprehensive test suite with serial test execution for reliability

## New Features

### Unified Load API

Load music notation from any source with a single method:

```rust
use verovioxide::Toolkit;

let mut voxide = Toolkit::new()?;

// Load from file (format auto-detected)
voxide.load("score.musicxml")?;
voxide.load("score.mei")?;
voxide.load("score.abc")?;

// Load from string
voxide.load("<mei>...</mei>")?;

// Load from bytes
voxide.load(file_bytes)?;
```

### Unified Render API

Render to any format with type-safe builders:

```rust
use verovioxide::{Toolkit, Svg, Midi, Mei, Timemap};

let mut voxide = Toolkit::new()?;
voxide.load("score.mei")?;

// SVG rendering with type-safe output
let svg: String = voxide.render(Svg::page(1))?;
let svg: String = voxide.render(Svg::page(1).with_declaration())?;
let pages: Vec<String> = voxide.render(Svg::all_pages())?;
let pages: Vec<String> = voxide.render(Svg::pages(2, 5))?;

// Other formats
let midi: String = voxide.render(Midi)?;
let mei: String = voxide.render(Mei)?;
let timemap: String = voxide.render(Timemap)?;

// Format-specific options
let timemap = voxide.render(
    Timemap::with_options()
        .include_measures(true)
        .include_rests(false)
)?;

let mei = voxide.render(
    Mei::with_options()
        .remove_ids(true)
        .page_based(false)
)?;
```

### File Rendering

Render directly to files with format inference or explicit specification:

```rust
// Format inferred from extension
voxide.render_to("output.svg")?;
voxide.render_to("output.mid")?;
voxide.render_to("output.mei")?;

// Explicit format specification
voxide.render_to_as("output.svg", Svg::page(3))?;
voxide.render_to_as("output.svg", Svg::all_pages())?;  // Creates directory
voxide.render_to_as("output.json", Timemap)?;
```

### Unified Query API

Query element information with type-safe return values:

```rust
use verovioxide::{Toolkit, Page, Attrs, Time, Times, Elements, Features};

let mut voxide = Toolkit::new()?;
voxide.load("score.mei")?;

// Element queries with compile-time type checking
let page: u32 = voxide.get(Page::of("note-001"))?;
let attrs: String = voxide.get(Attrs::of("note-001"))?;
let time: f64 = voxide.get(Time::of("note-001"))?;
let times: String = voxide.get(Times::of("note-001"))?;

// Time-based queries
let elements: String = voxide.get(Elements::at(5000))?;

// Document features
let features: String = voxide.get(Features)?;
let features: String = voxide.get(
    Features::with_options().option("key", "value")
)?;
```

### Available Query Types

| Query | Builder | Return Type | Description |
|-------|---------|-------------|-------------|
| `Page` | `Page::of(id)` | `u32` | Page number containing element |
| `Attrs` | `Attrs::of(id)` | `String` | Element attributes as JSON |
| `Time` | `Time::of(id)` | `f64` | Element onset time (ms) |
| `Times` | `Times::of(id)` | `String` | All element times as JSON |
| `ExpansionIds` | `ExpansionIds::of(id)` | `String` | Expansion IDs as JSON |
| `MidiValues` | `MidiValues::of(id)` | `String` | MIDI values as JSON |
| `NotatedId` | `NotatedId::of(id)` | `String` | Original notated element ID |
| `Elements` | `Elements::at(ms)` | `String` | Elements at time as JSON |
| `Features` | `Features` | `String` | Document features as JSON |

### PNG Rendering

Render music notation to PNG images with high-quality SVG-to-PNG conversion via resvg:

```rust
use verovioxide::{Toolkit, Png};

let mut voxide = Toolkit::new()?;
voxide.load("score.mei")?;

// Basic PNG rendering
let png_bytes: Vec<u8> = voxide.render(Png::page(1))?;

// With options
let png_bytes = voxide.render(
    Png::page(1)
        .width(800)           // Scale to width
        .scale(2.0)           // Or zoom factor
        .white_background()   // White background
)?;

// Render all pages
let all_pngs: Vec<Vec<u8>> = voxide.render(Png::all_pages())?;

// File rendering
voxide.render_to("output.png")?;
voxide.render_to_as("output.png", Png::all_pages())?;  // Creates directory
```

### PNG Options

| Method | Description |
|--------|-------------|
| `.width(u32)` | Scale to target width (maintains aspect ratio) |
| `.height(u32)` | Scale to target height (maintains aspect ratio) |
| `.scale(f32)` | Zoom factor (1.0 = original, 2.0 = double) |
| `.background(r, g, b, a)` | Custom RGBA background color |
| `.white_background()` | Convenience for opaque white background |

PNG output is compatible with the `image` crate for terminal display with `viuer`:

```rust
let img = image::load_from_memory(&png_bytes)?;
viuer::print(&img, &viuer::Config::default())?;
```

## Improvements

### Test Coverage

- Overall test coverage improved to **95%+**
- Added `serial_test` dev-dependency for reliable integration test execution
- 83+ integration tests covering all major API paths (including 18 PNG tests)
- Comprehensive unit tests for all builders and options

### Documentation

- All new public items annotated with `*Added in 0.3.0.*`
- Added `#[cfg_attr(docsrs, doc(cfg(since = "0.3.0")))]` for docs.rs version badges
- Fixed all rustdoc link warnings
- Updated README with new unified API examples and PNG rendering section

## Backwards Compatibility

All existing methods remain available as legacy aliases:

```rust
// These still work exactly as before
let svg = voxide.render_to_svg(1)?;
let pages = voxide.render_all_pages()?;
let mei = voxide.get_mei()?;
let page = voxide.get_page_with_element("note-001")?;
let time = voxide.get_time_for_element("note-001")?;
```

## Breaking Changes

None. This release is fully backwards compatible with 0.2.0.

## Migration Guide

No migration required. Existing code continues to work unchanged. However, we recommend adopting the new unified APIs for cleaner, more idiomatic Rust code:

| Old API | New API |
|---------|---------|
| `load_data(s)` / `load_file(p)` | `load(source)` |
| `render_to_svg(n)` | `render(Svg::page(n))` |
| `render_all_pages()` | `render(Svg::all_pages())` |
| `render_to_midi()` | `render(Midi)` |
| `get_mei()` | `render(Mei)` |
| `get_page_with_element(id)` | `get(Page::of(id))` |
| `get_time_for_element(id)` | `get(Time::of(id))` |
| `get_elements_at_time(ms)` | `get(Elements::at(ms))` |
| — | `render(Png::page(n))` *(new)* |

## New Feature Flags

| Feature | Default | Description |
|---------|---------|-------------|
| `png` | Yes | PNG rendering support via resvg |

To disable PNG (reduces compile time and dependencies):

```toml
verovioxide = { version = "0.3", default-features = false, features = ["bundled-data"] }
```

## Contributors

- Duncan McGreggor (@oubiwann)
- Claude Opus 4.5 (AI pair programming assistant)

## Full Changelog

- Add PNG rendering support via resvg with options for dimensions, scaling, and background
- Add version annotations and improve test coverage to 95%+
- Add unified query API with trait-based get() method
- Add unified render API with builder pattern
- Add integration tests for README code examples
- Update README to use unified load() method
- Add unified load() method with LoadSource trait
- Fix publish targets in Makefile
- Various documentation improvements
