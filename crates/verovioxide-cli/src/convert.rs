//! Native score exports to checked files or raw stdout.
use super::output::Output;
use super::score::Score;
use super::{Failure, Setup, stdout_bytes};
use clap::{Args, ValueEnum};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use verovioxide::Toolkit;

#[derive(Args, Debug)]
pub(super) struct ConvertArgs {
    /// Score file, or - for UTF-8 notation on stdin
    input: PathBuf,
    /// Output file, or - for stdout
    #[arg(short, long)]
    output: PathBuf,
    /// Native export format, required for stdout and JSON
    #[arg(long, value_enum)]
    to: Option<Export>,
    /// Native input format, for example mei, musicxml or abc
    #[arg(long)]
    from: Option<String>,
    /// Replace an existing output file
    #[arg(long)]
    force: bool,
    #[command(flatten)]
    setup: Setup,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
enum Export {
    Mei,
    #[value(alias = "xml")]
    Musicxml,
    #[value(alias = "hum", alias = "krn")]
    Humdrum,
    Pae,
    #[value(alias = "mid")]
    Midi,
    Timemap,
    MidiJson,
    ExpansionMap,
}

impl Export {
    fn bytes(self, toolkit: &Toolkit) -> Result<Vec<u8>, String> {
        let result = match self {
            Self::Mei => toolkit.get_mei().map(String::into_bytes),
            Self::Musicxml => toolkit.export_to_musicxml().map(String::into_bytes),
            Self::Humdrum => toolkit.get_humdrum().map(String::into_bytes),
            Self::Pae => toolkit.render_to_pae().map(String::into_bytes),
            Self::Midi => toolkit.render_to_midi_bytes(),
            Self::Timemap => toolkit.render_to_timemap().map(String::into_bytes),
            Self::MidiJson => toolkit.render_to_midi_json().map(String::into_bytes),
            Self::ExpansionMap => toolkit.render_to_expansion_map().map(String::into_bytes),
        }
        .map_err(|e| format!("export {self:?}: {e}"))?;
        if result.iter().all(u8::is_ascii_whitespace) {
            return Err(format!("native {self:?} export is empty"));
        }
        if self == Self::Pae {
            let clef = result.split(|b| *b == b'\n').any(|line| {
                line.strip_prefix(b"@clef:")
                    .is_some_and(|value| value.len() >= 3 && value[2].is_ascii_digit())
            });
            if result
                .iter()
                .any(|b| b.is_ascii_control() && !b"\n\r\t".contains(b))
                || !clef
            {
                return Err("native PAE export contains invalid control bytes or clef".into());
            }
        }
        Ok(result)
    }
}

fn format(path: &Path, explicit: Option<Export>) -> Result<Export, Failure> {
    if path == Path::new("-") {
        return explicit.ok_or_else(|| Failure::Usage("stdout requires --to FORMAT".into()));
    }
    let suffix = path
        .extension()
        .and_then(OsStr::to_str)
        .map(str::to_ascii_lowercase);
    let inferred = match suffix.as_deref() {
        Some("mei") => Some(Export::Mei),
        Some("musicxml" | "xml") => Some(Export::Musicxml),
        Some("hum" | "krn") => Some(Export::Humdrum),
        Some("pae") => Some(Export::Pae),
        Some("mid" | "midi") => Some(Export::Midi),
        _ => None,
    };
    let json = matches!(
        explicit,
        Some(Export::Timemap | Export::MidiJson | Export::ExpansionMap)
    );
    if let (Some(a), Some(b)) = (inferred, explicit) {
        if a != b {
            return Err(Failure::Usage("--to conflicts with output suffix".into()));
        }
    }
    if matches!(suffix.as_deref(), Some("json")) && !json {
        return Err(Failure::Usage(
            ".json requires --to timemap, midi-json or expansion-map".into(),
        ));
    }
    if matches!(suffix.as_deref(), Some("svg" | "png")) {
        return Err(Failure::Usage("use render for SVG or PNG output".into()));
    }
    explicit
        .or(inferred)
        .ok_or_else(|| Failure::Usage("supply --to FORMAT for this output".into()))
}

pub(super) fn convert(args: ConvertArgs) -> Result<(), Failure> {
    let format = format(&args.output, args.to)?;
    let score = Score::load(&args.input, &args.setup, args.from.as_deref())?;
    if args.output == Path::new("-") {
        stdout_bytes(&format.bytes(&score.toolkit)?)?;
    } else {
        let output = Output::prepare(&score.protected_paths(), &args.output, args.force)?;
        output.write(&format.bytes(&score.toolkit)?)?;
    }
    Ok(())
}
