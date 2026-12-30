# vvoxide

Render notation through Verovioxide's safe Toolkit. Run each block independently
from the source workspace root. Build the CLI once with `make build` first. The checkout is currently
0.4.0. Registry installation requires publication. Each block lists
its private outputs and removes them on exit. Copy outputs you want to keep
before cleanup.

```sh
(
  set -eu
  export PATH="$PWD/bin:$PATH"
  make build
  test -x bin/vvoxide
  work=$(mktemp -d "${TMPDIR:-/tmp}/vvoxide-doc.XXXXXX")
  trap 'rm -rf "$work"' EXIT
  vvoxide --version
  vvoxide render test-fixtures/mei/simple.mei -o "$work/page.svg"
  vvoxide render test-fixtures/musicxml/simple.musicxml -o "$work/page.png" --scale 60
  vvoxide render - --from abc --to svg -o - < test-fixtures/abc/twinkle.abc > "$work/twinkle.svg"
  vvoxide render test-fixtures/mei/pagination.mei --all-pages \
    --page-width 600 --page-height 800 -o "$work/score-{page}.svg"
  vvoxide render examples/Goldberg-Variationen-1-and-2.musicxml --all-pages -o "$work/book" --to svg
  vvoxide render --help
  ls "$work"
)
```

Single-file output defaults to SVG without a suffix. A .svg or .png suffix
selects the format. Use `--to` for stdout or an ambiguous filename. A known
suffix that conflicts with `--to` is a usage error. PNG requires the `png`
feature. Scale is the native percentage for both formats. Input `-` reads UTF-8
notation from stdin. `--from` selects a native importer. Recognizable
XML/ABC mismatches are rejected before invoking the importer.

Use `--all-pages` with a filename containing one `{page}` token or a prefix.
A prefix `book` produces `book-001.svg`, `book-002.svg`, and so on.
A filename such as `book.svg` uses its stem. Pages are numbered from 1.
All destinations are checked before writing. Existing regular files require
`--force`. The input and configuration/font files cannot be overwritten.
Each page is installed separately. A later I/O failure can leave earlier pages
in place and reports their count.

## Checking a reused build target

When changing native pins at the same crate version, a long-lived Cargo target
can retain an older CLI even after the sys library rebuilds. Check the actual
executable with `--version` and compare its full native SHA with
`git ls-tree HEAD verovio`. A scoped CLI relink recovered one observed case.
For a target you explicitly own, set `CARGO_TARGET_DIR` to that target and run
`cargo clean -p verovioxide-cli --target-dir "$CARGO_TARGET_DIR"`, followed by
`cargo test -p verovioxide-cli --locked --test conversion`. Check
`"$CARGO_TARGET_DIR/debug/vvoxide" --version` after a host-default build.
For an explicit host target, use `$CARGO_TARGET_DIR/<target>/debug/vvoxide`.
Check `bin/vvoxide --version` after `make build` or the absolute installed path.
This recovery has been verified for one case. Keep shared or user-owned targets
intact and use a new private target when ownership is unclear.

## Resources and options

The default build includes resources and PNG. A minimal build can use a
resource directory explicitly. An explicit directory takes precedence even in
the default build and must contain the required native fonts.

```sh
(
  set -eu
  export PATH="$PWD/bin:$PATH"
  test -x bin/vvoxide
  work=$(mktemp -d "${TMPDIR:-/tmp}/vvoxide-doc.XXXXXX")
  trap 'rm -rf "$work"' EXIT
  cargo build --locked -p verovioxide-cli --no-default-features --message-format=json | \
    python3 scripts/ci-select-cli.py "$work/minimal-bin"
  PATH="$work/minimal-bin:$PATH" vvoxide render test-fixtures/mei/simple.mei \
    --resources verovio/data -o "$work/explicit.svg"
  ls "$work"
)
```

Pass a native JSON object with `--options FILE`. Explicit flags override
matching JSON keys. For example, create an options file in the disposable directory and run

