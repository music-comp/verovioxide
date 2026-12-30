//! Package-owned scores and resources retained for the duration of each test thread.
use std::cell::OnceCell;
use std::path::PathBuf;

pub fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

pub fn extracted_resources() -> PathBuf {
    // The test harness joins its worker threads after each test. Their TLS
    // destructors drop the TempDir after child processes and Toolkits finish.
    thread_local! {
        static DATA: OnceCell<tempfile::TempDir> = const { OnceCell::new() };
    }
    DATA.with(|data| {
        data.get_or_init(|| verovioxide_data::extract_resources().expect("extract test resources"))
            .path()
            .to_owned()
    })
}
