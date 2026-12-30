//! File-oriented command-line orchestration for vvoxide.

use clap::builder::{OsStringValueParser, TypedValueParser};
use clap::{Parser, Subcommand};
use std::ffi::OsString;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use verovioxide::{Svg, Toolkit};

mod output;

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
    /// Render one score page to an SVG file
    Render {
        /// MusicXML or MEI input file
        #[arg(value_parser = file_path_parser())]
        input: PathBuf,
        /// SVG output file
        #[arg(short, long, value_parser = file_path_parser())]
        output: PathBuf,
        /// One-based page number
        #[arg(long, default_value = "1", value_parser = clap::value_parser!(u32).range(1..))]
        page: u32,
        /// Replace an existing output file
        #[arg(long)]
        force: bool,
    },
}

fn file_path_parser() -> impl TypedValueParser<Value = PathBuf> {
    OsStringValueParser::new().try_map(|value: OsString| {
        if value == "-" {
            Err("stdin and stdout are not supported by this command yet".to_owned())
        } else {
            Ok(PathBuf::from(value))
        }
    })
}

/// Parse arguments and run the requested command, returning the process status.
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
        Ok(Some(message)) => {
            let mut stdout = io::stdout().lock();
            match writeln!(stdout, "{message}").and_then(|()| stdout.flush()) {
                Ok(()) => ExitCode::SUCCESS,
                Err(error) => {
                    eprintln!("vvoxide: write stdout: {error}");
                    ExitCode::FAILURE
                }
            }
        }
        Ok(None) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("vvoxide: {error}");
            ExitCode::FAILURE
        }
    }
}

fn execute(cli: Cli) -> Result<Option<String>, String> {
    if cli.version {
        let toolkit = Toolkit::without_resources().map_err(|e| e.to_string())?;
        let version = toolkit.try_version().map_err(|e| e.to_string())?;
        if version.is_empty() {
            return Err("native engine returned an empty version".into());
        }
        return Ok(Some(format!(
            "vvoxide {} (Verovio {version})",
            env!("CARGO_PKG_VERSION")
        )));
    }
    let Some(Command::Render {
        input,
        output,
        page,
        force,
    }) = cli.command
    else {
        return Err("a command is required".into());
    };
    render(&input, &output, page, force)?;
    Ok(None)
}

fn extension_is(path: &Path, extensions: &[&str]) -> bool {
    path.extension()
        .and_then(|s| s.to_str())
        .is_some_and(|ext| {
            extensions
                .iter()
                .any(|allowed| ext.eq_ignore_ascii_case(allowed))
        })
}

fn create_toolkit() -> Result<Toolkit, String> {
    #[cfg(feature = "bundled-data")]
    {
        Toolkit::new().map_err(|e| format!("initialize engine: {e}"))
    }
    #[cfg(not(feature = "bundled-data"))]
    {
        Err("bundled-data is disabled; rendering requires a build with bundled-data".into())
    }
}

fn render(input: &Path, destination: &Path, page: u32, force: bool) -> Result<(), String> {
    if !extension_is(input, &["mei", "musicxml", "xml"]) {
        return Err(format!("unsupported input format: {}", input.display()));
    }
    if !extension_is(destination, &["svg"]) {
        return Err(format!(
            "output must be an SVG file: {}",
            destination.display()
        ));
    }
    let input_metadata =
        std::fs::metadata(input).map_err(|e| format!("inspect input {}: {e}", input.display()))?;
    if !input_metadata.is_file() {
        return Err(format!("input is not a regular file: {}", input.display()));
    }
    let output = output::Output::prepare(input, destination, force)?;
    let mut toolkit = create_toolkit()?;
    toolkit
        .load_file(input)
        .map_err(|e| format!("load {}: {e}", input.display()))?;
    let count = toolkit
        .try_page_count()
        .map_err(|e| format!("count pages: {e}"))?;
    if page == 0 || page > count {
        return Err(format!("page {page} is outside the score's {count} pages"));
    }
    let svg = toolkit
        .render(Svg::page(page))
        .map_err(|e| format!("render page {page}: {e}"))?;
    output.write(svg.as_bytes())
}
