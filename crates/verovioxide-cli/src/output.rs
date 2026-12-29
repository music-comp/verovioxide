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
    pub(crate) fn prepare(input: &Path, path: &Path, force: bool) -> Result<Self, String> {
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
            Ok(metadata) => {
                if metadata.is_dir() {
                    return Err(format!("output is a directory: {}", path.display()));
                }
                if input.exists()
                    && same_file::is_same_file(input, path)
                        .map_err(|e| format!("compare input and output: {e}"))?
                {
                    return Err("input and output refer to the same file".into());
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
