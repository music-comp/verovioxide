//! Private helpers shared by the build script and its focused tests.
use sha2::{Digest, Sha256};
use std::io::{self, Read, Write};

pub fn copy_hashed(mut input: impl Read, mut output: impl Write, limit: u64) -> io::Result<String> {
    let mut hash = Sha256::new();
    let mut remaining = limit;
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = input.read(&mut buf)?;
        if n == 0 {
            break;
        }
        remaining = remaining.checked_sub(n as u64).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "download exceeds size limit")
        })?;
        output.write_all(&buf[..n])?;
        hash.update(&buf[..n]);
    }
    Ok(format!("{:x}", hash.finalize()))
}

pub fn verify_hash(actual: &str, expected: &str) -> Result<(), String> {
    if actual == expected && expected.len() == 64 && expected.bytes().all(|b| b.is_ascii_hexdigit())
    {
        Ok(())
    } else {
        Err(format!(
            "SHA256 mismatch: expected {expected}, got {actual}"
        ))
    }
}

pub fn library_name(target_os: &str, target_env: &str) -> &'static str {
    if target_os == "windows" && target_env == "msvc" {
        "verovio.lib"
    } else {
        "libverovio.a"
    }
}

/// Local bundles are trusted by the caller through their manifest path.
/// Digests detect corruption and bind the archive to that selected manifest.
pub const BUNDLE_SCHEMA: u64 = 1;
pub const MANIFEST_LIMIT: u64 = 64 * 1024;
pub const ARCHIVE_LIMIT: u64 = 2 * 1024 * 1024 * 1024;
pub const ARCHIVE_NAME: &str = "libverovio.a";

pub fn validate_manifest(
    bytes: &[u8],
    expected: &serde_json::Value,
) -> Result<(u64, String), String> {
    if bytes.len() as u64 > MANIFEST_LIMIT {
        return Err("manifest exceeds size limit".into());
    }
    let manifest: serde_json::Value =
        serde_json::from_slice(bytes).map_err(|e| format!("invalid manifest: {e}"))?;
    if manifest["schema"] != BUNDLE_SCHEMA || manifest["portable"] != *expected {
        return Err("incompatible prebuilt schema or portable identity".into());
    }
    let archive = &manifest["archive"];
    if archive["name"] != ARCHIVE_NAME {
        return Err("invalid archive name".into());
    }
    let size = archive["size"].as_u64().ok_or("invalid archive size")?;
    if size == 0 || size > ARCHIVE_LIMIT {
        return Err("archive size outside limit".into());
    }
    let digest = archive["sha256"].as_str().ok_or("missing archive digest")?;
    if digest.len() != 64
        || !digest
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return Err("invalid archive digest".into());
    }
    Ok((size, digest.to_owned()))
}

pub fn copy_verified(
    input: impl Read,
    output: impl Write,
    size: u64,
    digest: &str,
) -> Result<(), String> {
    struct Counting<W>(W, u64);
    impl<W: Write> Write for Counting<W> {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            let n = self.0.write(bytes)?;
            self.1 += n as u64;
            Ok(n)
        }
        fn flush(&mut self) -> io::Result<()> {
            self.0.flush()
        }
    }
    let mut output = Counting(output, 0);
    let actual = copy_hashed(input, &mut output, size).map_err(|e| e.to_string())?;
    if output.1 != size {
        return Err("archive length mismatch".into());
    }
    verify_hash(&actual, digest)
}

/// Frame-pointer policy changes code generation, not the C++ ABI. Newer
/// cc releases add this flag on Apple ARM64. Keep all other flags exact.
pub fn normalize_compiler_args(mut arguments: Vec<String>) -> Vec<String> {
    arguments.retain(|arg| arg != "-mno-omit-leaf-frame-pointer");
    arguments
}
