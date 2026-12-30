use midly::{MetaMessage, MidiMessage, Smf, Timing, TrackEventKind};
use serde_json::Value;
use std::ffi::OsStr;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn run(args: &[&OsStr], input: Option<&[u8]>) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_vvoxide"))
        .args(args)
        .arg("--resources")
        .arg(root().join("verovio/data"))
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

fn convert(input: &Path, format: &str) -> Vec<u8> {
    // Humdrum's native producer currently writes diagnostics to stdout.
    // Read the actual file payload until the engine correction lands.
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join("score.krn");
    if format == "humdrum" {
        let result = run(
            &[
                "convert".as_ref(),
                input.as_os_str(),
                "--to".as_ref(),
                format.as_ref(),
                "-o".as_ref(),
                file.as_os_str(),
            ],
            None,
        );
        assert_eq!(
            result.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&result.stderr)
        );
        return std::fs::read(file).unwrap();
    }
    let result = run(
        &[
            "convert".as_ref(),
            input.as_os_str(),
            "--to".as_ref(),
            format.as_ref(),
            "-o".as_ref(),
            "-".as_ref(),
        ],
        None,
    );
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    result.stdout
}

fn json(bytes: &[u8]) -> Value {
    serde_json::from_slice(bytes).unwrap()
}

fn notes(value: &Value) -> Vec<(u64, f64)> {
    value["tracks"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|track| track["notes"].as_array().unwrap())
        .map(|note| {
            (
                note["midi"].as_u64().unwrap(),
                note["time"].as_f64().unwrap(),
            )
        })
        .collect()
}

#[test]
fn notation_exports_reload_and_render_known_notes() {
    let score = root().join("test-fixtures/mei/query-ids.mei");
    for (format, root_tag) in [
        ("mei", Some("mei")),
        ("musicxml", Some("score-partwise")),
        ("humdrum", None),
    ] {
        let bytes = convert(&score, format);
        if let Some(tag) = root_tag {
            let doc = roxmltree::Document::parse(std::str::from_utf8(&bytes).unwrap()).unwrap();
            assert_eq!(doc.root_element().tag_name().name(), tag);
            assert_eq!(
                doc.descendants().filter(|n| n.has_tag_name("note")).count(),
                2
            );
        }
        let reload = run(
            &[
                "convert".as_ref(),
                "-".as_ref(),
                "--from".as_ref(),
                format.as_ref(),
                "--to".as_ref(),
                "midi-json".as_ref(),
                "-o".as_ref(),
                "-".as_ref(),
            ],
            Some(&bytes),
        );
        assert_eq!(
            reload.status.code(),
            Some(0),
            "{}",
            String::from_utf8_lossy(&reload.stderr)
        );
        assert_eq!(notes(&json(&reload.stdout)), vec![(60, 0.0), (62, 0.5)]);
        let rendered = run(
            &[
                "render".as_ref(),
                "-".as_ref(),
                "--from".as_ref(),
                format.as_ref(),
                "--to".as_ref(),
                "svg".as_ref(),
                "-o".as_ref(),
                "-".as_ref(),
            ],
            Some(&bytes),
        );
        assert_eq!(rendered.status.code(), Some(0));
        let svg =
            roxmltree::Document::parse(std::str::from_utf8(&rendered.stdout).unwrap()).unwrap();
        assert_eq!(
            svg.descendants()
                .filter(|n| n.attribute("class") == Some("note"))
                .count(),
            2
        );
    }
    let xml = std::fs::read(root().join("test-fixtures/musicxml/simple.musicxml")).unwrap();
    let mei = run(
        &[
            "convert".as_ref(),
            "-".as_ref(),
            "--from".as_ref(),
            "musicxml".as_ref(),
            "--to".as_ref(),
            "mei".as_ref(),
            "-o".as_ref(),
            "-".as_ref(),
        ],
        Some(&xml),
    );
    assert_eq!(mei.status.code(), Some(0));
    let rendered = run(
        &[
            "render".as_ref(),
            "-".as_ref(),
            "--from".as_ref(),
            "mei".as_ref(),
            "--to".as_ref(),
            "svg".as_ref(),
            "-o".as_ref(),
            "-".as_ref(),
        ],
        Some(&mei.stdout),
    );
    assert_eq!(rendered.status.code(), Some(0));
    let svg = roxmltree::Document::parse(std::str::from_utf8(&rendered.stdout).unwrap()).unwrap();
    assert_eq!(
        svg.descendants()
            .filter(|n| n.attribute("class") == Some("note"))
            .count(),
        16
    );
}

