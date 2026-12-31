# Migration to 0.4

0.4.2 keeps the native pin introduced in 0.4.1 and the 0.4.0 safe Rust API.
If you use local prebuilts, regenerate them for the matching crate version.
The bundled build needs no extra steps.

The pinned music-comp Verovio 6.5.0 fork (1bd63c49) is the sole supported native source. Stock 6.5.0 is incompatible. The crate now includes
the verified portable native source. Remove old source overrides unless you
need a matching full checkout, and remove obsolete font feature flags. Leipzig and
Bravura are bundled together, with Tinos for text. For additional fonts,
the safe `Toolkit` supports `register_text_font` and
`register_music_font` from bytes, their `_base64` forms, and their
`_file` forms. Music registration also takes SMuFL metadata. Each form
accepts an alias and returns the registered family. Select the returned
family or alias through the font options. See the sys `register_fonts`
example for the independent raw interface.

The typed `Options` reader accepts unknown fields and the legacy
`minMeasureWidth` and `expansion` keys. Serialization emits the native
`measureMinWidth` and `expand` keys. `mdivXPathQuery` retains its
existing spelling. The unsupported `svgXmlDeclaration`,
`svgFontFaceInclude`, `midiTempo` and `midiVelocity` fields and
builders were removed. Request an XML declaration through
`render_to_svg_with_declaration`.

`set_options_json` checks known option types and ranges. `render_data`
forwards native option forms, including native coercions and ignored
unknown keys, with checks for integer representability. Safe routes disallow enabling `setLocale` because it changes process-global locale. False native coercions remain usable on forwarding routes.
`redo_layout` reads its native `resetCache` payload and ignores
unrelated keys without applying them as options.

The raw editInfo name remains available as an alias of editResponse.
The distinct editStatus reports status. Prebuilt use requires a trusted
local manifest and matching profile. Safe consumers also supply matching
headers for the local CXX bridge, bundled by default. No remote prebuilt or
native source is downloaded by the build script.

First-party licensing is MIT OR Apache-2.0. Third-party components
retain their respective licences and notices.

The fork corrects default detailed timing and per-instance Humdrum caches.
No `expandNever` workaround is needed for the verified default fixtures.
The native loader now rejects recognizable mismatches between the selected format and score. PAE export
preserves encoded clef lines and fails for an unsupported or missing initial
clef. MEI-to-Humdrum conversion preserves the tested note timing and score
definition metronome marks. General intra-measure tempo placement remains
limited by native behavior.

The pinned fork repairs the `musicxml-hum` omitted-voice failure observed in
earlier fork configurations. Both MusicXML input routes remain available.
The tested alternate import preserves the scale and explicit staff mapping.
Safe calls preserve host stderr and locale. Raw calls retain native defaults
and must discard a handle after a caught exception. Raw diagnostics are
thread-local and can be read, taken or cleared through the sys crate.
