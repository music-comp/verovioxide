//! Read-only score reports and native option discovery.
use super::score::Score;
use super::{Failure, Setup, stdout_bytes};
use clap::{Args, Subcommand};
use serde_json::{Value, json};
use std::path::PathBuf;
use verovioxide::{Svg, Toolkit};

#[derive(Args, Debug)]
pub(super) struct ScoreArgs {
    /// Score file, or - for UTF-8 notation on stdin
    input: PathBuf,
    /// Native input format, for example mei or musicxml
    #[arg(long)]
    from: Option<String>,
    #[command(flatten)]
    setup: Setup,
}

impl ScoreArgs {
    fn load(&self) -> Result<Score, Failure> {
        Score::load(&self.input, &self.setup, self.from.as_deref())
    }
}

#[derive(Args, Debug)]
pub(super) struct ScoreReportArgs {
    #[command(flatten)]
    score: ScoreArgs,
    /// Write a JSON report
    #[arg(long)]
    json: bool,
}

#[derive(Subcommand, Debug)]
pub(super) enum QueryCommand {
    /// Query attributes, identity and timing for an XML ID
    Element {
        #[command(flatten)]
        score: ScoreArgs,
        /// XML ID of the element
        #[arg(long)]
        id: String,
        /// Write a JSON report
        #[arg(long)]
        json: bool,
    },
    /// Query elements at a time in milliseconds
    At {
        #[command(flatten)]
        score: ScoreArgs,
        /// Nonnegative time in milliseconds
        #[arg(long, value_parser = clap::value_parser!(i32).range(0..))]
        ms: i32,
        /// Write a JSON report
        #[arg(long)]
        json: bool,
    },
}

#[derive(Args, Debug)]
#[command(
    after_help = "Category output is Verovio's native option reference. Put native option keys and values in a JSON object and pass it to a score command with --options FILE."
)]
pub(super) struct OptionsArgs {
    /// Native help category, or an unknown category to list the menu
    #[arg(long, conflicts_with_all = ["defaults", "schema"])]
    category: Option<String>,
    /// Write native default options as JSON
    #[arg(long, conflicts_with = "schema")]
    defaults: bool,
    /// Write the native available-options schema as JSON
    #[arg(long)]
    schema: bool,
}

fn native<T>(result: verovioxide::Result<T>) -> Result<T, Failure> {
    result.map_err(|e| Failure::Runtime(e.to_string()))
}

fn value(text: &str) -> Result<Value, Failure> {
    let value: Value = serde_json::from_str(text)
        .map_err(|e| Failure::Runtime(format!("invalid native JSON: {e}")))?;
    if !value.is_object() {
        return Err("native JSON report is not an object".to_owned().into());
    }
    Ok(value)
}

fn report(value: &Value, json_output: bool, text: &str) -> Result<(), Failure> {
    let output = if json_output {
        serde_json::to_string_pretty(value).map_err(|e| e.to_string())?
    } else {
        text.to_owned()
    };
    stdout_bytes(format!("{output}\n").as_bytes())?;
    Ok(())
}

fn version_and_pages(score: &Score) -> Result<(String, u32), Failure> {
    let version = native(score.toolkit.try_version())?;
    if version.is_empty() {
        return Err("native engine returned an empty version".to_owned().into());
    }
    let pages = native(score.toolkit.try_page_count())?;
    Ok((version, pages))
}

pub(super) fn check(args: ScoreReportArgs) -> Result<(), Failure> {
    let score = args.score.load()?;
    let (version, pages) = version_and_pages(&score)?;
    let svg = native(score.toolkit.render(Svg::page(1)))?;
    if svg.trim().is_empty() {
        return Err("native first-page SVG is empty".to_owned().into());
    }
    let value = json!({"engine_version": version, "pages": pages, "first_page_rendered": true});
    report(
        &value,
        args.json,
        &format!("Score loaded · {pages} page(s) · first page rendered · Verovio {version}"),
    )
}

pub(super) fn inspect(args: ScoreReportArgs) -> Result<(), Failure> {
    let score = args.score.load()?;
    let (version, pages) = version_and_pages(&score)?;
    let requested = score.requested_from.as_deref();
    let value = json!({
        "engine_version": version, "pages": pages,
        "requested_input_format": requested, "detected_input_format": null
    });
    report(
        &value,
        args.json,
        &format!(
            "Verovio {version}\nPages: {pages}\nRequested input format: {}\nDetected input format: unavailable",
            requested.unwrap_or("unspecified")
        ),
    )
}

