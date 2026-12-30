//! Single-page and book engraving.
use super::output::Output;
use super::score::Score;
use super::{Failure, Format, RenderArgs, stdout_bytes};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use verovioxide::{Svg, Toolkit};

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

pub(super) fn render(args: RenderArgs) -> Result<(), Failure> {
    let stdout = args.output == Path::new("-");
    if args.all_pages && stdout {
        return Err(Failure::Usage(
            "multiple pages cannot be written to stdout".into(),
        ));
    }
    let format = output_format(&args.output, args.to)?;
    let score = Score::load(&args.input, &args.setup, args.from.as_deref())?;
    let toolkit = &score.toolkit;
    let count = toolkit
        .try_page_count()
        .map_err(|e| format!("count pages: {e}"))?;
    let page = args.page.unwrap_or(1);
    if page > count {
        return Err(format!("page {page} is outside the score's {count} pages").into());
    }
    if stdout {
        stdout_bytes(&render_page(toolkit, page, format)?)?;
        return Ok(());
    }
    let inputs = score.protected_paths();
    if !args.all_pages {
        let output = Output::prepare(&inputs, &args.output, args.force)?;
        output.write(&render_page(toolkit, page, format)?)?;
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
        let bytes = render_page(toolkit, index as u32 + 1, format)
            .map_err(|e| format!("after {index} written pages: {e}"))?;
        output
            .write(&bytes)
            .map_err(|e| format!("after {index} written pages: {e}"))?;
    }
    Ok(())
}
