//! File and stream orchestration for vvoxide engraving.

use clap::{Args, Parser, Subcommand, ValueEnum};
use serde_json::{Map, Value};
use std::ffi::{OsStr, OsString};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use verovioxide::{Svg, Toolkit};

mod output;
use output::Output;

#[derive(Parser, Debug)]
#[command(
    name = "vvoxide",
    about = "Render music notation with Verovio",
    disable_version_flag = true,
    arg_required_else_help = true
)]
struct Cli {
    /// Print the CLI and native engine versions
    #[arg(short = 'V', long)]
    version: bool,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand, Debug)]
enum Command {
    /// Render score pages to SVG or PNG
    Render(RenderArgs),
    /// Register and check fonts for this invocation
    Fonts {
        #[command(subcommand)]
        command: FontCommand,
    },
}

#[derive(Args, Debug)]
struct RenderArgs {
    /// Score file, or - for UTF-8 notation on stdin
    input: PathBuf,
    /// Output file, - for stdout, or a page pattern/prefix with --all-pages
    #[arg(short, long)]
    output: PathBuf,
    /// Native input format, for example mei, musicxml or abc
    #[arg(long)]
    from: Option<String>,
    /// Output format, required for stdout and ambiguous file names
    #[arg(long, value_enum)]
    to: Option<Format>,
    /// One-based page number
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..), conflicts_with = "all_pages")]
    page: Option<u32>,
    /// Render every page using {page} or a filename prefix
    #[arg(long)]
    all_pages: bool,
    /// Replace existing output files
    #[arg(long)]
    force: bool,
    #[command(flatten)]
    setup: Setup,
}

#[derive(Args, Debug)]
struct Setup {
    /// Verovio resource directory
    #[arg(long)]
    resources: Option<PathBuf>,
    /// Native options JSON object
    #[arg(long)]
    options: Option<PathBuf>,
    /// Native scale percentage
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
    scale: Option<u32>,
    /// Native page width
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
    page_width: Option<u32>,
    /// Native page height
    #[arg(long, value_parser = clap::value_parser!(u32).range(1..))]
    page_height: Option<u32>,
    /// Adjust page height to the content
    #[arg(long)]
    adjust_page_height: bool,
    #[command(flatten)]
    fonts: FontArgs,
}

#[derive(Args, Debug)]
struct FontArgs {
    /// Register a text font file for this invocation
    #[arg(long)]
    text_font: Option<PathBuf>,
    /// Register a music font file with its SMuFL metadata
    #[arg(long, requires = "smufl_metadata")]
    music_font: Option<PathBuf>,
    /// SMuFL metadata for --music-font
    #[arg(long, requires = "music_font")]
    smufl_metadata: Option<PathBuf>,
}

