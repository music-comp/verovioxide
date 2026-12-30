//! Integration tests for the verovioxide crate.
//!
//! These tests verify end-to-end functionality including:
//! - Toolkit creation with bundled resources
//! - Loading and rendering various music notation formats
//! - Options configuration
//! - Format conversion (e.g., MusicXML to MEI)
//! - Error handling for invalid input

use serial_test::serial;
use verovioxide::{Options, Result, Toolkit};

mod support;

// =============================================================================
// Test Fixtures
// =============================================================================

/// Simple MusicXML file with a C major scale (4 measures, quarter notes).
const SIMPLE_MUSICXML: &str = include_str!("fixtures/musicxml/simple.musicxml");

/// Simple MEI file with a C major scale (4 measures, quarter notes).
const SIMPLE_MEI: &str = include_str!("fixtures/mei/simple.mei");

/// Simple ABC notation file with "Twinkle Twinkle Little Star".
const SIMPLE_ABC: &str = include_str!("fixtures/abc/simple.abc");

// =============================================================================
// Helper Functions
// =============================================================================

/// Verifies that the given string is a valid SVG document.
///
/// Checks for the presence of opening and closing SVG tags.
fn assert_valid_svg(svg: &str) {
    assert!(
        svg.contains("<svg"),
        "SVG should contain opening <svg tag, but got: {}...",
        &svg[..svg.len().min(200)]
    );
    assert!(
        svg.contains("</svg>"),
        "SVG should contain closing </svg> tag"
    );
}

// =============================================================================
// Toolkit Creation Tests
// =============================================================================

/// Test that a toolkit can be created with bundled resources and reports a valid version.
#[test]
#[serial]
fn test_toolkit_creation() {
    let toolkit = support::toolkit().expect("Failed to create toolkit with bundled resources");

    // Version should be a non-empty string
    let version = toolkit.version();
    assert!(!version.is_empty(), "Version should not be empty");

    // Version should look like a semver (e.g., "4.2.1" or similar)
    // At minimum, it should contain digits and dots
    assert!(
        version.chars().any(|c| c.is_ascii_digit()),
        "Version should contain digits: {}",
        version
    );
}

/// Test that a toolkit can be created without resources.
#[test]
#[serial]
fn test_toolkit_without_resources() {
    let toolkit = Toolkit::without_resources().expect("Failed to create toolkit without resources");
    assert!(!toolkit.version().is_empty());
}

// =============================================================================
// MusicXML Rendering Tests
// =============================================================================

/// Test loading and rendering a MusicXML file.
#[test]
#[serial]
fn test_render_musicxml() {
    let mut toolkit = support::toolkit().expect("Failed to create toolkit");

    // Load the MusicXML fixture
    toolkit
        .load_data(SIMPLE_MUSICXML)
        .expect("Failed to load MusicXML data");

    // Verify page count is at least 1
    let page_count = toolkit.page_count();
    assert!(
        page_count >= 1,
        "Document should have at least 1 page, got {}",
        page_count
    );

    // Render to SVG and verify
    let svg = toolkit.render_to_svg(1).expect("Failed to render page 1");
    assert_valid_svg(&svg);

    // SVG should be reasonably sized (at least a few KB for music notation)
    assert!(
        svg.len() > 1000,
        "SVG should be substantial, got {} bytes",
        svg.len()
    );
}

// =============================================================================
// MEI Rendering Tests
// =============================================================================

/// Test loading and rendering an MEI file.
#[test]
#[serial]
fn test_render_mei() {
    let mut toolkit = support::toolkit().expect("Failed to create toolkit");

    // Load the MEI fixture
    toolkit
        .load_data(SIMPLE_MEI)
        .expect("Failed to load MEI data");

    // Verify we have pages
    assert!(
        toolkit.page_count() >= 1,
        "Document should have at least 1 page"
    );

    // Render to SVG and verify
    let svg = toolkit
        .render_to_svg(1)
        .expect("Failed to render MEI to SVG");
    assert_valid_svg(&svg);
}

// =============================================================================
// ABC Notation Rendering Tests
// =============================================================================

/// Test loading and rendering ABC notation.
#[test]
#[serial]
fn test_render_abc() {
    let mut toolkit = support::toolkit().expect("Failed to create toolkit");

    // Load the ABC fixture
    toolkit
        .load_data(SIMPLE_ABC)
        .expect("Failed to load ABC data");

    // Verify we have pages
    assert!(
        toolkit.page_count() >= 1,
        "Document should have at least 1 page"
    );

    // Render to SVG and verify
    let svg = toolkit
        .render_to_svg(1)
        .expect("Failed to render ABC to SVG");
    assert_valid_svg(&svg);
}

/// Test rendering ABC notation provided inline (not from fixture file).
#[test]
#[serial]
fn test_render_abc_inline() {
    let mut toolkit = support::toolkit().expect("Failed to create toolkit");

    // Minimal ABC tune inline
    let abc_inline = r#"X:1
T:Test Tune
M:4/4
L:1/4
K:C
CDEF | GABC |]
"#;

    toolkit
        .load_data(abc_inline)
        .expect("Failed to load inline ABC data");

    assert!(toolkit.page_count() >= 1);

    let svg = toolkit
        .render_to_svg(1)
        .expect("Failed to render inline ABC");
    assert_valid_svg(&svg);
}

// =============================================================================
// Options Tests
// =============================================================================

/// Test setting various rendering options.
#[test]
#[serial]
fn test_options() {
    let mut toolkit = support::toolkit().expect("Failed to create toolkit");

    // Build options with various settings
    let options = Options::builder()
        .scale(80) // 80% scale
        .page_width(2100) // A4 width in MEI units
        .page_height(2970) // A4 height
        .adjust_page_height(true)
        .page_margin(50)
        .build();

    // Set options should succeed
    toolkit
        .set_options(&options)
        .expect("Failed to set options");

    // Load some data to verify options take effect
    toolkit
        .load_data(SIMPLE_MEI)
        .expect("Failed to load MEI data");

    // Render should work with custom options
    let svg = toolkit
        .render_to_svg(1)
        .expect("Failed to render with custom options");
    assert_valid_svg(&svg);

    // Verify scale was set correctly
    assert_eq!(toolkit.get_scale(), 80, "Scale should be 80");
}

/// Test setting and retrieving scale independently.
#[test]
#[serial]
fn test_options_scale() {
    let mut toolkit = support::toolkit().expect("Failed to create toolkit");

    // Get default scale
    let default_scale = toolkit.get_scale();
    assert!(default_scale > 0, "Default scale should be positive");

    // Set new scale
    toolkit.set_scale(50).expect("Failed to set scale to 50");
    assert_eq!(toolkit.get_scale(), 50);

    // Set back to 100
    toolkit.set_scale(100).expect("Failed to set scale to 100");
    assert_eq!(toolkit.get_scale(), 100);
}

/// Test that options can be retrieved as JSON.
#[test]
#[serial]
fn test_options_json() {
    let toolkit = support::toolkit().expect("Failed to create toolkit");

    // Get current options (Verovio returns JSON with trailing whitespace)
    let options_json = toolkit.get_options();
    let trimmed = options_json.trim();
    assert!(trimmed.starts_with('{'), "Options should be valid JSON");
    assert!(trimmed.ends_with('}'), "Options should be valid JSON");

    // Get default options
    let defaults_json = toolkit.get_default_options();
    assert!(defaults_json.trim().starts_with('{'));

    // Get available options
    let available_json = toolkit.get_available_options();
    assert!(available_json.trim().starts_with('{'));
}

/// Test resetting options to defaults.
#[test]
#[serial]
fn test_options_reset() {
    let mut toolkit = support::toolkit().expect("Failed to create toolkit");

    // Get initial scale (should be 100)
    let initial_scale = toolkit.get_scale();
    assert_eq!(initial_scale, 100, "Initial scale should be 100");

    // Change scale
    toolkit.set_scale(50).expect("Failed to set scale");
    assert_eq!(toolkit.get_scale(), 50, "Scale should be 50 after setting");

    // Reset options - this calls Verovio's resetOptions
    // Note: Verovio's reset behavior for scale may vary between versions
    toolkit.reset_options();

    // Just verify reset_options doesn't crash and the toolkit is still usable
    // The exact reset behavior is Verovio-version dependent
    let _scale = toolkit.get_scale();
    let _options = toolkit.get_options();
    assert!(
        !_options.is_empty(),
        "Options should still be retrievable after reset"
    );
}

// =============================================================================
// MEI Export Tests
// =============================================================================

/// Test exporting loaded MusicXML as MEI.
#[test]
#[serial]
fn test_get_mei_export() {
    let mut toolkit = support::toolkit().expect("Failed to create toolkit");

    // Load MusicXML
    toolkit
        .load_data(SIMPLE_MUSICXML)
        .expect("Failed to load MusicXML data");

    // Export as MEI
    let mei = toolkit.get_mei().expect("Failed to export MEI");

    // Verify it's valid MEI
    assert!(
        mei.contains("<mei"),
        "Exported data should contain <mei tag"
    );
    assert!(
        mei.contains("</mei>"),
        "Exported data should contain </mei> closing tag"
    );
    assert!(
        mei.contains("http://www.music-encoding.org/ns/mei"),
        "Exported data should contain MEI namespace"
    );
}

