//! Direct raw controls for the integrated importer and exporters.
use std::ffi::{CStr, CString};
use verovioxide_sys::*;

unsafe fn string(ptr: *const std::ffi::c_char) -> String {
    assert!(!ptr.is_null());
    unsafe { CStr::from_ptr(ptr) }
        .to_string_lossy()
        .into_owned()
}

#[test]
fn test_native_import_and_exports() {
    let resources = verovioxide_data::extract_resources().unwrap();
    let path = CString::new(resources.path().to_str().unwrap()).unwrap();
    let score = CString::new(include_str!("fixtures/simple.mei")).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("score.mei");
    std::fs::write(&file, score.as_bytes()).unwrap();
    let file = CString::new(file.to_str().unwrap()).unwrap();
    // SAFETY: All strings and resources outlive the sequential calls on the live handle.
    unsafe {
        enableLogToBuffer(true);
        let tk = vrvToolkit_constructorResourcePath(path.as_ptr());
        assert!(!tk.is_null());
        assert!(vrvToolkit_setInputFrom(tk, c"abc".as_ptr()));
        assert!(!vrvToolkit_loadData(tk, score.as_ptr()));
        assert!(string(vrvToolkit_getLog(tk)).contains("does not match"));
        assert!(!vrvToolkit_loadFile(tk, file.as_ptr()));
        assert!(string(vrvToolkit_getLog(tk)).contains("does not match"));
        assert!(vrvToolkit_setOptions(
            tk,
            c"{\"inputFrom\":\"mei\"}".as_ptr()
        ));
        assert!(vrvToolkit_loadFile(tk, file.as_ptr()));
        let pae = string(vrvToolkit_renderToPAE(tk));
        assert!(pae.contains("@clef:G-2"));
        let pae = CString::new(pae).unwrap();
        assert!(vrvToolkit_setInputFrom(tk, c"pae".as_ptr()));
        assert!(vrvToolkit_loadData(tk, pae.as_ptr()));
        let hum = string(vrvToolkit_convertMEIToHumdrum(tk, score.as_ptr()));
        assert!(hum.contains("**kern") && !hum.contains(".ZZZ"));
        let hum = CString::new(hum).unwrap();
        assert!(vrvToolkit_setInputFrom(tk, c"humdrum".as_ptr()));
        assert!(vrvToolkit_loadData(tk, hum.as_ptr()));
        let midi = string(vrvToolkit_renderToMIDIJson(tk));
        let parsed: serde_json::Value = serde_json::from_str(&midi).unwrap();
        assert_eq!(parsed["tracks"][0]["notes"].as_array().unwrap().len(), 16);
        assert!(verovioxide_raw_take_error().is_null());
        vrvToolkit_destructor(tk);
        enableLogToBuffer(false);
    }
}
