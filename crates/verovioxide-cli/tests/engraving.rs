use std::ffi::OsStr;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

mod support;
use support::{extracted_resources, fixture};

fn run(args: &[&OsStr], stdin: Option<&[u8]>) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_vvoxide"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    if let Some(data) = stdin {
        child.stdin.take().unwrap().write_all(data).unwrap();
    } else {
        drop(child.stdin.take());
    }
    child.wait_with_output().unwrap()
}

fn strings(args: &[&str], stdin: Option<&[u8]>) -> Output {
    run(&args.iter().map(OsStr::new).collect::<Vec<_>>(), stdin)
}

fn check(result: &Output, code: i32) {
    assert_eq!(
        result.status.code(),
        Some(code),
        "stderr: {}",
        String::from_utf8_lossy(&result.stderr)
    );
    if code != 0 {
        assert!(result.stdout.is_empty());
        assert!(!result.stderr.is_empty());
    }
}

fn svg(bytes: &[u8]) -> roxmltree::Document<'_> {
    let doc = roxmltree::Document::parse(std::str::from_utf8(bytes).unwrap()).unwrap();
    assert_eq!(
        doc.root_element().tag_name().namespace(),
        Some("http://www.w3.org/2000/svg")
    );
    assert_eq!(doc.root_element().tag_name().name(), "svg");
    assert!(
        doc.descendants()
            .any(|n| n.attribute("class") == Some("note"))
    );
    doc
}

fn paths(bytes: &[u8]) -> Vec<String> {
    svg(bytes)
        .descendants()
        .filter(|n| n.has_tag_name("path"))
        .filter_map(|n| n.attribute("d").map(str::to_owned))
        .collect()
}

#[test]
fn streams_formats_and_explicit_extracted_resources() {
    let resources = extracted_resources();
    for (file, format) in [
        ("mei/simple.mei", "mei"),
        ("musicxml/simple.musicxml", "musicxml"),
        ("abc/twinkle.abc", "abc"),
    ] {
        let path = fixture(file);
        let data = std::fs::read(&path).unwrap();
        let stream = run(
            &[
                "render".as_ref(),
                "-".as_ref(),
                "-o".as_ref(),
                "-".as_ref(),
                "--to".as_ref(),
                "svg".as_ref(),
                "--from".as_ref(),
                format.as_ref(),
                "--resources".as_ref(),
                resources.as_os_str(),
            ],
            Some(&data),
        );
        check(&stream, 0);
        svg(&stream.stdout);
        let dir = tempfile::tempdir().unwrap();
        let extensionless = dir.path().join("score");
        std::fs::write(&extensionless, data).unwrap();
        let out = dir.path().join("out.svg");
        let file_result = run(
            &[
                "render".as_ref(),
                extensionless.as_os_str(),
                "-o".as_ref(),
                out.as_os_str(),
                "--from".as_ref(),
                format.as_ref(),
                "--resources".as_ref(),
                resources.as_os_str(),
            ],
            None,
        );
        check(&file_result, 0);
        assert!(file_result.stdout.is_empty());
        assert_eq!(paths(&stream.stdout), paths(&std::fs::read(out).unwrap()));
    }
    for data in [&b""[..], &b"\xff"[..], &b"<mei><broken"[..]] {
        check(
            &run(
                &[
                    "render".as_ref(),
                    "-".as_ref(),
                    "-o".as_ref(),
                    "-".as_ref(),
                    "--to".as_ref(),
                    "svg".as_ref(),
                    "--from".as_ref(),
                    "mei".as_ref(),
                    "--resources".as_ref(),
                    resources.as_os_str(),
                ],
                Some(data),
            ),
            1,
        );
    }
    check(
        &run(
            &[
                "render".as_ref(),
                "-".as_ref(),
                "-o".as_ref(),
                "-".as_ref(),
                "--to".as_ref(),
                "svg".as_ref(),
                "--from".as_ref(),
                "not-a-format".as_ref(),
                "--resources".as_ref(),
                resources.as_os_str(),
            ],
            Some(b"bad"),
        ),
        2,
    );
    check(&strings(&["render", "-", "-o", "-"], Some(b"bad")), 2);
    check(
        &strings(
            &["render", "-", "-o", "-", "--to", "svg", "--all-pages"],
            Some(b"bad"),
        ),
        2,
    );
    let mei = std::fs::read(fixture("mei/simple.mei")).unwrap();
    for format in ["musicxml", "abc"] {
        let mismatch = run(
            &[
                "render".as_ref(),
                "-".as_ref(),
                "-o".as_ref(),
                "-".as_ref(),
                "--to".as_ref(),
                "svg".as_ref(),
                "--from".as_ref(),
                format.as_ref(),
                "--resources".as_ref(),
                resources.as_os_str(),
            ],
            Some(&mei),
        );
        check(&mismatch, 1);
        assert!(String::from_utf8_lossy(&mismatch.stderr).contains("incompatible"));
    }
    let abc = std::fs::read(fixture("abc/twinkle.abc")).unwrap();
    let mismatch = run(
        &[
            "render".as_ref(),
            "-".as_ref(),
            "-o".as_ref(),
            "-".as_ref(),
            "--to".as_ref(),
            "svg".as_ref(),
            "--from".as_ref(),
            "musicxml".as_ref(),
            "--resources".as_ref(),
            resources.as_os_str(),
        ],
        Some(&abc),
    );
    check(&mismatch, 1);
}