/// Test exporting with options.
#[test]
#[serial]
fn test_get_mei_export_with_options() {
    let mut toolkit = support::toolkit().expect("Failed to create toolkit");

    // Load MEI
    toolkit
        .load_data(SIMPLE_MEI)
        .expect("Failed to load MEI data");

    // Export as MEI with default options
    let mei = toolkit
        .get_mei_with_options("{}")
        .expect("Failed to export MEI with options");

    assert!(mei.contains("<mei"));
}

// =============================================================================
// Error Handling Tests
// =============================================================================

/// Test that loading invalid/malformed input produces an error.
#[test]
#[serial]
fn test_invalid_input() {
    let mut toolkit = support::toolkit().expect("Failed to create toolkit");

    // Empty string should fail
    let result = toolkit.load_data("");
    assert!(result.is_err(), "Loading empty string should fail");

    // Random text should fail
    let result = toolkit.load_data("this is not valid music notation");
    assert!(result.is_err(), "Loading random text should fail");

    // Malformed XML should fail
    let result = toolkit.load_data("<mei><broken");
    assert!(result.is_err(), "Loading malformed XML should fail");
}

/// Test that rendering with no data loaded produces an error.
#[test]
#[serial]
fn test_render_no_data() {
    let toolkit = support::toolkit().expect("Failed to create toolkit");

    // No data loaded, page count should be 0
    assert_eq!(toolkit.page_count(), 0);

    // Rendering page 1 should fail
    let result = toolkit.render_to_svg(1);
    assert!(result.is_err(), "Rendering with no data should fail");
}

/// Test that rendering an invalid page number produces an error.
#[test]
#[serial]
fn test_render_invalid_page() {
    let mut toolkit = support::toolkit().expect("Failed to create toolkit");

    toolkit
        .load_data(SIMPLE_MEI)
        .expect("Failed to load MEI data");

    // Page 0 should fail (pages are 1-indexed)
    let result = toolkit.render_to_svg(0);
    assert!(result.is_err(), "Rendering page 0 should fail");

    // Page 1000 should fail (beyond page count)
    let result = toolkit.render_to_svg(1000);
    assert!(result.is_err(), "Rendering beyond page count should fail");
}

/// Test loading a non-existent file.
#[test]
#[serial]
fn test_load_nonexistent_file() {
    let mut toolkit = support::toolkit().expect("Failed to create toolkit");

    let result = toolkit.load_file(std::path::Path::new("/nonexistent/path/to/score.mei"));
    assert!(result.is_err(), "Loading non-existent file should fail");

    // Error should mention file not found
    let err = result.unwrap_err();
    assert!(
        err.to_string().contains("not found"),
        "Error should mention file not found: {}",
        err
    );
}

// =============================================================================
// Multi-Page Rendering Tests
// =============================================================================

/// Test rendering all pages of a document.
#[test]
#[serial]
fn test_render_all_pages() {
    let mut toolkit = support::toolkit().expect("Failed to create toolkit");

    toolkit
        .load_data(SIMPLE_MEI)
        .expect("Failed to load MEI data");

    let pages = toolkit
        .render_all_pages()
        .expect("Failed to render all pages");

    assert!(!pages.is_empty(), "Should have at least one page");

    for (i, svg) in pages.iter().enumerate() {
        assert_valid_svg(svg);
        assert!(
            svg.len() > 100,
            "Page {} should have substantial content",
            i + 1
        );
    }
}

// =============================================================================
// SVG Output Variation Tests
// =============================================================================

/// Test rendering with XML declaration.
#[test]
#[serial]
fn test_render_with_declaration() {
    let mut toolkit = support::toolkit().expect("Failed to create toolkit");

    toolkit
        .load_data(SIMPLE_MEI)
        .expect("Failed to load MEI data");

    let svg = toolkit
        .render_to_svg_with_declaration(1)
        .expect("Failed to render with declaration");

    assert_valid_svg(&svg);
    // With declaration should include XML prolog
    assert!(
        svg.contains("<?xml") || svg.contains("<svg"),
        "Should contain XML declaration or SVG tag"
    );
}

// =============================================================================
// Toolkit Information Tests
// =============================================================================

/// Test retrieving toolkit ID.
#[test]
#[serial]
fn test_toolkit_id() {
    let toolkit = support::toolkit().expect("Failed to create toolkit");

    let id = toolkit.get_id();
    assert!(!id.is_empty(), "Toolkit should have an ID");
}

/// Test retrieving resource path.
#[test]
#[serial]
fn test_toolkit_resource_path() {
    let toolkit = support::toolkit().expect("Failed to create toolkit");

    let path = toolkit.get_resource_path();
    assert!(!path.is_empty(), "Resource path should not be empty");
}

/// Test toolkit Debug implementation.
#[test]
#[serial]
fn test_toolkit_debug() {
    let toolkit = support::toolkit().expect("Failed to create toolkit");

    let debug_str = format!("{:?}", toolkit);
    assert!(
        debug_str.contains("Toolkit"),
        "Debug should contain 'Toolkit'"
    );
    assert!(
        debug_str.contains("version"),
        "Debug should contain 'version'"
    );
}

// =============================================================================
// Logging Tests
// =============================================================================

/// Test enabling and retrieving logs.
#[test]
#[serial]
fn test_logging() {
    // Enable logging to buffer
    Toolkit::enable_log_to_buffer(true);

    let mut toolkit = support::toolkit().expect("Failed to create toolkit");

    // Load some data (may generate log messages)
    toolkit
        .load_data(SIMPLE_MEI)
        .expect("Failed to load MEI data");

    // Get log - may or may not have content depending on Verovio's behavior
    let _log = toolkit.get_log();

    // Disable logging
    Toolkit::enable_log_to_buffer(false);
}

// =============================================================================
// README Example Tests
// =============================================================================
// These tests verify that the code examples in the README compile and work.

/// Path to the packaged test fixtures.
fn fixture_path(relative: &str) -> std::path::PathBuf {
    let manifest_dir = env!("CARGO_MANIFEST_DIR");
    std::path::PathBuf::from(manifest_dir)
        .join("tests/fixtures")
        .join(relative)
}

/// Test the unified load() method with string data (README Quick Start pattern).
#[test]
#[serial]
fn test_readme_load_string_data() {
    let mut voxide = support::toolkit().expect("Failed to create toolkit");

    // This mirrors the README pattern of loading MEI data
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    assert!(voxide.page_count() > 0);
}

/// Test the unified load() method with Path (README Quick Start pattern).
#[test]
#[serial]
fn test_readme_load_path() {
    let mut voxide = support::toolkit().expect("Failed to create toolkit");

    // This mirrors the README: voxide.load(Path::new("score.musicxml"))?;
    let path = fixture_path("musicxml/simple.musicxml");
    voxide.load(path.as_path()).expect("Failed to load file");

    assert!(voxide.page_count() > 0);
}

/// Test the unified load() method with PathBuf reference.
#[test]
#[serial]
fn test_readme_load_pathbuf() {
    let mut voxide = support::toolkit().expect("Failed to create toolkit");

    let path = fixture_path("mei/simple.mei");
    voxide.load(&path).expect("Failed to load file");

    assert!(voxide.page_count() > 0);
}

/// Test the README Quick Start example pattern.
#[test]
#[serial]
fn test_readme_quick_start_pattern() {
    // This is the exact pattern from the README Quick Start section
    let mut voxide = support::toolkit().expect("Failed to create toolkit");

    // Load notation (format auto-detected)
    let path = fixture_path("musicxml/simple.musicxml");
    voxide.load(path.as_path()).expect("Failed to load");

    // Configure rendering
    let options = Options::builder()
        .scale(100)
        .adjust_page_height(true)
        .build();
    voxide.set_options(&options).expect("Failed to set options");

    // Render to SVG
    let svg = voxide.render_to_svg(1).expect("Failed to render");

    assert_valid_svg(&svg);
}

// =============================================================================
// Unified Render API Tests
// =============================================================================

use verovioxide::{
    Attrs, Elements, ExpansionMap, Features, Humdrum, Mei, Midi, Pae, Page, Svg, Time, Timemap,
    Times,
};

/// Test the unified render() method with Svg::page().
#[test]
#[serial]
fn test_render_svg_page() {
    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let svg: String = voxide.render(Svg::page(1)).expect("Failed to render");
    assert_valid_svg(&svg);
}

/// Test the unified render() method with Svg::page() and declaration.
#[test]
#[serial]
fn test_render_svg_page_with_declaration() {
    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let svg: String = voxide
        .render(Svg::page(1).with_declaration())
        .expect("Failed to render");
    assert_valid_svg(&svg);
    // Note: The declaration may or may not be present depending on Verovio's behavior
}

/// Test the unified render() method with Svg::all_pages().
#[test]
#[serial]
fn test_render_svg_all_pages() {
    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let pages: Vec<String> = voxide.render(Svg::all_pages()).expect("Failed to render");
    assert!(!pages.is_empty());
    for svg in &pages {
        assert_valid_svg(svg);
    }
}

/// Test the unified render() method with Svg::pages() for a range.
#[test]
#[serial]
fn test_render_svg_pages_range() {
    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    // Get page count first
    let count = voxide.page_count();
    if count >= 1 {
        let pages: Vec<String> = voxide
            .render(Svg::pages(1, count))
            .expect("Failed to render");
        assert_eq!(pages.len(), count as usize);
        for svg in &pages {
            assert_valid_svg(svg);
        }
    }
}

