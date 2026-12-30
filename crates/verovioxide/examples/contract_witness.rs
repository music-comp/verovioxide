//! Write the deterministic Toolkit outputs used to compare source and prebuilt cores.
//! Internal source/prebuilt parity witness. Its 19 raw outputs include effective
//! options and native help that are not all exposed as CLI files. For user score
//! artifacts use `vvoxide bundle` and `vvoxide query`. Pass a new output directory
//! as the sole argument when invoking the built witness internally.
use std::path::Path;
use verovioxide::Toolkit;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let output = std::env::args_os()
        .nth(1)
        .ok_or("expected a new output directory")?;
    let output = Path::new(&output);
    std::fs::create_dir(output)?;
    let save = |name: &str, value: String| std::fs::write(output.join(name), value);
    let mut toolkit = Toolkit::new()?;
    save("midi.txt", toolkit.option_usage("midi")?)?;
    save("layout.txt", toolkit.option_usage("layout")?)?;
    save("full.txt", toolkit.get_option_usage_string())?;
    save("schema.json", toolkit.get_available_options())?;
    save("default.json", toolkit.get_default_options())?;
    toolkit.reset_xml_id_seed(1357);
    toolkit
        .set_options_json(r#"{"systemMaxPerPage":1,"expandNever":true,"adjustPageHeight":true}"#)?;
    toolkit.load_data(include_str!("../tests/fixtures/mei/query-ids.mei"))?;
    save("options.json", toolkit.get_options())?;
    save("pages", toolkit.page_count().to_string())?;
    save("score.svg", toolkit.render_to_svg(1)?)?;
    save("score.midi64", toolkit.render_to_midi()?)?;
    save("midi.json", toolkit.render_to_midi_json()?)?;
    save("score.musicxml", toolkit.export_to_musicxml()?)?;
    save(
        "timemap.json",
        toolkit.render_to_timemap_with_options("{}")?,
    )?;
    save("expansion.json", toolkit.render_to_expansion_map()?)?;
    save("score.mei", toolkit.get_mei_with_options("{}")?)?;
    save("attr.json", toolkit.get_element_attr("p02-d")?)?;
    save("times.json", toolkit.get_times_for_element("p02-d")?)?;
    save("time", toolkit.get_time_for_element("p02-d")?.to_string())?;
    save("values.json", toolkit.get_midi_values_for_element("p02-d")?)?;
    save("elements.json", toolkit.get_elements_at_time(750)?)?;
    Ok(())
}
