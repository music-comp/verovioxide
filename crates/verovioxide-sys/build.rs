//! Build Verovio in Cargo's OUT_DIR or use the legacy prebuilt feature.
mod build_support;

use build_support::{copy_hashed, library_name, verify_hash};
use serde_json::json;
use std::env;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

const VEROVIO_VERSION: &str = "5.7.0";
const SOURCE_SHA256: &str = "bf7483504ddbf2d7ff59ae53b547e6347f89f82583559bf264d97b3624279d5e";
const SOURCE_LIMIT: u64 = 64 * 1024 * 1024;
const PREBUILT_LIMIT: u64 = 512 * 1024 * 1024;
const MANIFEST_LIMIT: u64 = 1024 * 1024;
// The later prebuilt-contract slice replaces this legacy release identity.
const LEGACY_RELEASE: &str = "0.1.0";

fn download(url: &str, dest: &Path, limit: u64, expected: Option<&str>) -> Result<(), String> {
    let response = ureq::get(url)
        .call()
        .map_err(|e| format!("download {url}: {e}"))?;
    let partial = dest.with_extension("partial");
    let result = (|| {
        let file = File::create(&partial).map_err(|e| e.to_string())?;
        let digest = copy_hashed(response.into_body().into_reader(), file, limit)
            .map_err(|e| format!("download {url}: {e}"))?;
        if let Some(expected) = expected {
            verify_hash(&digest, expected)?;
        }
        // The destination is owned by this build script inside OUT_DIR.
        if dest.exists() {
            fs::remove_file(dest).map_err(|e| e.to_string())?;
        }
        fs::rename(&partial, dest).map_err(|e| e.to_string())
    })();
    if result.is_err() {
        let _ = fs::remove_file(partial);
    }
    result
}

fn file_hash(path: &Path, limit: u64) -> Result<String, String> {
    let file = File::open(path).map_err(|e| format!("{}: {e}", path.display()))?;
    copy_hashed(file, io::sink(), limit).map_err(|e| e.to_string())
}

// The flag distinguishes external inputs from files generated under OUT_DIR.
fn source_dir(out: &Path) -> Result<(PathBuf, bool), String> {
    if let Some(value) = env::var_os("VEROVIO_SOURCE_DIR") {
        let path = PathBuf::from(value);
        if !path.join("src").is_dir() {
            return Err(format!(
                "VEROVIO_SOURCE_DIR={} must contain src/",
                path.display()
            ));
        }
        return dunce::canonicalize(path)
            .map(|path| (path, true))
            .map_err(|e| e.to_string());
    }
    let local = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("../../verovio");
    if local.join("src").is_dir() {
        return dunce::canonicalize(local)
            .map(|path| (path, true))
            .map_err(|e| e.to_string());
    }
    // An uninitialized submodule directory can later acquire the source.
    // Do not watch a nonexistent path, which would dirty every Cargo build.
    if local.is_dir() {
        println!("cargo:rerun-if-changed={}", local.display());
    }
    let tarball = out.join("verovio-source.tar.gz");
    let valid = file_hash(&tarball, SOURCE_LIMIT)
        .is_ok_and(|hash| verify_hash(&hash, SOURCE_SHA256).is_ok());
    if !valid {
        let url = format!(
            "https://github.com/rism-digital/verovio/archive/refs/tags/version-{VEROVIO_VERSION}.tar.gz"
        );
        download(&url, &tarball, SOURCE_LIMIT, Some(SOURCE_SHA256))?;
    }
    // Recreate from the verified archive, never trust an existing extracted tree.
    let extracted = out.join("verovio-source");
    if extracted.exists() {
        fs::remove_dir_all(&extracted).map_err(|e| e.to_string())?;
    }
    fs::create_dir_all(&extracted).map_err(|e| e.to_string())?;
    let file = File::open(&tarball).map_err(|e| e.to_string())?;
    tar::Archive::new(flate2::read::GzDecoder::new(file))
        .unpack(&extracted)
        .map_err(|e| format!("extract source: {e}"))?;
    let root = extracted.join(format!("verovio-version-{VEROVIO_VERSION}"));
    if !root.join("src").is_dir() {
        return Err(format!("source archive lacks {}", root.display()));
    }
    Ok((root, false))
}

fn collect_inputs(root: &Path, dir: &Path, paths: &mut Vec<PathBuf>) -> Result<(), String> {
    for entry in fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        let ty = entry.file_type().map_err(|e| e.to_string())?;
        if ty.is_dir() {
            collect_inputs(root, &path, paths)?;
        } else if ty.is_file() && path.file_name().is_some_and(|n| n != "git_commit.h") {
            paths.push(
                path.strip_prefix(root)
                    .map_err(|e| e.to_string())?
                    .to_owned(),
            );
        }
    }
    Ok(())
}

