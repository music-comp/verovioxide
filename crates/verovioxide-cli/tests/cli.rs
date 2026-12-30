use std::path::Path;
use std::process::{Command, Output};

#[allow(dead_code)]
mod support;
use support::fixture;

fn run(args: &[&std::ffi::OsStr]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_vvoxide"))
        .args(args)
        .output()
        .unwrap()
}

fn strings(args: &[&str]) -> Output {
    run(&args.iter().map(std::ffi::OsStr::new).collect::<Vec<_>>())
}

fn status(output: &Output, code: i32) {
    assert_eq!(
        output.status.code(),
        Some(code),
        "stdout={} stderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    if code != 0 {
        assert!(output.stdout.is_empty());
        assert!(!output.stderr.is_empty());
    }
}

#[test]
fn help_and_version_do_not_require_bundled_extracted_resources() {
    for args in [&["--help"][..], &["render", "--help"][..]] {
        let result = strings(args);
        status(&result, 0);
        assert!(
            String::from_utf8_lossy(&result.stdout).contains("render")
                || String::from_utf8_lossy(&result.stdout).contains("Render")
        );
        assert!(result.stderr.is_empty());
    }
    let version = strings(&["--version"]);
    status(&version, 0);
    let text = String::from_utf8(version.stdout).unwrap();
    assert!(
        text.contains(concat!("vvoxide ", env!("CARGO_PKG_VERSION")))
            && text.contains("6.5.0")
            && text.contains("b35e5a63")
    );
    assert!(version.stderr.is_empty());
}

#[test]
fn usage_rejects_unsupported_and_invalid_arguments() {
    for args in [
        &["render"][..],
        &["render", "score.mei"][..],
        &["render", "score.mei", "-o", "out.svg", "--page", "0"][..],
        &[
            "render",
            "score.mei",
            "-o",
            "out.svg",
            "--all-pages",
            "--page",
            "1",
        ][..],
        &["convert", "score.mei"][..],
        &["render", "-", "-o", "-"][..],
    ] {
        status(&strings(args), 2);
    }
}

#[test]
fn invalid_formats_and_destinations_are_reported() {
    let dir = tempfile::tempdir().unwrap();
    let out = dir.path().join("out.svg");
    let unsupported = dir.path().join("score.abc");
    let result = run(&[
        "render".as_ref(),
        unsupported.as_os_str(),
        "-o".as_ref(),
        out.as_os_str(),
    ]);
    status(&result, 1);
    assert!(String::from_utf8_lossy(&result.stderr).contains("inspect"));
    let input = fixture("musicxml/simple.musicxml");
    let wrong = dir.path().join("out.pdf");
    status(
        &run(&[
            "render".as_ref(),
            input.as_os_str(),
            "-o".as_ref(),
            wrong.as_os_str(),
        ]),
        2,
    );
    let missing_parent = dir.path().join("missing/out.svg");
    status(
        &run(&[
            "render".as_ref(),
            input.as_os_str(),
            "-o".as_ref(),
            missing_parent.as_os_str(),
        ]),
        1,
    );
    assert!(!out.exists());
}

#[cfg(not(feature = "bundled-data"))]
#[test]
fn minimal_build_explains_missing_extracted_resources() {
    let dir = tempfile::tempdir().unwrap();
    let input = fixture("musicxml/simple.musicxml");
    let out = dir.path().join("out.svg");
    let result = run(&[
        "render".as_ref(),
        input.as_os_str(),
        "-o".as_ref(),
        out.as_os_str(),
    ]);
    status(&result, 1);
    assert!(String::from_utf8_lossy(&result.stderr).contains("bundled-data is disabled"));
    assert!(!out.exists());
}

#[cfg(feature = "bundled-data")]
fn svg_geometry(svg: &str) -> Vec<String> {
    let doc = roxmltree::Document::parse(svg).unwrap();
    let root = doc.root_element();
    assert_eq!(root.tag_name().name(), "svg");
    assert_eq!(
        root.tag_name().namespace(),
        Some("http://www.w3.org/2000/svg")
    );
    let paths: Vec<_> = root
        .descendants()
        .filter(|n| n.has_tag_name("path"))
        .filter_map(|n| n.attribute("d").map(str::to_owned))
        .collect();
    assert!(!paths.is_empty());
    paths
}

