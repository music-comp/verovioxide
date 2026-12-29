//! Raw FFI bindings to the Verovio C++ library.
//!
//! This crate provides unsafe, low-level bindings to the Verovio music engraving library
//! via its C wrapper API. For a safe, idiomatic Rust API, use the `verovioxide` crate instead.
//!
//! # Safety
//!
//! All functions in this crate are unsafe and require careful handling:
//!
//! - Toolkit pointers must be valid and non-null (obtained from constructor functions)
//! - String pointers must be valid null-terminated C strings
//! - Returned string pointers are owned by the toolkit and may be invalidated by subsequent calls
//! - The toolkit must be properly destroyed with `vrvToolkit_destructor` to avoid memory leaks
//! - Native logging, locale and Humdrum state are shared. Serialize calls
//!   involving shared state across handles and keep returned strings as owned copies.
//! - MIDI and timing operations require a loaded score. Native code may assert
//!   or throw on invalid input. Rust calls use guarded binding-owned exports. Native assertions and termination remain possible.
//! - Font byte lengths must fit a nonnegative C int and describe readable
//!   buffers. Metadata, aliases and paths must be valid NUL-terminated strings.
//!
//! # Example
//!
//! ```no_run
//! use std::ffi::{CStr, CString};
//! use verovioxide_sys::*;
//!
//! unsafe {
//!     // Create a toolkit instance
//!     let toolkit = vrvToolkit_constructorNoResource();
//!     assert!(!toolkit.is_null());
//!
//!     // Get the version
//!     let version_ptr = vrvToolkit_getVersion(toolkit);
//!     let version = CStr::from_ptr(version_ptr).to_string_lossy();
//!     println!("Verovio version: {}", version);
//!
//!     // Clean up
//!     vrvToolkit_destructor(toolkit);
//! }
//! ```
//!
//! # Memory Management
//!
//! - String values returned by Verovio are stored internally in the toolkit instance
//! - These strings remain valid until the next call that returns a string, or until
//!   the toolkit is destroyed
//! - Callers should copy returned strings if they need to persist beyond the next API call

#![allow(non_snake_case)]
#![allow(clippy::missing_safety_doc)]

use std::ffi::{c_char, c_double, c_int, c_uchar, c_void};

// Re-export bindings module if it exists
mod bindings;
pub use bindings::*;

