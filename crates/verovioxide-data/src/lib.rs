//! Bundled Verovio 6.5 resources. Leipzig and Bravura are included.
//! Other fonts can be registered with the native toolkit at runtime.

use include_dir::{Dir, include_dir};
use std::io;
use std::path::Path;
use tempfile::TempDir;
use thiserror::Error;

/// The embedded verovio data directory.
///
/// This contains all bundled SMuFL fonts and resources compiled into the binary.
/// The bundle contains the stock Verovio 6.5 resources.
static VEROVIO_DATA: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/data");

/// Errors that can occur when working with verovioxide data resources.
#[derive(Debug, Error)]
pub enum DataError {
    /// Failed to create the temporary directory.
    #[error("failed to create temporary directory: {0}")]
    TempDirCreation(#[source] io::Error),

    /// Failed to create a directory during extraction.
    #[error("failed to create directory '{path}': {source}")]
    DirectoryCreation {
        /// The path that failed to be created.
        path: String,
        /// The underlying I/O error.
        #[source]
        source: io::Error,
    },

    /// Failed to write a file during extraction.
    #[error("failed to write file '{path}': {source}")]
    FileWrite {
        /// The path that failed to be written.
        path: String,
        /// The underlying I/O error.
        #[source]
        source: io::Error,
    },
}

/// Returns a reference to the embedded verovio data directory.
///
/// This provides in-memory access to all bundled resources without extraction.
/// Use this when you need to read resources directly from the embedded data.
///
/// # Example
///
/// ```
/// use verovioxide_data::resource_dir;
///
/// let dir = resource_dir();
///
/// // List all top-level files
/// for file in dir.files() {
///     println!("File: {}", file.path().display());
/// }
///
/// // Access a specific file - fonts/Bravura_metadata.json is always included
/// let file = dir.get_file("fonts/Bravura_metadata.json").expect("fonts/Bravura_metadata.json should exist");
/// let contents = file.contents_utf8().expect("Should be valid UTF-8");
/// assert!(contents.len() > 0);
/// ```
#[must_use]
pub fn resource_dir() -> &'static Dir<'static> {
    &VEROVIO_DATA
}

/// Extracts all embedded resources to a temporary directory.
///
/// This creates a temporary directory and writes all embedded resources to it,
/// preserving the directory structure. The returned `TempDir` will automatically
/// clean up when dropped.
///
/// Use this when you need file-system access to the resources, for example when
/// interfacing with C libraries that expect file paths.
///
/// # Errors
///
/// Returns a [`DataError`] if:
/// - The temporary directory cannot be created
/// - A subdirectory cannot be created
/// - A file cannot be written
///
/// # Example
///
/// ```no_run
/// use verovioxide_data::extract_resources;
///
/// let temp_dir = extract_resources().expect("Failed to extract resources");
/// let bravura_path = temp_dir.path().join("fonts/Bravura_metadata.json");
/// assert!(bravura_path.exists());
///
/// // Use the resources...
///
/// // TempDir is automatically cleaned up when dropped
/// ```
pub fn extract_resources() -> Result<TempDir, DataError> {
    let temp_dir = TempDir::new().map_err(DataError::TempDirCreation)?;
    extract_dir_contents(&VEROVIO_DATA, temp_dir.path())?;
    Ok(temp_dir)
}

/// Recursively extracts directory contents to the target path.
fn extract_dir_contents(dir: &Dir<'_>, target: &Path) -> Result<(), DataError> {
    // Extract all files in this directory
    for file in dir.files() {
        let file_path = target.join(file.path());
        std::fs::write(&file_path, file.contents()).map_err(|source| DataError::FileWrite {
            path: file_path.display().to_string(),
            source,
        })?;
    }

    // Recursively extract subdirectories
    for subdir in dir.dirs() {
        let subdir_path = target.join(subdir.path());
        std::fs::create_dir_all(&subdir_path).map_err(|source| DataError::DirectoryCreation {
            path: subdir_path.display().to_string(),
            source,
        })?;
        extract_dir_contents(subdir, target)?;
    }

    Ok(())
}

/// Whether Leipzig is bundled.
#[must_use]
pub const fn has_leipzig() -> bool {
    true
}
/// Whether Bravura is bundled.
#[must_use]
pub const fn has_bravura() -> bool {
    true
}
/// Whether Gootville is bundled.
#[must_use]
pub const fn has_gootville() -> bool {
    false
}
/// Whether Leland is bundled.
#[must_use]
pub const fn has_leland() -> bool {
    false
}
/// Whether Petaluma is bundled.
#[must_use]
pub const fn has_petaluma() -> bool {
    false
}
/// Names of the bundled music fonts.
///
/// ```
/// use verovioxide_data::{available_fonts, default_font};
/// assert_eq!(available_fonts(), ["Leipzig", "Bravura"]);
/// assert_eq!(default_font(), "Leipzig");
/// ```
#[must_use]
pub fn available_fonts() -> Vec<&'static str> {
    vec!["Leipzig", "Bravura"]
}
/// The default Verovio music font.
#[must_use]
pub const fn default_font() -> &'static str {
    "Leipzig"
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    fn files(dir: &Dir<'_>, result: &mut Vec<(String, String)>) {
        for file in dir.files() {
            result.push((
                file.path().to_string_lossy().into_owned(),
                format!("{:x}", Sha256::digest(file.contents())),
            ));
        }
        for child in dir.dirs() {
            files(child, result);
        }
    }

    #[test]
    fn test_bundle_matches_stock_paths_and_hashes() {
        let expected = [
            (
                "fonts/Bravura.woff2",
                "a10e9fb553a823203beed6dfa6d0f02464ca943a59d1cab91cf581cc4c0783c0",
            ),
            (
                "fonts/Bravura_metadata.json",
                "7083c7715937cf6a67f57463373a09bf1e9b0609906f8a7a20c56a9bf76b052e",
            ),
            (
                "fonts/Bravura_subset.woff2",
                "a1154d47d283712d67622fa55fa00f69d27e3b0b91a58caede5675c6cef801c5",
            ),
            (
                "fonts/Leipzig.woff2",
                "c7db72b33a382d5589612c1f3176ccdf5a0c38231fa839806ff1367a6cc69fe6",
            ),
            (
                "fonts/Leipzig_metadata.json",
                "ad6f0732e5a803a6bba89a5c4f64cb03f7e5e494949ef062bfa934e8defa79d8",
            ),
            (
                "fonts/Leipzig_subset.woff2",
                "b774ca972521994128afb4d727c42526b9f08f480a5525df0f417bebb162aecc",
            ),
            (
                "fonts/README.md",
                "39fbb7eab1613c7b2c1404eb0556ba879f778351278d2059ad1ce68b6c041375",
            ),
            (
                "fonts/Tinos-Bold.woff2",
                "06591737d8fd8215b2fb703cabefcccd3431a34dc383774127e76516790a2e82",
            ),
            (
                "fonts/Tinos-BoldItalic.woff2",
                "27aa9a1c511c5072c6d60475ae0a3d13fc33b3da8631005a05ecf1a431c8325e",
            ),
            (
                "fonts/Tinos-Italic.woff2",
                "c264ef6211fc500cf89d40777f0ab8eda3b7e57c7926ee8b4cfdd826c37828b9",
            ),
            (
                "fonts/Tinos-METADATA.pb",
                "e9db6bd24890351be0ac41486fbcf4ccb10b34ec19f2e77d7a5517f2eb1dbafe",
            ),
            (
                "fonts/Tinos-OFL.txt",
                "4f4bc3806a1e55789c6ef75ca5fc628297b05292f74966474dc0d40324abc609",
            ),
            (
                "fonts/Tinos-Regular.woff2",
                "90a44b1ca994c9f23f23a5d7417843bcdd3b88e87e5bd342d00205d6301dd453",
            ),
            (
                "footer.svg",
                "9d5f2f798262269cd0c375c9536bc6b16d7387e447eaf0e197a6a9b5e0ec28bf",
            ),
            (
                "tuning-glyphnames.json",
                "4d09dd45bc7b7b887dbb86b6adfd33c4dc1bdf1a870ec259754cf34a346bd3bb",
            ),
        ];
        let mut actual = Vec::new();
        files(resource_dir(), &mut actual);
        actual.sort();
        assert_eq!(
            actual,
            expected.map(|(path, hash)| (path.to_owned(), hash.to_owned()))
        );
        let extracted = extract_resources().unwrap();
        for (path, hash) in expected {
            let data = std::fs::read(extracted.path().join(path)).unwrap();
            assert_eq!(format!("{:x}", Sha256::digest(data)), hash, "{path}");
        }
        fn count(path: &Path) -> usize {
            std::fs::read_dir(path)
                .unwrap()
                .map(|entry| {
                    let path = entry.unwrap().path();
                    if path.is_dir() { count(&path) } else { 1 }
                })
                .sum()
        }
        assert_eq!(count(extracted.path()), expected.len());
    }

    #[test]
    fn test_bundled_fonts() {
        assert!(has_leipzig() && has_bravura());
        assert!(!has_gootville() && !has_leland() && !has_petaluma());
        assert_eq!(available_fonts(), ["Leipzig", "Bravura"]);
        assert_eq!(default_font(), "Leipzig");
    }

    #[test]
    fn test_extracted_resources_removed_on_drop() {
        let extracted = extract_resources().unwrap();
        let path = extracted.path().to_owned();
        assert!(path.join("fonts/Leipzig.woff2").is_file());
        drop(extracted);
        assert!(!path.exists());
    }

    #[test]
    fn test_extraction_reports_io_failures() {
        let temp = TempDir::new().unwrap();
        let missing = temp.path().join("missing");
        assert!(matches!(
            extract_dir_contents(resource_dir(), &missing),
            Err(DataError::FileWrite { .. })
        ));
        std::fs::write(temp.path().join("fonts"), b"not a directory").unwrap();
        assert!(matches!(
            extract_dir_contents(resource_dir(), temp.path()),
            Err(DataError::DirectoryCreation { .. })
        ));
    }

    #[test]
    fn test_data_errors_display_context() {
        let error = io::Error::new(io::ErrorKind::PermissionDenied, "denied");
        assert!(
            DataError::TempDirCreation(error)
                .to_string()
                .contains("temporary")
        );
        let error = io::Error::new(io::ErrorKind::PermissionDenied, "denied");
        assert!(
            DataError::DirectoryCreation {
                path: "dir".into(),
                source: error
            }
            .to_string()
            .contains("dir")
        );
        let error = io::Error::new(io::ErrorKind::PermissionDenied, "denied");
        assert!(
            DataError::FileWrite {
                path: "file".into(),
                source: error
            }
            .to_string()
            .contains("file")
        );
    }
}