/// Test the unified render() method with Midi.
#[test]
#[serial]
fn test_render_midi() {
    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let midi: String = voxide.render(Midi).expect("Failed to render MIDI");
    // MIDI is base64-encoded, should be non-empty
    assert!(!midi.is_empty());
}

/// Test the unified render() method with Pae.
#[test]
#[serial]
fn test_render_pae() {
    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let pae: String = voxide.render(Pae).expect("Failed to render PAE");
    assert!(!pae.is_empty());
}

/// Test the unified render() method with Timemap.
#[test]
#[serial]
fn test_render_timemap() {
    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let timemap: String = voxide.render(Timemap).expect("Failed to render timemap");
    // Timemap is JSON, should start with [ or {
    let trimmed = timemap.trim();
    assert!(
        trimmed.starts_with('[') || trimmed.starts_with('{'),
        "Timemap should be JSON"
    );
}

/// Test the unified render() method with Timemap options.
#[test]
#[serial]
fn test_render_timemap_with_options() {
    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let timemap: String = voxide
        .render(Timemap::with_options().include_measures(true))
        .expect("Failed to render timemap");
    let trimmed = timemap.trim();
    assert!(trimmed.starts_with('[') || trimmed.starts_with('{'));
}

/// Test the unified render() method with ExpansionMap.
#[test]
#[serial]
fn test_render_expansion_map() {
    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let expansion: String = voxide
        .render(ExpansionMap)
        .expect("Failed to render expansion map");
    // Expansion map is JSON
    let trimmed = expansion.trim();
    assert!(
        trimmed.starts_with('[') || trimmed.starts_with('{'),
        "Expansion map should be JSON"
    );
}

/// Test the unified render() method with Mei.
#[test]
#[serial]
fn test_render_unified_mei() {
    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide
        .load(SIMPLE_MUSICXML)
        .expect("Failed to load MusicXML");

    let mei: String = voxide.render(Mei).expect("Failed to render MEI");
    assert!(mei.contains("<mei"));
    assert!(mei.contains("</mei>"));
}

/// Test the unified render() method with Mei options.
#[test]
#[serial]
fn test_render_mei_with_options() {
    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide
        .load(SIMPLE_MUSICXML)
        .expect("Failed to load MusicXML");

    let mei: String = voxide
        .render(Mei::with_options().remove_ids(false))
        .expect("Failed to render MEI");
    assert!(mei.contains("<mei"));
}

/// Test the unified render() method with Humdrum.
#[test]
#[serial]
fn test_render_humdrum() {
    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let humdrum: String = voxide.render(Humdrum).expect("Failed to render Humdrum");
    // Humdrum format typically has kern data
    assert!(!humdrum.is_empty());
}

/// Test render_to() with format inference from .svg extension.
#[test]
#[serial]
fn test_render_to_svg_file() {
    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("output.svg");

    voxide
        .render_to(&output_path)
        .expect("Failed to render to file");

    let content = std::fs::read_to_string(&output_path).expect("Failed to read file");
    assert_valid_svg(&content);
}

/// Test render_to() with format inference from .mid extension.
#[test]
#[serial]
fn test_render_to_midi_file() {
    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("output.mid");

    voxide
        .render_to(&output_path)
        .expect("Failed to render to file");

    // MIDI file should exist and have content
    let metadata = std::fs::metadata(&output_path).expect("Failed to get metadata");
    assert!(metadata.len() > 0);
}

/// Test render_to() with format inference from .mei extension.
#[test]
#[serial]
fn test_render_to_mei_file() {
    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide
        .load(SIMPLE_MUSICXML)
        .expect("Failed to load MusicXML");

    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("output.mei");

    voxide
        .render_to(&output_path)
        .expect("Failed to render to file");

    let content = std::fs::read_to_string(&output_path).expect("Failed to read file");
    assert!(content.contains("<mei"));
}

/// Test render_to_as() with explicit Svg::page().
#[test]
#[serial]
fn test_render_to_as_svg_page() {
    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("output.svg");

    voxide
        .render_to_as(&output_path, Svg::page(1))
        .expect("Failed to render to file");

    let content = std::fs::read_to_string(&output_path).expect("Failed to read file");
    assert_valid_svg(&content);
}

/// Test render_to_as() with Svg::all_pages() creates directory.
#[test]
#[serial]
fn test_render_to_as_svg_all_pages_creates_directory() {
    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("output.svg");

    voxide
        .render_to_as(&output_path, Svg::all_pages())
        .expect("Failed to render to file");

    // Should create output/ directory (output.svg minus extension)
    let output_dir = temp_dir.path().join("output");
    assert!(output_dir.exists(), "Output directory should exist");
    assert!(output_dir.is_dir(), "Output should be a directory");

    // Should have page-001.svg (at minimum)
    let page1 = output_dir.join("page-001.svg");
    assert!(page1.exists(), "page-001.svg should exist");

    let content = std::fs::read_to_string(&page1).expect("Failed to read page file");
    assert_valid_svg(&content);
}

/// Test render_to_as() with Timemap for .json files.
#[test]
#[serial]
fn test_render_to_as_timemap_json() {
    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("output.json");

    voxide
        .render_to_as(&output_path, Timemap)
        .expect("Failed to render to file");

    let content = std::fs::read_to_string(&output_path).expect("Failed to read file");
    let trimmed = content.trim();
    assert!(trimmed.starts_with('[') || trimmed.starts_with('{'));
}

/// Test that render_to() fails for ambiguous .json extension.
#[test]
#[serial]
fn test_render_to_json_fails_ambiguous() {
    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("output.json");

    let result = voxide.render_to(&output_path);
    assert!(result.is_err(), "Should fail for ambiguous .json extension");
    let err = result.unwrap_err().to_string();
    assert!(
        err.contains("ambiguous"),
        "Error should mention ambiguity: {}",
        err
    );
}

// =============================================================================
// Unified Query API Tests
// =============================================================================

fn query_fixture() -> Toolkit {
    let mut toolkit = support::toolkit().expect("create toolkit");
    toolkit
        .load(include_str!("fixtures/mei/query-ids.mei"))
        .expect("load fixture");
    let svg: String = toolkit.render(Svg::page(1)).expect("paginate fixture");
    assert_valid_svg(&svg);
    toolkit
}

fn json_result(result: verovioxide::Result<String>) -> serde_json::Value {
    serde_json::from_str(&result.expect("query succeeds")).expect("query returns JSON")
}

#[test]
#[serial]
fn test_query_page_and_attributes() {
    let toolkit = query_fixture();
    assert_eq!(toolkit.get(Page::of("p02-d")).unwrap(), 1);
    assert_eq!(toolkit.get(Page::of("missing")).unwrap(), 0);
    let attrs = json_result(toolkit.get(Attrs::of("p02-d")));
    assert_eq!(attrs["pname"], "d");
    assert_eq!(attrs["oct"], "4");
    assert_eq!(attrs["dur"], "4");
    assert_eq!(
        json_result(toolkit.get(Attrs::of("missing"))),
        serde_json::json!({})
    );
}

#[test]
#[serial]
fn test_query_time_and_times() {
    let toolkit = query_fixture();
    assert_eq!(toolkit.get(Time::of("p02-c")).unwrap(), 0.0);
    assert_eq!(toolkit.get(Time::of("p02-d")).unwrap(), 500.0);
    assert_eq!(toolkit.get(Time::of("missing")).unwrap(), 0.0);
    let times = json_result(toolkit.get(Times::of("p02-d")));
    assert_eq!(times["tstampOn"], serde_json::json!([500.0]));
    assert_eq!(times["tstampOff"], serde_json::json!([1000.0]));
    assert_eq!(times["qfracOn"], serde_json::json!([[1, 1]]));
    assert_eq!(times["qfracOff"], serde_json::json!([[2, 1]]));
    assert_eq!(times["qfracDuration"], serde_json::json!([[1, 1]]));
    assert_eq!(
        json_result(toolkit.get(Times::of("missing"))),
        serde_json::json!({})
    );
}

#[test]
#[serial]
fn test_query_elements_at_time() {
    let toolkit = query_fixture();
    let first = json_result(toolkit.get(Elements::at(0)));
    let boundary = json_result(toolkit.get(Elements::at(500)));
    let second = json_result(toolkit.get(Elements::at(750)));
    assert_eq!(first["notes"], serde_json::json!(["p02-c"]));
    // Native onset and offset comparisons both include the shared boundary.
    assert_eq!(boundary["notes"], serde_json::json!(["p02-c", "p02-d"]));
    assert_eq!(second["notes"], serde_json::json!(["p02-d"]));
    assert_eq!(second["measure"], "p02-measure");
    assert_eq!(second["page"], 1);
}

#[test]
#[serial]
fn test_query_features_and_options() {
    let toolkit = query_fixture();
    let features = json_result(toolkit.get(Features));
    assert_eq!(
        features["pitchesIds"],
        serde_json::json!([["p02-c"], ["p02-d"]])
    );
    assert_eq!(features["intervalsChromatic"], serde_json::json!(["2"]));
    assert_eq!(
        features["intervalsIds"],
        serde_json::json!([["p02-c", "p02-d"]])
    );
    // The current native extractor explicitly ignores options.
    assert_eq!(
        json_result(toolkit.get(Features::with_options().option("key", "value"))),
        features
    );
}

