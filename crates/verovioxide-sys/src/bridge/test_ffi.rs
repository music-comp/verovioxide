//! Test-only CXX transport for host-policy and exception probes.
#[cxx::bridge(namespace = "verovioxide_bridge")]
pub mod ffi {
    unsafe extern "C++" {
        include!("bridge.h");
        type Native = crate::bridge::ffi::Native;
        unsafe fn test_exception(kind: i32) -> Result<()>;
        unsafe fn test_host_policy(native: Pin<&mut Native>, data: &[u8]) -> Result<bool>;
    }
}
