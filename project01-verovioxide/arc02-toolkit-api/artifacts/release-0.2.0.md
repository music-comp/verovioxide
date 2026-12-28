# verovioxide 0.2.0 Release Notes

**Release Date:** February 2, 2026

This release achieves **100% Verovio API coverage** with 26 new safe Rust wrapper methods, bringing the total from 34 to 60 methods.

## What's New

### Complete Verovio API Coverage

The safe Rust API now wraps every function in the Verovio C API:

| Layer | Coverage |
|-------|----------|
| FFI Bindings (verovioxide-sys) | 60/60 (100%) |
| Safe Rust API (verovioxide) | 60/60 (100%) |

### New Methods (26 total)

#### File Output (7 methods)
Save rendered output directly to files without intermediate strings:

```rust
toolkit.render_to_svg_file(&path, page)?;      // SVG to file
toolkit.render_to_midi_file(&path)?;           // MIDI to file
toolkit.render_to_pae_file(&path)?;            // PAE to file
toolkit.render_to_expansion_map_file(&path)?;  // Expansion map to file
toolkit.render_to_timemap_file(&path, opts)?;  // Timemap to file
toolkit.save_file(&path, opts)?;               // Document to file
toolkit.save_humdrum_to_file(&path)?;          // Humdrum to file
```

#### Format Conversion (4 methods)
Convert between music notation formats:

```rust
let humdrum = toolkit.convert_humdrum_to_humdrum(data)?;  // Process Humdrum
let midi = toolkit.convert_humdrum_to_midi(data)?;        // Humdrum → MIDI
let humdrum = toolkit.convert_mei_to_humdrum(mei)?;       // MEI → Humdrum
let output = toolkit.render_data(data, opts)?;            // One-shot render
```

#### Element Queries (5 methods)
Query detailed information about musical elements:

```rust
let ids = toolkit.get_expansion_ids_for_element(xml_id)?;   // Expansion IDs
let midi = toolkit.get_midi_values_for_element(xml_id)?;    // MIDI values
let id = toolkit.get_notated_id_for_element(xml_id)?;       // Notated ID
let times = toolkit.get_times_for_element(xml_id)?;         // Timing info
let features = toolkit.get_descriptive_features(opts)?;     // Music features
```

#### Format Control (2 methods)
Explicitly set input/output formats:

```rust
toolkit.set_input_from("musicxml")?;  // Set input format
toolkit.set_output_to("mei")?;        // Set output format
```

#### ZIP Loading (2 methods)
Load compressed MusicXML files:

```rust
toolkit.load_zip_data_base64(base64_data)?;  // From base64 string
toolkit.load_zip_data_buffer(&bytes)?;       // From byte slice
```

#### PAE Validation (2 methods)
Validate Plaine & Easie code:

```rust
let result = toolkit.validate_pae(pae_code)?;       // Validate string
let result = toolkit.validate_pae_file(&path)?;     // Validate file
```

#### Other (4 methods)

```rust
toolkit.select(selection_json)?;       // Select elements
toolkit.redo_page_pitch_pos_layout();  // Redo pitch layout
toolkit.reset_xml_id_seed(seed);       // Reset ID generation
let usage = toolkit.get_option_usage_string();  // CLI help text
```

### Improved Test Coverage

Test coverage increased from 76% to **95%+**:

- 242 unit tests (up from 181)
- All new methods thoroughly tested
- Null byte injection testing for security
- Error path coverage

## Breaking Changes

None. This release is fully backwards compatible with 0.1.x.

## Upgrade Guide

Update your `Cargo.toml`:

```toml
[dependencies]
verovioxide = "0.2.0"
```

Or via command line:

```bash
cargo update -p verovioxide
```

## API Coverage by Category

| Category | Methods |
|----------|---------|
| Lifecycle | `new`, `with_resource_path`, `without_resources` |
| Loading | `load_data`, `load_file`, `load_zip_data_base64`, `load_zip_data_buffer` |
| Format Control | `set_input_from`, `set_output_to` |
| Rendering | `render_to_svg`, `render_to_svg_with_declaration`, `render_all_pages`, `render_data` |
| File Output | `render_to_svg_file`, `render_to_midi_file`, `render_to_pae_file`, `render_to_expansion_map_file`, `render_to_timemap_file`, `save_file`, `save_humdrum_to_file` |
| Export | `get_mei`, `get_mei_with_options`, `get_humdrum`, `render_to_midi`, `render_to_pae`, `render_to_timemap`, `render_to_timemap_with_options`, `render_to_expansion_map` |
| Conversion | `convert_humdrum_to_humdrum`, `convert_humdrum_to_midi`, `convert_mei_to_humdrum` |
| Element Queries | `get_element_attr`, `get_elements_at_time`, `get_time_for_element`, `get_times_for_element`, `get_page_with_element`, `get_expansion_ids_for_element`, `get_midi_values_for_element`, `get_notated_id_for_element`, `get_descriptive_features` |
| Options | `set_options`, `get_options`, `get_default_options`, `get_available_options`, `reset_options`, `get_option_usage_string` |
| Scale | `set_scale`, `get_scale` |
| Resources | `set_resource_path`, `get_resource_path` |
| Layout | `redo_layout`, `redo_page_pitch_pos_layout` |
| Selection | `select` |
| Editing | `edit`, `edit_info` |
| Validation | `validate_pae`, `validate_pae_file` |
| Utility | `version`, `get_id`, `get_log`, `page_count`, `reset_xml_id_seed` |
| Logging | `enable_log`, `enable_log_to_buffer` |

## Links

- [Documentation](https://docs.rs/verovioxide)
- [Repository](https://github.com/oxur/verovioxide)
- [Changelog](https://github.com/oxur/verovioxide/releases)

## Full Changelog

- Add 26 safe Rust wrappers for complete Verovio API coverage (100%)
- Add comprehensive tests, bringing coverage from 76% to 95%+
- Add file output methods: `render_to_svg_file`, `render_to_midi_file`, etc.
- Add format conversion: `convert_humdrum_to_humdrum`, `convert_humdrum_to_midi`, `convert_mei_to_humdrum`
- Add element queries: `get_expansion_ids_for_element`, `get_midi_values_for_element`, etc.
- Add ZIP loading: `load_zip_data_base64`, `load_zip_data_buffer`
- Add PAE validation: `validate_pae`, `validate_pae_file`
- Add format control: `set_input_from`, `set_output_to`
- Add layout/utility: `select`, `redo_page_pitch_pos_layout`, `reset_xml_id_seed`, `get_option_usage_string`