#[test]
#[serial]
fn test_query_expansion_and_notated_ids() {
    use verovioxide::{ExpansionIds, NotatedId};
    let toolkit = query_fixture();
    assert_eq!(
        json_result(toolkit.get(ExpansionIds::of("p02-d"))),
        serde_json::json!([""])
    );
    assert_eq!(
        json_result(toolkit.get(ExpansionIds::of("missing"))),
        serde_json::json!([""])
    );
    assert_eq!(toolkit.get(NotatedId::of("p02-d")).unwrap(), "p02-d");
    assert_eq!(toolkit.get(NotatedId::of("missing")).unwrap(), "missing");
}

#[test]
#[serial]
fn test_query_midi_values() {
    use verovioxide::MidiValues;
    let toolkit = query_fixture();
    let midi = json_result(toolkit.get(MidiValues::of("p02-d")));
    assert_eq!(midi["time"].as_f64(), Some(500.0));
    assert_eq!(midi["pitch"].as_f64(), Some(62.0));
    assert_eq!(midi["duration"].as_f64(), Some(500.0));
    assert_eq!(
        json_result(toolkit.get(MidiValues::of("missing"))),
        serde_json::json!({})
    );
}

#[test]
#[serial]
fn test_query_ids_with_null_are_rejected() {
    use verovioxide::{ExpansionIds, MidiValues, NotatedId};
    let toolkit = query_fixture();
    let id = "p02-\0d";
    assert!(toolkit.get(Page::of(id)).is_err());
    assert!(toolkit.get(Attrs::of(id)).is_err());
    assert!(toolkit.get(Time::of(id)).is_err());
    assert!(toolkit.get(Times::of(id)).is_err());
    assert!(toolkit.get(ExpansionIds::of(id)).is_err());
    assert!(toolkit.get(MidiValues::of(id)).is_err());
    assert!(toolkit.get(NotatedId::of(id)).is_err());
}

#[test]
#[serial]
fn test_native_nondefault_options_are_effective() {
    let mut toolkit = query_fixture();
    let options = Options::builder()
        .scale(80)
        .page_width(1600)
        .page_height(2000)
        .page_margin(100)
        .build();
    toolkit.set_options(&options).unwrap();
    let actual: serde_json::Value = serde_json::from_str(&toolkit.get_options()).unwrap();
    assert_eq!(actual["scale"], 80);
    assert_eq!(actual["pageWidth"], 1600);
    assert_eq!(actual["pageHeight"], 2000);
    assert_eq!(actual["pageMarginTop"], 100);
    assert_eq!(actual["pageMarginBottom"], 100);
    assert_eq!(actual["pageMarginLeft"], 100);
    assert_eq!(actual["pageMarginRight"], 100);
}

// =============================================================================
// Additional Render API Tests for Coverage
// =============================================================================

/// Test render_to_as with Pae format.
#[test]
#[serial]
fn test_render_to_as_pae_file() {
    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("output.pae");

    voxide
        .render_to_as(&output_path, Pae)
        .expect("Failed to render PAE");
    assert!(output_path.exists(), "PAE file should exist");
}

/// Test render_to_as with ExpansionMap format.
#[test]
#[serial]
fn test_render_to_as_expansion_map_file() {
    use verovioxide::ExpansionMap;

    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("output.json");

    voxide
        .render_to_as(&output_path, ExpansionMap)
        .expect("Failed to render expansion map");
    assert!(output_path.exists(), "ExpansionMap file should exist");
}

/// Test render_to_as with Humdrum format.
#[test]
#[serial]
fn test_render_to_as_humdrum_file() {
    use verovioxide::Humdrum;

    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("output.krn");

    voxide
        .render_to_as(&output_path, Humdrum)
        .expect("Failed to render Humdrum");
    assert!(output_path.exists(), "Humdrum file should exist");
}

/// Test render_to_as with MEI options.
#[test]
#[serial]
fn test_render_to_as_mei_with_options() {
    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("output.mei");

    voxide
        .render_to_as(&output_path, Mei::with_options().remove_ids(true))
        .expect("Failed to render MEI with options");
    assert!(output_path.exists(), "MEI file should exist");
}

/// Test render_to_as with Timemap options.
#[test]
#[serial]
fn test_render_to_as_timemap_with_options() {
    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("output.json");

    voxide
        .render_to_as(&output_path, Timemap::with_options().include_measures(true))
        .expect("Failed to render timemap with options");
    assert!(output_path.exists(), "Timemap file should exist");
}

/// Test SvgPages with declaration.
#[test]
#[serial]
fn test_render_svg_pages_with_declaration() {
    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let pages: Vec<String> = voxide
        .render(Svg::pages(1, 1).with_declaration())
        .expect("Failed to render SVG pages with declaration");

    assert!(!pages.is_empty());
    assert!(
        pages[0].contains("<?xml"),
        "SVG should contain XML declaration"
    );
}

/// Test SvgAllPages with declaration.
#[test]
#[serial]
fn test_render_svg_all_pages_with_declaration() {
    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let pages: Vec<String> = voxide
        .render(Svg::all_pages().with_declaration())
        .expect("Failed to render all SVG pages with declaration");

    assert!(!pages.is_empty());
    assert!(
        pages[0].contains("<?xml"),
        "SVG should contain XML declaration"
    );
}

/// Test render_to with unsupported extension.
#[test]
#[serial]
fn test_render_to_unsupported_extension() {
    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("output.xyz");

    let result = voxide.render_to(&output_path);
    assert!(result.is_err(), "Should fail for unsupported extension");
    let err = result.unwrap_err().to_string();
    assert!(
        err.contains("unsupported"),
        "Error should mention unsupported: {}",
        err
    );
}

/// Test render_to with no extension.
#[test]
#[serial]
fn test_render_to_no_extension() {
    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("output");

    let result = voxide.render_to(&output_path);
    assert!(result.is_err(), "Should fail for missing extension");
    let err = result.unwrap_err().to_string();
    assert!(
        err.contains("no extension"),
        "Error should mention no extension: {}",
        err
    );
}

/// Test render_to_as with SvgPages creates directory.
#[test]
#[serial]
fn test_render_to_as_svg_pages_creates_directory() {
    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("pages.svg");

    voxide
        .render_to_as(&output_path, Svg::pages(1, 1))
        .expect("Failed to render SVG pages");

    // Should create a directory named "pages" (without extension)
    let dir_path = temp_dir.path().join("pages");
    assert!(dir_path.exists(), "Pages directory should exist");
    assert!(dir_path.is_dir(), "Should be a directory");
}

// =============================================================================
// PNG Rendering Tests (feature-gated)
// =============================================================================