#[test]
fn resources_fail_closed_and_minimal_build_can_render() {
    let input = fixture("mei/simple.mei");
    let resources = extracted_resources();
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("out.svg");
    let bad = dir.path().join("empty");
    std::fs::create_dir(&bad).unwrap();
    std::fs::write(&out, b"sentinel").unwrap();
    let invalid = run(
        &[
            "render".as_ref(),
            input.as_os_str(),
            "-o".as_ref(),
            out.as_os_str(),
            "--force".as_ref(),
            "--resources".as_ref(),
            bad.as_os_str(),
        ],
        None,
    );
    check(&invalid, 1);
    assert_eq!(std::fs::read(&out).unwrap(), b"sentinel");
    let valid = run(
        &[
            "render".as_ref(),
            input.as_os_str(),
            "-o".as_ref(),
            out.as_os_str(),
            "--force".as_ref(),
            "--resources".as_ref(),
            resources.as_os_str(),
        ],
        None,
    );
    check(&valid, 0);
    svg(&std::fs::read(out).unwrap());
}

#[cfg(feature = "bundled-data")]
#[test]
fn options_and_flags_match_independent_reference() {
    use verovioxide::{Svg, Toolkit};
    let dir = tempfile::tempdir().unwrap();
    let options = dir.path().join("options.json");
    std::fs::write(&options, br#"{"breaksSmartSb":0.5,"scale":75}"#).unwrap();
    let input = fixture("mei/simple.mei");
    let result = run(
        &[
            "render".as_ref(),
            input.as_os_str(),
            "-o".as_ref(),
            "-".as_ref(),
            "--to".as_ref(),
            "svg".as_ref(),
            "--options".as_ref(),
            options.as_os_str(),
            "--scale".as_ref(),
            "60".as_ref(),
            "--page-width".as_ref(),
            "2100".as_ref(),
            "--page-height".as_ref(),
            "2970".as_ref(),
            "--adjust-page-height".as_ref(),
        ],
        None,
    );
    check(&result, 0);
    let mut reference = Toolkit::new().unwrap();
    reference.set_options_json(r#"{"breaksSmartSb":0.5,"scale":60,"pageWidth":2100,"pageHeight":2970,"adjustPageHeight":true}"#).unwrap();
    let actual: serde_json::Value =
        serde_json::from_str(&reference.try_get_options().unwrap()).unwrap();
    assert_eq!(actual["breaksSmartSb"], 0.5);
    assert_eq!(actual["scale"], 60);
    reference.load_file(&input).unwrap();
    let expected = reference.render(Svg::page(1)).unwrap();
    assert_eq!(
        svg(&result.stdout).root_element().attribute("width"),
        svg(expected.as_bytes()).root_element().attribute("width")
    );
    assert_eq!(paths(&result.stdout), paths(expected.as_bytes()));
    reference.set_options_json(r#"{"scale":75}"#).unwrap();
    let other = reference.render(Svg::page(1)).unwrap();
    assert_ne!(
        svg(&result.stdout).root_element().attribute("width"),
        svg(other.as_bytes()).root_element().attribute("width")
    );
    let out = dir.path().join("sentinel.svg");
    std::fs::write(&out, b"sentinel").unwrap();
    for json in [
        "{",
        "[]",
        r#"{"unknownOption":1}"#,
        r#"{"scale":-1}"#,
        r#"{"setLocale":true}"#,
    ] {
        std::fs::write(&options, json).unwrap();
        let failed = run(
            &[
                "render".as_ref(),
                input.as_os_str(),
                "-o".as_ref(),
                out.as_os_str(),
                "--force".as_ref(),
                "--options".as_ref(),
                options.as_os_str(),
            ],
            None,
        );
        check(&failed, 1);
        assert_eq!(std::fs::read(&out).unwrap(), b"sentinel");
    }
}

#[test]
fn fonts_register_select_and_reject_invalid_inputs() {
    let resources = extracted_resources();
    let fonts = resources.join("fonts");
    let text = fonts.join("Tinos-Regular.woff2");
    let music = fonts.join("Bravura.woff2");
    let metadata = fonts.join("Bravura_metadata.json");
    let result = run(
        &[
            "fonts".as_ref(),
            "check".as_ref(),
            "--resources".as_ref(),
            extracted_resources().as_os_str(),
            "--text-font".as_ref(),
            text.as_os_str(),
            "--music-font".as_ref(),
            music.as_os_str(),
            "--smufl-metadata".as_ref(),
            metadata.as_os_str(),
        ],
        None,
    );
    check(&result, 0);
    let report = String::from_utf8(result.stdout).unwrap();
    assert!(report.contains("text: Tinos") && report.contains("music: Bravura"));
    check(&strings(&["fonts", "check"], None), 2);
    check(
        &run(
            &[
                "fonts".as_ref(),
                "check".as_ref(),
                "--music-font".as_ref(),
                music.as_os_str(),
            ],
            None,
        ),
        2,
    );
    let dir = tempfile::tempdir().unwrap();
    let bad = dir.path().join("bad.woff2");
    std::fs::write(&bad, b"invalid font").unwrap();
    check(
        &run(
            &[
                "fonts".as_ref(),
                "check".as_ref(),
                "--resources".as_ref(),
                resources.as_os_str(),
                "--text-font".as_ref(),
                bad.as_os_str(),
            ],
            None,
        ),
        1,
    );
    check(
        &run(
            &[
                "fonts".as_ref(),
                "check".as_ref(),
                "--resources".as_ref(),
                resources.as_os_str(),
                "--text-font".as_ref(),
                dir.path().join("missing").as_os_str(),
            ],
            None,
        ),
        1,
    );

    let input = fixture("mei/simple.mei");
    let sentinel = dir.path().join("sentinel.svg");
    std::fs::write(&sentinel, b"preserve").unwrap();
    for args in [
        vec!["--text-font".as_ref(), bad.as_os_str()],
        vec![
            "--music-font".as_ref(),
            music.as_os_str(),
            "--smufl-metadata".as_ref(),
            dir.path().join("missing").as_os_str(),
        ],
    ] {
        let mut command: Vec<&OsStr> = vec![
            "render".as_ref(),
            input.as_os_str(),
            "-o".as_ref(),
            sentinel.as_os_str(),
            "--force".as_ref(),
            "--resources".as_ref(),
            resources.as_os_str(),
        ];
        command.extend(args);
        check(&run(&command, None), 1);
        assert_eq!(std::fs::read(&sentinel).unwrap(), b"preserve");
    }
    let leipzig = fonts.join("Leipzig.woff2");
    let leipzig_meta = fonts.join("Leipzig_metadata.json");
    let render = |font: &Path, meta: &Path| {
        run(
            &[
                "render".as_ref(),
                input.as_os_str(),
                "-o".as_ref(),
                "-".as_ref(),
                "--to".as_ref(),
                "svg".as_ref(),
                "--resources".as_ref(),
                resources.as_os_str(),
                "--music-font".as_ref(),
                font.as_os_str(),
                "--smufl-metadata".as_ref(),
                meta.as_os_str(),
                "--text-font".as_ref(),
                text.as_os_str(),
            ],
            None,
        )
    };
    let a = render(&music, &metadata);
    let b = render(&leipzig, &leipzig_meta);
    check(&a, 0);
    check(&b, 0);
    fn notehead(data: &[u8]) -> String {
        svg(data)
            .descendants()
            .find(|n| {
                n.has_tag_name("path") && n.attribute("id").is_some_and(|s| s.starts_with("E0A4"))
            })
            .and_then(|n| n.attribute("d"))
            .unwrap()
            .to_owned()
    }
    assert_ne!(notehead(&a.stdout), notehead(&b.stdout));

    // Compare actual text outlines with the native canonical-family selection.
    let options = dir.path().join("text-paths.json");
    std::fs::write(&options, br#"{"svgTextAsPaths":true}"#).unwrap();
    let resources = extracted_resources();
    let selected = run(
        &[
            "render".as_ref(),
            input.as_os_str(),
            "-o".as_ref(),
            "-".as_ref(),
            "--to".as_ref(),
            "svg".as_ref(),
            "--resources".as_ref(),
            resources.as_os_str(),
            "--options".as_ref(),
            options.as_os_str(),
            "--text-font".as_ref(),
            text.as_os_str(),
        ],
        None,
    );
    check(&selected, 0);
    let mut reference = verovioxide::Toolkit::with_resource_path(&resources).unwrap();
    reference
        .set_options_json(r#"{"fontText":"Tinos","svgTextAsPaths":true}"#)
        .unwrap();
    reference.load_file(&input).unwrap();
    let canonical = reference.render(verovioxide::Svg::page(1)).unwrap();
    fn text_outlines(data: &[u8]) -> Vec<String> {
        svg(data)
            .descendants()
            .filter(|n| {
                n.has_tag_name("path")
                    && n.attribute("id").is_some_and(|id| id.starts_with("text-"))
            })
            .filter_map(|n| n.attribute("d").map(str::to_owned))
            .collect()
    }
    let outlines = text_outlines(&selected.stdout);
    assert!(!outlines.is_empty());
    assert_eq!(outlines, text_outlines(canonical.as_bytes()));
}

#[cfg(all(feature = "png", feature = "bundled-data"))]
#[test]
fn png_pixels_match_safe_reference_and_selected_page() {
    use verovioxide::{Png, Toolkit};
    let input = fixture("mei/pagination.mei");
    let result = run(
        &[
            "render".as_ref(),
            input.as_os_str(),
            "-o".as_ref(),
            "-".as_ref(),
            "--to".as_ref(),
            "png".as_ref(),
            "--page".as_ref(),
            "2".as_ref(),
            "--page-width".as_ref(),
            "600".as_ref(),
            "--page-height".as_ref(),
            "800".as_ref(),
            "--scale".as_ref(),
            "30".as_ref(),
        ],
        None,
    );
    check(&result, 0);
    let image = image::load_from_memory(&result.stdout).unwrap().to_rgba8();
    let mut toolkit = Toolkit::new().unwrap();
    toolkit
        .set_options_json(r#"{"scale":30,"pageWidth":600,"pageHeight":800}"#)
        .unwrap();
    toolkit.load_file(&input).unwrap();
    let reference = toolkit.render(Png::page(2)).unwrap();
    let expected = image::load_from_memory(&reference).unwrap().to_rgba8();
    assert_eq!(image.dimensions(), expected.dimensions());
    assert_eq!(image.as_raw(), expected.as_raw());
    let page_one = toolkit.render(Png::page(1)).unwrap();
    assert_ne!(
        image.as_raw(),
        image::load_from_memory(&page_one)
            .unwrap()
            .to_rgba8()
            .as_raw()
    );
}

#[cfg(feature = "bundled-data")]
#[test]
fn book_preflight_and_prefix_preserve_outputs() {
    let input = fixture("mei/pagination.mei");
    let book_run = |args: &[&OsStr], stdin: Option<&[u8]>| {
        let mut args = args.to_vec();
        args.extend(["--page-width", "600", "--page-height", "800"].map(OsStr::new));
        run(&args, stdin)
    };
    let dir = tempfile::tempdir().unwrap();
    let pattern = dir.path().join("score-{page}.svg");
    let first = dir.path().join("score-001.svg");
    let second = dir.path().join("score-002.svg");
    std::fs::write(&second, b"second sentinel").unwrap();
    let failed = book_run(
        &[
            "render".as_ref(),
            input.as_os_str(),
            "-o".as_ref(),
            pattern.as_os_str(),
            "--all-pages".as_ref(),
        ],
        None,
    );
    check(&failed, 1);
    assert!(!first.exists());
    assert_eq!(std::fs::read(&second).unwrap(), b"second sentinel");
    std::fs::write(&first, b"first sentinel").unwrap();
    let ok = book_run(
        &[
            "render".as_ref(),
            input.as_os_str(),
            "-o".as_ref(),
            pattern.as_os_str(),
            "--all-pages".as_ref(),
            "--force".as_ref(),
            "--scale".as_ref(),
            "30".as_ref(),
        ],
        None,
    );
    check(&ok, 0);
    assert!(ok.stdout.is_empty());
    assert_ne!(
        paths(&std::fs::read(&first).unwrap()),
        paths(&std::fs::read(&second).unwrap())
    );
    let mut reference = verovioxide::Toolkit::new().unwrap();
    reference
        .set_options_json(r#"{"scale":30,"pageWidth":600,"pageHeight":800}"#)
        .unwrap();
    reference.load_file(&input).unwrap();
    let count = reference.try_page_count().unwrap();
    assert!(count > 1);
    for page in 1..=count {
        let path = dir.path().join(format!("score-{page:03}.svg"));
        let actual = std::fs::read(path).unwrap();
        let expected = reference.render(verovioxide::Svg::page(page)).unwrap();
        assert_eq!(paths(&actual), paths(expected.as_bytes()), "page {page}");
    }
    assert!(
        !dir.path()
            .join(format!("score-{:03}.svg", count + 1))
            .exists()
    );
    let prefix = dir.path().join("prefix");
    check(
        &book_run(
            &[
                "render".as_ref(),
                input.as_os_str(),
                "-o".as_ref(),
                prefix.as_os_str(),
                "--all-pages".as_ref(),
                "--scale".as_ref(),
                "30".as_ref(),
            ],
            None,
        ),
        0,
    );
    svg(&std::fs::read(dir.path().join("prefix-001.svg")).unwrap());
    check(
        &book_run(
            &[
                "render".as_ref(),
                input.as_os_str(),
                "-o".as_ref(),
                pattern.as_os_str(),
                "--all-pages".as_ref(),
                "--page".as_ref(),
                "1".as_ref(),
            ],
            None,
        ),
        2,
    );

    std::fs::remove_file(&second).unwrap();
    std::fs::hard_link(&first, &second).unwrap();
    let before = std::fs::read(&first).unwrap();
    let conflict = book_run(
        &[
            "render".as_ref(),
            input.as_os_str(),
            "-o".as_ref(),
            pattern.as_os_str(),
            "--all-pages".as_ref(),
            "--force".as_ref(),
        ],
        None,
    );
    check(&conflict, 1);
    assert_eq!(std::fs::read(&first).unwrap(), before);
}

#[cfg(all(feature = "png", feature = "bundled-data"))]
#[test]
fn png_book_and_closed_stdout() {
    let input = fixture("mei/pagination.mei");
    let dir = tempfile::tempdir().unwrap();
    let pattern = dir.path().join("book-{page}.png");
    check(
        &run(
            &[
                "render".as_ref(),
                input.as_os_str(),
                "-o".as_ref(),
                pattern.as_os_str(),
                "--all-pages".as_ref(),
                "--page-width".as_ref(),
                "600".as_ref(),
                "--page-height".as_ref(),
                "800".as_ref(),
                "--scale".as_ref(),
                "15".as_ref(),
            ],
            None,
        ),
        0,
    );
    for page in [1, 2] {
        let bytes = std::fs::read(dir.path().join(format!("book-{page:03}.png"))).unwrap();
        assert!(image::load_from_memory(&bytes).unwrap().width() > 0);
    }
}

#[cfg(all(unix, feature = "bundled-data"))]
#[test]
fn closed_render_stdout_is_reported() {
    use std::os::unix::net::UnixStream;
    let (writer, reader) = UnixStream::pair().unwrap();
    drop(reader);
    let input = fixture("mei/simple.mei");
    let result = Command::new(env!("CARGO_BIN_EXE_vvoxide"))
        .args([
            OsStr::new("render"),
            input.as_os_str(),
            OsStr::new("-o"),
            OsStr::new("-"),
            OsStr::new("--to"),
            OsStr::new("svg"),
        ])
        .stdout(Stdio::from(std::os::fd::OwnedFd::from(writer)))
        .stderr(Stdio::piped())
        .output()
        .unwrap();
    check(&result, 1);
    assert!(String::from_utf8_lossy(&result.stderr).contains("write stdout"));
}

#[cfg(not(feature = "png"))]
#[test]
fn disabled_png_rejects_before_output() {
    let input = fixture("mei/simple.mei");
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("out.png");
    let result = run(
        &[
            "render".as_ref(),
            input.as_os_str(),
            "-o".as_ref(),
            out.as_os_str(),
        ],
        None,
    );
    check(&result, 1);
    assert!(String::from_utf8_lossy(&result.stderr).contains("PNG support is disabled"));
    assert!(!out.exists());
}
