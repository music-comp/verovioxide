# verovioxide-data

Bundled Verovio 6.5.0 runtime resources for verovioxide.

Leipzig and Bravura are always included, alongside Tinos text fonts.
The exact stock resource tree includes full and subset WOFF2 fonts,
SMuFL metadata, footer and tuning data. Additional fonts can be registered
with the native toolkit using the raw sys API.

```rust
use verovioxide_data::{available_fonts, extract_resources, resource_dir};
assert_eq!(available_fonts(), ["Leipzig", "Bravura"]);
assert!(resource_dir().get_file("fonts/Bravura_metadata.json").is_some());
let resources = extract_resources().unwrap();
assert!(resources.path().join("fonts/Leipzig.woff2").exists());
```

The temporary directory lives until its returned owner is dropped.

## Migration

Remove the former font-leipzig, font-bravura, font-gootville,
font-leland, font-petaluma and all-fonts features. The bundled fonts are
always present. Supply other fonts through native runtime registration.

## License

First-party code is MIT OR Apache-2.0. Fonts retain their SIL OFL terms.
See NOTICE, data/fonts/README.md and third-party/Tinos-OFL.txt.