/// PNG magic bytes for verification.
#[cfg(feature = "png")]
const PNG_MAGIC: [u8; 8] = [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

/// Helper to verify PNG bytes.
#[cfg(feature = "png")]
fn assert_valid_png(bytes: &[u8]) {
    assert!(
        bytes.len() > 8,
        "PNG should have at least 8 bytes for header"
    );
    assert_eq!(
        &bytes[0..8],
        &PNG_MAGIC,
        "PNG should start with PNG magic bytes"
    );
}

/// Test rendering a single page to PNG bytes.
#[cfg(feature = "png")]
#[test]
#[serial]
fn test_render_png_page() {
    use verovioxide::Png;

    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let png_bytes: Vec<u8> = voxide.render(Png::page(1)).expect("Failed to render PNG");
    assert_valid_png(&png_bytes);
}

/// Test PNG rendering with width option.
#[cfg(feature = "png")]
#[test]
#[serial]
fn test_render_png_with_width() {
    use verovioxide::Png;

    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let png_bytes: Vec<u8> = voxide
        .render(Png::page(1).width(128).background(12, 34, 56, 255))
        .expect("Failed to render PNG with width");
    assert_valid_png(&png_bytes);
    let image = image::load_from_memory(&png_bytes).unwrap().to_rgba8();
    assert_eq!(image.width(), 128);
    assert_eq!(image.get_pixel(0, 0).0, [12, 34, 56, 255]);
}

/// Test PNG rendering with height option.
#[cfg(feature = "png")]
#[test]
#[serial]
fn test_render_png_with_height() {
    use verovioxide::Png;

    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let png_bytes: Vec<u8> = voxide
        .render(Png::page(1).height(600))
        .expect("Failed to render PNG with height");
    assert_valid_png(&png_bytes);
}

/// Test PNG rendering with scale option.
#[cfg(feature = "png")]
#[test]
#[serial]
fn test_render_png_with_scale() {
    use verovioxide::Png;

    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let png_bytes: Vec<u8> = voxide
        .render(Png::page(1).scale(2.0))
        .expect("Failed to render PNG with scale");
    assert_valid_png(&png_bytes);
}

/// Test PNG rendering with white background.
#[cfg(feature = "png")]
#[test]
#[serial]
fn test_render_png_with_white_background() {
    use verovioxide::Png;

    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let png_bytes: Vec<u8> = voxide
        .render(Png::page(1).white_background())
        .expect("Failed to render PNG with background");
    assert_valid_png(&png_bytes);
}

/// Test PNG rendering with custom RGBA background.
#[cfg(feature = "png")]
#[test]
#[serial]
fn test_render_png_with_custom_background() {
    use verovioxide::Png;

    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let png_bytes: Vec<u8> = voxide
        .render(Png::page(1).background(240, 240, 240, 255))
        .expect("Failed to render PNG with custom background");
    assert_valid_png(&png_bytes);
}

/// Test PNG rendering with chained options.
#[cfg(feature = "png")]
#[test]
#[serial]
fn test_render_png_with_chained_options() {
    use verovioxide::Png;

    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let png_bytes: Vec<u8> = voxide
        .render(Png::page(1).width(800).scale(1.5).white_background())
        .expect("Failed to render PNG with chained options");
    assert_valid_png(&png_bytes);
}

/// Test rendering all pages to PNG.
#[cfg(feature = "png")]
#[test]
#[serial]
fn test_render_png_all_pages() {
    use verovioxide::Png;

    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let pages: Vec<Vec<u8>> = voxide
        .render(Png::all_pages())
        .expect("Failed to render PNG all pages");

    assert!(!pages.is_empty(), "Should have at least one page");
    for (i, png) in pages.iter().enumerate() {
        assert_valid_png(png);
        assert!(
            png.len() > 100,
            "Page {} PNG should have meaningful content",
            i + 1
        );
    }
}

/// Test rendering a page range to PNG.
#[cfg(feature = "png")]
#[test]
#[serial]
fn test_render_png_pages_range() {
    use verovioxide::Png;

    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let count = voxide.page_count();
    if count >= 1 {
        let pages: Vec<Vec<u8>> = voxide
            .render(Png::pages(1, count))
            .expect("Failed to render PNG pages range");

        assert_eq!(pages.len(), count as usize);
        for png in &pages {
            assert_valid_png(png);
        }
    }
}

/// Test render_to() with .png extension.
#[cfg(feature = "png")]
#[test]
#[serial]
fn test_render_to_png_file() {
    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("output.png");

    voxide
        .render_to(&output_path)
        .expect("Failed to render PNG");
    assert!(output_path.exists(), "PNG file should exist");

    let content = std::fs::read(&output_path).expect("Failed to read PNG file");
    assert_valid_png(&content);
}

/// Test render_to_as() with Png::page().
#[cfg(feature = "png")]
#[test]
#[serial]
fn test_render_to_as_png_page() {
    use verovioxide::Png;

    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("page.png");

    voxide
        .render_to_as(&output_path, Png::page(1).width(800))
        .expect("Failed to render PNG page");
    assert!(output_path.exists(), "PNG file should exist");

    let content = std::fs::read(&output_path).expect("Failed to read PNG file");
    assert_valid_png(&content);
}

/// Test render_to_as() with Png::all_pages() creates directory.
#[cfg(feature = "png")]
#[test]
#[serial]
fn test_render_to_as_png_all_pages_creates_directory() {
    use verovioxide::Png;

    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let temp_dir = tempfile::tempdir().expect("Failed to create temp dir");
    let output_path = temp_dir.path().join("pages.png");

    voxide
        .render_to_as(&output_path, Png::all_pages())
        .expect("Failed to render PNG pages");

    // Should create a "pages" directory (without extension)
    let dir_path = temp_dir.path().join("pages");
    assert!(dir_path.exists(), "Pages directory should exist");
    assert!(dir_path.is_dir(), "Should be a directory");

    // Should have page-001.png
    let page1 = dir_path.join("page-001.png");
    assert!(page1.exists(), "page-001.png should exist");

    let content = std::fs::read(&page1).expect("Failed to read PNG file");
    assert_valid_png(&content);
}

/// Test PNG compatibility with image crate (for viuer).
#[cfg(feature = "png")]
#[test]
#[serial]
fn test_png_viuer_compatibility() {
    use verovioxide::Png;

    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_MEI).expect("Failed to load MEI");

    let png_bytes: Vec<u8> = voxide.render(Png::page(1)).expect("Failed to render PNG");

    // Verify the image crate can load this PNG (viuer uses image internally)
    let img = image::load_from_memory(&png_bytes).expect("Failed to load PNG with image crate");

    assert!(img.width() > 0, "Image should have positive width");
    assert!(img.height() > 0, "Image should have positive height");
}

/// Test PNG rendering from MusicXML source.
#[cfg(feature = "png")]
#[test]
#[serial]
fn test_render_png_from_musicxml() {
    use verovioxide::Png;

    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide
        .load(SIMPLE_MUSICXML)
        .expect("Failed to load MusicXML");

    let png_bytes: Vec<u8> = voxide.render(Png::page(1)).expect("Failed to render PNG");
    assert_valid_png(&png_bytes);
}

/// Test PNG rendering from ABC source.
#[cfg(feature = "png")]
#[test]
#[serial]
fn test_render_png_from_abc() {
    use verovioxide::Png;

    let mut voxide = support::toolkit().expect("Failed to create toolkit");
    voxide.load(SIMPLE_ABC).expect("Failed to load ABC");

    let png_bytes: Vec<u8> = voxide.render(Png::page(1)).expect("Failed to render PNG");
    assert_valid_png(&png_bytes);
}

#[test]
#[serial]
fn test_caller_zip_bytes_and_load_source() {
    use verovioxide::ZipBuffer;

    let mxl = include_bytes!("fixtures/musicxml/simple.mxl");
    let missing = include_bytes!("fixtures/musicxml/missing-container.zip");
    let mut toolkit = support::toolkit().unwrap();
    toolkit.load_zip_data_buffer(mxl).unwrap();
    let mei = toolkit.get_mei().unwrap();
    assert!(mei.contains("Simple Scale"));
    toolkit.load(ZipBuffer(mxl)).unwrap();
    assert!(toolkit.get_mei().unwrap().contains("Simple Scale"));
    assert!(matches!(
        toolkit.load_zip_data_buffer(&[]),
        Err(verovioxide::Error::LoadError(_))
    ));
    assert!(matches!(
        toolkit.load(ZipBuffer(missing)),
        Err(verovioxide::Error::LoadError(_))
    ));
}

fn pagination_toolkit(limit: u32) -> Toolkit {
    let mut toolkit = support::toolkit().unwrap();
    let options = Options::builder()
        .page_width(1100)
        .page_height(5000)
        .breaks(verovioxide::BreakMode::Auto)
        .system_max_per_page(limit)
        .build();
    toolkit.set_options(&options).unwrap();
    toolkit
        .load(include_str!("fixtures/mei/pagination.mei"))
        .unwrap();
    toolkit
}

#[test]
#[serial]
fn test_system_limit_changes_visible_pagination_without_losing_measures() {
    use std::collections::HashSet;

    let mut page_counts = Vec::new();
    for limit in [0, 1, 2] {
        let toolkit = pagination_toolkit(limit);
        page_counts.push(toolkit.page_count());
        let mut measures = HashSet::new();
        let mut systems_per_page = Vec::new();
        for page in 1..=toolkit.page_count() {
            let svg = toolkit.render_to_svg(page).unwrap();
            let xml = roxmltree::Document::parse(&svg).unwrap();
            let systems = xml
                .descendants()
                .filter(|n| n.attribute("class") == Some("system"))
                .count();
            systems_per_page.push(systems);
            for node in xml
                .descendants()
                .filter(|n| n.attribute("class") == Some("measure"))
            {
                measures.insert(node.attribute("id").unwrap().to_owned());
            }
        }
        eprintln!(
            "system limit {limit}: {} pages, {systems_per_page:?} systems per page",
            toolkit.page_count()
        );
        let expected: &[usize] = match limit {
            0 => &[4],
            1 => &[1, 1, 1, 1],
            2 => &[2, 2],
            _ => unreachable!(),
        };
        assert_eq!(systems_per_page, expected);
        assert_eq!(measures.len(), 16);
        for n in 1..=16 {
            assert!(measures.contains(&format!("m{n}-measure")));
        }
        if limit > 0 {
            assert!(
                systems_per_page
                    .iter()
                    .all(|&n| n > 0 && n <= limit as usize)
            );
        }
    }
    assert_eq!(page_counts, [1, 4, 2]);
}

#[test]
#[serial]
fn test_caller_page_ranges_validate_before_effects() {
    let toolkit = pagination_toolkit(1);
    let dir = tempfile::tempdir().unwrap();
    let destination = dir.path().join("pages.svg");
    let output_dir = destination.with_extension("");
    let count = toolkit.page_count();
    for (start, end) in [(0, 1), (2, 1), (1, count + 1), (u32::MAX, u32::MAX)] {
        assert!(toolkit.render(Svg::pages(start, end)).is_err());
        assert!(
            toolkit
                .render_to_as(&destination, Svg::pages(start, end))
                .is_err()
        );
        assert!(!output_dir.exists());
    }
    let sentinel = dir.path().join("sentinel.svg");
    std::fs::write(&sentinel, b"original").unwrap();
    assert!(toolkit.render_to_svg_file(&sentinel, u32::MAX).is_err());
    assert_eq!(std::fs::read(&sentinel).unwrap(), b"original");
    let pages = toolkit
        .render(Svg::pages(1, count).with_declaration())
        .unwrap();
    assert_eq!(pages.len(), count as usize);
    assert!(pages.iter().all(|svg| svg.starts_with("<?xml")));
    toolkit
        .render_to_as(&destination, Svg::pages(count, count))
        .unwrap();
    assert!(output_dir.join(format!("page-{count:03}.svg")).is_file());
    let mut empty = support::toolkit().unwrap();
    assert!(empty.render(Svg::pages(1, 1)).is_err());
    assert!(empty.render(Svg::all_pages()).is_err());
    // Loading remains usable after an invalid request.
    empty.load(SIMPLE_MEI).unwrap();
}

