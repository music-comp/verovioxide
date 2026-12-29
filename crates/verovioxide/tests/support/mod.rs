//! Test resources are explicit when the library's bundled-data feature is off.
pub fn toolkit() -> crate::Result<crate::Toolkit> {
    #[cfg(feature = "bundled-data")]
    {
        crate::Toolkit::new()
    }
    #[cfg(not(feature = "bundled-data"))]
    {
        static RESOURCES: std::sync::OnceLock<tempfile::TempDir> = std::sync::OnceLock::new();
        let resources = RESOURCES
            .get_or_init(|| verovioxide_data::extract_resources().expect("extract test resources"));
        crate::Toolkit::with_resource_path(resources.path())
    }
}
