# Verovioxide

[![CI](https://github.com/music-comp/verovioxide/actions/workflows/ci.yml/badge.svg)](https://github.com/music-comp/verovioxide/actions/workflows/ci.yml)
[![Crate](https://img.shields.io/crates/v/verovioxide.svg)](https://crates.io/crates/verovioxide)
[API documentation](https://docs.rs/verovioxide/)

Rust bindings to the [Verovio](https://www.verovio.org/) music notation
engraving library. The workspace targets stock Verovio 6.5.0 and Rust 1.85
or newer. The 0.4 work is described in [migration notes](https://github.com/music-comp/verovioxide/blob/main/MIGRATION-0.4.md);
package versions remain 0.3.0 until release preparation. The APIs below describe
this source tree; the published 0.3 release has a different API.

## Getting started

```toml
[dependencies]
verovioxide = "0.3"
```

The first build compiles the native C++ library. Install a C/C++ compiler and
allow access to the pinned source archive, or provide a matching local
Verovio checkout with `VEROVIO_SOURCE_DIR`. On macOS use the verified build
profile for the whole application, including the final link.

```bash
export MACOSX_DEPLOYMENT_TARGET=13.3
```

The native build defaults to 13.3 on macOS and rejects lower explicit
values. Earlier macOS runtimes have not been tested.

```rust
use std::path::Path;
use verovioxide::{Options, Result, Toolkit};

fn main() -> Result<()> {
    let mut toolkit = Toolkit::new()?;
    toolkit.set_options(&Options::builder().scale(100).build())?;
    toolkit.load_file(Path::new("score.musicxml"))?;
    toolkit.render_to("score.svg")?;
    Ok(())
}
```

The toolkit loads MusicXML, MEI, ABC, Humdrum and Plaine & Easie. It can
render SVG, MEI, Humdrum, PAE, MIDI and timing data. PNG conversion is
available with the `png` feature.

```rust
use verovioxide::{Midi, Svg, Timemap};

let svg: String = toolkit.render(Svg::page(1))?;
let pages: Vec<String> = toolkit.render(Svg::all_pages())?;
let midi: String = toolkit.render(Midi)?; // Base64
let timing: String = toolkit.render(Timemap::with_options().include_measures(true))?;
toolkit.render_to_as("score.svg", Svg::page(2))?;
toolkit.render_to("score.mid")?;
```

```rust
use verovioxide::{Attrs, Elements, Page, Time, Times};
let page = toolkit.get(Page::of("note-001"))?;
let attributes = toolkit.get(Attrs::of("note-001"))?;
let milliseconds = toolkit.get(Time::of("note-001"))?;
let times = toolkit.get(Times::of("note-001"))?;
let sounding = toolkit.get(Elements::at(5000))?;
```

The options builder exposes 34 supported typed controls, including
pagination contributed by Paul. Additional native options can be passed to
`set_options_json`.

```rust
use verovioxide::Options;
let options = Options::builder().system_max_per_page(3).scale(100).build();
toolkit.set_options(&options)?;
toolkit.set_options_json(r#"{"expandNever":true}"#)?;
let musicxml = toolkit.export_to_musicxml()?;
let midi_json = toolkit.render_to_midi_json()?;
```

Previously saved options can be read with `Options::from_json`. The legacy
`minMeasureWidth` and `expansion` keys remain readable and serialize as
`measureMinWidth` and `expand`. See the migration notes for removed controls. The safe API provisionally prevents
enabling `setLocale` because it changes process-global locale.

## Resources and fonts

Default features include `bundled-data` and `png`. Leipzig and Bravura
are bundled with Tinos text resources. To supply a complete Verovio data
directory yourself, disable default features and use the explicit path.

```toml
[dependencies]
verovioxide = { version = "0.3", default-features = false, features = ["png"] }
```

```rust
use std::path::Path;
use verovioxide::{Png, Toolkit};

let mut toolkit = Toolkit::with_resource_path(Path::new("/path/to/verovio/data"))?;
toolkit.load_file(Path::new("score.mei"))?;
let png: Vec<u8> = toolkit.render(Png::page(1).width(800).white_background())?;
toolkit.render_to_as(Path::new("score.png"), Png::page(1))?;
```

Additional fonts can be registered at runtime with the safe
`register_text_font` and `register_music_font` methods or their Base64
and file variants. Music registration also requires matching SMuFL metadata.
Select the returned family or alias with the font options.

```rust
use std::path::Path;
use verovioxide::Options;
let family = toolkit.register_music_font_file(
    Path::new("Leland.otf"),
    Path::new("Leland_metadata.json"),
    "AppMusic",
)?;
toolkit.set_options(&Options::builder().font(family).build())?;
```

The font and metadata must describe the same family. Text fonts can be
registered with `register_text_font_file`. The sys crate
includes a [raw registration example](https://github.com/music-comp/verovioxide/blob/main/crates/verovioxide-sys/examples/register_fonts.rs).

## Build and API boundaries

- `verovioxide` provides the safe Toolkit and typed rendering and query APIs.
- `verovioxide-sys` provides raw C bindings. Its default `bundled` feature
  compiles the native library. A no-default build also selects source unless
  `prebuilt` alone is requested without a trusted local manifest. No remote prebuilt is downloaded.
  The `bridge` feature adds the typed transport used by the safe crate.
- `verovioxide-data` embeds the stock resource files.

Cargo reuses native outputs when inputs are unchanged. Use a new
`CARGO_TARGET_DIR` for a fresh build. The native library is statically
linked, with platform C++ runtime dependencies as required by the target.

The binding inventory covers 69 documented Toolkit members and three
environment functions, with 16 undocumented declarations classified
separately. This scope does not establish complete native semantic safety.
The native schema contains 227 options, including nine command-only keys.
The typed builder covers a subset and checked JSON provides access to
additional supported options. `Toolkit` is Send and not Sync. Safe calls
serialize native access, including construction and destruction. Raw and
foreign callers do not share that lock. Logging is process-global and
Humdrum buffer isolation remains limited. Stock 6.5 default timing can
disagree between scalar and detailed Times responses. For affected scores,
set `{"expandNever":true}` before loading to obtain consistent timing in
the verified fixture. A native exception poisons its
handle. Retrieve the error with `take_native_error` and discard the
handle. Native assertions and allocation exhaustion are outside the
exception barrier's recovery guarantees.

## Examples and development

```bash
git clone --recursive https://github.com/music-comp/verovioxide.git
cd verovioxide
export MACOSX_DEPLOYMENT_TARGET=13.3  # macOS
cargo run --locked -p verovioxide --example render_musicxml -- \
  test-fixtures/musicxml/simple.musicxml simple.svg
cargo run --locked -p verovioxide --no-default-features --example explicit_resources -- \
  verovio/data test-fixtures/mei/simple.mei explicit.svg
mkdir -p output-dir
cargo run --locked -p verovioxide --example render_all_pages -- \
  test-fixtures/mei/pagination.mei output-dir/page
```

Run `make help` for the local checks. `make coverage` measures Rust
lines with sys and native code excluded. Run
`scripts/check-fixtures.sh` and `scripts/check-verovio-surface.py` to
check the local inventories. See [upgrade guidance](https://github.com/music-comp/verovioxide/blob/main/docs/upgrading-verovio.md)
for the source-pin review process. See
[local prebuilt instructions](https://github.com/music-comp/verovioxide/blob/main/docs/local-prebuilt.md)
for trust, profile and header requirements.

Paul Schuegraf ([@pschuegr](https://github.com/pschuegr)) contributed
pagination support in [PR 1](https://github.com/music-comp/verovioxide/pull/1),
including `system_max_per_page`.

## License

First-party code is MIT OR Apache-2.0. See LICENSE-MIT, LICENSE-APACHE and
NOTICE. Verovio and bundled third-party components retain their respective
licenses and notices in the crates.