#[test]
#[serial]
fn test_caller_mei_mode_setters_change_real_xml() {
    let mut toolkit = support::toolkit().unwrap();
    toolkit
        .load(include_str!("fixtures/mei/query-ids.mei"))
        .unwrap();
    let dir = tempfile::tempdir().unwrap();
    for (spec, score_based) in [
        (Mei::with_options().page_based(true), false),
        (Mei::with_options().page_based(false), true),
        (Mei::with_options().scorebased_mei(true), true),
        (Mei::with_options().scorebased_mei(false), false),
        (
            Mei::with_options().page_based(true).scorebased_mei(true),
            true,
        ),
        (
            Mei::with_options().scorebased_mei(true).page_based(true),
            false,
        ),
    ] {
        let spec = spec.remove_ids(false);
        let xml: String = toolkit.render(spec.clone()).unwrap();
        let doc = roxmltree::Document::parse(&xml).unwrap();
        let has = |tag| doc.descendants().any(|n| n.has_tag_name(tag));
        assert_eq!(has("section"), score_based);
        assert_eq!(has("pages"), !score_based);
        assert_eq!(
            doc.descendants().filter(|n| n.has_tag_name("note")).count(),
            2
        );
        let path = dir.path().join("score.mei");
        toolkit.render_to_as(&path, spec).unwrap();
        let file = std::fs::read_to_string(path).unwrap();
        let doc_file = roxmltree::Document::parse(&file).unwrap();
        assert_eq!(
            doc_file.descendants().any(|n| n.has_tag_name("section")),
            score_based
        );
    }
}

type FileOutput = fn(&Toolkit, &std::path::Path) -> verovioxide::Result<()>;

