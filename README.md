# Verovioxide

[![CI](https://github.com/music-comp/verovioxide/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/music-comp/verovioxide/actions/workflows/ci.yml)
![Verovio 6.5.0](https://img.shields.io/badge/Verovio-6.5.0-blue)
[![Crate](https://img.shields.io/crates/v/verovioxide.svg)](https://crates.io/crates/verovioxide)
[![API documentation](https://docs.rs/verovioxide/badge.svg)](https://docs.rs/verovioxide/)

Rust bindings to the [Verovio](https://www.verovio.org/) music notation
engraving library. Verovioxide 0.4.1 bundles the
[Verovio 6.5.0 fork](https://github.com/music-comp/verovio/tree/b35e5a63fb611b1adfbd711997876a95496b45a8)
and requires Rust 1.85 or newer, a C compiler and a C++20 compiler.
See [C++ capabilities and Rust coverage](#c-capabilities-and-rust-coverage)
or [migrate from 0.3](https://github.com/music-comp/verovioxide/blob/main/MIGRATION-0.4.md).

## Command line

Install `vvoxide` from crates.io and render the first page of a MusicXML score.
On macOS, run `export MACOSX_DEPLOYMENT_TARGET=13.3` before installing.

```sh
cargo install --locked --version '=0.4.1' verovioxide-cli
vvoxide --version
vvoxide render score.musicxml -o page.svg
```

From a source checkout, the following example builds the CLI, renders a
test score and removes the temporary output on exit.

```sh
(
  set -eu
  export PATH="$PWD/bin:$PATH"
  make build
  test -x bin/vvoxide
  work=$(mktemp -d "${TMPDIR:-/tmp}/vvoxide-doc.XXXXXX")
  trap 'rm -rf "$work"' EXIT
  vvoxide render test-fixtures/musicxml/simple.musicxml -o "$work/page.svg" \
    --scale 40 --adjust-page-height
  vvoxide --version
  vvoxide render --help
  ls "$work"
)
```

The [CLI guide](crates/verovioxide-cli/README.md) covers stdin, SVG and PNG
output, page ranges, fonts and rendering options.

## Getting started

Add the library to your `Cargo.toml`.

```toml
[dependencies]
verovioxide = "0.4"
```

The first build compiles the bundled, verified native C++ source. Install a
C/C++ compiler. Cargo needs no network access for the native source after
fetching the crate. A matching full checkout can be selected with
`VEROVIO_SOURCE_DIR`. On macOS use the verified build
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

To browse the [Toolkit API](crates/verovioxide/src/toolkit.rs) locally
from a source checkout, run the following command and open
`target/doc/verovioxide/index.html`. Limiting parallelism reduces peak memory
during the native build.

```sh
cargo doc --locked -j 2 -p verovioxide --no-deps
```

The `musicxml-hum` input selection uses Verovio's alternate MusicXML importer.
The pinned fork fixes the omitted-voice failure on the tested scale and
staff/voice controls. The normal `musicxml` route remains available.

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
`measureMinWidth` and `expand`. See the migration notes for removed controls. The safe API prevents
enabling `setLocale` because it changes process-global locale.

## C++ capabilities and Rust coverage

Verovioxide 0.4.1 covers all 69 documented declarations in Verovio 6.5.0’s
[`vrv::Toolkit`](https://github.com/music-comp/verovio/blob/b35e5a63fb611b1adfbd711997876a95496b45a8/include/vrv/toolkit.h#L38-L753),
including construction and destruction, plus the three
[environment functions](https://github.com/music-comp/verovio/blob/b35e5a63fb611b1adfbd711997876a95496b45a8/include/vrv/toolkitdef.h#L49-L56).
The table pairs representative C++ entry points with their safe Rust equivalents.

| Task | Verovio C++ | Verovioxide Rust |
| --- | --- | --- |
| Create a toolkit and locate resources | `Toolkit`, `~Toolkit`, `SetResourcePath`, `GetVersion` | `Toolkit::new`, automatic cleanup on drop, `set_resource_path`, `version` |
| Load scores and compressed files | `LoadFile`, `LoadData`, `LoadZipDataBuffer`, `LoadZipDataBase64` | `load_file`, `load_data`, `load_zip_data_buffer`, `load_zip_data_base64` |
| Register music and text fonts | `RegisterMusicFont`, `RegisterTextFont` and variants | `register_music_font`, `register_text_font` and their `_file` and `_base64` variants |
| Configure engraving | `GetAvailableOptions`, `SetOptions`, `PrintOptionUsage` | `get_available_options`, typed `set_options`, checked `set_options_json`, `write_option_usage` |
| Select and edit music | `Select`, `Edit`, `EditResponse`, `EditStatus` | `select`, `edit`, `edit_response`, `edit_status` use Verovio’s JSON interface |
| Lay out and engrave pages | `RedoLayout`, `RedoPagePitchPosLayout`, `GetPageCount`, `RenderToSVG` | `redo_layout`, `redo_page_pitch_pos_layout`, `try_page_count`, `render_to_svg`, `render_all_pages` |
| Export MEI and MusicXML | `GetMEI`, `SaveFile`, `ExportToMusicXML` | `get_mei`, `save_file`, `export_to_musicxml` |
| Convert Humdrum and validate Plaine & Easie (PAE) | `ConvertMEIToHumdrum`, `ConvertHumdrumToMIDI`, `ValidatePAE`, `RenderToPAE` | `convert_mei_to_humdrum`, `convert_humdrum_to_midi`, `validate_pae`, `render_to_pae` |
| Export MIDI and MIDI JSON | `RenderToMIDI`, `RenderToMIDIFile`, `RenderToMIDIJson` | `render_to_midi` (base64), `render_to_midi_bytes`, `render_to_midi_file`, `render_to_midi_json` |
| Follow playback and repeats | `RenderToTimemap`, `RenderToExpansionMap`, `GetElementsAtTime`, `GetTimesForElement` | `render_to_timemap`, `render_to_expansion_map`, `get_elements_at_time`, `get_times_for_element` |
| Inspect elements and musical features | `GetPageWithElement`, `GetElementAttr`, `GetDescriptiveFeatures` | `get_page_with_element`, `get_element_attr`, `get_descriptive_features` |
| Set process-wide defaults and logging | `SetDefaultResourcePath`, `EnableLog`, `EnableLogToBuffer` | `Toolkit::set_default_resource_path`, `Toolkit::set_log_level`, `Toolkit::try_enable_log_to_buffer` |

Rust adds PNG rasterisation via the `png` feature and MIDI parsing via
[`midly`](#midi-files-and-interpretation). Native MIDI export works without `midly`.

### What remains outside the safe API

The C++ header also lists [16 public helpers outside the documented Toolkit API](https://github.com/music-comp/verovio/blob/b35e5a63fb611b1adfbd711997876a95496b45a8/include/vrv/toolkit.h#L757-L861).
Rust leaves these unwrapped.

| C++ helpers | Rust alternative or limitation |
| --- | --- |
| `RenderToDeviceContext` | Use SVG output. Rust cannot supply a custom C++ drawing backend. |
| `GetOptionsObj` | Read or set options by value. The native options object stays private. |
| `SetCString`, `GetCString` | Rust returns owned strings instead of exposing native scratch storage. |
| `GetHumdrum(std::ostream&)`, `SetHumdrumBuffer`, `GetHumdrumBuffer`, `ClearHumdrumBuffer` | Use `get_humdrum` or `save_humdrum_to_file`. There is no direct buffer access. |
| `GetInputFrom`, `GetOutputTo` | Set formats with `set_input_from` and `set_output_to`. Keep the chosen values if you need to read them back. |
| `SetLocale`, `ResetLocale` | Safe calls preserve the host process’s locale. |
| `InitClock`, `ResetClock`, `GetRuntimeInSeconds`, `LogRuntime` | Native runtime instrumentation is disabled. Use `std::time::Instant` for elapsed time. |

The wider C++ engine, including direct traversal of `vrv::Doc` and manipulation
of `vrv::View`, is outside the bindings. Use element IDs, queries and MEI for
score inspection. The bundled build disables DARMS input and also disables
PAE support on MSVC. The unsafe `verovioxide-sys` crate exposes Verovio’s C
interface, which is a subset of the C++ API.

## MIDI files and interpretation

Every build can export owned MIDI bytes, base64, or a binary file. The bytes
are decoded from Verovio's output without validating or rewriting the MIDI.
Rendering, base64 decoding and file writing can each fail. MIDI JSON and timing
queries remain available independently.

For Rust MIDI interpretation, enable the optional `midly` feature. The
`verovioxide::midly` re-export exposes midly 0.5 directly, including its
borrowed event and error types. Its public version is part of this API.
The caller owns the bytes for as long as parsed events borrow from them.
Parsing errors come from midly.

```toml
[dependencies]
verovioxide = { version = "0.4", features = ["midly"] }
```

```rust
use verovioxide::{Toolkit, midly::{Smf, TrackEventKind}};

fn inspect(toolkit: &Toolkit) -> Result<(), Box<dyn std::error::Error>> {
    let bytes = toolkit.render_to_midi_bytes()?;
    let smf = Smf::parse(&bytes)?;
    for event in smf.tracks.iter().flatten() {
        if let TrackEventKind::Midi { message, .. } = event.kind {
            println!("{message:?}");
        }
    }
    Ok(())
}
```

The API example is also in the documentation for
`Toolkit::render_to_midi_bytes`. MIDI synthesis output is outside the scope
of this library.

## Resources and fonts

Default features include `bundled-data` and `png`. Leipzig and Bravura
are bundled with Tinos text resources. To supply a complete Verovio data
directory yourself, disable default features and use the explicit path.

```toml
[dependencies]
verovioxide = { version = "0.4", default-features = false, features = ["png"] }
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
- `verovioxide-data` embeds the unchanged resource files.

Cargo reuses native outputs when inputs are unchanged. Use a new
`CARGO_TARGET_DIR` for a fresh build. The native library is statically
linked, with platform C++ runtime dependencies as required by the target.

The native schema contains 227 options, including nine command-only keys.
The typed builder covers a subset and checked JSON provides access to
additional supported options. `Toolkit` is Send and not Sync. Safe calls
serialize binding-owned native access, including construction, destruction
and raw calls. Foreign native clients must coordinate separately. Safe calls
preserve host stderr and locale. Raw calls retain native capture and global
controls. Logging remains process-global. Default timing is verified for the
included repeat and reload fixtures. A native exception poisons its handle.
Retrieve the error with `take_native_error` and discard the handle. Raw callers
can read or take the first pending thread-local error with
`verovioxide_raw_error` and `verovioxide_raw_take_error`. Native assertions,
invalid pointers, termination and allocation exhaustion remain outside the
exception barrier's recovery guarantees.

## Examples and development

In a recursive source checkout, run from the workspace root. The commands
below use the same CLI described in the [CLI readme](crates/verovioxide-cli/README.md).

```sh
(
  set -eu
  export PATH="$PWD/bin:$PATH"
  make build
  test -x bin/vvoxide
  work=$(mktemp -d "${TMPDIR:-/tmp}/vvoxide-doc.XXXXXX")
  trap 'rm -rf "$work"' EXIT
  vvoxide render test-fixtures/musicxml/simple.musicxml -o "$work/simple.svg" \
    --scale 40 --adjust-page-height
  vvoxide render test-fixtures/mei/simple.mei --resources verovio/data -o "$work/explicit.svg"
  vvoxide render test-fixtures/mei/pagination.mei --all-pages \
    --page-width 600 --page-height 800 -o "$work/page-{page}.svg"
  vvoxide render - --from abc --to svg -o "$work/twinkle.svg" < test-fixtures/abc/twinkle.abc
  vvoxide fonts check --resources verovio/data \
    --text-font verovio/data/fonts/Tinos-Regular.woff2 \
    --music-font verovio/data/fonts/Bravura.woff2 \
    --smufl-metadata verovio/data/fonts/Bravura_metadata.json
  ls "$work"
)
```

The Rust examples remain useful for studying the safe and raw APIs.
`contract_witness` is an internal 19-output source/prebuilt comparison
program. The raw `register_fonts` example additionally exercises byte,
Base64 and file registration and compares glyph geometry. See the
[example sources](crates/verovioxide/examples) and [raw example](crates/verovioxide-sys/examples/register_fonts.rs).
The CLI font flags use file registration.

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

See [native source inventory](https://github.com/music-comp/verovioxide/blob/main/docs/native-source.md) for regeneration and pin review.
