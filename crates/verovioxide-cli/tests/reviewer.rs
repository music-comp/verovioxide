use serde_json::{Value, json};
use std::ffi::OsStr;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn run(args: &[&OsStr], input: Option<&[u8]>, resources: bool) -> Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_vvoxide"));
    command.args(args);
    if resources {
        command.arg("--resources").arg(root().join("verovio/data"));
    }
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    if let Some(input) = input {
        child.stdin.take().unwrap().write_all(input).unwrap();
    } else {
        drop(child.stdin.take());
    }
    child.wait_with_output().unwrap()
}

fn report(args: &[&OsStr], input: Option<&[u8]>) -> Value {
    let result = run(args, input, true);
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    serde_json::from_slice(&result.stdout).unwrap()
}

#[test]
fn check_and_inspect_report_real_score_facts() {
    let path = root().join("test-fixtures/mei/query-ids.mei");
    let input = std::fs::read(&path).unwrap();
    let check = report(
        &["check".as_ref(), path.as_os_str(), "--json".as_ref()],
        None,
    );
    assert_eq!(check["pages"], 1);
    assert_eq!(check["first_page_rendered"], true);
    assert!(
        check["engine_version"]
            .as_str()
            .unwrap()
            .starts_with("6.5.0")
    );
    let inspect = report(
        &[
            "inspect".as_ref(),
            "-".as_ref(),
            "--from".as_ref(),
            "mei".as_ref(),
            "--json".as_ref(),
        ],
        Some(&input),
    );
    assert_eq!(inspect["pages"], 1);
    assert_eq!(inspect["requested_input_format"], "mei");
    assert!(inspect["detected_input_format"].is_null());
    assert_eq!(inspect["engine_version"], check["engine_version"]);
    let text = run(&["inspect".as_ref(), path.as_os_str()], None, true);
    assert_eq!(text.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&text.stdout).contains("Detected input format: unavailable"));
    let bad = run(
        &[
            "check".as_ref(),
            "-".as_ref(),
            "--json".as_ref(),
            "--from".as_ref(),
            "mei".as_ref(),
        ],
        Some(b"<mei><broken"),
        true,
    );
    assert_eq!(bad.status.code(), Some(1));
    assert!(bad.stdout.is_empty() && !bad.stderr.is_empty());
}

fn element(path: &Path, id: &str) -> Value {
    report(
        &[
            "query".as_ref(),
            "element".as_ref(),
            path.as_os_str(),
            "--id".as_ref(),
            id.as_ref(),
            "--json".as_ref(),
        ],
        None,
    )
}

#[test]
fn element_reports_distinguish_zero_missing_and_repeat_ids() {
    let path = root().join("test-fixtures/mei/query-ids.mei");
    for (id, pitch, time, name) in [("p02-c", 60, 0, "c"), ("p02-d", 62, 500, "d")] {
        let r = element(&path, id);
        assert_eq!(r["requested_id"], id);
        assert_eq!(r["notated_id"], id);
        assert_eq!(r["drawing_page"], 1);
        assert_eq!(r["attributes"]["pname"], name);
        assert_eq!(r["midi"]["pitch"], pitch);
        assert_eq!(r["time_ms"].as_f64().unwrap(), f64::from(time));
        assert_eq!(r["times"]["tstampOn"], json!([f64::from(time)]));
        assert_eq!(r["times"]["tstampOff"], json!([f64::from(time + 500)]));
    }
    let missing = element(&path, "not-present");
    for key in [
        "notated_id",
        "drawing_page",
        "attributes",
        "midi",
        "time_ms",
        "times",
    ] {
        assert!(missing[key].is_null(), "{key}");
    }
    assert_eq!(missing["expansion_ids"], json!([]));
    let measure = element(&path, "p02-measure");
    assert_eq!(measure["drawing_page"], 1);
    assert!(measure["attributes"].is_object());
    assert!(measure["time_ms"].is_null() && measure["midi"].is_null());
    let repeat = root().join("test-fixtures/mei/timing-repeat.mei");
    let first = element(&repeat, "target");
    let second = element(&repeat, "target-rend2");
    assert_eq!(first["time_ms"].as_f64(), Some(500.0));
    assert_eq!(second["time_ms"].as_f64(), Some(1500.0));
    assert_eq!(second["notated_id"], "target");
    assert_eq!(second["expansion_ids"], json!(["target", "target-rend2"]));
    assert_eq!(second["times"]["tstampOn"], json!([1500.0]));
    assert!(second["drawing_page"].is_null());
    assert_eq!(second["midi"]["pitch"], 62);
    assert!(element(&repeat, "not-present")["time_ms"].is_null());
}