```sh
(
  set -eu
  export PATH="$PWD/bin:$PATH"
  test -x bin/vvoxide
  work=$(mktemp -d "${TMPDIR:-/tmp}/vvoxide-doc.XXXXXX")
  trap 'rm -rf "$work"' EXIT
  printf '%s\n' '{"breaksSmartSb":0.5,"scale":75}' > "$work/options.json"
  vvoxide render test-fixtures/mei/simple.mei -o "$work/options.svg" \
    --options "$work/options.json" --scale 60 --page-width 2100 --page-height 2970 \
    --adjust-page-height
  ls "$work"
)
```

Native options are validated by the safe library before loading the score.
For fonts, supply a text font separately or a music font and its SMuFL metadata
together. Registration applies to this invocation only.

```sh
(
  set -eu
  export PATH="$PWD/bin:$PATH"
  test -x bin/vvoxide
  work=$(mktemp -d "${TMPDIR:-/tmp}/vvoxide-doc.XXXXXX")
  trap 'rm -rf "$work"' EXIT
  vvoxide fonts check --resources verovio/data \
    --text-font verovio/data/fonts/Tinos-Regular.woff2 \
    --music-font verovio/data/fonts/Bravura.woff2 \
    --smufl-metadata verovio/data/fonts/Bravura_metadata.json
  vvoxide render test-fixtures/mei/simple.mei -o "$work/fonts.svg" \
    --text-font verovio/data/fonts/Tinos-Regular.woff2 \
    --music-font verovio/data/fonts/Bravura.woff2 \
    --smufl-metadata verovio/data/fonts/Bravura_metadata.json
  ls "$work"
)
```

Diagnostics go to stderr. Successful stdout contains only the requested bytes
or the requested version/font report. Exit status is 0 for success, 2 for usage
errors and 1 for runtime failures.

## Conversion

```sh
(
  set -eu
  export PATH="$PWD/bin:$PATH"
  test -x bin/vvoxide
  work=$(mktemp -d "${TMPDIR:-/tmp}/vvoxide-doc.XXXXXX")
  trap 'rm -rf "$work"' EXIT
  vvoxide convert test-fixtures/musicxml/simple.musicxml -o "$work/score.mei"
  vvoxide convert "$work/score.mei" -o "$work/score.mid"
  vvoxide convert - --from musicxml --to mei -o - \
    < test-fixtures/musicxml/simple.musicxml > "$work/stdin.mei"
  vvoxide convert test-fixtures/mei/query-ids.mei -o "$work/score.pae"
  vvoxide convert test-fixtures/mei/query-ids.mei -o "$work/score.krn"
  vvoxide convert test-fixtures/mei/query-ids.mei --to timemap -o "$work/timing.json"
  vvoxide convert test-fixtures/mei/query-ids.mei --to midi-json -o "$work/midi.json"
  vvoxide convert test-fixtures/mei/timing-repeat.mei --to expansion-map -o "$work/expansion.json"
  ls "$work"
)
```

Native exports include MEI, MusicXML (`xml`), Humdrum (`hum`, `krn`), PAE,
MIDI (`mid`), timemap, midi-json and expansion-map. File extensions .mei,
.musicxml/.xml, .hum/.krn, .pae and .mid/.midi infer the format. JSON and
stdout require `--to`. Known suffix conflicts are rejected. The same resource,
input format, option and font flags used by render apply. Existing files need
`--force`, and input/configuration files cannot be overwritten.

MIDI is the native binary file and needs no optional MIDI parser feature.
Timemap `tstamp` is in milliseconds and `qstamp` counts quarter notes.
MIDI JSON uses seconds for `time` and `duration`, with ticks and PPQ also
provided. Expansion maps associate score identities with their expansions.
Native formats can lose notation features during conversion.

PAE export supports scores with an encoded initial clef. An unsupported or
missing initial clef can cause export to fail. The pinned engine repairs the
tested Humdrum stream and timing defects. Native format and representation
limits still apply, and conversion may lose notation features.

The shared input guard rejects recognizable XML/ABC importer mismatches.
It is limited to those recognizable cases. Native assertions, invalid pointers,
termination and allocation exhaustion remain outside the exception barrier's
recovery guarantees. Use trusted score inputs.