fn element(score: Score, id: &str, json_output: bool) -> Result<(), Failure> {
    if id.is_empty() {
        return Err(Failure::Usage("--id must be nonempty".into()));
    }
    let toolkit = &score.toolkit;
    let page = native(toolkit.get_page_with_element(id))?;
    let attrs = value(&native(toolkit.get_element_attr(id))?)?;
    let midi = value(&native(toolkit.get_midi_values_for_element(id))?)?;
    let times = value(&native(toolkit.get_times_for_element(id))?)?;
    let has_data = page > 0
        || attrs.as_object().is_some_and(|a| !a.is_empty())
        || midi.as_object().is_some_and(|a| !a.is_empty())
        || times.as_object().is_some_and(|a| !a.is_empty());
    let (notated, expansions) = if has_data {
        let ids: Value = serde_json::from_str(&native(toolkit.get_expansion_ids_for_element(id))?)
            .map_err(|e| format!("invalid native expansion IDs: {e}"))?;
        let notated = native(toolkit.get_notated_id_for_element(id))?;
        let ids = ids
            .as_array()
            .ok_or_else(|| "invalid native expansion IDs".to_owned())?;
        if ids.iter().any(|id| !id.is_string()) {
            return Err("invalid native expansion IDs".to_owned().into());
        }
        let ids: Vec<Value> = ids
            .iter()
            .filter(|id| id.as_str() != Some(""))
            .cloned()
            .collect();
        (Some(notated), ids)
    } else {
        (None, Vec::new())
    };
    // A simple native time of zero is also the missing-ID sentinel.
    let time = if midi.get("time").is_some() || times.get("tstampOn").is_some() {
        Some(native(toolkit.get_time_for_element(id))?)
    } else {
        None
    };
    let available = |v: Value| {
        if v.as_object().is_some_and(|o| o.is_empty()) {
            Value::Null
        } else {
            v
        }
    };
    let value = json!({
        "requested_id": id, "notated_id": notated, "expansion_ids": expansions,
        "drawing_page": (page > 0).then_some(page), "attributes": available(attrs),
        "midi": available(midi), "time_ms": time, "times": available(times)
    });
    report(
        &value,
        json_output,
        &format!(
            "Element: {id}\nNotated ID: {}\nDrawing page: {}\nTime (ms): {}\nAttributes: {}\nMIDI: {}\nTimes: {}\nExpansion IDs: {}",
            value["notated_id"],
            value["drawing_page"],
            value["time_ms"],
            value["attributes"],
            value["midi"],
            value["times"],
            value["expansion_ids"]
        ),
    )
}

pub(super) fn query(command: QueryCommand) -> Result<(), Failure> {
    match command {
        QueryCommand::Element { score, id, json } => {
            if id.is_empty() {
                return Err(Failure::Usage("--id must be nonempty".into()));
            }
            element(score.load()?, &id, json)
        }
        QueryCommand::At { score, ms, json } => {
            let score = score.load()?;
            let result = value(&native(score.toolkit.get_elements_at_time(ms))?)?;
            let available = result.as_object().is_some_and(|object| !object.is_empty());
            let value = json!({"ms": ms, "available": available, "elements": result});
            report(
                &value,
                json,
                &format!("Time: {ms} ms\nElements: {}", value["elements"]),
            )
        }
    }
}

pub(super) fn options(args: OptionsArgs) -> Result<(), Failure> {
    let toolkit = native(Toolkit::without_resources())?;
    if args.defaults || args.schema {
        let text = if args.defaults {
            native(toolkit.try_get_default_options())?
        } else {
            native(toolkit.try_get_available_options())?
        };
        let value = value(&text)?;
        if value.as_object().is_some_and(|object| object.is_empty()) {
            return Err("native options report is empty".to_owned().into());
        }
        report(&value, true, "")
    } else {
        let text = native(toolkit.option_usage(args.category.as_deref().unwrap_or("")))?;
        if text.is_empty() {
            return Err("native option help is empty".to_owned().into());
        }
        stdout_bytes(text.as_bytes())?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_reports_require_json_objects() {
        assert!(matches!(value("{}"), Ok(report) if report.is_object()));
        assert!(value("not JSON").is_err());
        assert!(value("null").is_err());
        assert!(value("[]").is_err());
    }
}
