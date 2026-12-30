# verovioxide-data

The local 0.4.0 candidate bundles unchanged Verovio 6.5.0 resources for
[verovioxide](https://crates.io/crates/verovioxide). The default safe
crate embeds these resources through its `bundled-data` feature.

Leipzig and Bravura music fonts and Tinos text resources are included
together. The former per-font feature flags have been removed. Other
fonts can be registered through the safe Toolkit's runtime registration
methods with the matching SMuFL metadata for music fonts.

```rust
let resources = verovioxide_data::extract_resources()?;
let mut toolkit = verovioxide::Toolkit::with_resource_path(resources.path())?;
// Keep resources alive while using toolkit.
```

The example requires dependencies on both crates. The extracted directory
is removed when its owner is dropped. For in-memory access use
`resource_dir()`.

First-party code is MIT OR Apache-2.0. The font and resource notices are
included in `third-party/` and the resource tree.
