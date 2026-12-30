# vvoxide

Render notation through Verovioxide's safe Toolkit. From the workspace run
`make build` and use the installed `./bin/vvoxide`.

```sh
./bin/vvoxide --version
./bin/vvoxide render test-fixtures/mei/simple.mei -o page.svg
./bin/vvoxide render test-fixtures/musicxml/simple.musicxml -o page.png --scale 60
./bin/vvoxide render - --from abc --to svg -o - < test-fixtures/abc/twinkle.abc > page.svg
./bin/vvoxide render examples/Goldberg-Variationen-1-and-2.musicxml \
  --all-pages -o 'score-{page}.svg'
./bin/vvoxide render examples/Goldberg-Variationen-1-and-2.musicxml \
  --all-pages -o book --to svg
./bin/vvoxide render --help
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

## Resources and options

The default build includes resources and PNG. A minimal build can use a
resource directory explicitly. An explicit directory takes precedence even in
the default build and must contain the required native fonts.

```sh
cargo build --locked -p verovioxide-cli --no-default-features --target-dir target/cli-minimal
target/cli-minimal/debug/vvoxide render test-fixtures/mei/simple.mei \
  --resources verovio/data -o explicit.svg
```

Pass a native JSON object with `--options FILE`. Explicit flags override
matching JSON keys. For example, save `{"breaksSmartSb":0.5,"scale":75}` as
`options.json`, then run

```sh
./bin/vvoxide render test-fixtures/mei/simple.mei -o page.svg --force \
  --options options.json --scale 60 --page-width 2100 --page-height 2970 \
  --adjust-page-height
```

Native options are validated by the safe library before loading the score.
For fonts, supply a text font separately or a music font and its SMuFL metadata
together. Registration applies to this invocation only.

```sh
./bin/vvoxide fonts check --resources verovio/data \
  --text-font verovio/data/fonts/Tinos-Regular.woff2 \
  --music-font verovio/data/fonts/Bravura.woff2 \
  --smufl-metadata verovio/data/fonts/Bravura_metadata.json
./bin/vvoxide render test-fixtures/mei/simple.mei -o fonts.svg \
  --text-font verovio/data/fonts/Tinos-Regular.woff2 \
  --music-font verovio/data/fonts/Bravura.woff2 \
  --smufl-metadata verovio/data/fonts/Bravura_metadata.json
```

Diagnostics go to stderr. Successful stdout contains only the requested bytes
or the requested version/font report. Exit status is 0 for success, 2 for usage
errors and 1 for runtime failures.
