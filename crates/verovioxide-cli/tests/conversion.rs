use midly::{MetaMessage, MidiMessage, Smf, Timing, TrackEventKind};
use serde_json::Value;
use std::ffi::OsStr;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Output, Stdio};

mod support;
use support::{extracted_resources, fixture};

fn run(args: &[&OsStr], input: Option<&[u8]>) -> Output {
    let cwd = tempfile::tempdir().unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_vvoxide"))
        .current_dir(cwd.path())
        .args(args)
        .arg("--resources")
        .arg(extracted_resources())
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
    let score = fixture("mei/query-ids.mei");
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
    let xml = std::fs::read(fixture("musicxml/simple.musicxml")).unwrap();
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
    let score = fixture("musicxml/simple.musicxml");
    let bytes = convert(&score, "midi");
    let mut toolkit = verovioxide::Toolkit::with_resource_path(&extracted_resources()).unwrap();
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
    let score = fixture("mei/query-ids.mei");
    let mut toolkit = verovioxide::Toolkit::with_resource_path(&extracted_resources()).unwrap();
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
    let repeat = fixture("mei/timing-repeat.mei");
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
    let score = fixture("mei/query-ids.mei");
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
    let missing_clef = dir.path().join("missing-clef.mei");
    let score_text = std::fs::read_to_string(&score).unwrap();
    let without_clef = score_text.replace(r#" clef.shape="G" clef.line="2""#, "");
    assert_ne!(score_text, without_clef);
    std::fs::write(&missing_clef, without_clef).unwrap();
    let pae = dir.path().join("score.pae");
    std::fs::write(&pae, b"sentinel").unwrap();
    let result = run(
        &[
            "convert".as_ref(),
            missing_clef.as_os_str(),
            "-o".as_ref(),
            pae.as_os_str(),
            "--force".as_ref(),
        ],
        None,
    );
    assert_eq!(result.status.code(), Some(1));
    assert!(!result.stderr.is_empty());
    assert_eq!(std::fs::read(pae).unwrap(), b"sentinel");
    let exported = convert(&score, "pae");
    assert!(
        std::str::from_utf8(&exported)
            .unwrap()
            .contains("@clef:G-2")
    );
    let reloaded = run(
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
        Some(&exported),
    );
    assert_eq!(reloaded.status.code(), Some(0), "{:?}", reloaded.stderr);
    assert_eq!(notes(&json(&reloaded.stdout)), vec![(60, 0.0), (62, 0.5)]);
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
        .arg(fixture("mei/query-ids.mei"))
        .arg("--resources")
        .arg(extracted_resources())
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
    let mei = std::fs::read(fixture("mei/query-ids.mei")).unwrap();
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
    let score = fixture("mei/query-ids.mei");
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

#[test]
fn humdrum_stream_and_score_definition_tempo_survive() {
    let score = fixture("mei/query-ids.mei");
    let text = std::fs::read_to_string(score).unwrap();
    let text = text
        .replace("<tempo tstamp=\"1\" midi.bpm=\"120\">Allegro</tempo>", "")
        .replace("<scoreDef ", "<scoreDef mm=\"100\" ");
    let dir = tempfile::tempdir().unwrap();
    let score = dir.path().join("tempo.mei");
    let file = dir.path().join("tempo.krn");
    std::fs::write(&score, text).unwrap();
    let hum = convert(&score, "humdrum");
    assert!(std::str::from_utf8(&hum).unwrap().contains("*MM100"));
    let written = run(
        &[
            "convert".as_ref(),
            score.as_os_str(),
            "-o".as_ref(),
            file.as_os_str(),
        ],
        None,
    );
    assert_eq!(written.status.code(), Some(0), "{:?}", written.stderr);
    assert!(written.stdout.is_empty());
    assert_eq!(std::fs::read(&file).unwrap(), hum);
    let midi = convert(&file, "midi");
    let smf = Smf::parse(&midi).unwrap();
    let mut tempos = Vec::new();
    for track in smf.tracks {
        for event in track {
            if let TrackEventKind::Meta(MetaMessage::Tempo(t)) = event.kind {
                tempos.push(t.as_int());
            }
        }
    }
    assert!(tempos.contains(&600_000), "{tempos:?}");
    let result = run(
        &[
            "convert".as_ref(),
            file.as_os_str(),
            "--to".as_ref(),
            "midi-json".as_ref(),
            "-o".as_ref(),
            "-".as_ref(),
        ],
        None,
    );
    assert_eq!(result.status.code(), Some(0), "{:?}", result.stderr);
    assert_eq!(notes(&json(&result.stdout)), vec![(60, 0.0), (62, 0.6)]);
}

/// Read native SMF events with midly, integrating the tempo map in seconds.
fn performed_notes(bytes: &[u8]) -> Vec<(u8, f64, f64)> {
    use std::collections::{BTreeMap, VecDeque};
    let smf = Smf::parse(bytes).unwrap();
    let Timing::Metrical(ppq) = smf.header.timing else {
        panic!("metrical MIDI required")
    };
    let mut events = Vec::new();
    for track in smf.tracks {
        let mut tick = 0u32;
        for event in track {
            tick += event.delta.as_int();
            events.push((tick, event.kind));
        }
    }
    events.sort_by_key(|event| event.0);
    let mut tempo = 500_000u32;
    let mut previous = 0;
    let mut seconds = 0.0;
    let mut active: BTreeMap<(u8, u8), VecDeque<f64>> = BTreeMap::new();
    let mut notes = Vec::new();
    for (tick, event) in events {
        seconds +=
            f64::from(tick - previous) * f64::from(tempo) / f64::from(ppq.as_int()) / 1_000_000.0;
        previous = tick;
        match event {
            TrackEventKind::Meta(MetaMessage::Tempo(value)) => tempo = value.as_int(),
            TrackEventKind::Midi {
                channel,
                message: MidiMessage::NoteOn { key, vel },
            } if vel.as_int() > 0 => {
                active
                    .entry((channel.as_int(), key.as_int()))
                    .or_default()
                    .push_back(seconds);
            }
            TrackEventKind::Midi {
                channel,
                message: MidiMessage::NoteOff { key, .. },
            }
            | TrackEventKind::Midi {
                channel,
                message: MidiMessage::NoteOn { key, .. },
            } => {
                let onset = active
                    .get_mut(&(channel.as_int(), key.as_int()))
                    .and_then(VecDeque::pop_front)
                    .expect("note-off without note-on");
                notes.push((key.as_int(), onset, seconds));
            }
            _ => {}
        }
    }
    assert!(active.values().all(VecDeque::is_empty), "unreleased notes");
    notes.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
    notes
}

fn successful(result: Output) -> Vec<u8> {
    if !result.stderr.is_empty() {
        eprint!("{}", String::from_utf8_lossy(&result.stderr));
    }
    assert_eq!(result.status.code(), Some(0), "{:?}", result.stderr);
    result.stdout
}

fn controlled(input: &Path, format: &str, options: &Path, output: &OsStr) -> Vec<u8> {
    successful(run(
        &[
            "convert".as_ref(),
            input.as_os_str(),
            "--to".as_ref(),
            format.as_ref(),
            "--options".as_ref(),
            options.as_os_str(),
            "-o".as_ref(),
            output,
        ],
        None,
    ))
}

#[test]
fn humdrum_five_scores_preserve_performance_and_streams() {
    let dir = tempfile::tempdir().unwrap();
    let options = dir.path().join("options.json");
    std::fs::write(&options, br#"{"xmlIdChecksum":true}"#).unwrap();
    let scores = [
        ("mei/query-ids.mei", 2),
        ("mei/simple.mei", 16),
        ("musicxml/simple.musicxml", 16),
        ("mei/pagination.mei", 32),
        ("abc/twinkle.abc", 84),
    ];
    let mut total = 0;
    for (name, count) in scores {
        let input = fixture(name);
        let file = dir.path().join("score.krn");
        let file_stdout = controlled(&input, "humdrum", &options, file.as_os_str());
        assert!(file_stdout.is_empty(), "{name}: file mode wrote stdout");
        let payload = std::fs::read(&file).unwrap();
        let stdout = controlled(&input, "humdrum", &options, "-".as_ref());
        assert!(!payload.is_empty() && std::str::from_utf8(&payload).unwrap().contains("**kern"));
        assert!(!payload.windows(4).any(|w| w == b".ZZZ"));
        assert_eq!(stdout, payload, "{name}: stream differs from file");
        let svg = successful(run(
            &[
                "render".as_ref(),
                file.as_os_str(),
                "--to".as_ref(),
                "svg".as_ref(),
                "--options".as_ref(),
                options.as_os_str(),
                "-o".as_ref(),
                "-".as_ref(),
            ],
            None,
        ));
        let document = roxmltree::Document::parse(std::str::from_utf8(&svg).unwrap()).unwrap();
        assert!(document.root_element().has_tag_name("svg"), "{name}");
        assert!(
            document
                .descendants()
                .any(|n| n.attribute("class") == Some("note")),
            "{name}"
        );
        let original = performed_notes(&controlled(&input, "midi", &options, "-".as_ref()));
        let reloaded = performed_notes(&controlled(&file, "midi", &options, "-".as_ref()));
        assert_eq!(original.len(), count, "{name}");
        assert_eq!(reloaded.len(), count, "{name}");
        for (a, b) in original.iter().zip(&reloaded) {
            assert_eq!(a.0, b.0, "{name}: pitch {a:?} vs {b:?}");
            assert!(
                (a.1 - b.1).abs() < 0.00001 && (a.2 - b.2).abs() < 0.00001,
                "{name}: timing {a:?} vs {b:?}"
            );
        }
        match name {
            "mei/query-ids.mei" => {
                assert_eq!(original[0].0, 60);
                assert_eq!(original[1].0, 62);
                assert!(original[0].1.abs() < 1e-9 && (original[1].1 - 0.5).abs() < 1e-9);
            }
            "mei/simple.mei" | "musicxml/simple.musicxml" => {
                let pitches: Vec<_> = original.iter().map(|n| n.0).collect();
                assert_eq!(
                    pitches,
                    [
                        60, 62, 64, 65, 67, 69, 71, 72, 72, 71, 69, 67, 65, 64, 62, 60
                    ]
                );
            }
            "abc/twinkle.abc" => {
                assert_eq!(original[0].0, 60);
                assert_eq!(original[0].1, 0.0);
                assert!((original[1].1 - 0.6).abs() < 1e-9);
            }
            _ => {}
        }
        total += count;
        std::fs::remove_file(file).unwrap();
    }
    assert_eq!(total, 150);
}

#[test]
fn musicxml_pae_file_stream_and_reload_preserve_supported_notes() {
    let dir = tempfile::tempdir().unwrap();
    let score = fixture("musicxml/simple.musicxml");
    let output = dir.path().join("score.pae");
    let options = dir.path().join("options.json");
    std::fs::write(&options, br#"{"xmlIdChecksum":true}"#).unwrap();
    assert!(controlled(&score, "pae", &options, output.as_os_str()).is_empty());
    let pae = std::fs::read(&output).unwrap();
    assert!(std::str::from_utf8(&pae).unwrap().contains("@clef:G-2"));
    assert_eq!(controlled(&score, "pae", &options, "-".as_ref()), pae);
    let xml = std::fs::read(score).unwrap();
    let piped = successful(run(
        &[
            "convert".as_ref(),
            "-".as_ref(),
            "--from".as_ref(),
            "musicxml".as_ref(),
            "--to".as_ref(),
            "pae".as_ref(),
            "-o".as_ref(),
            "-".as_ref(),
            "--options".as_ref(),
            options.as_os_str(),
        ],
        Some(&xml),
    ));
    assert_eq!(piped, pae);
    let rendered = successful(run(
        &[
            "render".as_ref(),
            "-".as_ref(),
            "--from".as_ref(),
            "pae".as_ref(),
            "--to".as_ref(),
            "svg".as_ref(),
            "-o".as_ref(),
            "-".as_ref(),
            "--options".as_ref(),
            options.as_os_str(),
        ],
        Some(&pae),
    ));
    let svg = roxmltree::Document::parse(std::str::from_utf8(&rendered).unwrap()).unwrap();
    assert_eq!(
        svg.descendants()
            .filter(|n| n.attribute("class") == Some("note"))
            .count(),
        16
    );
    let midi = successful(run(
        &[
            "convert".as_ref(),
            "-".as_ref(),
            "--from".as_ref(),
            "pae".as_ref(),
            "--to".as_ref(),
            "midi".as_ref(),
            "-o".as_ref(),
            "-".as_ref(),
            "--options".as_ref(),
            options.as_os_str(),
        ],
        Some(&pae),
    ));
    let actual = performed_notes(&midi);
    let expected = performed_notes(&controlled(
        &fixture("musicxml/simple.musicxml"),
        "midi",
        &options,
        "-".as_ref(),
    ));
    assert_eq!(actual.len(), 16);
    assert_eq!(actual.len(), expected.len());
    for (a, b) in actual.iter().zip(expected) {
        assert_eq!(a.0, b.0);
        assert!(
            (a.1 - b.1).abs() < 1e-5 && (a.2 - b.2).abs() < 1e-5,
            "{a:?} vs {b:?}"
        );
    }
}

#[test]
fn musicxml_hum_import_file_and_stream_preserve_performance() {
    let dir = tempfile::tempdir().unwrap();
    let options = dir.path().join("options.json");
    std::fs::write(
        &options,
        br#"{"inputFrom":"musicxml-hum","xmlIdChecksum":true}"#,
    )
    .unwrap();
    let score = fixture("musicxml/simple.musicxml");
    let input = std::fs::read(&score).unwrap();
    let output = dir.path().join("score.mid");
    let file = successful(run(
        &[
            "convert".as_ref(),
            score.as_os_str(),
            "--options".as_ref(),
            options.as_os_str(),
            "--to".as_ref(),
            "midi".as_ref(),
            "-o".as_ref(),
            output.as_os_str(),
        ],
        None,
    ));
    assert!(file.is_empty());
    let file = std::fs::read(output).unwrap();
    let stream = successful(run(
        &[
            "convert".as_ref(),
            "-".as_ref(),
            "--from".as_ref(),
            "musicxml-hum".as_ref(),
            "--to".as_ref(),
            "midi".as_ref(),
            "-o".as_ref(),
            "-".as_ref(),
            "--options".as_ref(),
            options.as_os_str(),
        ],
        Some(&input),
    ));
    assert_eq!(file, stream);
    let actual = performed_notes(&stream);
    let direct = performed_notes(&controlled(
        &score,
        "midi",
        &{
            let path = dir.path().join("direct.json");
            std::fs::write(&path, br#"{"inputFrom":"musicxml","xmlIdChecksum":true}"#).unwrap();
            path
        },
        "-".as_ref(),
    ));
    let pitches = [
        60, 62, 64, 65, 67, 69, 71, 72, 72, 71, 69, 67, 65, 64, 62, 60,
    ];
    assert_eq!(actual.len(), pitches.len());
    assert_eq!(direct.len(), pitches.len());
    for (index, ((pitch, on, off), reference)) in actual.iter().zip(direct).enumerate() {
        assert_eq!(*pitch, pitches[index]);
        assert!((*on - index as f64 * 0.5).abs() < 1e-6);
        assert!((*off - (*on + 0.5 * 119.0 / 120.0)).abs() < 1e-6);
        assert_eq!((*pitch, *on, *off), reference);
    }
    let svg = successful(run(
        &[
            "render".as_ref(),
            "-".as_ref(),
            "--from".as_ref(),
            "musicxml-hum".as_ref(),
            "--to".as_ref(),
            "svg".as_ref(),
            "-o".as_ref(),
            "-".as_ref(),
            "--options".as_ref(),
            options.as_os_str(),
        ],
        Some(&input),
    ));
    let svg = roxmltree::Document::parse(std::str::from_utf8(&svg).unwrap()).unwrap();
    assert_eq!(
        svg.descendants()
            .filter(|n| n.attribute("class") == Some("note"))
            .count(),
        16
    );
}