unsafe extern "C" {
    // =========================================================================
    // Global Functions
    // =========================================================================

    /// Enable or disable logging output.
    ///
    /// When enabled, Verovio will output log messages to stderr.
    ///
    /// # Arguments
    ///
    /// * `value` - `true` to enable logging, `false` to disable
    #[link_name = "verovioxide_guarded_enableLog"]
    pub fn enableLog(value: bool);

    /// Enable or disable logging to an internal buffer.
    ///
    /// When enabled, log messages are stored in a buffer that can be retrieved
    /// with `vrvToolkit_getLog`.
    ///
    /// # Arguments
    ///
    /// * `value` - `true` to enable buffer logging, `false` to disable
    #[link_name = "verovioxide_guarded_enableLogToBuffer"]
    pub fn enableLogToBuffer(value: bool);

    // =========================================================================
    // Constructor / Destructor
    // =========================================================================

    /// Create a new Verovio toolkit instance with default resource path.
    ///
    /// The default resource path is set to "/data".
    ///
    /// # Returns
    ///
    /// A pointer to the newly created toolkit instance, or null on failure.
    #[link_name = "verovioxide_guarded_vrvToolkit_constructor"]
    pub fn vrvToolkit_constructor() -> *mut c_void;

    /// Create a new Verovio toolkit instance with a custom resource path.
    ///
    /// # Arguments
    ///
    /// * `resourcePath` - Path to the Verovio resources directory (null-terminated C string)
    ///
    /// # Returns
    ///
    /// A pointer to the newly created toolkit instance, or null on failure.
    #[link_name = "verovioxide_guarded_vrvToolkit_constructorResourcePath"]
    pub fn vrvToolkit_constructorResourcePath(resourcePath: *const c_char) -> *mut c_void;

    /// Create a new Verovio toolkit instance without loading resources.
    ///
    /// This is useful for operations that don't require font resources.
    ///
    /// # Returns
    ///
    /// A pointer to the newly created toolkit instance, or null on failure.
    #[link_name = "verovioxide_guarded_vrvToolkit_constructorNoResource"]
    pub fn vrvToolkit_constructorNoResource() -> *mut c_void;

    /// Destroy a Verovio toolkit instance and free its resources.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance to destroy
    ///
    /// # Safety
    ///
    /// The toolkit pointer must be valid and must not be used after this call.
    #[link_name = "verovioxide_guarded_vrvToolkit_destructor"]
    pub fn vrvToolkit_destructor(tkPtr: *mut c_void);

    // =========================================================================
    // Editing Functions
    // =========================================================================

    /// Perform an editor action on the loaded document.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `editorAction` - JSON string describing the editor action
    ///
    /// # Returns
    ///
    /// `true` if the action was successful, `false` otherwise.
    #[link_name = "verovioxide_guarded_vrvToolkit_edit"]
    pub fn vrvToolkit_edit(tkPtr: *mut c_void, editorAction: *const c_char) -> bool;

    /// Legacy alias for `vrvToolkit_editResponse`.
    /// The returned string has the same borrowed lifetime as that function.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    ///
    /// # Returns
    ///
    /// A JSON string with edit information. The pointer is valid until the next
    /// API call that returns a string.
    #[link_name = "verovioxide_guarded_vrvToolkit_editInfo"]
    pub fn vrvToolkit_editInfo(tkPtr: *mut c_void) -> *const c_char;

    // =========================================================================
    // Options Functions
    // =========================================================================

    /// Get all available options and their descriptions.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    ///
    /// # Returns
    ///
    /// A JSON string describing all available options.
    #[link_name = "verovioxide_guarded_vrvToolkit_getAvailableOptions"]
    pub fn vrvToolkit_getAvailableOptions(tkPtr: *mut c_void) -> *const c_char;

    /// Get the default values for all options.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    ///
    /// # Returns
    ///
    /// A JSON string with default option values.
    #[link_name = "verovioxide_guarded_vrvToolkit_getDefaultOptions"]
    pub fn vrvToolkit_getDefaultOptions(tkPtr: *mut c_void) -> *const c_char;

    /// Get the current option values.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    ///
    /// # Returns
    ///
    /// A JSON string with current option values.
    #[link_name = "verovioxide_guarded_vrvToolkit_getOptions"]
    pub fn vrvToolkit_getOptions(tkPtr: *mut c_void) -> *const c_char;

    /// Get a usage string for command-line options.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    ///
    /// # Returns
    ///
    /// A string describing command-line option usage.
    #[link_name = "verovioxide_guarded_vrvToolkit_getOptionUsageString"]
    pub fn vrvToolkit_getOptionUsageString(tkPtr: *mut c_void) -> *const c_char;

    /// Set toolkit options from a JSON string.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `options` - JSON string containing option key-value pairs
    ///
    /// # Returns
    ///
    /// `true` if options were set successfully, `false` otherwise.
    #[link_name = "verovioxide_guarded_vrvToolkit_setOptions"]
    pub fn vrvToolkit_setOptions(tkPtr: *mut c_void, options: *const c_char) -> bool;

    /// Reset all options to their default values.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    #[link_name = "verovioxide_guarded_vrvToolkit_resetOptions"]
    pub fn vrvToolkit_resetOptions(tkPtr: *mut c_void);

    // =========================================================================
    // Loading Functions
    // =========================================================================

    /// Load music data from a string.
    ///
    /// The data format is auto-detected (MEI, MusicXML, Humdrum, PAE, ABC).
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `data` - The music data as a null-terminated string
    ///
    /// # Returns
    ///
    /// `true` if the data was loaded successfully, `false` otherwise.
    #[link_name = "verovioxide_guarded_vrvToolkit_loadData"]
    pub fn vrvToolkit_loadData(tkPtr: *mut c_void, data: *const c_char) -> bool;

    /// Load music data from a file.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `filename` - Path to the file to load
    ///
    /// # Returns
    ///
    /// `true` if the file was loaded successfully, `false` otherwise.
    #[link_name = "verovioxide_guarded_vrvToolkit_loadFile"]
    pub fn vrvToolkit_loadFile(tkPtr: *mut c_void, filename: *const c_char) -> bool;

    /// Load compressed MusicXML data from a base64-encoded string.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `data` - Base64-encoded ZIP data
    ///
    /// # Returns
    ///
    /// `true` if the data was loaded successfully, `false` otherwise.
    #[link_name = "verovioxide_guarded_vrvToolkit_loadZipDataBase64"]
    pub fn vrvToolkit_loadZipDataBase64(tkPtr: *mut c_void, data: *const c_char) -> bool;

    /// Load compressed MusicXML data from a binary buffer.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `data` - Pointer to the ZIP data buffer
    /// * `length` - Length of the buffer in bytes
    ///
    /// # Returns
    ///
    /// `true` if the data was loaded successfully, `false` otherwise.
    #[link_name = "verovioxide_guarded_vrvToolkit_loadZipDataBuffer"]
    pub fn vrvToolkit_loadZipDataBuffer(
        tkPtr: *mut c_void,
        data: *const c_uchar,
        length: c_int,
    ) -> bool;

    // =========================================================================
    // Input/Output Format Functions
    // =========================================================================

    /// Set the input format explicitly.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `inputFrom` - Input format string (e.g., "mei", "musicxml", "humdrum")
    ///
    /// # Returns
    ///
    /// `true` if the format was set successfully, `false` otherwise.
    #[link_name = "verovioxide_guarded_vrvToolkit_setInputFrom"]
    pub fn vrvToolkit_setInputFrom(tkPtr: *mut c_void, inputFrom: *const c_char) -> bool;

    /// Set the output format.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `outputTo` - Output format string
    ///
    /// # Returns
    ///
    /// `true` if the format was set successfully, `false` otherwise.
    #[link_name = "verovioxide_guarded_vrvToolkit_setOutputTo"]
    pub fn vrvToolkit_setOutputTo(tkPtr: *mut c_void, outputTo: *const c_char) -> bool;

    // =========================================================================
    // Rendering Functions
    // =========================================================================

    /// Render the loaded data and return output in one step.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `data` - Music data to render
    /// * `options` - JSON string with rendering options
    ///
    /// # Returns
    ///
    /// The rendered output (format depends on outputTo setting).
    #[link_name = "verovioxide_guarded_vrvToolkit_renderData"]
    pub fn vrvToolkit_renderData(
        tkPtr: *mut c_void,
        data: *const c_char,
        options: *const c_char,
    ) -> *const c_char;

    /// Render a page to SVG.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `page_no` - Page number to render (1-based)
    /// * `xmlDeclaration` - Whether to include the XML declaration
    ///
    /// # Returns
    ///
    /// SVG content as a string.
    #[link_name = "verovioxide_guarded_vrvToolkit_renderToSVG"]
    pub fn vrvToolkit_renderToSVG(
        tkPtr: *mut c_void,
        page_no: c_int,
        xmlDeclaration: bool,
    ) -> *const c_char;

    /// Render a page to SVG and save to a file.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `filename` - Output file path
    /// * `pageNo` - Page number to render (1-based)
    ///
    /// # Returns
    ///
    /// `true` if the file was saved successfully, `false` otherwise.
    #[link_name = "verovioxide_guarded_vrvToolkit_renderToSVGFile"]
    pub fn vrvToolkit_renderToSVGFile(
        tkPtr: *mut c_void,
        filename: *const c_char,
        pageNo: c_int,
    ) -> bool;

    /// Render the loaded document to MIDI (base64-encoded).
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    ///
    /// # Returns
    ///
    /// Base64-encoded MIDI data.
    #[link_name = "verovioxide_guarded_vrvToolkit_renderToMIDI"]
    pub fn vrvToolkit_renderToMIDI(tkPtr: *mut c_void) -> *const c_char;

    /// Render the loaded document to a MIDI file.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `filename` - Output file path
    ///
    /// # Returns
    ///
    /// `true` if the file was saved successfully, `false` otherwise.
    #[link_name = "verovioxide_guarded_vrvToolkit_renderToMIDIFile"]
    pub fn vrvToolkit_renderToMIDIFile(tkPtr: *mut c_void, filename: *const c_char) -> bool;

    /// Render the loaded document to Plaine & Easie code.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    ///
    /// # Returns
    ///
    /// PAE code as a string.
    #[link_name = "verovioxide_guarded_vrvToolkit_renderToPAE"]
    pub fn vrvToolkit_renderToPAE(tkPtr: *mut c_void) -> *const c_char;

    /// Render the loaded document to a PAE file.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `filename` - Output file path
    ///
    /// # Returns
    ///
    /// `true` if the file was saved successfully, `false` otherwise.
    #[link_name = "verovioxide_guarded_vrvToolkit_renderToPAEFile"]
    pub fn vrvToolkit_renderToPAEFile(tkPtr: *mut c_void, filename: *const c_char) -> bool;

    /// Render the expansion map for the document.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    ///
    /// # Returns
    ///
    /// JSON string with the expansion map.
    #[link_name = "verovioxide_guarded_vrvToolkit_renderToExpansionMap"]
    pub fn vrvToolkit_renderToExpansionMap(tkPtr: *mut c_void) -> *const c_char;

    /// Render the expansion map to a file.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `filename` - Output file path
    ///
    /// # Returns
    ///
    /// `true` if the file was saved successfully, `false` otherwise.
    #[link_name = "verovioxide_guarded_vrvToolkit_renderToExpansionMapFile"]
    pub fn vrvToolkit_renderToExpansionMapFile(tkPtr: *mut c_void, filename: *const c_char)
    -> bool;

    /// Render the timemap for the document.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `c_options` - JSON options string
    ///
    /// # Returns
    ///
    /// JSON string with the timemap.
    #[link_name = "verovioxide_guarded_vrvToolkit_renderToTimemap"]
    pub fn vrvToolkit_renderToTimemap(
        tkPtr: *mut c_void,
        c_options: *const c_char,
    ) -> *const c_char;

    /// Render the timemap to a file.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `filename` - Output file path
    /// * `c_options` - JSON options string
    ///
    /// # Returns
    ///
    /// `true` if the file was saved successfully, `false` otherwise.
    #[link_name = "verovioxide_guarded_vrvToolkit_renderToTimemapFile"]
    pub fn vrvToolkit_renderToTimemapFile(
        tkPtr: *mut c_void,
        filename: *const c_char,
        c_options: *const c_char,
    ) -> bool;

    // =========================================================================
    // MEI Functions
    // =========================================================================

    /// Get the MEI representation of the loaded document.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `options` - JSON options string (e.g., for page range selection)
    ///
    /// # Returns
    ///
    /// MEI XML content as a string.
    #[link_name = "verovioxide_guarded_vrvToolkit_getMEI"]
    pub fn vrvToolkit_getMEI(tkPtr: *mut c_void, options: *const c_char) -> *const c_char;

    /// Save the document to a file.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `filename` - Output file path
    /// * `c_options` - JSON options string
    ///
    /// # Returns
    ///
    /// `true` if the file was saved successfully, `false` otherwise.
    #[link_name = "verovioxide_guarded_vrvToolkit_saveFile"]
    pub fn vrvToolkit_saveFile(
        tkPtr: *mut c_void,
        filename: *const c_char,
        c_options: *const c_char,
    ) -> bool;

    // =========================================================================
    // Humdrum Functions
    // =========================================================================

    /// Get the Humdrum representation of the loaded document.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    ///
    /// # Returns
    ///
    /// Humdrum content as a string.
    #[link_name = "verovioxide_guarded_vrvToolkit_getHumdrum"]
    pub fn vrvToolkit_getHumdrum(tkPtr: *mut c_void) -> *const c_char;

    /// Save the Humdrum representation to a file.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `filename` - Output file path
    ///
    /// # Returns
    ///
    /// `true` if the file was saved successfully, `false` otherwise.
    #[link_name = "verovioxide_guarded_vrvToolkit_getHumdrumFile"]
    pub fn vrvToolkit_getHumdrumFile(tkPtr: *mut c_void, filename: *const c_char) -> bool;

    /// Convert Humdrum data to processed Humdrum.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `humdrumData` - Input Humdrum data
    ///
    /// # Returns
    ///
    /// Processed Humdrum content.
    #[link_name = "verovioxide_guarded_vrvToolkit_convertHumdrumToHumdrum"]
    pub fn vrvToolkit_convertHumdrumToHumdrum(
        tkPtr: *mut c_void,
        humdrumData: *const c_char,
    ) -> *const c_char;

    /// Convert Humdrum data to MIDI.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `humdrumData` - Input Humdrum data
    ///
    /// # Returns
    ///
    /// Base64-encoded MIDI data.
    #[link_name = "verovioxide_guarded_vrvToolkit_convertHumdrumToMIDI"]
    pub fn vrvToolkit_convertHumdrumToMIDI(
        tkPtr: *mut c_void,
        humdrumData: *const c_char,
    ) -> *const c_char;

    /// Convert MEI data to Humdrum.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `meiData` - Input MEI data
    ///
    /// # Returns
    ///
    /// Humdrum content.
    #[link_name = "verovioxide_guarded_vrvToolkit_convertMEIToHumdrum"]
    pub fn vrvToolkit_convertMEIToHumdrum(
        tkPtr: *mut c_void,
        meiData: *const c_char,
    ) -> *const c_char;

    // =========================================================================
    // Page Information Functions
    // =========================================================================

    /// Get the total number of pages in the loaded document.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    ///
    /// # Returns
    ///
    /// The number of pages.
    #[link_name = "verovioxide_guarded_vrvToolkit_getPageCount"]
    pub fn vrvToolkit_getPageCount(tkPtr: *mut c_void) -> c_int;

    /// Get the page number containing a specific element.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `xmlId` - The xml:id of the element
    ///
    /// # Returns
    ///
    /// The page number (1-based), or 0 if not found.
    #[link_name = "verovioxide_guarded_vrvToolkit_getPageWithElement"]
    pub fn vrvToolkit_getPageWithElement(tkPtr: *mut c_void, xmlId: *const c_char) -> c_int;

    // =========================================================================
    // Scale Functions
    // =========================================================================

    /// Get the current rendering scale.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    ///
    /// # Returns
    ///
    /// The scale as a percentage (e.g., 100 for 100%).
    #[link_name = "verovioxide_guarded_vrvToolkit_getScale"]
    pub fn vrvToolkit_getScale(tkPtr: *mut c_void) -> c_int;

    /// Set the rendering scale.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `scale` - The scale as a percentage
    ///
    /// # Returns
    ///
    /// `true` if the scale was set successfully, `false` otherwise.
    #[link_name = "verovioxide_guarded_vrvToolkit_setScale"]
    pub fn vrvToolkit_setScale(tkPtr: *mut c_void, scale: c_int) -> bool;

    // =========================================================================
    // Element Query Functions
    // =========================================================================

    /// Get attributes of an element by its xml:id.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `xmlId` - The xml:id of the element
    ///
    /// # Returns
    ///
    /// JSON string with element attributes.
    #[link_name = "verovioxide_guarded_vrvToolkit_getElementAttr"]
    pub fn vrvToolkit_getElementAttr(tkPtr: *mut c_void, xmlId: *const c_char) -> *const c_char;

    /// Get elements at a specific time in milliseconds.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `millisec` - Time in milliseconds
    ///
    /// # Returns
    ///
    /// JSON string with element IDs at the specified time.
    #[link_name = "verovioxide_guarded_vrvToolkit_getElementsAtTime"]
    pub fn vrvToolkit_getElementsAtTime(tkPtr: *mut c_void, millisec: c_int) -> *const c_char;

    /// Get expansion IDs for an element.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `xmlId` - The xml:id of the element
    ///
    /// # Returns
    ///
    /// JSON string with expansion IDs.
    #[link_name = "verovioxide_guarded_vrvToolkit_getExpansionIdsForElement"]
    pub fn vrvToolkit_getExpansionIdsForElement(
        tkPtr: *mut c_void,
        xmlId: *const c_char,
    ) -> *const c_char;

    /// Get MIDI values for an element.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `xmlId` - The xml:id of the element
    ///
    /// # Returns
    ///
    /// JSON string with MIDI values.
    #[link_name = "verovioxide_guarded_vrvToolkit_getMIDIValuesForElement"]
    pub fn vrvToolkit_getMIDIValuesForElement(
        tkPtr: *mut c_void,
        xmlId: *const c_char,
    ) -> *const c_char;

    /// Get the notated ID for an element.
    ///
    /// This is useful when working with expansions where elements may have
    /// different rendered IDs than their notated IDs.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `xmlId` - The xml:id of the element
    ///
    /// # Returns
    ///
    /// The notated ID as a string.
    #[link_name = "verovioxide_guarded_vrvToolkit_getNotatedIdForElement"]
    pub fn vrvToolkit_getNotatedIdForElement(
        tkPtr: *mut c_void,
        xmlId: *const c_char,
    ) -> *const c_char;

    /// Get the time (in milliseconds) for an element.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `xmlId` - The xml:id of the element
    ///
    /// # Returns
    ///
    /// The time in milliseconds.
    #[link_name = "verovioxide_guarded_vrvToolkit_getTimeForElement"]
    pub fn vrvToolkit_getTimeForElement(tkPtr: *mut c_void, xmlId: *const c_char) -> c_double;

    /// Get timing information for an element.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `xmlId` - The xml:id of the element
    ///
    /// # Returns
    ///
    /// JSON string with timing information.
    #[link_name = "verovioxide_guarded_vrvToolkit_getTimesForElement"]
    pub fn vrvToolkit_getTimesForElement(tkPtr: *mut c_void, xmlId: *const c_char)
    -> *const c_char;

    // =========================================================================
    // Feature Extraction
    // =========================================================================

    /// Get descriptive features from the loaded document.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `options` - JSON options string
    ///
    /// # Returns
    ///
    /// JSON string with descriptive features.
    #[link_name = "verovioxide_guarded_vrvToolkit_getDescriptiveFeatures"]
    pub fn vrvToolkit_getDescriptiveFeatures(
        tkPtr: *mut c_void,
        options: *const c_char,
    ) -> *const c_char;

    // =========================================================================
    // Resource Path Functions
    // =========================================================================

    /// Get the current resource path.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    ///
    /// # Returns
    ///
    /// The resource path as a string.
    #[link_name = "verovioxide_guarded_vrvToolkit_getResourcePath"]
    pub fn vrvToolkit_getResourcePath(tkPtr: *mut c_void) -> *const c_char;

    /// Set the resource path.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `path` - The new resource path
    ///
    /// # Returns
    ///
    /// `true` if the path was set successfully, `false` otherwise.
    #[link_name = "verovioxide_guarded_vrvToolkit_setResourcePath"]
    pub fn vrvToolkit_setResourcePath(tkPtr: *mut c_void, path: *const c_char) -> bool;

    // =========================================================================
    // Layout Functions
    // =========================================================================

    /// Redo the layout with optional new options.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `c_options` - JSON options string (can be empty)
    #[link_name = "verovioxide_guarded_vrvToolkit_redoLayout"]
    pub fn vrvToolkit_redoLayout(tkPtr: *mut c_void, c_options: *const c_char);

    /// Redo the pitch position layout for the current page.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    #[link_name = "verovioxide_guarded_vrvToolkit_redoPagePitchPosLayout"]
    pub fn vrvToolkit_redoPagePitchPosLayout(tkPtr: *mut c_void);

    // =========================================================================
    // Selection Functions
    // =========================================================================

    /// Select elements in the document.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `selection` - JSON string describing the selection
    ///
    /// # Returns
    ///
    /// `true` if the selection was applied successfully, `false` otherwise.
    #[link_name = "verovioxide_guarded_vrvToolkit_select"]
    pub fn vrvToolkit_select(tkPtr: *mut c_void, selection: *const c_char) -> bool;

    // =========================================================================
    // Utility Functions
    // =========================================================================

    /// Get the Verovio version string.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    ///
    /// # Returns
    ///
    /// The version string.
    #[link_name = "verovioxide_guarded_vrvToolkit_getVersion"]
    pub fn vrvToolkit_getVersion(tkPtr: *mut c_void) -> *const c_char;

    /// Get the toolkit instance ID.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    ///
    /// # Returns
    ///
    /// The instance ID string.
    #[link_name = "verovioxide_guarded_vrvToolkit_getID"]
    pub fn vrvToolkit_getID(tkPtr: *mut c_void) -> *const c_char;

    /// Get the log buffer contents.
    ///
    /// Requires `enableLogToBuffer(true)` to have been called.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    ///
    /// # Returns
    ///
    /// The log contents as a string.
    #[link_name = "verovioxide_guarded_vrvToolkit_getLog"]
    pub fn vrvToolkit_getLog(tkPtr: *mut c_void) -> *const c_char;

    /// Reset the XML ID seed.
    ///
    /// This affects how new xml:id values are generated.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `seed` - The new seed value
    #[link_name = "verovioxide_guarded_vrvToolkit_resetXmlIdSeed"]
    pub fn vrvToolkit_resetXmlIdSeed(tkPtr: *mut c_void, seed: c_int);

    // =========================================================================
    // PAE Validation Functions
    // =========================================================================

    /// Validate Plaine & Easie code.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `data` - PAE code to validate
    ///
    /// # Returns
    ///
    /// JSON string with validation results.
    #[link_name = "verovioxide_guarded_vrvToolkit_validatePAE"]
    pub fn vrvToolkit_validatePAE(tkPtr: *mut c_void, data: *const c_char) -> *const c_char;

    /// Validate Plaine & Easie code from a file.
    ///
    /// # Arguments
    ///
    /// * `tkPtr` - Pointer to the toolkit instance
    /// * `filename` - Path to the PAE file
    ///
    /// # Returns
    ///
    /// JSON string with validation results.
    #[link_name = "verovioxide_guarded_vrvToolkit_validatePAEFile"]
    pub fn vrvToolkit_validatePAEFile(tkPtr: *mut c_void, filename: *const c_char)
    -> *const c_char;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::CStr;

    #[test]
    fn test_constructor_destructor() {
        unsafe {
            let toolkit = vrvToolkit_constructorNoResource();
            assert!(!toolkit.is_null());
            vrvToolkit_destructor(toolkit);
        }
    }

    #[test]
    fn test_get_version() {
        unsafe {
            let toolkit = vrvToolkit_constructorNoResource();
            assert!(!toolkit.is_null());

            let version_ptr = vrvToolkit_getVersion(toolkit);
            assert!(!version_ptr.is_null());

            let version = CStr::from_ptr(version_ptr).to_string_lossy();
            // Version should be non-empty and look like a version number
            assert!(!version.is_empty());

            vrvToolkit_destructor(toolkit);
        }
    }

    #[test]
    fn test_page_count_empty() {
        unsafe {
            let toolkit = vrvToolkit_constructorNoResource();
            assert!(!toolkit.is_null());

            // No document loaded, so page count should be 0
            let page_count = vrvToolkit_getPageCount(toolkit);
            assert_eq!(page_count, 0);

            vrvToolkit_destructor(toolkit);
        }
    }

    #[test]
    fn test_get_options() {
        unsafe {
            let toolkit = vrvToolkit_constructorNoResource();
            assert!(!toolkit.is_null());

            let options_ptr = vrvToolkit_getOptions(toolkit);
            assert!(!options_ptr.is_null());

            let options = CStr::from_ptr(options_ptr).to_string_lossy();
            // Options should be a JSON object (may have trailing whitespace)
            let trimmed = options.trim();
            assert!(trimmed.starts_with('{'));
            assert!(trimmed.ends_with('}'));

            vrvToolkit_destructor(toolkit);
        }
    }

    #[test]
    fn test_logging() {
        unsafe {
            // Enable logging to buffer
            enableLogToBuffer(true);
            enableLog(true);

            let toolkit = vrvToolkit_constructorNoResource();
            assert!(!toolkit.is_null());

            // Get log - should work without crashing
            let log_ptr = vrvToolkit_getLog(toolkit);
            assert!(!log_ptr.is_null());

            // Disable logging
            enableLog(false);
            enableLogToBuffer(false);

            vrvToolkit_destructor(toolkit);
        }
    }

    #[test]
    fn test_is_valid_toolkit() {
        use crate::bindings::{NULL_TOOLKIT, ToolkitPtr, is_valid_toolkit};

        // Null pointer should be invalid
        assert!(!is_valid_toolkit(NULL_TOOLKIT));

        // Non-null pointer should be valid
        unsafe {
            let toolkit: ToolkitPtr = vrvToolkit_constructorNoResource();
            assert!(is_valid_toolkit(toolkit));
            vrvToolkit_destructor(toolkit);
        }
    }

    #[test]
    fn test_null_toolkit_constant() {
        use crate::bindings::NULL_TOOLKIT;

        assert!(NULL_TOOLKIT.is_null());
    }

    #[test]
    fn test_toolkit_ptr_type() {
        use crate::bindings::ToolkitPtr;

        // Verify ToolkitPtr is the correct type
        let ptr: ToolkitPtr = std::ptr::null_mut();
        assert!(ptr.is_null());
    }
}

