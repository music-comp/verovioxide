# Migration to 0.4

Verovio 6.5.0 is the sole supported native source version. Update local
source overrides and remove obsolete font feature flags. Leipzig and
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
unknown keys, with checks for integer representability. The safe routes
that call native SetOptions provisionally disallow enabling `setLocale`
because it changes process-global locale. This restriction is provisional
pending native policy review.
`redo_layout` reads its native `resetCache` payload and ignores
unrelated keys without applying them as options.

The raw editInfo name remains available as an alias of editResponse.
The distinct editStatus reports status. Prebuilt use requires a trusted
local manifest and matching profile. Safe consumers also supply matching
headers for the local CXX bridge. No remote prebuilt is downloaded.

First-party licensing is MIT OR Apache-2.0. Third-party components
retain their respective licences and notices.

Stock 6.5 default timing can disagree between scalar and detailed Times
responses. Setting `{"expandNever":true}` before loading gives consistent
results for the verified fixture. The native default remains unchanged.
