use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

/// A checked single-file destination. The final rename also protects existing
/// output from partial writes.
pub(crate) struct Output {
    path: PathBuf,
    parent: PathBuf,
    force: bool,
}

impl Output {
    pub(crate) fn prepare(inputs: &[&Path], path: &Path, force: bool) -> Result<Self, String> {
        let parent = path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        if !parent.is_dir() {
            return Err(format!(
                "output directory does not exist: {}",
                parent.display()
            ));
        }
        match fs::symlink_metadata(path) {
            Ok(_) => {
                // Follow a symlink using metadata only. Opening a FIFO to
                // compare identities could block indefinitely.
                let metadata = fs::metadata(path)
                    .map_err(|e| format!("inspect output {}: {e}", path.display()))?;
                if !metadata.is_file() {
                    return Err(format!("output is not a regular file: {}", path.display()));
                }
                for input in inputs {
                    if same_file::is_same_file(input, path)
                        .map_err(|e| format!("compare input and output: {e}"))?
                    {
                        return Err("input and output refer to the same file".into());
                    }
                }
                if !force {
                    return Err(format!("output exists (use --force): {}", path.display()));
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("inspect {}: {e}", path.display())),
        }
        Ok(Self {
            path: path.to_owned(),
            parent: parent.to_owned(),
            force,
        })
    }

    pub(crate) fn write(self, bytes: &[u8]) -> Result<(), String> {
        let mut temp = tempfile::NamedTempFile::new_in(&self.parent)
            .map_err(|e| format!("create output in {}: {e}", self.parent.display()))?;
        temp.write_all(bytes)
            .map_err(|e| format!("write {}: {e}", self.path.display()))?;
        let result = if self.force {
            temp.persist(&self.path)
        } else {
            temp.persist_noclobber(&self.path)
        };
        result.map_err(|e| format!("install {}: {}", self.path.display(), e.error))?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_clobber_survives_a_destination_created_after_preflight() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("input.mei");
        let path = dir.path().join("out.svg");
        fs::write(&input, b"input").unwrap();
        let output = Output::prepare(&[&input], &path, false).unwrap();
        fs::write(&path, b"other writer").unwrap();
        assert!(output.write(b"new").is_err());
        assert_eq!(fs::read(path).unwrap(), b"other writer");
    }

    #[test]
    fn failed_install_preserves_destination_and_reports_errors() {
        let dir = tempfile::tempdir().unwrap();
        let input = dir.path().join("input.mei");
        let path = dir.path().join("out.svg");
        let output = Output::prepare(&[&input], &path, true).unwrap();
        fs::create_dir(&path).unwrap();
        assert!(output.write(b"new").is_err());
        assert!(path.is_dir());
        assert!(Output::prepare(&[&input], &path, true).is_err());

        let parent = dir.path().join("removed");
        fs::create_dir(&parent).unwrap();
        let output = Output::prepare(&[&input], &parent.join("out.svg"), false).unwrap();
        fs::remove_dir(parent).unwrap();
        assert!(output.write(b"new").is_err());
    }
}
