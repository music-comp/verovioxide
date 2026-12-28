# Slice 02 · Safe API and fixtures

[Arc 01](../arc-plan.md) · [Step register](ledger.md) · [Shared checks](../ledger.md)

Turn the raw bindings and resources into safe loading, options, errors and
SVG output. This is the first usable Rust path and the basis for the examples.
`3f0e4c3` (2026-01-31) adds Toolkit, options, error handling, integration
tests and simple MusicXML, MEI and ABC fixtures. Its message reports 133
passing workspace tests. `7686b3d` adds tests and guards for unloaded MIDI
and PAE rendering. `2804b87` replaces the unsupported unified margin option
with individual margins.

The fixture requests below survive in full. At intake, `git ls-tree -r 4ed1710
-- test-fixtures` shows no `piano.musicxml` or `multi-page.musicxml`.
The plan’s size and build estimates are historical estimates only.

The source is the 2026-02-02 Final revision of 0001 at `ae4d85a`.
No separate exit gate or assignment was recovered. The shared checklist
belongs to the arc. The implementation sketches below describe the proposal.

## Version History

- 2026-12-28 · v1.0 · Historical reconstruction from 0001 at `4ed1710`.
  The original record below is preserved as evidence, including its terminology.

<details>
<summary>Historical source · crates/design/docs/06-final/0001-verovioxide-implementation-plan.md · lines 220–674</summary>

<!-- original crates/design/docs/06-final/0001-verovioxide-implementation-plan.md 220-674 -->
### Phase 4: `verovioxide` Crate (Safe API)

1. **Create `crates/verovioxide/Cargo.toml`**

   ```toml
   [package]
   name = "verovioxide"
   version.workspace = true
   edition.workspace = true
   license.workspace = true
   description = "Safe Rust bindings to the Verovio music notation engraving library"

   [features]
   default = ["bundled-data"]
   bundled-data = ["verovioxide-data"]

   [dependencies]
   verovioxide-sys = { path = "../verovioxide-sys" }
   verovioxide-data = { path = "../verovioxide-data", optional = true }
   thiserror = "2"
   serde = { version = "1", features = ["derive"] }
   serde_json = "1"
   ```

2. **Create `crates/verovioxide/src/error.rs`**

   ```rust
   #[derive(Debug, thiserror::Error)]
   pub enum Error {
       #[error("Failed to initialize toolkit: {0}")]
       InitializationError(String),
       #[error("Failed to load data: {0}")]
       LoadError(String),
       #[error("Failed to render: {0}")]
       RenderError(String),
       #[error("Invalid options: {0}")]
       OptionsError(String),
       #[error("Resource error: {0}")]
       ResourceError(#[from] verovioxide_data::DataError),
       #[error("IO error: {0}")]
       IoError(#[from] std::io::Error),
   }
   ```

3. **Create `crates/verovioxide/src/options.rs`**

   ```rust
   #[derive(Debug, Clone, Default, serde::Serialize)]
   #[serde(rename_all = "camelCase")]
   pub struct Options {
       #[serde(skip_serializing_if = "Option::is_none")]
       pub scale: Option<u32>,
       #[serde(skip_serializing_if = "Option::is_none")]
       pub page_width: Option<u32>,
       #[serde(skip_serializing_if = "Option::is_none")]
       pub page_height: Option<u32>,
       #[serde(skip_serializing_if = "Option::is_none")]
       pub adjust_page_height: Option<bool>,
       #[serde(skip_serializing_if = "Option::is_none")]
       pub font: Option<String>,
       // ... more options from Verovio documentation
   }

   impl Options {
       pub fn new() -> Self { Self::default() }
       pub fn scale(mut self, scale: u32) -> Self { self.scale = Some(scale); self }
       pub fn page_width(mut self, width: u32) -> Self { self.page_width = Some(width); self }
       pub fn page_height(mut self, height: u32) -> Self { self.page_height = Some(height); self }
       pub fn adjust_page_height(mut self, adjust: bool) -> Self { self.adjust_page_height = Some(adjust); self }
       pub fn font(mut self, font: impl Into<String>) -> Self { self.font = Some(font.into()); self }
       // ... additional builder methods
   }
   ```

