//! Shared Toolkit configuration and score input policy.
use super::{Failure, FontArgs, Setup};
use serde_json::{Map, Value};
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use verovioxide::Toolkit;

pub(super) fn regular_file(path: &Path) -> Result<(), String> {
    let metadata =
        std::fs::metadata(path).map_err(|e| format!("inspect {}: {e}", path.display()))?;
    if !metadata.is_file() {
        return Err(format!("not a regular file: {}", path.display()));
    }
    Ok(())
}

pub(super) fn create_toolkit(resources: Option<&Path>) -> Result<Toolkit, String> {
    if let Some(path) = resources {
        if !path.is_dir() {
            return Err(format!(
                "resource directory does not exist: {}",
                path.display()
            ));
        }
        // The pinned native engine requires these faces at initialization.
        for file in [
            "Leipzig.woff2",
            "Leipzig_metadata.json",
            "Bravura.woff2",
            "Bravura_metadata.json",
            "Tinos-Regular.woff2",
        ] {
            regular_file(&path.join("fonts").join(file))?;
        }
        return Toolkit::with_resource_path(path)
            .map_err(|e| format!("initialize resources {}: {e}", path.display()));
    }
    #[cfg(feature = "bundled-data")]
    {
        Toolkit::new().map_err(|e| format!("initialize engine: {e}"))
    }
    #[cfg(not(feature = "bundled-data"))]
    {
        Err("bundled-data is disabled; supply --resources DIR".into())
    }
}

pub(super) fn register_fonts(
    toolkit: &mut Toolkit,
    fonts: &FontArgs,
) -> Result<Vec<(&'static str, String)>, String> {
    let mut names = Vec::new();
    if let Some(path) = &fonts.text_font {
        regular_file(path)?;
        let name = toolkit
            .register_text_font_file(path, "VvoxideText")
            .map_err(|e| format!("register text font: {e}"))?;
        names.push(("text", name));
    }
    if let (Some(path), Some(metadata)) = (&fonts.music_font, &fonts.smufl_metadata) {
        regular_file(path)?;
        regular_file(metadata)?;
        let name = toolkit
            .register_music_font_file(path, metadata, "VvoxideMusic")
            .map_err(|e| format!("register music font: {e}"))?;
        names.push(("music", name));
    }
    Ok(names)
}

pub(super) fn configure(
    toolkit: &mut Toolkit,
    setup: &Setup,
    from: Option<&str>,
    bundle: bool,
) -> Result<(Option<String>, Option<i32>), Failure> {
    let mut options = Map::new();
    if let Some(path) = &setup.options {
        regular_file(path)?;
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("read options {}: {e}", path.display()))?;
        let value: Value =
            serde_json::from_str(&text).map_err(|e| format!("invalid options JSON: {e}"))?;
        options = value
            .as_object()
            .cloned()
            .ok_or_else(|| "options must be a JSON object".to_owned())?;
    }
    let seed = if bundle {
        let seed = match options.remove("xmlIdSeed") {
            None => 1357,
            Some(value) => value
                .as_i64()
                .and_then(|n| i32::try_from(n).ok())
                .filter(|n| *n > 0)
                .ok_or_else(|| Failure::Usage("bundle requires a positive xmlIdSeed".into()))?,
        };
        Some(seed)
    } else {
        None
    };
    for (key, value) in [
        ("scale", setup.scale),
        ("pageWidth", setup.page_width),
        ("pageHeight", setup.page_height),
    ] {
        if let Some(value) = value {
            options.insert(key.into(), value.into());
        }
    }
    if setup.adjust_page_height {
        options.insert("adjustPageHeight".into(), true.into());
    }
    register_fonts(toolkit, &setup.fonts)?;
    if setup.fonts.text_font.is_some() {
        options.insert("fontText".into(), "VvoxideText".into());
    }
    if setup.fonts.music_font.is_some() {
        options.insert("font".into(), "VvoxideMusic".into());
    }
    let effective_from = from.map(str::to_owned).or_else(|| {
        options
            .get("inputFrom")
            .and_then(Value::as_str)
            .map(str::to_owned)
    });
    if !options.is_empty() {
        toolkit
            .set_options_json(&Value::Object(options).to_string())
            .map_err(|e| format!("set options: {e}"))?;
    }
    if let Some(format) = from {
        toolkit
            .set_input_from(format)
            .map_err(|e| Failure::Usage(format!("--from: {e}")))?;
    }
    if let Some(seed) = seed {
        toolkit
            .try_reset_xml_id_seed(seed)
            .map_err(|e| format!("set XML ID seed: {e}"))?;
    }
    Ok((effective_from, seed))
}

