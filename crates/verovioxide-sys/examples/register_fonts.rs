//! Register bundled font bytes under application aliases using the raw C API.
//! File registration is available through the CLI. Run from the workspace
//! root after `make build`:
//! ```bash
//! (
//!   set -eu
//!   export PATH="$PWD/bin:$PATH"
//!   test -x bin/vvoxide
//!   work=$(mktemp -d "${TMPDIR:-/tmp}/vvoxide-doc.XXXXXX")
//!   trap 'rm -rf "$work"' EXIT
//!   vvoxide fonts check --resources verovio/data \
//!     --text-font verovio/data/fonts/Tinos-Regular.woff2 \
//!     --music-font verovio/data/fonts/Bravura.woff2 \
//!     --smufl-metadata verovio/data/fonts/Bravura_metadata.json
//!   ls "$work"
//! )
//! ```
//! This internal raw-API witness also checks byte and Base64 aliases and glyph outlines.
use base64::{Engine, engine::general_purpose::STANDARD};
use std::ffi::{CStr, CString};
use verovioxide_sys::*;

const SCORE: &str = r##"<mei xmlns="http://www.music-encoding.org/ns/mei" meiversion="5.1">
<music><body><mdiv><score><scoreDef meter.count="4" meter.unit="4"><staffGrp>
<staffDef n="1" lines="5" clef.shape="G" clef.line="2"/></staffGrp></scoreDef>
<section><measure n="1"><staff n="1"><layer n="1"><note xml:id="n1" pname="c" oct="4" dur="1"/>
</layer></staff><dir startid="#n1"><rend fontname="TextBytes">Allegro</rend></dir>
</measure></section></score></mdiv></body></music></mei>"##;

fn string(s: &str) -> CString {
    CString::new(s).expect("no embedded NUL")
}
unsafe fn owned(p: *const std::ffi::c_char) -> String {
    assert!(!p.is_null());
    unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned()
}

fn paths(svg: &str) -> Vec<&str> {
    svg.split(" d=\"")
        .skip(1)
        .map(|part| part.split('"').next().unwrap())
        .collect()
}

fn main() {
    let data = verovioxide_data::extract_resources().unwrap();
    let fonts = data.path().join("fonts");
    let text_path = fonts.join("Tinos-Regular.woff2");
    let music_path = fonts.join("Bravura.woff2");
    let meta_path = fonts.join("Bravura_metadata.json");
    let text = std::fs::read(&text_path).unwrap();
    let music = std::fs::read(&music_path).unwrap();
    let metadata = string(&std::fs::read_to_string(&meta_path).unwrap());
    let text64 = string(&STANDARD.encode(&text));
    let music64 = string(&STANDARD.encode(&music));
    let text_path = string(text_path.to_str().expect("UTF-8 temporary path"));
    let music_path = string(music_path.to_str().expect("UTF-8 temporary path"));
    let meta_path = string(meta_path.to_str().expect("UTF-8 temporary path"));
    let path = string(data.path().to_str().expect("UTF-8 temporary path"));
    unsafe {
        // Native calls share process-global state. Keep this example sequential.
        let tk = vrvToolkit_constructorResourcePath(path.as_ptr());
        assert!(!tk.is_null());
        let ntext = i32::try_from(text.len()).unwrap();
        let nmusic = i32::try_from(music.len()).unwrap();
        assert_eq!(
            owned(vrvToolkit_registerTextFont(
                tk,
                text.as_ptr(),
                ntext,
                c"TextBytes".as_ptr()
            )),
            "Tinos"
        );
        assert_eq!(
            owned(vrvToolkit_registerMusicFont(
                tk,
                music.as_ptr(),
                nmusic,
                metadata.as_ptr(),
                c"MusicBytes".as_ptr()
            )),
            "Bravura"
        );
        assert_eq!(
            owned(vrvToolkit_registerTextFontBase64(
                tk,
                text64.as_ptr(),
                c"Text64".as_ptr()
            )),
            "Tinos"
        );
        assert_eq!(
            owned(vrvToolkit_registerMusicFontBase64(
                tk,
                music64.as_ptr(),
                metadata.as_ptr(),
                c"Music64".as_ptr()
            )),
            "Bravura"
        );
        assert_eq!(
            owned(vrvToolkit_registerTextFontFile(
                tk,
                text_path.as_ptr(),
                c"TextFile".as_ptr()
            )),
            "Tinos"
        );
        assert_eq!(
            owned(vrvToolkit_registerMusicFontFile(
                tk,
                music_path.as_ptr(),
                meta_path.as_ptr(),
                c"MusicFile".as_ptr()
            )),
            "Bravura"
        );
        assert!(
            owned(vrvToolkit_registerTextFontFile(
                tk,
                c"/nonexistent/font".as_ptr(),
                c"Bad".as_ptr()
            ))
            .is_empty()
        );
        assert!(vrvToolkit_setOptions(
            tk,
            c"{\"font\":\"MusicBytes\",\"fontText\":\"TextBytes\",\"svgTextAsPaths\":true}"
                .as_ptr()
        ));
        assert!(vrvToolkit_loadData(tk, string(SCORE).as_ptr()));
        let alias = owned(vrvToolkit_renderToSVG(tk, 1, false));
        assert!(alias.contains("<svg") && alias.contains("<path"));
        assert!(vrvToolkit_setOptions(
            tk,
            c"{\"font\":\"Bravura\",\"fontText\":\"Tinos\",\"svgTextAsPaths\":true}".as_ptr()
        ));
        let canonical = owned(vrvToolkit_renderToSVG(tk, 1, false));
        // SVG preserves the requested font-family spelling. Compare path
        // geometry, which identifies the rendered faces independently of it.
        assert!(
            paths(&alias) == paths(&canonical),
            "alias glyph geometry differs"
        );
        assert!(alias.contains("text-") && alias.contains("E0A2"));
        assert!(vrvToolkit_setOptions(
            tk,
            c"{\"font\":\"Leipzig\",\"svgTextAsPaths\":true}".as_ptr()
        ));
        let leipzig = owned(vrvToolkit_renderToSVG(tk, 1, false));
        assert!(
            paths(&canonical) != paths(&leipzig),
            "music face geometry should differ"
        );
        vrvToolkit_destructor(tk);
    }
}