#[test]
fn time_queries_preserve_native_boundaries_and_silence() {
    let path = root().join("test-fixtures/mei/query-ids.mei");
    let mut reference =
        verovioxide::Toolkit::with_resource_path(&root().join("verovio/data")).unwrap();
    reference.load_file(&path).unwrap();
    for ms in [0, 499, 500, 501, 750, 1000, 2000] {
        let number = ms.to_string();
        let r = report(
            &[
                "query".as_ref(),
                "at".as_ref(),
                path.as_os_str(),
                "--ms".as_ref(),
                number.as_ref(),
                "--json".as_ref(),
            ],
            None,
        );
        let native: Value =
            serde_json::from_str(&reference.get_elements_at_time(ms).unwrap()).unwrap();
        assert_eq!(r["elements"], native, "{ms}");
        assert_eq!(r["ms"], ms);
        assert_eq!(r["available"], !native.as_object().unwrap().is_empty());
        if ms == 500 {
            assert_eq!(r["elements"]["notes"], json!(["p02-c", "p02-d"]));
        }
        if ms == 750 {
            assert_eq!(r["elements"]["notes"], json!(["p02-d"]));
        }
        if ms == 2000 {
            assert_eq!(r["elements"], json!({}));
        }
    }
    let repeat = root().join("test-fixtures/mei/timing-repeat.mei");
    let r = report(
        &[
            "query".as_ref(),
            "at".as_ref(),
            repeat.as_os_str(),
            "--ms".as_ref(),
            "1500".as_ref(),
            "--json".as_ref(),
        ],
        None,
    );
    assert!(
        r["elements"]["notes"]
            .as_array()
            .unwrap()
            .contains(&json!("target-rend2"))
    );
}

#[test]
fn options_are_native_and_resource_free() {
    let help = run(&["options".as_ref(), "--help".as_ref()], None, false);
    assert_eq!(help.status.code(), Some(0));
    let help = String::from_utf8(help.stdout).unwrap();
    assert!(help.contains("native option reference") && help.contains("--options FILE"));
    let midi = run(
        &["options".as_ref(), "--category".as_ref(), "midi".as_ref()],
        None,
        false,
    );
    let layout = run(
        &["options".as_ref(), "--category".as_ref(), "layout".as_ref()],
        None,
        false,
    );
    let menu = run(
        &[
            "options".as_ref(),
            "--category".as_ref(),
            "unknown".as_ref(),
        ],
        None,
        false,
    );
    for result in [&midi, &layout, &menu] {
        assert_eq!(result.status.code(), Some(0));
    }
    let midi = String::from_utf8(midi.stdout).unwrap();
    let layout = String::from_utf8(layout.stdout).unwrap();
    assert!(midi.contains("--midi-tempo-adjustment"));
    assert!(layout.contains("--bar-line-width"));
    assert_ne!(midi, layout);
    assert!(String::from_utf8_lossy(&menu.stdout).contains("Help manual categories"));
    let native = verovioxide::Toolkit::without_resources().unwrap();
    for (flag, expected) in [
        ("--defaults", native.try_get_default_options().unwrap()),
        ("--schema", native.try_get_available_options().unwrap()),
    ] {
        let result = run(&["options".as_ref(), flag.as_ref()], None, false);
        assert_eq!(result.status.code(), Some(0));
        let actual: Value = serde_json::from_slice(&result.stdout).unwrap();
        assert_eq!(actual, serde_json::from_str::<Value>(&expected).unwrap());
        if flag == "--defaults" {
            assert!(actual.get("scale").is_some());
        } else {
            assert!(actual["groups"].is_object() || actual["groups"].is_array());
        }
    }
    for flags in [
        vec![OsStr::new("--defaults"), OsStr::new("--schema")],
        vec![
            "--category".as_ref(),
            "midi".as_ref(),
            "--defaults".as_ref(),
        ],
        vec!["--category".as_ref(), "midi".as_ref(), "--schema".as_ref()],
    ] {
        let mut args = vec![OsStr::new("options")];
        args.extend(flags);
        let result = run(&args, None, false);
        assert_eq!(result.status.code(), Some(2));
        assert!(result.stdout.is_empty() && !result.stderr.is_empty());
    }
}