## Score inspection and queries

```sh
(
  set -eu
  export PATH="$PWD/bin:$PATH"
  test -x bin/vvoxide
  work=$(mktemp -d "${TMPDIR:-/tmp}/vvoxide-doc.XXXXXX")
  trap 'rm -rf "$work"' EXIT
  vvoxide check test-fixtures/mei/query-ids.mei
  vvoxide inspect test-fixtures/mei/query-ids.mei --from mei --json
  vvoxide query element test-fixtures/mei/query-ids.mei --id p02-d --json
  vvoxide query at test-fixtures/mei/query-ids.mei --ms 750 --json
  vvoxide options --category midi
  vvoxide options --defaults
  vvoxide options --schema
  ls "$work"
)
```

Check loads and renders the first page. It does not validate an XML schema.
Inspect reports the engine version and page count. The requested input format
is reported when supplied. Detected format is unavailable through the current
safe API and is reported as null in JSON.

Element reports retain the requested, notated and expansion IDs. A null
drawing page means the native drawing-page lookup returned no page. An expanded
note can still have a real time. Null attributes, MIDI or detailed timing mean
that the corresponding native query supplied no data. A zero millisecond
onset is valid. A missing ID can produce a successful report with null fields.
Detailed times retain native millisecond timestamps and quarter-note fractions.

Time queries accept nonnegative signed 32-bit milliseconds. An empty native
result is reported with `available: false`. Native boundary behavior can
include both adjacent notes at a shared endpoint. After the score ends, an
empty result is normal.

Options need no score or resource directory. Category help uses Verovio's
native option names and examples. The examples in that reference use the
native `verovio` command syntax. For vvoxide, put native option keys and values
in a JSON object and pass it to the score command with `--options FILE`.
An unknown category displays the native category menu. `--defaults`, `--schema` and `--category` are mutually exclusive.

## Publisher bundle

```sh
(
  set -eu
  export PATH="$PWD/bin:$PATH"
  test -x bin/vvoxide
  work=$(mktemp -d "${TMPDIR:-/tmp}/vvoxide-doc.XXXXXX")
  trap 'rm -rf "$work"' EXIT
  vvoxide bundle test-fixtures/mei/timing-repeat.mei -o "$work/new-bundle"
  vvoxide bundle - --from musicxml -o "$work/another-bundle" \
    < test-fixtures/musicxml/simple.musicxml
  ls "$work"
)
```

The destination must be a new directory under an existing parent. There is
no overwrite or stdout mode. The command uses the shared score setup flags,
including `--resources`, `--options`, display and font options. A positive
`xmlIdSeed` in the options object is honored. The bundle default is 1357.
Zero and negative seeds are rejected for bundles. Other commands retain their
native defaults.

The bundle contains ordered `page-001.svg` files, native `score.mid` bytes,
native `timemap.json`, and `manifest.json` installed last as the completion
marker. Schema version 1 records CLI and native versions, the effective seed,
one-based page entries, relative MIDI/timemap paths, units, and a
`performed_ids` mapping to notated SVG IDs and pages. Repeated IDs may map to
the same notated element. A timed ID that cannot be resolved uniquely causes
the command to fail. Timemap timestamps are milliseconds and quarter
positions are in quarter notes. MIDI uses ticks and tempo.

At a fixed CLI/native build and target, repeated invocations with the same
input and options produce the same artifacts. Generated IDs are seeded before
load. Native SVG and MIDI bytes are preserved. Formats and engines can change
across versions, so compare bundles from the same build.

Ordinary failures remove only files owned by the invocation. A changed or
foreign entry is preserved and incomplete cleanup is reported. A rejected
rerun leaves the old directory unchanged. Abrupt termination can leave an
incomplete directory without a manifest. This is not a crash-durable or
globally atomic transaction.

## Install after publication

On macOS set the deployment profile for the entire build:

```bash
export MACOSX_DEPLOYMENT_TARGET=13.3 # macOS
cargo install --locked --version '=0.4.0' verovioxide-cli
```

The 0.4.0 registry command becomes available after publication.
