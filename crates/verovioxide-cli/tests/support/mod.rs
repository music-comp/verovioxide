//! Package-owned scores and resources retained for the lifetime of each test process.
use std::path::PathBuf;
use std::sync::OnceLock;

pub fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

pub fn extracted_resources() -> PathBuf {
    static DATA: OnceLock<tempfile::TempDir> = OnceLock::new();
    DATA.get_or_init(|| verovioxide_data::extract_resources().expect("extract test resources"))
        .path()
        .to_owned()
}
