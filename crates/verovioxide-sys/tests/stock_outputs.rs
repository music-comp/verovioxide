//! Exercise the new stock outputs and the legacy edit alias sequentially.
use std::ffi::{CStr, CString};
use verovioxide_sys::*;

unsafe fn copy_string(ptr: *const std::ffi::c_char) -> String {
    assert!(!ptr.is_null());
    unsafe { CStr::from_ptr(ptr) }
        .to_string_lossy()
        .into_owned()
}

#[test]
fn test_stock_outputs_and_edit_alias() {
    let data = CString::new(include_str!("fixtures/simple.mei")).unwrap();
    let resources = verovioxide_data::extract_resources().unwrap();
    let path = CString::new(resources.path().to_str().unwrap()).unwrap();
    let out = tempfile::tempdir().unwrap();
    let xml_path = CString::new(out.path().join("score.xml").to_str().unwrap()).unwrap();
    let midi_path = CString::new(out.path().join("score.json").to_str().unwrap()).unwrap();
    unsafe {
        let tk = vrvToolkit_constructorResourcePath(path.as_ptr());
        assert!(!tk.is_null());
        assert!(copy_string(vrvToolkit_getVersion(tk)).starts_with("6.5.0"));
        assert!(vrvToolkit_loadData(tk, data.as_ptr()));
        let xml = copy_string(vrvToolkit_exportToMusicXML(tk));
        assert!(xml.contains("<score-partwise"), "{xml}");
        assert!(vrvToolkit_exportToMusicXMLFile(tk, xml_path.as_ptr()));
        assert!(
            std::fs::read_to_string(out.path().join("score.xml"))
                .unwrap()
                .contains("<score-partwise")
        );
        let midi = copy_string(vrvToolkit_renderToMIDIJson(tk));
        let parsed: serde_json::Value = serde_json::from_str(&midi).unwrap();
        assert!(!parsed.is_null());
        assert!(vrvToolkit_renderToMIDIJsonFile(tk, midi_path.as_ptr()));
        let file: serde_json::Value =
            serde_json::from_slice(&std::fs::read(out.path().join("score.json")).unwrap()).unwrap();
        assert_eq!(file, parsed);
        assert!(!vrvToolkit_edit(tk, c"not json".as_ptr()));
        let response = copy_string(vrvToolkit_editResponse(tk));
        assert_eq!(copy_string(vrvToolkit_editInfo(tk)), response);
        let status = copy_string(vrvToolkit_editStatus(tk));
        assert_ne!(status, response);
        vrvToolkit_destructor(tk);
    }
    for missing in [
        "Leipzig.woff2",
        "Bravura_metadata.json",
        "Tinos-Regular.woff2",
    ] {
        let incomplete = verovioxide_data::extract_resources().unwrap();
        std::fs::remove_file(incomplete.path().join("fonts").join(missing)).unwrap();
        let path = CString::new(incomplete.path().to_str().unwrap()).unwrap();
        unsafe {
            let tk = vrvToolkit_constructorNoResource();
            assert!(!tk.is_null());
            assert!(!vrvToolkit_setResourcePath(tk, path.as_ptr()), "{missing}");
            vrvToolkit_destructor(tk);
        }
    }
}
