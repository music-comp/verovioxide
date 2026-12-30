//! File and stream orchestration for vvoxide.

use clap::{Args, Parser, Subcommand, ValueEnum};

use std::ffi::OsString;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode;
use verovioxide::Toolkit;

mod bundle;
mod convert;
mod output;
mod render;
mod reviewer;
mod score;
use score::{create_toolkit, register_fonts};

#[derive(Parser, Debug)]
#[command(
    name = "vvoxide",
    about = "Work with music notation using Verovio",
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
    /// Convert a score using native notation, MIDI or JSON exports
    Convert(convert::ConvertArgs),
    /// Publish a deterministic local score artifact bundle
    Bundle(bundle::BundleArgs),
    /// Load and render the first page to check a score
    Check(reviewer::ScoreReportArgs),
    /// Report engine and score information
    Inspect(reviewer::ScoreReportArgs),
    /// Query score elements and timing
    Query {
        #[command(subcommand)]
        command: reviewer::QueryCommand,
    },
    /// Show Verovio option reference, defaults or schema for --options
    Options(reviewer::OptionsArgs),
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
        Some(Command::Render(args)) => render::render(args),
        Some(Command::Convert(args)) => convert::convert(args),
        Some(Command::Bundle(args)) => bundle::bundle(args),
        Some(Command::Check(args)) => reviewer::check(args),
        Some(Command::Inspect(args)) => reviewer::inspect(args),
        Some(Command::Query { command }) => reviewer::query(command),
        Some(Command::Options(args)) => reviewer::options(args),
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

#[cfg(all(test, feature = "bundled-data"))]
mod tests {
    use super::*;
    use serde_json::Value;
    use std::ffi::OsStr;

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
        assert!(score::configure(&mut toolkit, &args.setup, None, false).is_ok());
        let actual: Value = serde_json::from_str(&toolkit.try_get_options().unwrap()).unwrap();
        assert_eq!(actual["breaksSmartSb"], 0.5);
        assert_eq!(actual["scale"], 60);
        assert_eq!(actual["pageWidth"], 2100);
        assert_eq!(actual["pageHeight"], 2970);
        assert_eq!(actual["adjustPageHeight"], true);
    }
}