#[derive(Subcommand, Debug)]
enum FontCommand {
    /// Register the supplied fonts and print their returned family names
    Check {
        #[arg(long)]
        resources: Option<PathBuf>,
        #[command(flatten)]
        fonts: FontArgs,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
enum Format {
    /// Scalable vector graphics
    Svg,
    /// Portable network graphics
    #[value(hide = !cfg!(feature = "png"))]
    Png,
}

impl Format {
    fn extension(self) -> &'static str {
        match self {
            Self::Svg => "svg",
            Self::Png => "png",
        }
    }
}

enum Failure {
    Usage(String),
    Runtime(String),
}

impl From<String> for Failure {
    fn from(error: String) -> Self {
        Self::Runtime(error)
    }
}

/// Parse arguments and return the process status.
pub fn entry(args: impl IntoIterator<Item = OsString>) -> ExitCode {
    let cli = match Cli::try_parse_from(args) {
        Ok(cli) => cli,
        Err(error) => {
            let code = if error.use_stderr() { 2 } else { 0 };
            if let Err(print_error) = error.print() {
                eprintln!("vvoxide: {print_error}");
                return ExitCode::FAILURE;
            }
            return ExitCode::from(code);
        }
    };
    match execute(cli) {
        Ok(()) => ExitCode::SUCCESS,
        Err(Failure::Usage(error)) => {
            eprintln!("vvoxide: {error}");
            ExitCode::from(2)
        }
        Err(Failure::Runtime(error)) => {
            eprintln!("vvoxide: {error}");
            ExitCode::FAILURE
        }
    }
}

fn stdout_bytes(bytes: &[u8]) -> Result<(), String> {
    let mut stdout = io::stdout().lock();
    stdout
        .write_all(bytes)
        .and_then(|()| stdout.flush())
        .map_err(|e| format!("write stdout: {e}"))
}

fn execute(cli: Cli) -> Result<(), Failure> {
    if cli.version {
        let toolkit = Toolkit::without_resources().map_err(|e| e.to_string())?;
        let version = toolkit.try_version().map_err(|e| e.to_string())?;
        if version.is_empty() {
            return Err("native engine returned an empty version".to_owned().into());
        }
        stdout_bytes(
            format!(
                "vvoxide {} (Verovio {version})\n",
                env!("CARGO_PKG_VERSION")
            )
            .as_bytes(),
        )?;
        return Ok(());
    }
    match cli.command {
        Some(Command::Render(args)) => render(args),
        Some(Command::Fonts {
            command: FontCommand::Check { resources, fonts },
        }) => {
            if fonts.text_font.is_none() && fonts.music_font.is_none() {
                return Err(Failure::Usage("fonts check requires a font file".into()));
            }
            let mut toolkit = create_toolkit(resources.as_deref())?;
            let names = register_fonts(&mut toolkit, &fonts)?;
            for (kind, name) in names {
                stdout_bytes(format!("{kind}: {name}\n").as_bytes())?;
            }
            Ok(())
        }
        None => Err(Failure::Usage("a command is required".into())),
    }
}

fn regular_file(path: &Path) -> Result<(), String> {
    let metadata =
        std::fs::metadata(path).map_err(|e| format!("inspect {}: {e}", path.display()))?;
    if !metadata.is_file() {
        return Err(format!("not a regular file: {}", path.display()));
    }
    Ok(())
}

fn create_toolkit(resources: Option<&Path>) -> Result<Toolkit, String> {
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

fn register_fonts(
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

fn configure(
    toolkit: &mut Toolkit,
    setup: &Setup,
    from: Option<&str>,
) -> Result<Option<String>, Failure> {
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
    Ok(effective_from)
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

fn output_format(path: &Path, explicit: Option<Format>) -> Result<Format, Failure> {
    let suffix = path.extension().and_then(OsStr::to_str);
    let inferred = match suffix {
        Some(s) if s.eq_ignore_ascii_case("svg") => Some(Format::Svg),
        Some(s) if s.eq_ignore_ascii_case("png") => Some(Format::Png),
        _ => None,
    };
    if let (Some(a), Some(b)) = (inferred, explicit) {
        if a != b {
            return Err(Failure::Usage("--to conflicts with output suffix".into()));
        }
    }
    if path == Path::new("-") && explicit.is_none() {
        return Err(Failure::Usage(
            "stdout requires --to svg or --to png".into(),
        ));
    }
    let format = match (explicit, inferred, suffix) {
        (Some(format), _, _) | (None, Some(format), _) => format,
        (None, None, None) => Format::Svg,
        _ => {
            return Err(Failure::Usage(
                "unknown output suffix; supply --to svg or --to png".into(),
            ));
        }
    };
    if format == Format::Png && !cfg!(feature = "png") {
        return Err("PNG support is disabled in this build".to_owned().into());
    }
    Ok(format)
}

fn page_path(pattern: &Path, page: u32, format: Format) -> Result<PathBuf, Failure> {
    let name = pattern
        .file_name()
        .ok_or_else(|| Failure::Usage("book output needs a filename".into()))?;
    if let Some(name) = name.to_str() {
        let count = name.matches("{page}").count();
        if count > 1 {
            return Err(Failure::Usage("use one {page} token".into()));
        }
        if count == 1 {
            return Ok(pattern.with_file_name(name.replace("{page}", &format!("{page:03}"))));
        }
    }
    let stem = pattern.file_stem().unwrap_or(name);
    let mut name = stem.to_os_string();
    name.push(format!("-{page:03}.{}", format.extension()));
    Ok(pattern.with_file_name(name))
}

fn render_page(toolkit: &Toolkit, page: u32, format: Format) -> Result<Vec<u8>, String> {
    match format {
        Format::Svg => toolkit
            .render(Svg::page(page))
            .map(String::into_bytes)
            .map_err(|e| format!("render page {page}: {e}")),
        Format::Png => {
            #[cfg(feature = "png")]
            {
                toolkit
                    .render(verovioxide::Png::page(page))
                    .map_err(|e| format!("render PNG page {page}: {e}"))
            }
            #[cfg(not(feature = "png"))]
            {
                Err("PNG support is disabled in this build".into())
            }
        }
    }
}

fn render(args: RenderArgs) -> Result<(), Failure> {
    let stdin = args.input == Path::new("-");
    let stdout = args.output == Path::new("-");
    if args.all_pages && stdout {
        return Err(Failure::Usage(
            "multiple pages cannot be written to stdout".into(),
        ));
    }
    let format = output_format(&args.output, args.to)?;
    if !stdin {
        regular_file(&args.input)?;
    }
    let mut toolkit = create_toolkit(args.setup.resources.as_deref())?;
    let from = configure(&mut toolkit, &args.setup, args.from.as_deref())?;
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
            let bytes = std::fs::read(&args.input)
                .map_err(|e| format!("read {}: {e}", args.input.display()))?;
            check_explicit_input(from.as_deref(), &bytes)?;
        }
        toolkit
            .load_file(&args.input)
            .map_err(|e| format!("load {}: {e}", args.input.display()))?;
    }
    let count = toolkit
        .try_page_count()
        .map_err(|e| format!("count pages: {e}"))?;
    let page = args.page.unwrap_or(1);
    if count == 0 || page > count {
        return Err(format!("page {page} is outside the score's {count} pages").into());
    }
    if stdout {
        stdout_bytes(&render_page(&toolkit, page, format)?)?;
        return Ok(());
    }
    let mut inputs = Vec::new();
    if !stdin {
        inputs.push(args.input.as_path());
    }
    for path in [
        &args.setup.options,
        &args.setup.fonts.text_font,
        &args.setup.fonts.music_font,
        &args.setup.fonts.smufl_metadata,
    ]
    .into_iter()
    .flatten()
    {
        inputs.push(path.as_path());
    }
    if !args.all_pages {
        let output = Output::prepare(&inputs, &args.output, args.force)?;
        output.write(&render_page(&toolkit, page, format)?)?;
        return Ok(());
    }
    let mut paths = Vec::new();
    let mut outputs = Vec::new();
    for page in 1..=count {
        let path = page_path(&args.output, page, format)?;
        let output = Output::prepare(&inputs, &path, args.force)?;
        for previous in &paths {
            let previous: &PathBuf = previous;
            let same = if path.exists() && previous.exists() {
                same_file::is_same_file(&path, previous)
                    .map_err(|e| format!("compare outputs: {e}"))?
            } else {
                let parent = |p: &Path| -> Result<PathBuf, String> {
                    let parent = p
                        .parent()
                        .filter(|p| !p.as_os_str().is_empty())
                        .unwrap_or(Path::new("."));
                    Ok(std::fs::canonicalize(parent)
                        .map_err(|e| format!("resolve output directory: {e}"))?
                        .join(
                            p.file_name()
                                .ok_or_else(|| "output needs a filename".to_owned())?,
                        ))
                };
                parent(&path)? == parent(previous)?
            };
            if same {
                return Err("duplicate book output path".to_owned().into());
            }
        }
        outputs.push(output);
        paths.push(path);
    }
    for (index, output) in outputs.into_iter().enumerate() {
        let bytes = render_page(&toolkit, index as u32 + 1, format)
            .map_err(|e| format!("after {index} written pages: {e}"))?;
        output
            .write(&bytes)
            .map_err(|e| format!("after {index} written pages: {e}"))?;
    }
    Ok(())
}

#[cfg(all(test, feature = "bundled-data"))]
mod tests {
    use super::*;

    #[test]
    fn configured_options_reach_native_before_loading() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("options.json");
        std::fs::write(&path, br#"{"breaksSmartSb":0.5,"scale":75}"#).unwrap();
        let cli = Cli::try_parse_from([
            OsStr::new("vvoxide"),
            OsStr::new("render"),
            OsStr::new("score"),
            OsStr::new("-o"),
            OsStr::new("out.svg"),
            OsStr::new("--options"),
            path.as_os_str(),
            OsStr::new("--scale"),
            OsStr::new("60"),
            OsStr::new("--page-width"),
            OsStr::new("2100"),
            OsStr::new("--page-height"),
            OsStr::new("2970"),
            OsStr::new("--adjust-page-height"),
        ])
        .unwrap();
        let Some(Command::Render(args)) = cli.command else {
            panic!("expected render")
        };
        let mut toolkit = Toolkit::new().unwrap();
        assert!(configure(&mut toolkit, &args.setup, None).is_ok());
        let actual: Value = serde_json::from_str(&toolkit.try_get_options().unwrap()).unwrap();
        assert_eq!(actual["breaksSmartSb"], 0.5);
        assert_eq!(actual["scale"], 60);
        assert_eq!(actual["pageWidth"], 2100);
        assert_eq!(actual["pageHeight"], 2970);
        assert_eq!(actual["adjustPageHeight"], true);
    }
}