// Additional stock 6.5 entry points. Pointer ownership follows the module safety contract.
unsafe extern "C" {
    /// Copy the last edit response. The pointer is borrowed from the toolkit.
    #[link_name = "verovioxide_guarded_vrvToolkit_editResponse"]
    pub fn vrvToolkit_editResponse(tkPtr: *mut c_void) -> *const c_char;
    /// Copy the edit status. This differs from the edit response.
    #[link_name = "verovioxide_guarded_vrvToolkit_editStatus"]
    pub fn vrvToolkit_editStatus(tkPtr: *mut c_void) -> *const c_char;
    /// Export the loaded score as MusicXML in the toolkit string buffer.
    #[link_name = "verovioxide_guarded_vrvToolkit_exportToMusicXML"]
    pub fn vrvToolkit_exportToMusicXML(tkPtr: *mut c_void) -> *const c_char;
    /// Export the loaded score to a MusicXML file.
    #[link_name = "verovioxide_guarded_vrvToolkit_exportToMusicXMLFile"]
    pub fn vrvToolkit_exportToMusicXMLFile(tkPtr: *mut c_void, filename: *const c_char) -> bool;
    /// Register readable font bytes under a NUL-terminated alias.
    #[link_name = "verovioxide_guarded_vrvToolkit_registerTextFont"]
    pub fn vrvToolkit_registerTextFont(
        tkPtr: *mut c_void,
        data: *const c_uchar,
        length: c_int,
        alias: *const c_char,
    ) -> *const c_char;
    /// Register font bytes with NUL-terminated SMuFL metadata and alias.
    #[link_name = "verovioxide_guarded_vrvToolkit_registerMusicFont"]
    pub fn vrvToolkit_registerMusicFont(
        tkPtr: *mut c_void,
        data: *const c_uchar,
        length: c_int,
        smuflMetadataJson: *const c_char,
        alias: *const c_char,
    ) -> *const c_char;
    /// Register a base64-encoded text font and alias.
    #[link_name = "verovioxide_guarded_vrvToolkit_registerTextFontBase64"]
    pub fn vrvToolkit_registerTextFontBase64(
        tkPtr: *mut c_void,
        data: *const c_char,
        alias: *const c_char,
    ) -> *const c_char;
    /// Register base64 music font data with SMuFL metadata and alias.
    #[link_name = "verovioxide_guarded_vrvToolkit_registerMusicFontBase64"]
    pub fn vrvToolkit_registerMusicFontBase64(
        tkPtr: *mut c_void,
        data: *const c_char,
        smuflMetadataJson: *const c_char,
        alias: *const c_char,
    ) -> *const c_char;
    /// Register a text font from a NUL-terminated file path and alias.
    #[link_name = "verovioxide_guarded_vrvToolkit_registerTextFontFile"]
    pub fn vrvToolkit_registerTextFontFile(
        tkPtr: *mut c_void,
        filename: *const c_char,
        alias: *const c_char,
    ) -> *const c_char;
    /// Register a music font and matching SMuFL metadata file under an alias.
    #[link_name = "verovioxide_guarded_vrvToolkit_registerMusicFontFile"]
    pub fn vrvToolkit_registerMusicFontFile(
        tkPtr: *mut c_void,
        filename: *const c_char,
        smuflMetadataFilename: *const c_char,
        alias: *const c_char,
    ) -> *const c_char;
    /// Render the loaded score as MIDI JSON in the toolkit string buffer.
    #[link_name = "verovioxide_guarded_vrvToolkit_renderToMIDIJson"]
    pub fn vrvToolkit_renderToMIDIJson(tkPtr: *mut c_void) -> *const c_char;
    /// Render the loaded score to a MIDI JSON file.
    #[link_name = "verovioxide_guarded_vrvToolkit_renderToMIDIJsonFile"]
    pub fn vrvToolkit_renderToMIDIJsonFile(tkPtr: *mut c_void, filename: *const c_char) -> bool;
}

/// Internal, unsafe CXX transport used by the safe crate.
#[cfg(feature = "bridge")]
#[doc(hidden)]
pub mod bridge;

unsafe extern "C" {
    /// Read the first pending raw exception on this thread, or null.
    /// The pointer remains valid until the next diagnostic operation on this thread.
    pub fn verovioxide_raw_error() -> *const c_char;
    /// Take the first pending raw exception. The returned pointer is thread-local.
    pub fn verovioxide_raw_take_error() -> *const c_char;
    /// Clear the first pending raw exception on this thread.
    pub fn verovioxide_raw_clear_error();
}

unsafe extern "C" {
    /// Exercise exception containment and stream cleanup on a live raw handle.
    ///
    /// # Safety
    /// The handle must be valid. Dispose of it after this test-only fault.
    #[doc(hidden)]
    #[cfg(feature = "test-hooks")]
    pub fn verovioxide_raw_test_exception(
        toolkit: *mut c_void,
        kind: c_int,
        category: c_int,
    ) -> bool;
}