#[test]
fn reviewer_failures_and_text_keep_streams_separate() {
    let path = root().join("test-fixtures/mei/query-ids.mei");
    for ms in ["-1", "2147483648", "bad"] {
        let result = run(
            &[
                "query".as_ref(),
                "at".as_ref(),
                path.as_os_str(),
                "--ms".as_ref(),
                ms.as_ref(),
                "--json".as_ref(),
            ],
            None,
            true,
        );
        assert_eq!(result.status.code(), Some(2));
        assert!(result.stdout.is_empty() && !result.stderr.is_empty());
    }
    let missing = run(
        &["query".as_ref(), "at".as_ref(), path.as_os_str()],
        None,
        true,
    );
    assert_eq!(missing.status.code(), Some(2));
    let empty = run(
        &[
            "query".as_ref(),
            "element".as_ref(),
            path.as_os_str(),
            "--id".as_ref(),
            "".as_ref(),
        ],
        None,
        true,
    );
    assert_eq!(empty.status.code(), Some(2));
    let text = run(
        &[
            "query".as_ref(),
            "element".as_ref(),
            path.as_os_str(),
            "--id".as_ref(),
            "p02-d".as_ref(),
        ],
        None,
        true,
    );
    assert_eq!(text.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&text.stdout).contains("Time (ms): 500"));
    let bad = run(
        &["inspect".as_ref(), "-".as_ref(), "--json".as_ref()],
        Some(b"\xff"),
        true,
    );
    assert_eq!(bad.status.code(), Some(1));
    assert!(bad.stdout.is_empty() && !bad.stderr.is_empty());
}

#[cfg(unix)]
#[test]
fn reviewer_closed_stdout_is_reported() {
    use std::os::unix::net::UnixStream;
    let path = root().join("test-fixtures/mei/query-ids.mei");
    for args in [
        vec!["options".as_ref(), "--defaults".as_ref()],
        vec!["options".as_ref(), "--category".as_ref(), "midi".as_ref()],
        vec![
            "inspect".as_ref(),
            path.as_os_str(),
            "--json".as_ref(),
            "--resources".as_ref(),
            root().join("verovio/data").as_os_str(),
        ],
    ] {
        let (writer, reader) = UnixStream::pair().unwrap();
        drop(reader);
        let result = Command::new(env!("CARGO_BIN_EXE_vvoxide"))
            .args(args)
            .stdout(Stdio::from(std::os::fd::OwnedFd::from(writer)))
            .stderr(Stdio::piped())
            .output()
            .unwrap();
        assert_eq!(result.status.code(), Some(1));
        assert!(String::from_utf8_lossy(&result.stderr).contains("write stdout"));
    }
}

#[test]
fn reviewer_uses_shared_resource_option_and_input_guards() {
    let dir = tempfile::tempdir().unwrap();
    let score = root().join("test-fixtures/mei/query-ids.mei");
    let options = dir.path().join("options.json");
    std::fs::write(&options, br#"{"setLocale":true}"#).unwrap();
    let missing = dir.path().join("missing");
    for args in [
        vec![
            OsStr::new("inspect"),
            score.as_os_str(),
            "--json".as_ref(),
            "--options".as_ref(),
            options.as_os_str(),
        ],
        vec![
            "query".as_ref(),
            "element".as_ref(),
            score.as_os_str(),
            "--id".as_ref(),
            "p02-c".as_ref(),
            "--json".as_ref(),
            "--resources".as_ref(),
            missing.as_os_str(),
        ],
        vec![
            "check".as_ref(),
            score.as_os_str(),
            "--json".as_ref(),
            "--text-font".as_ref(),
            missing.as_os_str(),
        ],
        vec![
            "inspect".as_ref(),
            score.as_os_str(),
            "--json".as_ref(),
            "--from".as_ref(),
            "abc".as_ref(),
        ],
    ] {
        // Resource selection is explicit here, so the missing-resource case
        // must not receive a second --resources argument.
        let result = run(&args, None, !args.contains(&OsStr::new("--resources")));
        assert_eq!(result.status.code(), Some(1));
        assert!(result.stdout.is_empty() && !result.stderr.is_empty());
    }
}