4. **Create `crates/verovioxide/src/toolkit.rs`**

   ```rust
   use std::ffi::{CStr, CString};
   use std::os::raw::c_void;
   use std::path::Path;
   use crate::{Error, Options};
   use verovioxide_sys::*;

   pub struct Toolkit {
       ptr: *mut c_void,
       _resource_dir: Option<tempfile::TempDir>, // Keep alive if extracted
   }

   impl Toolkit {
       /// Create toolkit with bundled resources (requires bundled-data feature)
       #[cfg(feature = "bundled-data")]
       pub fn new() -> Result<Self, Error> {
           let resource_dir = verovioxide_data::extract_resources()?;
           Self::with_resource_path(resource_dir.path())
               .map(|mut tk| { tk._resource_dir = Some(resource_dir); tk })
       }

       /// Create toolkit with explicit resource path
       pub fn with_resource_path(path: impl AsRef<Path>) -> Result<Self, Error> {
           let path_str = path.as_ref().to_str()
               .ok_or_else(|| Error::InitializationError("Invalid path".into()))?;
           let path_cstr = CString::new(path_str)
               .map_err(|e| Error::InitializationError(e.to_string()))?;

           let ptr = unsafe { vrvToolkit_constructorResourcePath(path_cstr.as_ptr()) };
           if ptr.is_null() {
               return Err(Error::InitializationError("Failed to create toolkit".into()));
           }
           Ok(Self { ptr, _resource_dir: None })
       }

       /// Load music notation data (MusicXML, MEI, ABC, Humdrum)
       pub fn load_data(&mut self, data: &str) -> Result<(), Error> {
           let data_cstr = CString::new(data)
               .map_err(|e| Error::LoadError(e.to_string()))?;

           let success = unsafe { vrvToolkit_loadData(self.ptr, data_cstr.as_ptr()) };
           if !success {
               let log = self.get_log();
               return Err(Error::LoadError(log));
           }
           Ok(())
       }

       /// Render a page to SVG
       pub fn render_to_svg(&self, page: u32) -> Result<String, Error> {
           let options_json = CString::new("{}").unwrap();
           let svg_ptr = unsafe {
               vrvToolkit_renderToSVG(self.ptr, page as i32, options_json.as_ptr())
           };

           if svg_ptr.is_null() {
               return Err(Error::RenderError("Render returned null".into()));
           }

           let svg = unsafe { CStr::from_ptr(svg_ptr) }
               .to_string_lossy()
               .into_owned();

           Ok(svg)
       }

       /// Get the number of pages in the loaded document
       pub fn page_count(&self) -> u32 {
           unsafe { vrvToolkit_getPageCount(self.ptr) as u32 }
       }

       /// Set rendering options
       pub fn set_options(&mut self, options: &Options) -> Result<(), Error> {
           let json = serde_json::to_string(options)
               .map_err(|e| Error::OptionsError(e.to_string()))?;
           let json_cstr = CString::new(json)
               .map_err(|e| Error::OptionsError(e.to_string()))?;

           let success = unsafe { vrvToolkit_setOptions(self.ptr, json_cstr.as_ptr()) };
           if !success {
               return Err(Error::OptionsError("Failed to set options".into()));
           }
           Ok(())
       }

       /// Get the Verovio version string
       pub fn version(&self) -> String {
           let version_ptr = unsafe { vrvToolkit_getVersion(self.ptr) };
           if version_ptr.is_null() {
               return String::new();
           }
           unsafe { CStr::from_ptr(version_ptr) }
               .to_string_lossy()
               .into_owned()
       }

       /// Get the log output from the last operation
       pub fn get_log(&self) -> String {
           let log_ptr = unsafe { vrvToolkit_getLog(self.ptr) };
           if log_ptr.is_null() {
               return String::new();
           }
           unsafe { CStr::from_ptr(log_ptr) }
               .to_string_lossy()
               .into_owned()
       }

       /// Export the loaded data as MEI
       pub fn get_mei(&self) -> Result<String, Error> {
           let options_json = CString::new("{}").unwrap();
           let mei_ptr = unsafe { vrvToolkit_getMEI(self.ptr, options_json.as_ptr()) };

           if mei_ptr.is_null() {
               return Err(Error::RenderError("getMEI returned null".into()));
           }

           let mei = unsafe { CStr::from_ptr(mei_ptr) }
               .to_string_lossy()
               .into_owned();

           Ok(mei)
       }
   }

   impl Drop for Toolkit {
       fn drop(&mut self) {
           unsafe { vrvToolkit_destructor(self.ptr); }
       }
   }

   // Safety: Toolkit can be sent between threads, but not shared
   // Each Toolkit instance has its own internal state
   unsafe impl Send for Toolkit {}
   ```

