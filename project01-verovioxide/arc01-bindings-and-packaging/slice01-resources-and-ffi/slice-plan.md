# Slice 01 · Resources and FFI

[Arc 01](../arc-plan.md) · [Step register](ledger.md) · [Shared checks](../ledger.md)

Start with the workspace, Verovio sources and processed fonts. The planned
native bridge and resource access feed the safe API in slice 02. The workspace
and manifests appear in `9563d4a` (2026-01-30). `ea4789e` (2026-01-31)
adds licenses, NOTICE, resource helpers, raw bindings and native compilation.
`50a2f69` moves the resource input into the data package.

Compare `0.1.0:crates/verovioxide-sys/build.rs` with phase 3. The build uses
cc. The planned cmake build and separate system and humdrum feature switches
are absent from the tagged sys manifest. Data extraction returns a TempDir
in the tagged data crate. The proposed signature used PathBuf.

The source is the 2026-02-02 Final revision of 0001 at `ae4d85a`.
No separate exit gate or assignment was recovered. The shared checklist
belongs to the arc. The implementation sketches below describe the proposal.

## Version History

- 2026-12-28 · v1.0 · Historical reconstruction from 0001 at `4ed1710`.
  The original record below is preserved as evidence, including its terminology.

<details>
<summary>Historical source · crates/design/docs/06-final/0001-verovioxide-implementation-plan.md · lines 84–219</summary>

<!-- original crates/design/docs/06-final/0001-verovioxide-implementation-plan.md 84-219 -->
### Phase 1: Project Scaffolding

1. **Create workspace `Cargo.toml`**

   ```toml
   [workspace]
   resolver = "2"
   members = ["crates/*"]

   [workspace.package]
   version = "0.1.0"
   edition = "2024"
   license = "MIT OR Apache-2.0"
   repository = "https://github.com/oxur/verovioxide"
   authors = ["oxur contributors"]
   ```

2. **Create license files**
   - `LICENSE-MIT`
   - `LICENSE-APACHE`
   - `NOTICE` file with attribution:

     ```
     This project includes code from:

     Verovio - Music notation engraving library
     Copyright (c) RISM Digital
     Licensed under LGPL-2.1-or-later
     https://github.com/rism-digital/verovio

     SMuFL Fonts (Leipzig, Bravura, Gootville, Leland, Petaluma)
     Licensed under SIL Open Font License 1.1
     ```

---

### Phase 2: `verovioxide-data` Crate

1. **Create `crates/verovioxide-data/Cargo.toml`**

   ```toml
   [package]
   name = "verovioxide-data"
   version.workspace = true
   edition.workspace = true
   license.workspace = true
   description = "Bundled SMuFL fonts and resources for verovioxide"

   [features]
   default = ["font-leipzig"]
   font-leipzig = []
   font-bravura = []
   font-gootville = []
   font-leland = []
   font-petaluma = []
   all-fonts = ["font-leipzig", "font-bravura", "font-gootville", "font-leland", "font-petaluma"]

   [dependencies]
   include_dir = "0.7"
   tempfile = "3"
   thiserror = "2"

   [build-dependencies]
   # None needed if we use include_dir! macro
   ```

2. **Create `crates/verovioxide-data/src/lib.rs`**
   - Define `extract_resources() -> Result<PathBuf, DataError>`
   - Define `resource_dir() -> &'static Dir` for in-memory access
   - Feature-gated font inclusion

3. **Copy font data from `verovio/data/`**
   - Only the processed font data (not source `.sfd` files)
   - Include metadata JSON files

---

### Phase 3: `verovioxide-sys` Crate

1. **Create `crates/verovioxide-sys/Cargo.toml`**

   ```toml
   [package]
   name = "verovioxide-sys"
   version.workspace = true
   edition.workspace = true
   license.workspace = true
   description = "Raw FFI bindings to the Verovio music engraving library"
   links = "verovio"

   [features]
   default = ["bundled"]
   bundled = []           # Compile verovio from source
   system = []            # Link to system libverovio
   humdrum = []           # Include Humdrum support (larger binary)

   [build-dependencies]
   cc = "1"
   cmake = "0.1"
   pkg-config = "0.3"
   reqwest = { version = "0.12", features = ["blocking"], optional = true }
   flate2 = { version = "1", optional = true }
   tar = { version = "0.4", optional = true }
   ```

2. **Create `crates/verovioxide-sys/build.rs`**
   - Implement `find_verovio_source()`:
     - Check `VEROVIO_SOURCE_DIR` env var
     - Check for `../../verovio` submodule
     - Download release tarball if neither exists
   - Compile verovio as static library using `cmake` crate
   - Generate/emit linker flags

3. **Create `crates/verovioxide-sys/src/lib.rs`**
   - Define raw FFI functions matching `c_wrapper.h`:

     ```rust
     extern "C" {
         pub fn vrvToolkit_constructor() -> *mut c_void;
         pub fn vrvToolkit_constructorResourcePath(path: *const c_char) -> *mut c_void;
         pub fn vrvToolkit_destructor(tk: *mut c_void);
         pub fn vrvToolkit_loadData(tk: *mut c_void, data: *const c_char) -> bool;
         pub fn vrvToolkit_renderToSVG(tk: *mut c_void, page: c_int, options: *const c_char) -> *const c_char;
         pub fn vrvToolkit_getPageCount(tk: *mut c_void) -> c_int;
         pub fn vrvToolkit_setOptions(tk: *mut c_void, options: *const c_char) -> bool;
         pub fn vrvToolkit_getOptions(tk: *mut c_void) -> *const c_char;
         pub fn vrvToolkit_getVersion(tk: *mut c_void) -> *const c_char;
         pub fn vrvToolkit_getMEI(tk: *mut c_void, options: *const c_char) -> *const c_char;
         pub fn vrvToolkit_renderToMIDI(tk: *mut c_void) -> *const c_char;
         pub fn vrvToolkit_getLog(tk: *mut c_void) -> *const c_char;
         // ... additional functions as needed
     }
     ```

---

<!-- end original -->

</details>