#[test]
fn native_midi_bytes_preserve_pitches_attacks_releases_and_tempo() {
    let score = root().join("test-fixtures/musicxml/simple.musicxml");
    let bytes = convert(&score, "midi");
    let mut toolkit =
        verovioxide::Toolkit::with_resource_path(&root().join("verovio/data")).unwrap();
    toolkit.load_file(&score).unwrap();
    assert_eq!(bytes, toolkit.render_to_midi_bytes().unwrap());
    let dir = tempfile::tempdir().unwrap();
    let output = dir.path().join("score.mid");
    let file = run(
        &[
            "convert".as_ref(),
            score.as_os_str(),
            "-o".as_ref(),
            output.as_os_str(),
        ],
        None,
    );
    assert_eq!(file.status.code(), Some(0));
    assert!(file.stdout.is_empty());
    assert_eq!(std::fs::read(output).unwrap(), bytes);
    let smf = Smf::parse(&bytes).unwrap();
    let Timing::Metrical(ppq) = smf.header.timing else {
        panic!("metrical MIDI required")
    };
    let mut attacks = Vec::new();
    let mut releases = Vec::new();
    let mut tempos = Vec::new();
    for track in smf.tracks {
        let mut tick = 0u32;
        for event in track {
            tick += event.delta.as_int();
            match event.kind {
                TrackEventKind::Meta(MetaMessage::Tempo(t)) => tempos.push((tick, t.as_int())),
                TrackEventKind::Midi {
                    message: MidiMessage::NoteOn { key, vel },
                    ..
                } if vel.as_int() > 0 => attacks.push((tick, key.as_int())),
                TrackEventKind::Midi {
                    message: MidiMessage::NoteOff { key, .. },
                    ..
                }
                | TrackEventKind::Midi {
                    message: MidiMessage::NoteOn { key, .. },
                    ..
                } => releases.push((tick, key.as_int())),
                _ => {}
            }
        }
    }
    let pitches = [
        60, 62, 64, 65, 67, 69, 71, 72, 72, 71, 69, 67, 65, 64, 62, 60,
    ];
    let quarter = u32::from(ppq.as_int());
    assert_eq!(tempos.first(), Some(&(0, 500_000)));
    assert_eq!(
        attacks,
        pitches
            .iter()
            .enumerate()
            .map(|(i, p)| (i as u32 * quarter, *p))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        releases,
        pitches
            .iter()
            .enumerate()
            .map(|(i, p)| ((i as u32 + 1) * quarter - 1, *p))
            .collect::<Vec<_>>()
    );
}

#[test]
fn json_exports_preserve_native_units_and_repeat_ids() {
    let score = root().join("test-fixtures/mei/query-ids.mei");
    let mut toolkit =
        verovioxide::Toolkit::with_resource_path(&root().join("verovio/data")).unwrap();
    toolkit.load_file(&score).unwrap();
    let time = json(&convert(&score, "timemap"));
    assert_eq!(time, json(toolkit.render_to_timemap().unwrap().as_bytes()));
    assert_eq!(time[0]["on"], serde_json::json!(["p02-c"]));
    assert_eq!(time[1]["on"], serde_json::json!(["p02-d"]));
    assert_eq!(time[1]["tstamp"], 500.0);
    assert_eq!(time[1]["qstamp"], 1.0);
    assert_eq!(time[2]["tstamp"], 1000.0);
    let midi = json(&convert(&score, "midi-json"));
    assert_eq!(
        midi,
        json(toolkit.render_to_midi_json().unwrap().as_bytes())
    );
    assert_eq!(midi["header"]["ppq"], 120);
    assert_eq!(notes(&midi), vec![(60, 0.0), (62, 0.5)]);
    assert_eq!(midi["tracks"][0]["notes"][1]["id"], "p02-d");
    assert_eq!(midi["tracks"][0]["notes"][1]["ticks"], 120);
    let repeat = root().join("test-fixtures/mei/timing-repeat.mei");
    let map = json(&convert(&repeat, "expansion-map"));
    assert_eq!(map["target"], serde_json::json!(["target", "target-rend2"]));
    assert_eq!(map["target-rend2"], map["target"]);
    let time = json(&convert(&repeat, "timemap"));
    assert_eq!(time[3]["on"], serde_json::json!(["target-rend2"]));
    assert_eq!(time[3]["tstamp"], 1500.0);
}