5. **Create `crates/verovioxide/src/lib.rs`**

   ```rust
   //! Safe Rust bindings to the Verovio music notation engraving library.
   //!
   //! # Example
   //!
   //! ```no_run
   //! use verovioxide::{Toolkit, Options};
   //!
   //! fn main() -> verovioxide::Result<()> {
   //!     let mut toolkit = Toolkit::new()?;
   //!
   //!     let options = Options::new()
   //!         .scale(40)
   //!         .adjust_page_height(true);
   //!     toolkit.set_options(&options)?;
   //!
   //!     let musicxml = std::fs::read_to_string("score.musicxml")?;
   //!     toolkit.load_data(&musicxml)?;
   //!
   //!     let svg = toolkit.render_to_svg(1)?;
   //!     std::fs::write("output.svg", &svg)?;
   //!
   //!     Ok(())
   //! }
   //! ```

   pub mod error;
   pub mod options;
   pub mod toolkit;

   pub use error::Error;
   pub use options::Options;
   pub use toolkit::Toolkit;

   /// Convenience Result type for verovioxide operations
   pub type Result<T> = std::result::Result<T, Error>;
   ```

---

### Phase 5: Test Fixtures and Tests

1. **Create `test-fixtures/` directory structure**

   ```
   test-fixtures/
   ├── musicxml/
   │   ├── simple.musicxml        # User-provided: single staff, few measures
   │   ├── multi-page.musicxml    # User-provided: longer piece for pagination
   │   └── piano.musicxml         # User-provided: grand staff (two staves)
   ├── mei/
   │   └── simple.mei             # Basic MEI file
   └── abc/
       └── simple.abc             # Basic ABC notation
   ```

2. **Create integration tests: `crates/verovioxide/tests/integration_test.rs`**

   ```rust
   use verovioxide::{Toolkit, Options};

   #[test]
   fn test_version() {
       let tk = Toolkit::new().unwrap();
       let version = tk.version();
       assert!(version.starts_with("5."), "Expected version 5.x, got {}", version);
   }

   #[test]
   fn test_render_simple_musicxml() {
       let mut tk = Toolkit::new().unwrap();
       let musicxml = include_str!("../../../test-fixtures/musicxml/simple.musicxml");
       tk.load_data(musicxml).unwrap();

       assert!(tk.page_count() >= 1, "Expected at least 1 page");

       let svg = tk.render_to_svg(1).unwrap();
       assert!(svg.contains("<svg"), "SVG should contain opening tag");
       assert!(svg.contains("</svg>"), "SVG should contain closing tag");
   }

   #[test]
   fn test_render_with_options() {
       let mut tk = Toolkit::new().unwrap();
       let options = Options::new()
           .scale(50)
           .page_width(1000)
           .adjust_page_height(true);

       tk.set_options(&options).unwrap();

       let musicxml = include_str!("../../../test-fixtures/musicxml/simple.musicxml");
       tk.load_data(musicxml).unwrap();

       let svg = tk.render_to_svg(1).unwrap();
       assert!(svg.contains("<svg"));
   }

   #[test]
   fn test_render_piano_grand_staff() {
       let mut tk = Toolkit::new().unwrap();
       let musicxml = include_str!("../../../test-fixtures/musicxml/piano.musicxml");
       tk.load_data(musicxml).unwrap();

       let svg = tk.render_to_svg(1).unwrap();
       assert!(svg.contains("<svg"));
       // Grand staff should have multiple staff elements
       assert!(svg.matches("<g class=\"staff\"").count() >= 2
               || svg.matches("staff").count() >= 2,
               "Grand staff should have at least 2 staves");
   }

   #[test]
   fn test_render_mei() {
       let mut tk = Toolkit::new().unwrap();
       let mei = include_str!("../../../test-fixtures/mei/simple.mei");
       tk.load_data(mei).unwrap();

       let svg = tk.render_to_svg(1).unwrap();
       assert!(svg.contains("<svg"));
   }

   #[test]
   fn test_render_abc() {
       let mut tk = Toolkit::new().unwrap();
       let abc = r#"
   X:1
   T:Simple Tune
   M:4/4
   L:1/4
   K:C
   CDEF|GABc|cBAG|FEDC|
   "#;
       tk.load_data(abc).unwrap();

       let svg = tk.render_to_svg(1).unwrap();
       assert!(svg.contains("<svg"));
   }

   #[test]
   fn test_multi_page_rendering() {
       let mut tk = Toolkit::new().unwrap();
       let options = Options::new()
           .page_height(500)  // Force multiple pages with small height
           .adjust_page_height(false);
       tk.set_options(&options).unwrap();

       let musicxml = include_str!("../../../test-fixtures/musicxml/multi-page.musicxml");
       tk.load_data(musicxml).unwrap();

       let page_count = tk.page_count();
       assert!(page_count >= 1, "Should have at least 1 page");

       for page in 1..=page_count {
           let svg = tk.render_to_svg(page).unwrap();
           assert!(svg.contains("<svg"), "Page {} should be valid SVG", page);
       }
   }

   #[test]
   fn test_get_mei_export() {
       let mut tk = Toolkit::new().unwrap();
       let musicxml = include_str!("../../../test-fixtures/musicxml/simple.musicxml");
       tk.load_data(musicxml).unwrap();

       let mei = tk.get_mei().unwrap();
       assert!(mei.contains("<mei"), "Export should contain MEI root element");
   }

   #[test]
   fn test_invalid_input_returns_error() {
       let mut tk = Toolkit::new().unwrap();
       let result = tk.load_data("this is not valid musicxml or mei or abc");
       // Verovio may or may not error on invalid input, but should not panic
       // If it does error, we should get a LoadError
       if result.is_err() {
           match result.unwrap_err() {
               verovioxide::Error::LoadError(_) => (), // Expected
               e => panic!("Expected LoadError, got {:?}", e),
           }
       }
   }
   ```

3. **Add unit tests for options: append to `crates/verovioxide/src/options.rs`**

   ```rust
   #[cfg(test)]
   mod tests {
       use super::*;

       #[test]
       fn test_options_serialization() {
           let options = Options::new()
               .scale(50)
               .page_width(2100)
               .font("Bravura");

           let json = serde_json::to_string(&options).unwrap();
           assert!(json.contains("\"scale\":50"));
           assert!(json.contains("\"pageWidth\":2100"));
           assert!(json.contains("\"font\":\"Bravura\""));
       }

       #[test]
       fn test_options_skip_none() {
           let options = Options::new().scale(50);
           let json = serde_json::to_string(&options).unwrap();

           assert!(json.contains("scale"));
           assert!(!json.contains("pageWidth"));
           assert!(!json.contains("pageHeight"));
       }

       #[test]
       fn test_options_camel_case() {
           let options = Options::new()
               .page_width(100)
               .page_height(200)
               .adjust_page_height(true);

           let json = serde_json::to_string(&options).unwrap();

           // Should use camelCase, not snake_case
           assert!(json.contains("pageWidth"));
           assert!(json.contains("pageHeight"));
           assert!(json.contains("adjustPageHeight"));
           assert!(!json.contains("page_width"));
           assert!(!json.contains("page_height"));
       }

       #[test]
       fn test_default_options() {
           let options = Options::default();
           let json = serde_json::to_string(&options).unwrap();
           assert_eq!(json, "{}");
       }
   }
   ```

---

<!-- end original -->

</details>

<details>
<summary>Historical source · crates/design/docs/06-final/0001-verovioxide-implementation-plan.md · lines 1130–1151</summary>

<!-- original crates/design/docs/06-final/0001-verovioxide-implementation-plan.md 1130-1151 -->
## Test Fixtures Needed

Please provide the following test files to be placed in `test-fixtures/`:

1. **`musicxml/simple.musicxml`** — Single staff, 4-8 measures, basic notes
2. **`musicxml/multi-page.musicxml`** — Longer piece (20+ measures) for pagination tests
3. **`musicxml/piano.musicxml`** — Grand staff (treble + bass clef)
4. **`mei/simple.mei`** — Basic MEI file with a few measures

Alternatively, these can be sourced from:

- Verovio's test suite: `verovio/regression/input/`
- MusicXML test suite: <https://github.com/w3c/musicxml/tree/main/schema>

---

## Notes

- **Rust Edition**: Using 2024; change to `2021` if preferred for stability
- **Humdrum Support**: Feature-flagged since it increases binary size ~30%
- **Build Time**: First build compiles Verovio C++ (~2-5 minutes); subsequent builds use cache
- **Binary Size**: ~5-10 MB depending on fonts included
<!-- end original -->

</details>
