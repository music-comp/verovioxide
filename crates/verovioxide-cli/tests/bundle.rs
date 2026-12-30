use midly::{MetaMessage, MidiMessage, Smf, Timing, TrackEventKind};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use verovioxide::{Svg, Toolkit};

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn run(input: &Path, output: &Path, extra: &[&str], stdin: Option<&[u8]>) -> Output {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_vvoxide"));
    cmd.arg("bundle")
        .arg(input)
        .arg("-o")
        .arg(output)
        .args(extra)
        .arg("--resources")
        .arg(root().join("verovio/data"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let mut child = cmd.spawn().unwrap();
    if let Some(bytes) = stdin {
        child.stdin.take().unwrap().write_all(bytes).unwrap();
    } else {
        drop(child.stdin.take());
    }
    child.wait_with_output().unwrap()
}

fn success(result: Output) {
    assert_eq!(
        result.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(result.stdout.is_empty());
}

fn tree(path: &Path) -> BTreeMap<String, Vec<u8>> {
    fs::read_dir(path)
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap();
            assert!(entry.file_type().unwrap().is_file());
            (
                entry.file_name().into_string().unwrap(),
                fs::read(entry.path()).unwrap(),
            )
        })
        .collect()
}

fn verify_inventory(path: &Path, count: usize) -> Value {
    let files = tree(path);
    let manifest: Value = serde_json::from_slice(&files["manifest.json"]).unwrap();
    assert_eq!(manifest["schema_version"], 1);
    assert_eq!(manifest["pages"].as_array().unwrap().len(), count);
    let mut names = BTreeSet::from(["manifest.json".to_owned()]);
    for (i, page) in manifest["pages"].as_array().unwrap().iter().enumerate() {
        assert_eq!(page["page"], i + 1);
        let name = page["path"].as_str().unwrap();
        assert_eq!(name, format!("page-{:03}.svg", i + 1));
        assert!(names.insert(name.to_owned()));
    }
    for key in ["midi", "timemap"] {
        assert!(names.insert(manifest[key].as_str().unwrap().to_owned()));
    }
    assert_eq!(names, files.keys().cloned().collect());
    manifest
}

struct MidiEvents {
    ppq: u32,
    attacks: Vec<(u32, u8)>,
    releases: Vec<(u32, u8)>,
    tempos: Vec<(u32, u32)>,
}

fn midi(bytes: &[u8]) -> MidiEvents {
    let smf = Smf::parse(bytes).unwrap();
    let Timing::Metrical(ppq) = smf.header.timing else {
        panic!("expected metrical MIDI")
    };
    let mut attacks = Vec::new();
    let mut releases = Vec::new();
    let mut tempos = Vec::new();
    for track in smf.tracks {
        let mut tick = 0;
        for event in track {
            tick += event.delta.as_int();
            match event.kind {
                TrackEventKind::Meta(MetaMessage::Tempo(t)) => tempos.push((tick, t.as_int())),
                TrackEventKind::Midi {
                    message: MidiMessage::NoteOn { key, vel },
                    ..
                } if vel.as_int() > 0 => attacks.push((tick, key.as_int())),
                TrackEventKind::Midi {
                    message: MidiMessage::NoteOff { key, .. } | MidiMessage::NoteOn { key, .. },
                    ..
                } => releases.push((tick, key.as_int())),
                _ => {}
            }
        }
    }
    MidiEvents {
        ppq: u32::from(ppq.as_int()),
        attacks,
        releases,
        tempos,
    }
}

#[test]
fn bundle_multipage_is_deterministic_and_resolves_performed_ids() {
    let temp = tempfile::tempdir().unwrap();
    let score = root().join("test-fixtures/mei/pagination.mei");
    let first = temp.path().join("first");
    let second = temp.path().join("second");
    let flags = ["--page-width", "600", "--page-height", "800"];
    success(run(&score, &first, &flags, None));
    success(run(&score, &second, &flags, None));
    assert_eq!(tree(&first), tree(&second));
    let manifest = verify_inventory(&first, 4);
    assert_eq!(manifest["xml_id_seed"], 1357);
    assert!(manifest["cli_version"].as_str().is_some());
    assert!(
        manifest["verovio_version"]
            .as_str()
            .unwrap()
            .starts_with("6.5.0")
    );
    let mut svg_ids = BTreeMap::new();
    let mut toolkit = Toolkit::with_resource_path(&root().join("verovio/data")).unwrap();
    toolkit
        .set_options_json(r#"{"pageWidth":600,"pageHeight":800}"#)
        .unwrap();
    toolkit.try_reset_xml_id_seed(1357).unwrap();
    toolkit.load_file(&score).unwrap();
    assert_eq!(toolkit.try_page_count().unwrap(), 4);
    for page in 1..=4 {
        let svg = fs::read_to_string(first.join(format!("page-{page:03}.svg"))).unwrap();
        let direct: String = toolkit.render(Svg::page(page)).unwrap();
        assert_eq!(svg, direct);
        let doc = roxmltree::Document::parse(&svg).unwrap();
        let root = doc.root_element();
        assert_eq!(root.tag_name().name(), "svg");
        assert!(root.attribute("viewBox").is_some() || root.attribute("width").is_some());
        for node in doc
            .descendants()
            .filter(|n| n.attribute("class") == Some("note"))
        {
            svg_ids.insert(node.attribute("id").unwrap().to_owned(), page);
        }
    }
    let timing: Value =
        serde_json::from_slice(&fs::read(first.join("timemap.json")).unwrap()).unwrap();
    assert_eq!(
        timing,
        serde_json::from_str::<Value>(&toolkit.render_to_timemap().unwrap()).unwrap()
    );
    for event in timing.as_array().unwrap() {
        for field in ["on", "off"] {
            if let Some(ids) = event[field].as_array() {
                for id in ids {
                    let mapping = &manifest["performed_ids"][id.as_str().unwrap()];
                    let notated = mapping["notated_id"].as_str().unwrap();
                    assert_eq!(
                        mapping["page"].as_u64(),
                        svg_ids.get(notated).copied().map(u64::from)
                    );
                }
            }
        }
    }
    assert_eq!(svg_ids.len(), 32);
    assert_eq!(manifest["performed_ids"].as_object().unwrap().len(), 32);
}

#[test]
fn bundle_repeat_and_generated_ids_align_with_native_midi() {
    let temp = tempfile::tempdir().unwrap();
    let score = root().join("test-fixtures/mei/timing-repeat.mei");
    let input = fs::read(&score).unwrap();
    let first = temp.path().join("first");
    let second = temp.path().join("second");
    let third = temp.path().join("third");
    let options = temp.path().join("options.json");
    fs::write(&options, br#"{"xmlIdSeed":42}"#).unwrap();
    let flags = ["--options", options.to_str().unwrap(), "--from", "mei"];
    success(run(&score, &first, &flags, None));
    success(run(Path::new("-"), &second, &flags, Some(&input)));
    success(run(&score, &third, &flags, None));
    assert_eq!(tree(&first), tree(&third));
    // File and stdin loading can have different native source metadata. Both
    // must nevertheless agree on generated IDs and the actual performance.
    let a = verify_inventory(&first, 1);
    let b = verify_inventory(&second, 1);
    assert_eq!(a["xml_id_seed"], 42);
    assert_eq!(a["performed_ids"], b["performed_ids"]);
    assert_eq!(a["performed_ids"]["target-rend2"]["notated_id"], "target");
    let timing: Value =
        serde_json::from_slice(&fs::read(first.join("timemap.json")).unwrap()).unwrap();
    assert_eq!(timing[3]["on"], serde_json::json!(["target-rend2"]));
    assert_eq!(timing[3]["tstamp"], 1500.0);
    assert_eq!(timing[3]["qstamp"], 3.0);
    let MidiEvents {
        ppq,
        attacks,
        releases,
        tempos,
    } = midi(&fs::read(first.join("score.mid")).unwrap());
    assert_eq!(tempos.first(), Some(&(0, 500_000)));
    assert_eq!(
        attacks,
        vec![(0, 60), (ppq, 62), (2 * ppq, 60), (3 * ppq, 62)]
    );
    assert_eq!(
        releases,
        vec![
            (ppq - 1, 60),
            (2 * ppq - 1, 62),
            (3 * ppq - 1, 60),
            (4 * ppq - 1, 62)
        ]
    );
    let svg = fs::read_to_string(first.join("page-001.svg")).unwrap();
    let doc = roxmltree::Document::parse(&svg).unwrap();
    for mapping in a["performed_ids"].as_object().unwrap().values() {
        let id = mapping["notated_id"].as_str().unwrap();
        assert!(
            doc.descendants()
                .any(|n| n.attribute("id") == Some(id) && n.attribute("class") == Some("note"))
        );
    }
}

#[test]
fn bundle_musicxml_preserves_sixteen_note_performance() {
    let temp = tempfile::tempdir().unwrap();
    let output = temp.path().join("bundle");
    success(run(
        &root().join("test-fixtures/musicxml/simple.musicxml"),
        &output,
        &[],
        None,
    ));
    let manifest = verify_inventory(&output, 1);
    assert_eq!(manifest["performed_ids"].as_object().unwrap().len(), 16);
    let MidiEvents {
        ppq,
        attacks,
        releases,
        tempos,
    } = midi(&fs::read(output.join("score.mid")).unwrap());
    let pitches = [
        60, 62, 64, 65, 67, 69, 71, 72, 72, 71, 69, 67, 65, 64, 62, 60,
    ];
    assert_eq!(tempos.first(), Some(&(0, 500_000)));
    assert_eq!(
        attacks,
        pitches
            .iter()
            .enumerate()
            .map(|(i, p)| (i as u32 * ppq, *p))
            .collect::<Vec<_>>()
    );
    assert_eq!(
        releases,
        pitches
            .iter()
            .enumerate()
            .map(|(i, p)| ((i as u32 + 1) * ppq - 1, *p))
            .collect::<Vec<_>>()
    );
}

#[test]
fn bundle_rejects_existing_and_invalid_destinations_without_changes() {
    let temp = tempfile::tempdir().unwrap();
    let score = root().join("test-fixtures/mei/query-ids.mei");
    let existing = temp.path().join("old");
    success(run(&score, &existing, &[], None));
    let old = tree(&existing);
    let empty = temp.path().join("empty");
    fs::create_dir(&empty).unwrap();
    let file = temp.path().join("file");
    fs::write(&file, b"sentinel").unwrap();
    for dest in [&existing, &empty, &file, Path::new("-")] {
        let result = run(&score, dest, &[], None);
        assert_ne!(result.status.code(), Some(0));
        assert!(result.stdout.is_empty());
    }
    assert_eq!(old, tree(&existing));
    assert_eq!(fs::read_dir(&empty).unwrap().count(), 0);
    assert_eq!(fs::read(&file).unwrap(), b"sentinel");
    #[cfg(unix)]
    {
        let link = temp.path().join("link");
        std::os::unix::fs::symlink(temp.path().join("missing"), &link).unwrap();
        assert_eq!(run(&score, &link, &[], None).status.code(), Some(1));
        assert!(
            fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink()
        );
    }
    let output = temp.path().join("new");
    let options = temp.path().join("options.json");
    fs::write(&options, br#"{"xmlIdSeed":0}"#).unwrap();
    let result = run(
        &score,
        &output,
        &["--options", options.to_str().unwrap()],
        None,
    );
    assert_eq!(result.status.code(), Some(2));
    assert!(!output.exists());
    for invalid in [r#"{"xmlIdSeed":-1}"#, r#"{"xmlIdSeed":"42"}"#, "[]", "{"] {
        fs::write(&options, invalid).unwrap();
        let result = run(
            &score,
            &output,
            &["--options", options.to_str().unwrap()],
            None,
        );
        assert_ne!(result.status.code(), Some(0));
        assert!(!output.exists());
    }
    let result = run(&score, &output, &["--force"], None);
    assert_eq!(result.status.code(), Some(2));
    assert!(!output.exists());
    let missing_font = temp.path().join("missing.woff2");
    let result = run(
        &score,
        &output,
        &["--text-font", missing_font.to_str().unwrap()],
        None,
    );
    assert_eq!(result.status.code(), Some(1));
    assert!(!output.exists());
    let result = Command::new(env!("CARGO_BIN_EXE_vvoxide"))
        .arg("bundle")
        .arg(&score)
        .arg("-o")
        .arg(&output)
        .arg("--resources")
        .arg(temp.path().join("missing-resources"))
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(1));
    assert!(result.stdout.is_empty());
    assert!(!output.exists());
    let result = run(&temp.path().join("missing.mei"), &output, &[], None);
    assert_eq!(result.status.code(), Some(1));
    assert!(!output.exists());
}
