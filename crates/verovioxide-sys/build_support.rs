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
