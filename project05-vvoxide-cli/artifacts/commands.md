# vvoxide command design

These commands are planned for 0.4.0. The guiding example is a composer sending
a MusicXML score to an editor, who wants the first page, playback and a way to
look up a note without writing Rust. A book author can generate all assets from
the same input. Each operation uses the safe Verovioxide interface.

For MIDI follow [Project 02 Slice 14](../../project02-library-hardening/arc02-library-remediation/slice14-optional-midly/slice-plan.md).
Conversion and bundles write native MIDI bytes through the safe crate with
midly disabled by default. Use midly directly whenever Rust interprets those
bytes, including in tests. Keep the CLI free of custom MIDI checks and types.

## Build and install

- Add a workspace member at `crates/verovioxide-cli` with an explicit
  `[[bin]]` named `vvoxide`. Use the workspace edition, Rust 1.85, dual licence
  and version. Use a compatible argument parser with generated help and typed
  subcommands. Keep orchestration testable in the crate, with a minimal main.
- Declare the safe dependency with `default-features = false`. Give the CLI
  default features `bundled-data` and `png` forwarding to the matching
  `verovioxide` features. Build the minimal binary separately with
  `cargo build --locked -p verovioxide-cli --no-default-features --target-dir target/cli-minimal`.
  Test `target/cli-minimal/debug/vvoxide render test-fixtures/mei/simple.mei --resources verovio/data -o explicit.svg`
  on the native debug profile. Verify no bundled data or PNG dependency is
  enabled in that build, and test the diagnostic for a missing resource path.
  A workspace-wide build can unify library features, so it cannot prove this case.
- Preserve the workspace build. Have `make build` copy the executable emitted
  by the successful Cargo invocation into `./bin/vvoxide` (platform suffix as
  applicable). Select the CLI binary using Cargo JSON compiler-artifact messages
  and the executable field, including custom target roots, profiles and triples.
  Preserve Cargo diagnostics and exit status. Handle missing or ambiguous results.
  Copy via a same-directory temporary file and rename on success. Do not clear
  bin or replace unrelated files. Mirror this in `make build-release`.
- Add `/bin/` to the root ignore file. Check `git check-ignore bin/vvoxide`.
  Document `make build` and `export PATH="$PWD/bin:$PATH"` for contributors,
  plus `cargo install verovioxide-cli` after publication. Display the CLI and
  supported Verovio versions with `vvoxide --version`. Distinguish fork provenance
  in diagnostic output. Verify the [Project 02](../../project02-library-hardening/project-plan.md)
  engine badge agrees with the pin and runtime.

## Proposed command surface

| Task | Example | Behaviour |
| --- | --- | --- |
| Engrave one page | `vvoxide render score.musicxml -o page.svg` | Page 1, output type from suffix. Also PNG when available. |
| Render a book | `vvoxide render score.mei --all-pages -o 'score-{page}.svg'` | One-based, zero-padded page numbers starting at 001. Preflight the entire set. |
| Convert notation | `vvoxide convert score.musicxml -o score.mei` | MEI, MusicXML, Humdrum and PAE where the engine supports export. |
| Export for playback | `vvoxide convert score.abc -o score.mid` | Write a playable binary MIDI file. |
| Drive a playback UI | `vvoxide convert score.mei --to timemap -o times.json` | Also `midi-json` and `expansion-map`. Require a format for ambiguous JSON. |
| Check a submitted file | `vvoxide check score.musicxml` | Report load, layout and first-page rendering errors with nonzero status. Do not imply schema validation. |
| Summarise a score | `vvoxide inspect score.mei --json` | Page count, source format when known, active engine version and available metadata. No guessed titles or counts. |
| Review a note | `vvoxide query element score.mei --id p02-d --json` | Page, attributes, MIDI values and timing when applicable. Document missing values and repeat semantics. |
| Follow playback | `vvoxide query at score.mei --ms 750 --json` | Return active element IDs at this millisecond. Distinguish silence from an invalid request. |
| Discover settings | `vvoxide options --category midi` | Also `options --defaults` and `options --schema` as JSON. |
| Check a registered font | `vvoxide fonts check --music-font music.woff2 --smufl-metadata metadata.json` | Verify runtime registration and report the registered name. Allow `--text-font` separately. No persistent install. |
| Prepare web assets | `vvoxide bundle score.mei -o chapter-01` | New local directory with numbered SVGs, binary MIDI, timemap and a JSON manifest containing relative paths, page numbers, versions and units. |