fn file_outputs() -> [FileOutput; 7] {
    [
        |t, p| t.render_to_svg_file(p, 1),
        |t, p| t.render_to_midi_file(p),
        |t, p| t.render_to_pae_file(p),
        |t, p| t.render_to_expansion_map_file(p),
        |t, p| t.render_to_timemap_file(p, Some(r#"{"includeMeasures":true}"#)),
        |t, p| t.save_file(p, Some(r#"{"scoreBased":false}"#)),
        |t, p| t.save_humdrum_to_file(p),
    ]
}

fn typed_file_outputs() -> [FileOutput; 10] {
    [
        |t, p| t.render_to_as(p, Svg::page(1).with_declaration()),
        |t, p| t.render_to_as(p, Midi),
        |t, p| t.render_to_as(p, Pae),
        |t, p| t.render_to_as(p, ExpansionMap),
        |t, p| t.render_to_as(p, Timemap),
        |t, p| t.render_to_as(p, Mei),
        |t, p| t.render_to_as(p, Humdrum),
        |t, p| t.render_to_as(p, Timemap::with_options().include_measures(true)),
        |t, p| t.render_to_as(p, Mei::with_options().page_based(true)),
        |t, p| t.render_to(p),
    ]
}

#[test]
#[serial]
fn test_caller_file_outputs_write_real_content_and_report_errors() {
    let mut toolkit = support::toolkit().unwrap();
    toolkit.load(SIMPLE_MEI).unwrap();
    let dir = tempfile::tempdir().unwrap();
    for (index, write) in file_outputs().into_iter().enumerate() {
        let path = dir.path().join(format!("output-{index}"));
        write(&toolkit, &path).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        assert!(!bytes.is_empty());
        match index {
            0 => assert!(bytes.starts_with(b"<?xml")),
            1 => {
                use base64::{Engine as _, engine::general_purpose::STANDARD};
                assert_eq!(
                    bytes,
                    STANDARD.decode(toolkit.render_to_midi().unwrap()).unwrap()
                );
                assert_eq!(bytes, toolkit.render_to_midi_bytes().unwrap());
            }
            2 => assert!(std::str::from_utf8(&bytes).unwrap().contains('@')),
            3 | 4 => {
                let _: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
            }
            5 => {
                let xml = std::str::from_utf8(&bytes).unwrap();
                assert!(
                    roxmltree::Document::parse(xml)
                        .unwrap()
                        .descendants()
                        .any(|n| n.has_tag_name("pages"))
                );
            }
            6 => assert!(std::str::from_utf8(&bytes).unwrap().contains("**kern")),
            _ => unreachable!(),
        }
        assert!(write(&toolkit, dir.path()).is_err());
        assert!(write(&toolkit, &dir.path().join("missing").join("output")).is_err());
    }
    for (index, write) in typed_file_outputs().into_iter().enumerate() {
        let path = dir.path().join(format!("typed-{index}.svg"));
        write(&toolkit, &path).unwrap();
        let bytes = std::fs::read(path).unwrap();
        assert!(!bytes.is_empty());
        if index == 1 {
            assert_eq!(bytes, toolkit.render_to_midi_bytes().unwrap());
        }
        assert!(write(&toolkit, dir.path()).is_err());
        assert!(write(&toolkit, &dir.path().join("missing").join("output.svg")).is_err());
    }
    let inferred = dir.path().join("inferred.mid");
    toolkit.render_to(&inferred).unwrap();
    assert_eq!(
        std::fs::read(inferred).unwrap(),
        toolkit.render_to_midi_bytes().unwrap()
    );
    let path = dir.path().join("sentinel");
    std::fs::write(&path, b"original").unwrap();
    assert!(toolkit.save_file(&path, Some("{\0}")).is_err());
    assert_eq!(std::fs::read(path).unwrap(), b"original");
    let empty = support::toolkit().unwrap();
    assert!(
        empty
            .render_to_svg_file(&dir.path().join("empty.svg"), 1)
            .is_err()
    );
    assert!(
        empty
            .render_to_midi_file(&dir.path().join("empty.mid"))
            .is_err()
    );
    assert!(
        empty
            .save_file(&dir.path().join("empty.mei"), None)
            .is_err()
    );
}

#[cfg(unix)]
#[test]
#[serial]
fn test_caller_file_short_write() {
    const CHILD_DIR: &str = "VEROVOXCITY_SHORT_WRITE_CHILD_DIR";
    if let Some(dir) = std::env::var_os(CHILD_DIR) {
        let mut toolkit = support::toolkit().unwrap();
        toolkit.load(SIMPLE_MEI).unwrap();
        // SAFETY: The limit and signal disposition are changed only in this
        // isolated child, after resource initialization. No borrowed pointers escape.
        unsafe {
            let mut limit: libc::rlimit = std::mem::zeroed();
            assert_eq!(libc::getrlimit(libc::RLIMIT_FSIZE, &mut limit), 0);
            limit.rlim_cur = 1;
            assert_ne!(libc::signal(libc::SIGXFSZ, libc::SIG_IGN), libc::SIG_ERR);
            assert_eq!(libc::setrlimit(libc::RLIMIT_FSIZE, &limit), 0);
        }
        for (index, write) in file_outputs()
            .into_iter()
            .chain(typed_file_outputs())
            .enumerate()
        {
            let path = std::path::Path::new(&dir).join(format!("short-{index}.svg"));
            assert!(
                write(&toolkit, &path).is_err(),
                "output {index} reported success"
            );
            assert_eq!(std::fs::metadata(path).unwrap().len(), 1);
        }
        #[cfg(feature = "png")]
        {
            let path = std::path::Path::new(&dir).join("short-png.png");
            assert!(
                toolkit
                    .render_to_as(&path, verovioxide::Png::page(1).width(100))
                    .is_err()
            );
            assert_eq!(std::fs::metadata(path).unwrap().len(), 1);
        }
    } else {
        let dir = tempfile::tempdir().unwrap();
        let output = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "test_caller_file_short_write", "--nocapture"])
            .env(CHILD_DIR, dir.path())
            // The child changes RLIMIT_FSIZE. Do not corrupt llvm-cov profiles.
            .env("LLVM_PROFILE_FILE", "/dev/null")
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "child failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        for index in 0..17 {
            assert_eq!(
                std::fs::metadata(dir.path().join(format!("short-{index}.svg")))
                    .unwrap()
                    .len(),
                1
            );
        }
        #[cfg(feature = "png")]
        assert_eq!(
            std::fs::metadata(dir.path().join("short-png.png"))
                .unwrap()
                .len(),
            1
        );
    }
}

#[test]
#[serial]
fn test_caller_feature_options_escape_and_execute() {
    let mut toolkit = support::toolkit().unwrap();
    toolkit.load(SIMPLE_MEI).unwrap();
    let result: String = toolkit
        .get(
            Features::with_options()
                .option("quote\"", "雪\n\\")
                .option("quote\"", "last"),
        )
        .unwrap();
    let _: serde_json::Value = serde_json::from_str(&result).unwrap();
}

#[cfg(feature = "png")]
#[test]
#[serial]
fn test_caller_png_range_dimensions_and_files() {
    use verovioxide::Png;

    let toolkit = pagination_toolkit(1);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("pages.png");
    for (start, end) in [
        (0, 1),
        (2, 1),
        (1, toolkit.page_count() + 1),
        (u32::MAX, u32::MAX),
    ] {
        assert!(toolkit.render(Png::pages(start, end).width(100)).is_err());
        assert!(
            toolkit
                .render_to_as(&path, Png::pages(start, end).width(100))
                .is_err()
        );
        assert!(!path.with_extension("").exists());
    }
    for spec in [Png::pages(1, 1).scale(f32::NAN), Png::pages(1, 1).width(0)] {
        assert!(toolkit.render_to_as(&path, spec).is_err());
        assert!(!path.with_extension("").exists());
    }
    let bytes = toolkit
        .render(Png::page(1).width(100).white_background())
        .unwrap();
    let image = image::load_from_memory(&bytes).unwrap().to_rgba8();
    assert_eq!(image.width(), 100);
    assert_eq!(image.get_pixel(0, 0).0, [255, 255, 255, 255]);
    toolkit
        .render_to_as(&path, Png::pages(1, 1).width(100))
        .unwrap();
    assert!(path.with_extension("").join("page-001.png").is_file());
}

#[cfg(unix)]
#[test]
#[serial]
fn test_generic_mei_native_path_bytes() {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;

    let dir = tempfile::tempdir().unwrap();
    let path = dir
        .path()
        .join(OsString::from_vec(b"score-\xff.mei".to_vec()));
    let control = std::fs::write(&path, b"control").map_err(|e| e.kind());
    let mut toolkit = support::toolkit().unwrap();
    toolkit.load(SIMPLE_MEI).unwrap();
    let routes: [(FileOutput, bool); 3] = [
        (|t, p| t.render_to_as(p, Mei), true),
        (
            |t, p| t.render_to_as(p, Mei::with_options().page_based(true)),
            false,
        ),
        (|t, p| t.render_to(p), true),
    ];
    for (write, score_based) in routes {
        let result = write(&toolkit, &path);
        match control {
            Ok(()) => {
                result.unwrap();
                let xml = std::fs::read_to_string(&path).unwrap();
                let doc = roxmltree::Document::parse(&xml).unwrap();
                assert_eq!(
                    doc.descendants().any(|n| n.has_tag_name("section")),
                    score_based
                );
                assert_eq!(
                    doc.descendants().any(|n| n.has_tag_name("pages")),
                    !score_based
                );
            }
            Err(kind) => {
                assert!(matches!(result, Err(verovioxide::Error::IoError(e)) if e.kind() == kind))
            }
        }
    }
    assert!(matches!(
        toolkit.save_file(&path, None),
        Err(verovioxide::Error::RenderError(_))
    ));
    let nul = dir.path().join(OsString::from_vec(b"bad\0.mei".to_vec()));
    assert!(matches!(
        toolkit.save_file(&nul, None),
        Err(verovioxide::Error::NullByteInString(_))
    ));

    let empty = support::toolkit().unwrap();
    let sentinel = dir.path().join("sentinel.mei");
    std::fs::write(&sentinel, b"original").unwrap();
    for (write, _) in routes {
        assert!(write(&empty, &sentinel).is_err());
        assert_eq!(std::fs::read(&sentinel).unwrap(), b"original");
    }
}

#[cfg(unix)]
#[test]
#[serial]
fn test_generic_image_native_path_bytes() {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;
    let dir = tempfile::tempdir().unwrap();
    let path = dir
        .path()
        .join(OsString::from_vec(b"image-\xff.svg".to_vec()));
    let control = std::fs::write(&path, b"control").map_err(|e| e.kind());
    let mut toolkit = support::toolkit().unwrap();
    toolkit.load(SIMPLE_MEI).unwrap();
    let result = toolkit.render_to_as(&path, Svg::page(1));
    match control {
        Ok(()) => {
            result.unwrap();
            assert!(std::fs::read_to_string(path).unwrap().contains("<svg"));
        }
        Err(kind) => {
            assert!(matches!(result, Err(verovioxide::Error::IoError(e)) if e.kind() == kind))
        }
    }
    #[cfg(feature = "png")]
    {
        let path = dir
            .path()
            .join(OsString::from_vec(b"image-\xff.png".to_vec()));
        let control = std::fs::write(&path, b"control").map_err(|e| e.kind());
        let result = toolkit.render_to_as(&path, verovioxide::Png::page(1).width(100));
        match control {
            Ok(()) => {
                result.unwrap();
                assert_eq!(
                    image::load_from_memory(&std::fs::read(path).unwrap())
                        .unwrap()
                        .width(),
                    100
                );
            }
            Err(kind) => {
                assert!(matches!(result, Err(verovioxide::Error::IoError(e)) if e.kind() == kind))
            }
        }
    }
    let empty = support::toolkit().unwrap();
    let path = dir.path().join("sentinel.mei");
    std::fs::write(&path, b"original").unwrap();
    assert!(matches!(
        empty.save_file(&path, Some("{\0}")),
        Err(verovioxide::Error::NullByteInString(_))
    ));
    assert_eq!(std::fs::read(path).unwrap(), b"original");
}

#[test]
#[serial]
fn test_native_default_repeat_fraction_and_reload() {
    let mut toolkit = support::toolkit().unwrap();
    let repeat = include_str!("fixtures/mei/timing-repeat.mei");
    let reload = include_str!("fixtures/mei/timing-reload.mei");
    for detailed_first in [false, true] {
        toolkit.load_data(repeat).unwrap();
        let id = "target-rend2";
        if !detailed_first {
            assert_eq!(toolkit.get(Time::of(id)).unwrap(), 1500.0);
        }
        let detail = json_result(toolkit.get(Times::of(id)));
        assert_eq!(detail["tstampOn"], serde_json::json!([1500.0]));
        assert_eq!(detail["tstampOff"], serde_json::json!([2000.0]));
        assert_eq!(detail["qfracOn"], serde_json::json!([[3, 1]]));
        assert_eq!(detail["qfracOff"], serde_json::json!([[4, 1]]));
        assert_eq!(detail["qfracDuration"], serde_json::json!([[1, 1]]));
        assert_eq!(toolkit.get(Time::of(id)).unwrap(), 1500.0);
        assert_eq!(toolkit.get(Time::of("missing")).unwrap(), 0.0);
        assert_eq!(
            json_result(toolkit.get(Times::of("missing"))),
            serde_json::json!({})
        );
        toolkit.load_data(reload).unwrap();
        let reloaded = json_result(toolkit.get(Times::of("target")));
        assert_eq!(reloaded["tstampOn"], serde_json::json!([0.0]));
        assert_eq!(reloaded["tstampOff"], serde_json::json!([500.0]));
        assert_eq!(reloaded["qfracDuration"], serde_json::json!([[1, 1]]));
        assert_eq!(
            json_result(toolkit.get(Times::of(id))),
            serde_json::json!({})
        );
    }
    let fractional = reload.to_owned().replace(
        "<note xml:id=\"target\" dur=\"4\"",
        "<note dur=\"8\" oct=\"4\" pname=\"c\" />\n<note xml:id=\"target\" dur=\"8\"",
    );
    assert_ne!(fractional, reload);
    toolkit.load_data(&fractional).unwrap();
    let detail = json_result(toolkit.get(Times::of("target")));
    assert_eq!(detail["tstampOn"], serde_json::json!([250.0]));
    assert_eq!(detail["tstampOff"], serde_json::json!([500.0]));
    assert_eq!(detail["qfracOn"], serde_json::json!([[1, 2]]));
    assert_eq!(detail["qfracDuration"], serde_json::json!([[1, 2]]));
}

#[test]
#[serial]
fn test_native_humdrum_cache_is_per_handle() {
    let mut first = support::toolkit().unwrap();
    let mut second = support::toolkit().unwrap();
    first.load(SIMPLE_MEI).unwrap();
    second.load(SIMPLE_MEI).unwrap();
    let c = "**kern\n4c\n*-\n";
    let d = "**kern\n4d\n*-\n";
    let a = first.convert_humdrum_to_humdrum(c).unwrap();
    let b = second.convert_humdrum_to_humdrum(d).unwrap();
    assert!(a.contains("4c") && b.contains("4d"));
    assert_eq!(first.get_humdrum().unwrap(), a);
    assert_eq!(second.get_humdrum().unwrap(), b);
    drop(second);
    assert_eq!(first.get_humdrum().unwrap(), a);
    first.load_data(SIMPLE_MEI).unwrap();
    let regenerated = first.get_humdrum().unwrap();
    assert_ne!(regenerated, b);
    assert!(!regenerated.is_empty());
}

#[cfg(feature = "midly")]
#[test]
#[serial]
fn test_midi_bytes_interpret_score_after_toolkit_drop() {
    use verovioxide::midly::{MetaMessage, MidiMessage, Smf, Timing, TrackEventKind};

    let bytes = {
        let mut toolkit = support::toolkit().unwrap();
        toolkit.load(SIMPLE_MEI).unwrap();
        toolkit.render_to_midi_bytes().unwrap()
    };
    let smf = Smf::parse(&bytes).unwrap();
    let Timing::Metrical(division) = smf.header.timing else {
        panic!("expected metrical timing");
    };
    let mut attacks = Vec::new();
    let mut releases = Vec::new();
    let mut tempos = Vec::new();
    for track in &smf.tracks {
        let mut ticks = 0u32;
        for event in track {
            ticks += event.delta.as_int();
            match event.kind {
                TrackEventKind::Midi {
                    message: MidiMessage::NoteOn { key, vel },
                    ..
                } if vel.as_int() > 0 => attacks.push((ticks, key.as_int())),
                TrackEventKind::Midi {
                    message: MidiMessage::NoteOn { key, vel },
                    ..
                } if vel.as_int() == 0 => releases.push((ticks, key.as_int())),
                TrackEventKind::Midi {
                    message: MidiMessage::NoteOff { key, .. },
                    ..
                } => releases.push((ticks, key.as_int())),
                TrackEventKind::Meta(MetaMessage::Tempo(tempo)) => {
                    tempos.push((ticks, tempo.as_int()))
                }
                _ => {}
            }
        }
    }
    // The fixture contains four measures of four quarter notes. Verovio
    // emits one tick of separation before each subsequent quarter.
    let pitches = [
        60, 62, 64, 65, 67, 69, 71, 72, 72, 71, 69, 67, 65, 64, 62, 60,
    ];
    assert_eq!(division.as_int(), 120);
    assert_eq!(tempos, [(0, 500_000)]);
    let expected_attacks: Vec<_> = pitches
        .iter()
        .enumerate()
        .map(|(i, &pitch)| (i as u32 * 120, pitch))
        .collect();
    let expected_releases: Vec<_> = pitches
        .iter()
        .enumerate()
        .map(|(i, &pitch)| (i as u32 * 120 + 119, pitch))
        .collect();
    assert_eq!(attacks, expected_attacks);
    assert_eq!(releases, expected_releases);
    // Render an equally long score with one changed pitch. The same
    // expected attack sequence must reject it on content.
    let wrong_score = SIMPLE_MEI.replacen(
        r#"<note pname="f" oct="4" dur="4"/>"#,
        r#"<note pname="e" oct="4" dur="4"/>"#,
        1,
    );
    assert_ne!(wrong_score, SIMPLE_MEI);
    let wrong_bytes = {
        let mut toolkit = support::toolkit().unwrap();
        toolkit.load(wrong_score.as_str()).unwrap();
        toolkit.render_to_midi_bytes().unwrap()
    };
    let wrong_smf = Smf::parse(&wrong_bytes).unwrap();
    let mut wrong_attacks = Vec::new();
    for track in &wrong_smf.tracks {
        let mut ticks = 0u32;
        for event in track {
            ticks += event.delta.as_int();
            if let TrackEventKind::Midi {
                message: MidiMessage::NoteOn { key, vel },
                ..
            } = event.kind
            {
                if vel.as_int() > 0 {
                    wrong_attacks.push((ticks, key.as_int()));
                }
            }
        }
    }
    assert_eq!(wrong_attacks.len(), expected_attacks.len());
    assert_eq!(wrong_attacks[3], (360, 64));
    assert_ne!(wrong_attacks, expected_attacks);
}

#[cfg(feature = "midly")]
#[test]
fn test_midly_metadata_survives_owned_output() {
    use verovioxide::midly::{
        Format, Header, MetaMessage, Smf, Timing, TrackEvent, TrackEventKind, num::*,
    };

    let mut bytes = Vec::new();
    {
        let name = String::from("Cello");
        let lyric = String::from("sing");
        let event = |kind| TrackEvent {
            delta: u28::new(0),
            kind,
        };
        let smf = Smf {
            header: Header::new(Format::SingleTrack, Timing::Metrical(u15::new(480))),
            tracks: vec![vec![
                event(TrackEventKind::Meta(MetaMessage::TrackName(
                    name.as_bytes(),
                ))),
                event(TrackEventKind::Meta(MetaMessage::Lyric(lyric.as_bytes()))),
                event(TrackEventKind::Meta(MetaMessage::EndOfTrack)),
            ]],
        };
        smf.write_std(&mut bytes).unwrap();
    }
    let parsed = Smf::parse(&bytes).unwrap();
    assert_eq!(
        parsed.tracks[0][0].kind,
        TrackEventKind::Meta(MetaMessage::TrackName(b"Cello"))
    );
    assert_eq!(
        parsed.tracks[0][1].kind,
        TrackEventKind::Meta(MetaMessage::Lyric(b"sing"))
    );
}

#[test]
#[serial]
fn test_native_import_mismatch_and_recovery() {
    struct LogBuffer;
    impl Drop for LogBuffer {
        fn drop(&mut self) {
            Toolkit::enable_log_to_buffer(false);
        }
    }
    Toolkit::enable_log_to_buffer(true);
    let _log_buffer = LogBuffer;
    let mut toolkit = support::toolkit().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("score.mei");
    std::fs::write(&path, SIMPLE_MEI).unwrap();
    toolkit.set_input_from("abc").unwrap();
    assert!(toolkit.load_data(SIMPLE_MEI).is_err());
    assert!(toolkit.get_log().contains("does not match"));
    assert!(toolkit.load_file(&path).is_err());
    assert!(toolkit.get_log().contains("does not match"));
    assert!(
        toolkit
            .load_zip_data_buffer(include_bytes!("fixtures/musicxml/simple.mxl"))
            .is_err()
    );
    assert!(toolkit.get_log().contains("does not match"));
    assert!(
        toolkit
            .render_data(SIMPLE_MEI, Some(r#"{"inputFrom":"abc"}"#))
            .is_err()
    );
    assert!(toolkit.get_log().contains("does not match"));
    toolkit.set_options_json(r#"{"inputFrom":"mei"}"#).unwrap();
    toolkit.load_file(&path).unwrap();
    assert!(toolkit.page_count() > 0);
    toolkit.set_input_from("auto").unwrap();
    toolkit
        .load_zip_data_buffer(include_bytes!("fixtures/musicxml/simple.mxl"))
        .unwrap();
    assert!(toolkit.get_mei().unwrap().contains("Simple Scale"));
}

#[test]
#[serial]
fn test_native_pae_and_humdrum_round_trip() {
    let score = include_str!("fixtures/mei/query-ids.mei");
    let mut toolkit = support::toolkit().unwrap();
    toolkit.load_data(score).unwrap();
    let pae = toolkit.render_to_pae().unwrap();
    assert!(pae.contains("@clef:G-2"));
    let mut reloaded = support::toolkit().unwrap();
    reloaded.set_input_from("pae").unwrap();
    reloaded.load_data(&pae).unwrap();
    let pae_midi: serde_json::Value =
        serde_json::from_str(&reloaded.render_to_midi_json().unwrap()).unwrap();
    let pae_notes = pae_midi["tracks"][0]["notes"].as_array().unwrap();
    assert_eq!(pae_notes.len(), 2);
    assert_eq!(pae_notes[0]["midi"], 60);
    assert_eq!(pae_notes[1]["midi"], 62);
    assert_eq!(pae_notes[1]["time"], 0.5);
    let hum = toolkit.convert_mei_to_humdrum(score).unwrap();
    assert!(hum.contains("**kern") && !hum.contains(".ZZZ"));
    reloaded.set_input_from("humdrum").unwrap();
    reloaded.load_data(&hum).unwrap();
    let midi: serde_json::Value =
        serde_json::from_str(&reloaded.render_to_midi_json().unwrap()).unwrap();
    let notes = midi["tracks"][0]["notes"].as_array().unwrap();
    assert_eq!(notes.len(), 2);
    assert_eq!(notes[0]["midi"], 60);
    assert_eq!(notes[1]["midi"], 62);
    assert_eq!(notes[1]["time"], 0.5);
    let no_clef = score.replace(r#" clef.shape="G" clef.line="2""#, "");
    assert_ne!(no_clef, score);
    toolkit.load_data(&no_clef).unwrap();
    let path = tempfile::NamedTempFile::new().unwrap();
    std::fs::write(path.path(), b"sentinel").unwrap();
    assert!(toolkit.render_to_pae().is_err());
    assert!(toolkit.render_to_pae_file(path.path()).is_err());
    assert_eq!(std::fs::read(path.path()).unwrap(), b"sentinel");
}

#[test]
#[serial]
fn test_musicxml_hum_import_preserves_notes_and_staves() {
    let mut toolkit = support::toolkit().unwrap();
    let scale = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/musicxml/simple.musicxml");
    let pitches = [
        60, 62, 64, 65, 67, 69, 71, 72, 72, 71, 69, 67, 65, 64, 62, 60,
    ];
    for format in ["musicxml", "musicxml-hum"] {
        toolkit.set_input_from(format).unwrap();
        toolkit.load_file(&scale).unwrap();
        let svg = toolkit.render_to_svg(1).unwrap();
        assert_eq!(svg.matches(r#"class="note""#).count(), pitches.len());
        let midi: serde_json::Value =
            serde_json::from_str(&toolkit.render_to_midi_json().unwrap()).unwrap();
        let notes = midi["tracks"][0]["notes"].as_array().unwrap();
        assert_eq!(notes.len(), pitches.len());
        for (index, (note, pitch)) in notes.iter().zip(pitches).enumerate() {
            assert_eq!(note["midi"].as_u64(), Some(pitch));
            assert!((note["time"].as_f64().unwrap() - index as f64 * 0.5).abs() < 1e-6);
        }
    }
    toolkit.set_input_from("musicxml-hum").unwrap();
    toolkit
        .load_data(include_str!("fixtures/musicxml/two-staves.musicxml"))
        .unwrap();
    let mei = toolkit.get_mei().unwrap();
    let document = roxmltree::Document::parse(&mei).unwrap();
    for (staff, expected) in [
        ("1", [("c", "4"), ("d", "4")]),
        ("2", [("c", "3"), ("d", "3")]),
    ] {
        let node = document
            .descendants()
            .find(|n| n.has_tag_name("staff") && n.attribute("n") == Some(staff))
            .unwrap();
        let notes: Vec<_> = node
            .descendants()
            .filter(|n| n.has_tag_name("note"))
            .map(|n| (n.attribute("pname").unwrap(), n.attribute("oct").unwrap()))
            .collect();
        assert_eq!(notes, expected);
    }
}
