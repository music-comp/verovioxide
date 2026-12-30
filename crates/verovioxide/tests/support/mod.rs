//! Test resources are explicit when the library's bundled-data feature is off.
pub fn toolkit() -> crate::Result<crate::Toolkit> {
    #[cfg(feature = "bundled-data")]
    {
        crate::Toolkit::new()
    }
    #[cfg(not(feature = "bundled-data"))]
    {
        // Keep resources alive through each test thread and its joined children.
        // Thread-local destruction removes the extraction when that thread exits.
        thread_local! {
            static RESOURCES: std::cell::OnceCell<tempfile::TempDir> = const { std::cell::OnceCell::new() };
        }
        RESOURCES.with(|resources| {
            let resources = resources.get_or_init(|| {
                verovioxide_data::extract_resources().expect("extract test resources")
            });
            crate::Toolkit::with_resource_path(resources.path())
        })
    }
}