fn source_identity(root: &Path, track_inputs: bool) -> Result<String, String> {
    use sha2::{Digest, Sha256};
    let mut paths = Vec::new();
    for dir in ["src", "include", "libmei/dist", "libmei/addons", "tools"] {
        let path = root.join(dir);
        // Cargo treats outputs newer than the build start as dirty inputs.
        // Extracted sources are pinned by this script and owned by OUT_DIR.
        if track_inputs {
            println!("cargo:rerun-if-changed={}", path.display());
        }
        collect_inputs(root, &path, &mut paths)?;
    }
    paths.sort();
    let mut hash = Sha256::new();
    for relative in paths {
        for component in relative.components() {
            hash.update(component.as_os_str().to_string_lossy().as_bytes());
            hash.update(b"/");
        }
        hash.update([0]);
        let file = File::open(root.join(relative)).map_err(|e| e.to_string())?;
        io::copy(&mut io::BufReader::new(file), &mut HashWriter(&mut hash))
            .map_err(|e| e.to_string())?;
        hash.update([0]);
    }
    Ok(format!("{:x}", hash.finalize()))
}

struct HashWriter<'a>(&'a mut sha2::Sha256);
impl std::io::Write for HashWriter<'_> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        use sha2::Digest;
        self.0.update(bytes);
        Ok(bytes.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn identity(
    out: &Path,
    archive: &Path,
    target: &str,
    source: &str,
    mode: &str,
    config: serde_json::Value,
) -> Result<(), String> {
    use sha2::{Digest, Sha256};
    let digest = file_hash(archive, u64::MAX)?;
    let build_inputs = json!({"target": target, "source_sha256": source,
        "abi": "unguarded", "configuration": config});
    let build_digest = format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(&build_inputs).unwrap())
    );
    let record = json!({
        "target": target, "verovio_version": VEROVIO_VERSION,
        "source_sha256": source, "abi": "unguarded", "mode": mode,
        "archive": archive, "archive_sha256": digest,
        "build_sha256": build_digest, "build_inputs": build_inputs
    });
    fs::write(
        out.join("verovio-build-identity.json"),
        serde_json::to_vec_pretty(&record).unwrap(),
    )
    .map_err(|e| e.to_string())
}

fn prebuilt(out: &Path, target: &str, os: &str, target_env: &str) -> Result<(), String> {
    let base = format!("https://github.com/oxur/verovioxide/releases/download/v{LEGACY_RELEASE}");
    let manifest = out.join("legacy-hashes.json");
    download(
        &format!("{base}/hashes.json"),
        &manifest,
        MANIFEST_LIMIT,
        None,
    )?;
    let bytes = fs::read(&manifest).map_err(|e| e.to_string())?;
    let hashes: serde_json::Value = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let hash = hashes
        .get(target)
        .and_then(|v| v.as_str())
        .ok_or_else(|| format!("no prebuilt for {target}"))?;
    let name = if os == "windows" && target_env == "msvc" {
        format!("verovio-{VEROVIO_VERSION}-{target}.lib")
    } else {
        format!("libverovio-{VEROVIO_VERSION}-{target}.a")
    };
    let archive = out.join(library_name(os, target_env));
    download(
        &format!("{base}/{name}"),
        &archive,
        PREBUILT_LIMIT,
        Some(hash),
    )?;
    identity(
        out,
        &archive,
        target,
        "legacy-prebuilt",
        "prebuilt",
        json!({"release": LEGACY_RELEASE}),
    )?;
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=verovio");
    match (os, target_env) {
        ("macos" | "ios", _) => println!("cargo:rustc-link-lib=c++"),
        ("windows", "msvc") => (),
        _ => println!("cargo:rustc-link-lib=stdc++"),
    }
    Ok(())
}

