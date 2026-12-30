//! Deterministic score artifacts and exclusive local publication.
use super::score::Score;
use super::{Failure, Setup};
use clap::Args;
use same_file::Handle;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use verovioxide::Svg;

#[derive(Args, Debug)]
pub(super) struct BundleArgs {
    /// Score file, or - for UTF-8 notation on stdin
    input: PathBuf,
    /// New local directory for the bundle
    #[arg(short, long)]
    output: PathBuf,
    /// Native input format
    #[arg(long)]
    from: Option<String>,
    #[command(flatten)]
    setup: Setup,
}

struct Asset {
    name: String,
    bytes: Vec<u8>,
}

fn native<T>(result: verovioxide::Result<T>) -> Result<T, String> {
    result.map_err(|e| format!("bundle: {e}"))
}

fn artifacts(score: &Score) -> Result<(Vec<Asset>, Vec<u8>), String> {
    let toolkit = &score.toolkit;
    let count = native(toolkit.try_page_count())?;
    let mut assets = Vec::new();
    let mut pages = Vec::new();
    let mut ids = BTreeMap::new();
    for page in 1..=count {
        let svg: String = native(toolkit.render(Svg::page(page)))?;
        let xml = roxmltree::Document::parse(&svg)
            .map_err(|e| format!("invalid page {page} SVG: {e}"))?;
        if xml.root_element().tag_name().name() != "svg" {
            return Err(format!("page {page} is not SVG"));
        }
        for id in xml.descendants().filter_map(|node| node.attribute("id")) {
            ids.entry(id.to_owned()).or_insert_with(Vec::new).push(page);
        }
        let name = format!("page-{page:03}.svg");
        pages.push(json!({"page": page, "path": name}));
        assets.push(Asset {
            name,
            bytes: svg.into_bytes(),
        });
    }
    let midi = native(toolkit.render_to_midi_bytes())?;
    let timing = native(toolkit.render_to_timemap())?;
    let map: Value =
        serde_json::from_str(&timing).map_err(|e| format!("invalid native timemap: {e}"))?;
    let events = map
        .as_array()
        .ok_or_else(|| "native timemap is not an array".to_owned())?;
    let mut identity = BTreeMap::new();
    for event in events {
        for key in ["on", "off"] {
            if let Some(values) = event.get(key) {
                let values = values
                    .as_array()
                    .ok_or_else(|| format!("invalid timemap {key}"))?;
                for value in values {
                    let id = value
                        .as_str()
                        .ok_or_else(|| format!("invalid timemap {key} ID"))?;
                    if identity.contains_key(id) {
                        continue;
                    }
                    let notated = native(toolkit.get_notated_id_for_element(id))?;
                    let page = match ids.get(&notated).map(Vec::as_slice) {
                        Some([page]) => *page,
                        _ => {
                            return Err(format!(
                                "timed ID {id} has no unique notated SVG element ({notated})"
                            ));
                        }
                    };
                    identity.insert(id.to_owned(), json!({"notated_id": notated, "page": page}));
                }
            }
        }
    }
    assets.push(Asset {
        name: "score.mid".into(),
        bytes: midi,
    });
    assets.push(Asset {
        name: "timemap.json".into(),
        bytes: timing.into_bytes(),
    });
    let version = native(toolkit.try_version())?;
    let manifest = json!({
        "schema_version": 1, "cli_version": env!("CARGO_PKG_VERSION"), "verovio_version": version,
        "xml_id_seed": score.seed.ok_or_else(|| "missing bundle seed".to_owned())?,
        "pages": pages, "midi": "score.mid", "timemap": "timemap.json",
        "units": {"tstamp": "milliseconds", "qstamp": "quarter notes", "midi": "SMF ticks and tempo"},
        "performed_ids": identity
    });
    let mut bytes = serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?;
    bytes.push(b'\n');
    Ok((assets, bytes))
}

// Retain identities so a failed invocation never recursively removes a caller's
// directory or knowingly unlinks a replaced file.
struct Reservation {
    path: PathBuf,
    identity: Handle,
    files: Vec<(PathBuf, Handle)>,
}

fn same_entry(path: &Path, identity: &Handle, directory: bool) -> bool {
    fs::symlink_metadata(path).is_ok_and(|m| {
        (if directory { m.is_dir() } else { m.is_file() })
            && Handle::from_path(path).is_ok_and(|h| h == *identity)
    })
}

impl Reservation {
    fn write(&mut self, asset: &Asset) -> io::Result<()> {
        if !same_entry(&self.path, &self.identity, true) {
            return Err(io::Error::other("bundle directory changed"));
        }
        let path = self.path.join(&asset.name);
        let mut file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)?;
        let identity = Handle::from_file(file.try_clone()?)?;
        self.files.push((path, identity));
        file.write_all(&asset.bytes)?;
        file.flush()
    }

    fn cleanup(&self) -> Vec<String> {
        let mut errors = Vec::new();
        for (path, identity) in self.files.iter().rev() {
            if same_entry(path, identity, false) {
                if let Err(e) = fs::remove_file(path) {
                    errors.push(format!("remove {}: {e}", path.display()));
                }
            } else {
                errors.push(format!("preserved changed entry {}", path.display()));
            }
        }
        if same_entry(&self.path, &self.identity, true) {
            if let Err(e) = fs::remove_dir(&self.path) {
                errors.push(format!("remove {}: {e}", self.path.display()));
            }
        } else {
            errors.push(format!(
                "preserved changed directory {}",
                self.path.display()
            ));
        }
        errors
    }
}

