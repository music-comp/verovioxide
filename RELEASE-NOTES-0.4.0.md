# Verovioxide 0.4.0 · local release draft

This is an unpublished candidate. Registry installation instructions apply
after publication. The four workspace crates share version 0.4.0.

After publication, install the CLI with

```bash
export MACOSX_DEPLOYMENT_TARGET=13.3 # macOS
cargo install --locked --version '=0.4.0' verovioxide-cli
```

## Changes

- The CLI provides render, fonts, convert, check, inspect, query, options and
  bundle commands. SVG and PNG rendering, explicit resources, streams and
  multi-page output are supported within their documented feature boundaries.
- The safe Toolkit exposes typed options, native query results, owned MIDI
  bytes and optional direct midly integration. MIDI synthesis is outside scope.
  Native MIDI export remains available without midly.
- The pinned fork repairs the tested MusicXML Humdrum import, PAE clef output,
  Humdrum note and score-definition timing, default detailed timing and
  per-instance Humdrum caches. Input format mismatches are rejected where
  recognizable. Native engine version remains 6.5.0.
- Safe calls preserve host stderr and locale and use guarded native entry.
  Raw callers retain native defaults and pointer/lifetime obligations. After
  a caught exception, take the thread-local diagnostic and destroy the handle.

## Migration

Update local source overrides to the pinned music-comp Verovio fork
`b35e5a63fb611b1adfbd711997876a95496b45a8`. Stock 6.5.0 is incompatible. The sys crate now includes a verified portable
source subset and builds without a native-source download.
Rebuild local prebuilts for the 0.4.0 crate identity, using matching headers,
profile and toolchain. See [migration notes](MIGRATION-0.4.md) and
[local prebuilt guidance](docs/local-prebuilt.md).

Remove obsolete per-font feature flags and unsupported option fields/builders
for `svgXmlDeclaration`, `svgFontFaceInclude`, `midiTempo` and
`midiVelocity`. Use `render_to_svg_with_declaration` for the XML declaration.
Leipzig, Bravura and Tinos resources are bundled together. Register other fonts
at runtime with matching SMuFL metadata for music fonts. The supported
`system_max_per_page` option retains pagination support contributed by
Paul Schuegraf ([@pschuegr](https://github.com/pschuegr)) in PR 1.

## Limits and licensing

The tested alternate simple.musicxml route can emit meter and text-cluster
warnings. Direct import and the tested Goldberg route were quiet. Successful
IDs and pages do not establish complete glyph coverage. Native intra-measure
tempo placement remains limited. Native assertions, invalid pointers,
termination and allocation exhaustion are outside the exception recovery
contract. Foreign native clients must coordinate global state separately.

First-party code is MIT OR Apache-2.0. Verovio, fonts and other third-party
components retain their respective licences and notices in the crates.