fn bundled(out: &Path, target: &str, os: &str, target_env: &str) -> Result<(), String> {
    let (verovio_dir, track_inputs) = source_dir(out)?;
    let source = source_identity(&verovio_dir, track_inputs)?;
    let generated = out.join("verovio-include");
    fs::create_dir_all(&generated).map_err(|e| e.to_string())?;
    fs::write(generated.join("git_commit.h"), "#define GIT_COMMIT \"\"\n")
        .map_err(|e| e.to_string())?;
    let mut build = cc::Build::new();
    build.cpp(true).std("c++20").include(&generated);
    for dir in [
        "include",
        "include/vrv",
        "include/crc",
        "include/midi",
        "include/hum",
        "include/json",
        "include/pugi",
        "include/zip",
        "libmei/dist",
        "libmei/addons",
    ] {
        build.include(verovio_dir.join(dir));
    }
    if os == "windows" {
        build.include(verovio_dir.join("include/win32"));
    }
    build
        .define("NO_DARMS_SUPPORT", None)
        .define("NO_RUNTIME", None)
        .define("RESOURCE_DIR", "\"/usr/local/share/verovio\"");
    if target_env == "msvc" {
        build
            .flag("/bigobj")
            .flag("/W2")
            .flag("/wd4244")
            .define("NO_PAE_SUPPORT", None)
            .define("USE_PAE_OLD_PARSER", None);
    } else {
        for flag in [
            "-Wall",
            "-W",
            "-pedantic",
            "-Wno-unused-parameter",
            "-Wno-dollar-in-identifier-extension",
            "-Wno-conversion",
            "-Wno-float-conversion",
            "-Wno-missing-braces",
            "-Wno-missing-field-initializers",
            "-Wno-overloaded-virtual",
            "-Wno-shadow",
            "-Wno-sign-conversion",
            "-Wno-trigraphs",
            "-Wno-unknown-pragmas",
            "-Wno-unused-label",
        ] {
            build.flag(flag);
        }
    }
    // Collect source files
    let mut sources: Vec<PathBuf> = Vec::new();

    // Main verovio sources (excluding main.cpp)
    for entry in std::fs::read_dir(verovio_dir.join("src")).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext == "cpp")
            && path.file_name().is_some_and(|name| name != "main.cpp")
        {
            sources.push(path);
        }
    }

    // Humdrum sources
    if let Ok(entries) = std::fs::read_dir(verovio_dir.join("src/hum")) {
        for entry in entries {
            let entry = entry.unwrap();
            let path = entry.path();
            if path.extension().is_some_and(|ext| ext == "cpp") {
                sources.push(path);
            }
        }
    }

    // MIDI sources
    for entry in std::fs::read_dir(verovio_dir.join("src/midi")).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext == "cpp") {
            sources.push(path);
        }
    }

    // CRC sources
    for entry in std::fs::read_dir(verovio_dir.join("src/crc")).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext == "cpp") {
            sources.push(path);
        }
    }

    // JSON source (note: .cc extension)
    sources.push(verovio_dir.join("src/json/jsonxx.cc"));

    // pugixml source
    sources.push(verovio_dir.join("src/pugi/pugixml.cpp"));

    // libmei dist sources
    for entry in std::fs::read_dir(verovio_dir.join("libmei/dist")).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext == "cpp") {
            sources.push(path);
        }
    }

    // libmei addons sources
    for entry in std::fs::read_dir(verovio_dir.join("libmei/addons")).unwrap() {
        let entry = entry.unwrap();
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext == "cpp") {
            sources.push(path);
        }
    }

    // C wrapper
    sources.push(verovio_dir.join("tools/c_wrapper.cpp"));

    sources.sort();
    for file in &sources {
        build.file(file);
    }
    let compiler = build.get_compiler();
    let config = json!({
        "compiler": compiler.path(),
        "arguments": compiler.args().iter().map(|s| s.to_string_lossy()).collect::<Vec<_>>(),
        "profile": env::var("PROFILE").ok(),
        "opt_level": env::var("OPT_LEVEL").ok(),
        "debug": env::var("DEBUG").ok(),
        "target_features": env::var("CARGO_CFG_TARGET_FEATURE").ok(),
        "build_script_sha256": file_hash(&PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("build.rs"), u64::MAX)?,
        "build_support_sha256": file_hash(&PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("build_support.rs"), u64::MAX)?
    });
    build.compile("verovio");
    identity(
        out,
        &out.join(library_name(os, target_env)),
        target,
        &source,
        "bundled",
        config,
    )
}

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build_support.rs");
    println!("cargo:rerun-if-env-changed=VEROVIO_SOURCE_DIR");
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    let target = env::var("TARGET").expect("TARGET");
    let os = env::var("CARGO_CFG_TARGET_OS").expect("target OS");
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    let bundled_enabled = env::var_os("CARGO_FEATURE_BUNDLED").is_some();
    if env::var_os("CARGO_FEATURE_PREBUILT").is_some()
        && env::var_os("CARGO_FEATURE_FORCE_REBUILD").is_none()
    {
        match prebuilt(&out, &target, &os, &target_env) {
            Ok(()) => return,
            Err(e) if bundled_enabled => {
                println!("cargo:warning=Prebuilt unavailable, compiling source: {e}")
            }
            Err(e) => panic!("Prebuilt unavailable: {e}"),
        }
    }
    if bundled_enabled {
        bundled(&out, &target, &os, &target_env)
            .unwrap_or_else(|e| panic!("Verovio build failed: {e}"));
    }
}