// The hook provides deterministic private failure and collision controls in tests.
fn publish(
    path: &Path,
    assets: &[Asset],
    manifest: &[u8],
    mut hook: impl FnMut(&str) -> io::Result<()>,
) -> Result<(), String> {
    hook("reserve").map_err(|e| format!("reserve bundle: {e}"))?;
    fs::create_dir(path).map_err(|e| format!("create new bundle {}: {e}", path.display()))?;
    let identity = Handle::from_path(path).map_err(|e| {
        format!(
            "identify new bundle {}: {e}; directory may remain",
            path.display()
        )
    })?;
    let mut reservation = Reservation {
        path: path.to_owned(),
        identity,
        files: Vec::new(),
    };
    let result = (|| -> io::Result<()> {
        hook("reserved")?;
        for asset in assets {
            hook(&asset.name)?;
            reservation.write(asset)?;
        }
        hook("manifest")?;
        if !same_entry(path, &reservation.identity, true) {
            return Err(io::Error::other("bundle directory changed"));
        }
        let entries = fs::read_dir(path)?.collect::<io::Result<Vec<_>>>()?;
        if entries.len() != assets.len()
            || reservation
                .files
                .iter()
                .any(|(p, h)| !same_entry(p, h, false))
        {
            return Err(io::Error::other("bundle inventory changed"));
        }
        // Keep the temporary marker outside the bundle inventory.
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        let mut temp = tempfile::NamedTempFile::new_in(parent)?;
        temp.write_all(manifest)?;
        temp.flush()?;
        temp.persist_noclobber(path.join("manifest.json"))
            .map_err(|e| e.error)?;
        Ok(())
    })();
    if let Err(error) = result {
        let cleanup = reservation.cleanup();
        let extra = if cleanup.is_empty() {
            String::new()
        } else {
            format!("; cleanup incomplete: {}", cleanup.join("; "))
        };
        return Err(format!("publish bundle {}: {error}{extra}", path.display()));
    }
    Ok(())
}

pub(super) fn bundle(args: BundleArgs) -> Result<(), Failure> {
    if args.output == Path::new("-") || args.output.file_name().is_none() {
        return Err(Failure::Usage(
            "bundle requires a new directory path, not stdout".into(),
        ));
    }
    let parent = args
        .output
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    if !parent.is_dir() {
        return Err(format!("bundle parent does not exist: {}", parent.display()).into());
    }
    match fs::symlink_metadata(&args.output) {
        Ok(_) => {
            return Err(format!("bundle destination exists: {}", args.output.display()).into());
        }
        Err(e) if e.kind() == io::ErrorKind::NotFound => {}
        Err(e) => return Err(format!("inspect bundle destination: {e}").into()),
    }
    let score = Score::load_bundle(&args.input, &args.setup, args.from.as_deref())?;
    let (assets, manifest) = artifacts(&score)?;
    publish(&args.output, &assets, &manifest, |_| Ok(()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assets() -> Vec<Asset> {
        ["page-001.svg", "page-002.svg", "score.mid", "timemap.json"]
            .into_iter()
            .map(|name| Asset {
                name: name.into(),
                bytes: name.as_bytes().to_vec(),
            })
            .collect()
    }

    #[test]
    fn failures_remove_only_owned_files_before_completion() {
        let temp = tempfile::tempdir().unwrap();
        for fail in [
            "reserve",
            "reserved",
            "page-002.svg",
            "score.mid",
            "timemap.json",
            "manifest",
        ] {
            let path = temp.path().join(fail);
            let result = publish(&path, &assets(), b"complete", |step| {
                if step == fail {
                    Err(io::Error::other("injected"))
                } else {
                    Ok(())
                }
            });
            assert!(result.unwrap_err().contains("injected"));
            assert!(!path.exists(), "{fail}");
        }
    }

    #[test]
    fn late_destination_and_foreign_entries_are_preserved() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("bundle");
        let result = publish(&path, &assets(), b"complete", |step| {
            if step == "reserve" {
                fs::create_dir(&path)?;
            }
            Ok(())
        });
        assert!(result.is_err());
        assert!(path.is_dir());
        assert_eq!(fs::read_dir(&path).unwrap().count(), 0);
        fs::remove_dir(&path).unwrap();
        let result = publish(&path, &assets(), b"complete", |step| {
            if step == "manifest" {
                fs::write(path.join("foreign"), b"keep")?;
            }
            Ok(())
        });
        assert!(result.unwrap_err().contains("cleanup incomplete"));
        assert_eq!(fs::read(path.join("foreign")).unwrap(), b"keep");
        assert_eq!(fs::read_dir(&path).unwrap().count(), 1);
        assert!(!path.join("manifest.json").exists());
    }

    #[test]
    fn replacement_is_not_removed_during_cleanup() {
        let temp = tempfile::tempdir().unwrap();
        let path = temp.path().join("bundle");
        let result = publish(&path, &assets(), b"complete", |step| {
            if step == "score.mid" {
                fs::rename(path.join("page-001.svg"), path.join("moved"))?;
                fs::write(path.join("page-001.svg"), b"foreign")?;
                return Err(io::Error::other("injected"));
            }
            Ok(())
        });
        assert!(result.unwrap_err().contains("preserved changed entry"));
        assert_eq!(fs::read(path.join("page-001.svg")).unwrap(), b"foreign");
        assert_eq!(fs::read(path.join("moved")).unwrap(), b"page-001.svg");
        assert!(!path.join("manifest.json").exists());
    }
}