Keep common inputs consistent. Accept a file or `-` for stdin, with `--from`
for explicit input format. Allow `-o -` for a single result, with explicit
`--to` for generic conversion. Render defaults to SVG. Example pipeline for a
programmatic composer, `vvoxide convert - --from musicxml --to mei -o -`.
Reserve stdout for the requested bytes or structured result. Send warnings,
progress and errors to stderr. Support `--resources DIR`, `--options FILE`,
`--scale`, `--page-width`, `--page-height`, `--adjust-page-height` and runtime font
paths on relevant commands. Apply library defaults, then JSON, then explicit
flags. Preserve native JSON keys and apply them with
`Toolkit::set_options_json`. Avoid round-tripping through the smaller typed
Options struct. Test `{"breaksSmartSb":0.5,"scale":75}` with `--scale 60`
and verify both effective settings after the merge. Keep safe-option and locale
guards in effect. Reject conflicting formats, unsupported options, page zero, a missing
page, accidental overwrite and multiple results on stdout. Provide an explicit
`--force` for replacing requested single files. Never clobber the input.
Plan exit 0 for success, 2 for usage, 1 for input, engine or I/O failure.
A failed bundle must not appear complete. Preserve non-UTF8 file paths where
the underlying API supports them. Validate examples against real files.

## Inventory and migration

Source inventory covers origin/main at edadb30 and hardening at ae19c51.
Main has three rendering examples. Hardening adds three specialist examples.
Recheck the merge tip and all README, crate, script, Make, CI and example
sources before closing. Replace every user-facing cargo example invocation.
Keep instructional Rust source and move internal-only probes to tests or
test support when that better expresses their purpose.

| Current example | Planned runnable equivalent and retained check |
| --- | --- |
| `render_musicxml.rs` | `vvoxide render test-fixtures/musicxml/simple.musicxml --scale 40 --adjust-page-height -o rendered.svg`. Preserve the former optional output case as an explicit `-o output.svg`. |
| `render_abc.rs` | Extract the actual embedded repeated tune as `test-fixtures/abc/twinkle.abc` because simple.abc has different notes and playback directives. Run `vvoxide render test-fixtures/abc/twinkle.abc --scale 60 --adjust-page-height --page-width 2100 -o twinkle.svg`. |
| `render_all_pages.rs` | `vvoxide render test-fixtures/mei/pagination.mei --all-pages --page-width 2100 --page-height 2970 -o 'score-{page}.svg'`. Check score-001.svg onwards and the page prefix variant. |
| `explicit_resources.rs` | `vvoxide render test-fixtures/mei/simple.mei --resources verovio/data -o explicit.svg`. Repeat with bundled resources disabled. |
| `register_fonts.rs` | `vvoxide fonts check --text-font verovio/data/fonts/Tinos-Regular.woff2 --music-font verovio/data/fonts/Bravura.woff2 --smufl-metadata verovio/data/fonts/Bravura_metadata.json`. Retain separate raw file, base64 and byte registration tests. |
| `contract_witness.rs` | Teach `options`, `inspect`, `query`, `convert`, `render` and `bundle` using test-fixtures/mei/query-ids.mei. Preserve all 19 source/prebuilt outputs, fixed seed, options and unit checks in an internal integration test. |

Run the documented CLI commands with a clean output directory and parse actual
artifacts. Keep library-only no-default-feature coverage independent of the
CLI's normal defaults. Include a second example for a multi-page real score,
`examples/Goldberg-Variationen-1-and-2.musicxml`. Verify every path at the
actual release pin before printing the instructions.

## Scope and transfer

[P04 T02/T03/T05/T06/T07](../../project04-verovio-rs-comparison/arc02-comparison-and-transfer/slice01-engineering-comparison-and-transfer/artifacts/comparison-and-transfer.md) reinforces native byte export, checked
writes, supported native JSON with explicit option precedence, and runnable
examples. Duncan excludes synthesis output from vvoxide and Verovioxide.
This is a firm product boundary, not a deferred feature.
Live MIDI ports and real-time scheduling are separate, unapproved work.
Conversion and bundles must work with midly disabled. MIDI interpretation,
when used, goes directly through the optional midly APIs. No audio rendering
or playback device command is planned.
