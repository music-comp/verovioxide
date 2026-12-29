# vvoxide

The Verovioxide command-line interface renders music notation through the safe
Rust library. This source tree currently supports single-page SVG file output.

From the workspace, run `make build`, then

```sh
./bin/vvoxide render test-fixtures/musicxml/simple.musicxml -o page.svg
./bin/vvoxide render test-fixtures/mei/simple.mei --page 1 -o page.svg --force
./bin/vvoxide --version
./bin/vvoxide render --help
```

The default build includes bundled resources and PNG library support. Rendering
currently produces SVG files. An isolated build without bundled data can show
help and version information, but requires the explicit-resource support
planned for the next increment before it can render.