#[cfg(feature = "bundled-data")]
#[test]
fn renders_real_scores_and_selects_the_requested_page() {
    use verovioxide::{Svg, Toolkit};
    let dir = tempfile::tempdir().unwrap();
    for (name, page) in [
        ("musicxml/simple.musicxml", 1),
        ("mei/simple.mei", 1),
        ("mei/pagination.mei", 1),
        ("mei/pagination.mei", 2),
    ] {
        let input = fixture(name);
        let out = dir.path().join(format!("page-{page}.svg"));
        let result = run(&[
            "render".as_ref(),
            input.as_os_str(),
            "-o".as_ref(),
            out.as_os_str(),
            "--page-width".as_ref(),
            "600".as_ref(),
            "--page-height".as_ref(),
            "800".as_ref(),
            "--page".as_ref(),
            page.to_string().as_ref(),
            "--force".as_ref(),
        ]);
        status(&result, 0);
        assert!(result.stdout.is_empty());
        let svg = std::fs::read_to_string(&out).unwrap();
        let mut toolkit = Toolkit::new().unwrap();
        toolkit
            .set_options_json(r#"{"pageWidth":600,"pageHeight":800}"#)
            .unwrap();
        toolkit.load_file(&input).unwrap();
        let reference = toolkit.render(Svg::page(page)).unwrap();
        assert_eq!(svg_geometry(&svg), svg_geometry(&reference));
    }
}

#[cfg(feature = "bundled-data")]
#[test]
fn failures_preserve_input_and_existing_output() {
    let dir = tempfile::tempdir().unwrap();
    let input = fixture("musicxml/simple.musicxml");
    let out = dir.path().join("page.svg");
    std::fs::write(&out, b"sentinel").unwrap();
    let call = |file: &Path, extra: &[&std::ffi::OsStr]| {
        let mut args = vec![
            "render".as_ref(),
            file.as_os_str(),
            "-o".as_ref(),
            out.as_os_str(),
        ];
        args.extend_from_slice(extra);
        run(&args)
    };
    status(&call(&input, &[]), 1);
    status(
        &call(
            &input,
            &["--force".as_ref(), "--page".as_ref(), "9999".as_ref()],
        ),
        1,
    );
    status(
        &call(&dir.path().join("missing.mei"), &["--force".as_ref()]),
        1,
    );
    let malformed = dir.path().join("bad.mei");
    std::fs::write(&malformed, b"<mei><broken").unwrap();
    status(&call(&malformed, &["--force".as_ref()]), 1);
    assert_eq!(std::fs::read(&out).unwrap(), b"sentinel");
    status(&call(&input, &["--force".as_ref()]), 0);
    svg_geometry(&std::fs::read_to_string(&out).unwrap());

    let original = dir.path().join("input.mei");
    let alias = dir.path().join("alias.svg");
    std::fs::copy(fixture("mei/simple.mei"), &original).unwrap();
    std::fs::hard_link(&original, &alias).unwrap();
    let before = std::fs::read(&original).unwrap();
    let result = run(&[
        "render".as_ref(),
        original.as_os_str(),
        "-o".as_ref(),
        alias.as_os_str(),
        "--force".as_ref(),
    ]);
    status(&result, 1);
    assert!(String::from_utf8_lossy(&result.stderr).contains("same file"));
    assert_eq!(std::fs::read(original).unwrap(), before);
    assert_eq!(std::fs::read(alias).unwrap(), before);
}

#[cfg(all(unix, feature = "bundled-data"))]
#[test]
fn special_files_are_rejected_without_opening_them() {
    let dir = tempfile::tempdir().unwrap();
    let fifo = dir.path().join("output.svg");
    assert!(
        Command::new("mkfifo")
            .arg(&fifo)
            .status()
            .unwrap()
            .success()
    );
    let input = fixture("mei/simple.mei");
    let result = run(&[
        "render".as_ref(),
        input.as_os_str(),
        "-o".as_ref(),
        fifo.as_os_str(),
        "--force".as_ref(),
    ]);
    status(&result, 1);
    assert!(String::from_utf8_lossy(&result.stderr).contains("regular file"));
    let input_fifo = dir.path().join("input.mei");
    assert!(
        Command::new("mkfifo")
            .arg(&input_fifo)
            .status()
            .unwrap()
            .success()
    );
    let out = dir.path().join("out.svg");
    let result = run(&[
        "render".as_ref(),
        input_fifo.as_os_str(),
        "-o".as_ref(),
        out.as_os_str(),
    ]);
    status(&result, 1);
    assert!(String::from_utf8_lossy(&result.stderr).contains("regular file"));
    assert!(!out.exists());
}

#[cfg(unix)]
#[test]
fn closed_version_stdout_reports_failure() {
    use std::os::unix::net::UnixStream;
    use std::process::Stdio;
    let (writer, reader) = UnixStream::pair().unwrap();
    drop(reader);
    let result = Command::new(env!("CARGO_BIN_EXE_vvoxide"))
        .arg("--version")
        .stdout(Stdio::from(std::os::fd::OwnedFd::from(writer)))
        .stderr(Stdio::piped())
        .output()
        .unwrap();
    status(&result, 1);
    assert!(String::from_utf8_lossy(&result.stderr).contains("write stdout"));
}

#[cfg(all(target_os = "linux", feature = "bundled-data"))]
#[test]
fn output_preserves_non_utf8_path_bytes() {
    use std::os::unix::ffi::OsStringExt;
    let dir = tempfile::tempdir().unwrap();
    let out = dir
        .path()
        .join(std::ffi::OsString::from_vec(b"page-\xff.svg".to_vec()));
    let input = fixture("mei/simple.mei");
    let result = run(&[
        "render".as_ref(),
        input.as_os_str(),
        "-o".as_ref(),
        out.as_os_str(),
    ]);
    status(&result, 0);
    assert!(!svg_geometry(&std::fs::read_to_string(out).unwrap()).is_empty());
}