// Explicit native importers can assume their own syntax. Reject recognizable
// mismatches before invoking them, including inputFrom supplied in JSON.
fn check_explicit_input(format: Option<&str>, bytes: &[u8]) -> Result<(), String> {
    let Some(format) = format.filter(|f| *f != "auto") else {
        return Ok(());
    };
    let Ok(text) = std::str::from_utf8(bytes) else {
        // Native file loading also handles compressed and UTF-16 scores.
        return Ok(());
    };
    let text = text.trim_start_matches('\u{feff}').trim_start();
    let xml_format = matches!(
        format,
        "mei" | "mei-hum" | "mei-pb-serialized" | "musicxml" | "musicxml-hum" | "xml" | "cmme.xml"
    );
    if text.starts_with('<') {
        if !xml_format {
            return Err(format!("input is XML, incompatible with --from {format}"));
        }
        let document = roxmltree::Document::parse_with_options(
            text,
            roxmltree::ParsingOptions {
                allow_dtd: true,
                ..Default::default()
            },
        )
        .map_err(|e| format!("invalid XML input: {e}"))?;
        let root = document.root_element().tag_name().name();
        let compatible = match root {
            "mei" | "music" | "pages" => matches!(format, "mei" | "mei-hum"),
            "score-partwise" | "score-timewise" | "opus" => {
                matches!(format, "musicxml" | "musicxml-hum" | "xml")
            }
            "Piece" => format == "cmme.xml",
            "verovio-serialization" => format == "mei-pb-serialized",
            _ => true,
        };
        if !compatible {
            return Err(format!(
                "XML root <{root}> is incompatible with --from {format}"
            ));
        }
    } else if text.starts_with("X:") && xml_format {
        return Err(format!("input is ABC, incompatible with --from {format}"));
    }
    Ok(())
}

/// Owns the configured native score and the paths protected from output.
pub(super) struct Score {
    pub(super) toolkit: Toolkit,
    pub(super) inputs: Vec<PathBuf>,
    pub(super) requested_from: Option<String>,
    pub(super) seed: Option<i32>,
}

impl Score {
    pub(super) fn load(input: &Path, setup: &Setup, from: Option<&str>) -> Result<Self, Failure> {
        Self::load_inner(input, setup, from, false)
    }

    pub(super) fn load_bundle(
        input: &Path,
        setup: &Setup,
        from: Option<&str>,
    ) -> Result<Self, Failure> {
        Self::load_inner(input, setup, from, true)
    }

    fn load_inner(
        input: &Path,
        setup: &Setup,
        from: Option<&str>,
        bundle: bool,
    ) -> Result<Self, Failure> {
        let stdin = input == Path::new("-");
        if !stdin {
            regular_file(input)?;
        }
        let mut toolkit = create_toolkit(setup.resources.as_deref())?;
        let (from, seed) = configure(&mut toolkit, setup, from, bundle)?;
        if stdin {
            let mut data = String::new();
            io::stdin()
                .read_to_string(&mut data)
                .map_err(|e| format!("read UTF-8 stdin: {e}"))?;
            if data.trim().is_empty() {
                return Err("no score on stdin".to_owned().into());
            }
            check_explicit_input(from.as_deref(), data.as_bytes())?;
            toolkit
                .load_data(&data)
                .map_err(|e| format!("load stdin: {e}"))?;
        } else {
            if from.as_deref().is_some_and(|f| f != "auto") {
                let bytes =
                    std::fs::read(input).map_err(|e| format!("read {}: {e}", input.display()))?;
                check_explicit_input(from.as_deref(), &bytes)?;
            }
            toolkit
                .load_file(input)
                .map_err(|e| format!("load {}: {e}", input.display()))?;
        }
        if toolkit
            .try_page_count()
            .map_err(|e| format!("count pages: {e}"))?
            == 0
        {
            return Err("score has no pages".to_owned().into());
        }
        let mut inputs = Vec::new();
        if !stdin {
            inputs.push(input.to_owned());
        }
        inputs.extend(
            [
                &setup.options,
                &setup.fonts.text_font,
                &setup.fonts.music_font,
                &setup.fonts.smufl_metadata,
            ]
            .into_iter()
            .flatten()
            .cloned(),
        );
        Ok(Self {
            toolkit,
            inputs,
            requested_from: from,
            seed,
        })
    }

    pub(super) fn protected_paths(&self) -> Vec<&Path> {
        self.inputs.iter().map(PathBuf::as_path).collect()
    }
}
