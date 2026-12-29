#![cfg(unix)]
//! Real raw output and post-open failure checks for the integrated fork.
use std::ffi::CString;
use std::path::Path;
use verovioxide_sys::*;

unsafe fn outputs(tk: *mut std::ffi::c_void, path: &Path) -> Vec<bool> {
    let path = CString::new(path.to_str().unwrap()).unwrap();
    // SAFETY: The handle is live and paths and options are NUL terminated.
    unsafe {
        let p = path.as_ptr();
        vec![
            vrvToolkit_renderToSVGFile(tk, p, 1),
            vrvToolkit_renderToMIDIFile(tk, p),
            vrvToolkit_renderToMIDIJsonFile(tk, p),
            vrvToolkit_renderToPAEFile(tk, p),
            vrvToolkit_renderToExpansionMapFile(tk, p),
            vrvToolkit_renderToTimemapFile(tk, p, c"".as_ptr()),
            vrvToolkit_saveFile(tk, p, c"".as_ptr()),
            vrvToolkit_getHumdrumFile(tk, p),
            vrvToolkit_exportToMusicXMLFile(tk, p),
        ]
    }
}

fn with_toolkit(f: impl FnOnce(*mut std::ffi::c_void)) {
    let resources = verovioxide_data::extract_resources().unwrap();
    let path = CString::new(resources.path().to_str().unwrap()).unwrap();
    // SAFETY: The resource directory and score outlive all calls.
    unsafe {
        let tk = vrvToolkit_constructorResourcePath(path.as_ptr());
        assert!(!tk.is_null());
        assert!(!vrvToolkit_loadData(tk, c"".as_ptr()));
        assert!(verovioxide_raw_take_error().is_null());
        assert!(vrvToolkit_loadData(
            tk,
            CString::new(include_str!("fixtures/simple.mei"))
                .unwrap()
                .as_ptr()
        ));
        f(tk);
        assert!(verovioxide_raw_take_error().is_null());
        vrvToolkit_destructor(tk);
    }
}

#[test]
fn test_raw_output_failures() {
    const CHILD: &str = "VEROVIO_RAW_SHORT_WRITE_DIR";
    if let Some(dir) = std::env::var_os(CHILD) {
        with_toolkit(|tk| {
            // SAFETY: Only this child changes the process limit and signal.
            unsafe {
                let mut limit: libc::rlimit = std::mem::zeroed();
                assert_eq!(libc::getrlimit(libc::RLIMIT_FSIZE, &mut limit), 0);
                limit.rlim_cur = 1;
                assert_ne!(libc::signal(libc::SIGXFSZ, libc::SIG_IGN), libc::SIG_ERR);
                assert_eq!(libc::setrlimit(libc::RLIMIT_FSIZE, &limit), 0);
                // Each invocation writes a separate file.
                for i in 0..9 {
                    let path = Path::new(&dir).join(format!("short-{i}"));
                    let p = CString::new(path.to_str().unwrap()).unwrap();
                    let ok = match i {
                        0 => vrvToolkit_renderToSVGFile(tk, p.as_ptr(), 1),
                        1 => vrvToolkit_renderToMIDIFile(tk, p.as_ptr()),
                        2 => vrvToolkit_renderToMIDIJsonFile(tk, p.as_ptr()),
                        3 => vrvToolkit_renderToPAEFile(tk, p.as_ptr()),
                        4 => vrvToolkit_renderToExpansionMapFile(tk, p.as_ptr()),
                        5 => vrvToolkit_renderToTimemapFile(tk, p.as_ptr(), c"".as_ptr()),
                        6 => vrvToolkit_saveFile(tk, p.as_ptr(), c"".as_ptr()),
                        7 => vrvToolkit_getHumdrumFile(tk, p.as_ptr()),
                        _ => vrvToolkit_exportToMusicXMLFile(tk, p.as_ptr()),
                    };
                    assert!(!ok, "output {i}");
                    assert_eq!(std::fs::metadata(path).unwrap().len(), 1, "output {i}");
                    assert!(verovioxide_raw_take_error().is_null());
                }
            }
        });
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    with_toolkit(|tk| {
        // SAFETY: The live handle is used sequentially.
        let good = unsafe { outputs(tk, &dir.path().join("output")) };
        assert!(good.iter().all(|v| *v), "{good:?}");
        let bad = unsafe { outputs(tk, &dir.path().join("missing/output")) };
        assert!(bad.iter().all(|v| !*v), "{bad:?}");
    });
    let result = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "test_raw_output_failures", "--nocapture"])
        .env(CHILD, dir.path())
        .env("LLVM_PROFILE_FILE", "/dev/null")
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    for i in 0..9 {
        assert_eq!(
            std::fs::metadata(dir.path().join(format!("short-{i}")))
                .unwrap()
                .len(),
            1
        );
    }
}

#[cfg(feature = "test-hooks")]
#[test]
fn test_raw_exception_diagnostics() {
    for category in 0..5 {
        for kind in 0..3 {
            // SAFETY: Each injected fault uses a fresh live handle, then destroys it.
            unsafe {
                verovioxide_raw_clear_error();
                let tk = vrvToolkit_constructorNoResource();
                assert!(!tk.is_null());
                assert!(verovioxide_raw_test_exception(tk, kind, category));
                let first = verovioxide_raw_error();
                assert!(!first.is_null());
                let message = std::ffi::CStr::from_ptr(first).to_owned();
                assert!(verovioxide_raw_test_exception(tk, (kind + 1) % 3, category));
                assert_eq!(
                    std::ffi::CStr::from_ptr(verovioxide_raw_take_error()),
                    message.as_c_str()
                );
                assert!(verovioxide_raw_error().is_null());
                vrvToolkit_destructor(tk);
            }
        }
    }
}