#[test]
fn output_policy_and_invalid_native_pae_preserve_destinations() {
    let dir = tempfile::tempdir().unwrap();
    let score = root().join("test-fixtures/mei/query-ids.mei");
    let out = dir.path().join("score.json");
    std::fs::write(&out, b"sentinel").unwrap();
    for args in [
        vec![
            "convert".as_ref(),
            score.as_os_str(),
            "-o".as_ref(),
            out.as_os_str(),
        ],
        vec![
            "convert".as_ref(),
            score.as_os_str(),
            "-o".as_ref(),
            "-".as_ref(),
        ],
        vec![
            "convert".as_ref(),
            score.as_os_str(),
            "-o".as_ref(),
            out.as_os_str(),
            "--to".as_ref(),
            "mei".as_ref(),
        ],
    ] {
        let result = run(&args, None);
        assert_eq!(result.status.code(), Some(2));
        assert!(result.stdout.is_empty() && !result.stderr.is_empty());
        assert_eq!(std::fs::read(&out).unwrap(), b"sentinel");
    }
    let pae = dir.path().join("score.pae");
    std::fs::write(&pae, b"sentinel").unwrap();
    let result = run(
        &[
            "convert".as_ref(),
            score.as_os_str(),
            "-o".as_ref(),
            pae.as_os_str(),
            "--force".as_ref(),
        ],
        None,
    );
    assert_eq!(result.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&result.stderr).contains("invalid control bytes or clef"));
    assert_eq!(std::fs::read(pae).unwrap(), b"sentinel");
    let valid_pae = b"@clef:G-2\n@timesig:4/4\n@data:'4CDEF/\n";
    let result = run(
        &[
            "convert".as_ref(),
            "-".as_ref(),
            "--from".as_ref(),
            "pae".as_ref(),
            "--to".as_ref(),
            "midi-json".as_ref(),
            "-o".as_ref(),
            "-".as_ref(),
        ],
        Some(valid_pae),
    );
    assert_eq!(result.status.code(), Some(0));
    assert_eq!(
        notes(&json(&result.stdout)),
        vec![(60, 0.0), (62, 0.5), (64, 1.0), (65, 1.5)]
    );
    let result = run(
        &[
            "convert".as_ref(),
            score.as_os_str(),
            "-o".as_ref(),
            out.as_os_str(),
            "--to".as_ref(),
            "timemap".as_ref(),
            "--force".as_ref(),
        ],
        None,
    );
    assert_eq!(result.status.code(), Some(0));
    assert_eq!(json(&std::fs::read(&out).unwrap())[1]["tstamp"], 500.0);
    let input = dir.path().join("input.mei");
    std::fs::copy(&score, &input).unwrap();
    let alias = dir.path().join("alias.mei");
    std::fs::hard_link(&input, &alias).unwrap();
    let result = run(
        &[
            "convert".as_ref(),
            input.as_os_str(),
            "-o".as_ref(),
            alias.as_os_str(),
            "--force".as_ref(),
        ],
        None,
    );
    assert_eq!(result.status.code(), Some(1));
    assert_eq!(std::fs::read(input).unwrap(), std::fs::read(alias).unwrap());
}

#[cfg(unix)]
#[test]
fn closed_conversion_stdout_reports_failure() {
    use std::os::unix::net::UnixStream;
    let (writer, reader) = UnixStream::pair().unwrap();
    drop(reader);
    let result = Command::new(env!("CARGO_BIN_EXE_vvoxide"))
        .args(["convert", "--to", "midi", "-o", "-"])
        .arg(root().join("test-fixtures/mei/query-ids.mei"))
        .arg("--resources")
        .arg(root().join("verovio/data"))
        .stdout(Stdio::from(std::os::fd::OwnedFd::from(writer)))
        .stderr(Stdio::piped())
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&result.stderr).contains("write stdout"));
}

#[test]
fn shared_configuration_rejects_bad_options_and_mismatched_input() {
    let dir = tempfile::tempdir().unwrap();
    let options = dir.path().join("options.json");
    let out = dir.path().join("score.mei");
    std::fs::write(&out, b"sentinel").unwrap();
    for value in [
        b"{".as_slice(),
        b"[]",
        br#"{"unknownOption":1}"#,
        br#"{"setLocale":true}"#,
    ] {
        std::fs::write(&options, value).unwrap();
        let result = run(
            &[
                "convert".as_ref(),
                "-".as_ref(),
                "-o".as_ref(),
                out.as_os_str(),
                "--force".as_ref(),
                "--options".as_ref(),
                options.as_os_str(),
            ],
            Some(b"bad"),
        );
        assert_eq!(result.status.code(), Some(1));
        assert!(result.stdout.is_empty() && !result.stderr.is_empty());
        assert_eq!(std::fs::read(&out).unwrap(), b"sentinel");
    }
    let mei = std::fs::read(root().join("test-fixtures/mei/query-ids.mei")).unwrap();
    let result = run(
        &[
            "convert".as_ref(),
            "-".as_ref(),
            "-o".as_ref(),
            out.as_os_str(),
            "--force".as_ref(),
            "--from".as_ref(),
            "abc".as_ref(),
        ],
        Some(&mei),
    );
    assert_eq!(result.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&result.stderr).contains("incompatible"));
    assert_eq!(std::fs::read(out).unwrap(), b"sentinel");
}

#[test]
fn conversion_applies_shared_native_options() {
    let dir = tempfile::tempdir().unwrap();
    let options = dir.path().join("options.json");
    std::fs::write(
        &options,
        br#"{"transpose":"M2","breaksSmartSb":0.5,"scale":75}"#,
    )
    .unwrap();
    let score = root().join("test-fixtures/mei/query-ids.mei");
    let result = run(
        &[
            "convert".as_ref(),
            score.as_os_str(),
            "--options".as_ref(),
            options.as_os_str(),
            "--scale".as_ref(),
            "60".as_ref(),
            "--to".as_ref(),
            "midi-json".as_ref(),
            "-o".as_ref(),
            "-".as_ref(),
        ],
        None,
    );
    assert_eq!(result.status.code(), Some(0));
    assert_eq!(notes(&json(&result.stdout)), vec![(62, 0.0), (64, 0.5)]);
}
