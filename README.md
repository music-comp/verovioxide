# Verovioxide

[![CI](https://github.com/music-comp/verovioxide/actions/workflows/ci.yml/badge.svg)](https://github.com/music-comp/verovioxide/actions/workflows/ci.yml)
![Verovio 6.5.0](https://img.shields.io/badge/Verovio-6.5.0-blue)
[![Crate](https://img.shields.io/crates/v/verovioxide.svg)](https://crates.io/crates/verovioxide)
[API documentation](https://docs.rs/verovioxide/)

Rust bindings to the [Verovio](https://www.verovio.org/) music notation
engraving library. The workspace targets the [Verovio 6.5.0 fork](https://github.com/music-comp/verovio/tree/b35e5a63fb611b1adfbd711997876a95496b45a8) and Rust 1.85
or newer. The 0.4 work is described in [migration notes](https://github.com/music-comp/verovioxide/blob/main/MIGRATION-0.4.md);
the local candidate is 0.4.0. The APIs below describe this source tree.
Registry examples apply after publication; the published 0.3 release differs.

## Command line from this workspace

From the source checkout, build the local executable and put it on PATH.
Each example block creates a private directory, lists its outputs and removes it
on exit. Copy any outputs you want to keep before cleanup.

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

The source-tree CLI renders SVG and PNG from files or stdin, with resource,
option, font and multi-page controls. See [the CLI readme](crates/verovioxide-cli/README.md)
for runnable recipes. The current workspace version is 0.4.0. These commands
describe the checkout. Registry installation requires future publication.

## Getting started

After publication, the registry dependency is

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

The binding inventory covers 69 documented Toolkit members and three
environment functions, with 16 undocumented declarations classified
separately. This scope does not establish complete native semantic safety.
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
