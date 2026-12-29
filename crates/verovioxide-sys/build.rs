//! Build Verovio in Cargo's OUT_DIR or use the legacy prebuilt feature.
mod build_support;

use build_support::{copy_hashed, library_name, verify_hash};
use serde_json::json;
use std::env;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

const VEROVIO_VERSION: &str = "6.5.0";
const SOURCE_SHA256: &str = "9a95980411f71cbf13e6a6f96bbd799768445819c4f17e33708158d16c19b52a";
const SOURCE_LIMIT: u64 = 64 * 1024 * 1024;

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
    for dir in [
        "src",
        "include",
        "libmei/dist",
        "libmei/addons",
        "tools",
        "external",
    ] {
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

fn prebuilt(_out: &Path, target: &str, _os: &str, _target_env: &str) -> Result<(), String> {
    Err(format!(
        "no verified Verovio {VEROVIO_VERSION} prebuilt is available for {target}"
    ))
}

fn compiler_config(tool: &cc::Tool) -> serde_json::Value {
    json!({"path": tool.path(), "arguments": tool.args().iter().map(|s| s.to_string_lossy()).collect::<Vec<_>>()})
}

// Verovio 6.5 uses floating-point to_chars, available in our verified
// macOS profile from 13.3. Select it explicitly for native compilation.
fn macos_deployment_target(os: &str) -> Result<Option<String>, String> {
    if os != "macos" {
        return Ok(None);
    }
    let target = env::var("MACOSX_DEPLOYMENT_TARGET").unwrap_or_else(|_| "13.3".into());
    let parts = target
        .split('.')
        .map(str::parse::<u32>)
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| format!("invalid MACOSX_DEPLOYMENT_TARGET={target}; use 13.3 or newer"))?;
    if !(2..=3).contains(&parts.len()) || (parts[0], parts[1]) < (13, 3) {
        return Err(format!(
            "MACOSX_DEPLOYMENT_TARGET={target} is unsupported; export MACOSX_DEPLOYMENT_TARGET=13.3 or newer"
        ));
    }
    Ok(Some(target))
}

fn bundled(out: &Path, target: &str, os: &str, target_env: &str) -> Result<(), String> {
    let deployment = macos_deployment_target(os)?;
    let (verovio_dir, track_inputs) = source_dir(out)?;
    let version_file = verovio_dir.join("include/vrv/vrvdef.h");
    let version = fs::read_to_string(&version_file).map_err(|e| e.to_string())?;
    for (name, expected) in [("MAJOR", "6"), ("MINOR", "5"), ("REVISION", "0")] {
        let prefix = format!("#define VERSION_{name} ");
        if !version.lines().any(|line| {
            line.strip_prefix(&prefix)
                .is_some_and(|v| v.trim() == expected)
        }) {
            return Err(format!(
                "{} must identify Verovio {VEROVIO_VERSION}",
                version_file.display()
            ));
        }
    }
    let source = source_identity(&verovio_dir, track_inputs)?;
    let generated = out.join("verovio-include");
    fs::create_dir_all(&generated).map_err(|e| e.to_string())?;
    fs::write(generated.join("git_commit.h"), "#define GIT_COMMIT \"\"\n")
        .map_err(|e| e.to_string())?;
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let shim = manifest.join("compat.cpp");
    println!("cargo:rerun-if-changed={}", shim.display());
    let configure = |cpp: bool, mut build: cc::Build| {
        build.cpp(cpp).include(&generated);
        if let Some(target) = &deployment {
            build.flag(format!("-mmacosx-version-min={target}"));
        }
        if cpp {
            build.std("c++20");
        }
        for dir in [
            "include",
            "include/vrv",
            "include/hum",
            "libmei/dist",
            "libmei/addons",
            "external/crc",
            "external/json",
            "external/midifile/include",
            "external/miniz-cpp",
            "external/pugixml/src",
            "external/tuning-library/include",
            "external/harfbuzz/src",
            "external/woff2/include",
            "external/woff2/src",
            "external/brotli/c/include",
        ] {
            build.include(verovio_dir.join(dir));
        }
        if os == "windows" {
            build.include(verovio_dir.join("include/win32"));
        }
        build
            .define("NO_DARMS_SUPPORT", None)
            .define("NO_RUNTIME", None)
            .define("BROTLI_STATIC", None)
            .define("RESOURCE_DIR", "\"/usr/local/share/verovio\"");
        if os != "macos" && os != "ios" {
            build.define("PUGIXML_CHARCONV_FLOAT", None);
        }
        if target_env == "msvc" {
            build
                .flag("/bigobj")
                .flag("/W2")
                .flag("/wd4244")
                .define("NO_PAE_SUPPORT", None)
                .define("USE_PAE_OLD_PARSER", None);
        } else {
            build
                .flag_if_supported("-ffunction-sections")
                .flag_if_supported("-fdata-sections");
        }
        build
    };
    let upstream_warnings = |build: &mut cc::Build| {
        if target_env != "msvc" {
            build
                .flag("-Wno-unused-parameter")
                .flag("-Wno-missing-field-initializers");
        }
    };
    #[cfg(feature = "bridge")]
    {
        let mut bridge = configure(true, cxx_build::bridge("src/bridge.rs"));
        bridge.include(&manifest).file(manifest.join("bridge.cpp"));
        upstream_warnings(&mut bridge);
        bridge.compile("verovioxide_bridge");
        for path in ["src/bridge.rs", "bridge.h", "bridge.cpp"] {
            println!("cargo:rerun-if-changed={path}");
        }
    }
    let mut build = configure(true, cc::Build::new());
    upstream_warnings(&mut build);
    let mut sources = Vec::new();
    for dir in [
        "src",
        "src/hum",
        "libmei/dist",
        "libmei/addons",
        "external/midifile/src",
        "external/crc",
    ] {
        for entry in fs::read_dir(verovio_dir.join(dir)).map_err(|e| e.to_string())? {
            let path = entry.map_err(|e| e.to_string())?.path();
            if path.extension().is_some_and(|x| x == "cpp")
                && path.file_name().is_some_and(|x| x != "main.cpp")
            {
                sources.push(path);
            }
        }
    }
    sources.sort();
    build.files(sources);
    build
        .file(verovio_dir.join("external/pugixml/src/pugixml.cpp"))
        .file(verovio_dir.join("tools/c_wrapper.cpp"));
    let compiler = build.get_compiler();
    let mut objects = build.compile_intermediates();
    let mut compatibility = configure(true, cc::Build::new());
    compatibility.file(&shim);
    objects.extend(compatibility.compile_intermediates());
    let mut hb = configure(true, cc::Build::new());
    upstream_warnings(&mut hb);
    hb.define("HB_LEAN", None)
        .define("HB_MINI", None)
        .define("HB_OPTIMIZE_SIZE_MORE", None)
        .define("HB_CONFIG_OVERRIDE_H", Some("\"verovio-hb-config.h\""))
        .file(verovio_dir.join("external/harfbuzz/src/verovio-harfbuzz.cc"));
    if target_env != "msvc" {
        if hb.is_flag_supported("-Oz").unwrap_or(false) {
            hb.flag("-Oz");
        } else {
            hb.flag("-Os");
        }
        hb.flag_if_supported("-Wno-format-pedantic");
    }
    let hb_compiler = hb.get_compiler();
    objects.extend(hb.compile_intermediates());
    let mut woff = configure(true, cc::Build::new());
    upstream_warnings(&mut woff);
    woff.file(verovio_dir.join("external/woff2/src/verovio-woff2.cc"));
    if target_env != "msvc" {
        woff.flag("-Os");
    }
    let woff_compiler = woff.get_compiler();
    objects.extend(woff.compile_intermediates());
    let mut brotli = configure(false, cc::Build::new());
    upstream_warnings(&mut brotli);
    brotli.file(verovio_dir.join("external/brotli/c/verovio-brotli.c"));
    if target_env != "msvc" {
        brotli.flag("-Os");
    }
    let brotli_compiler = brotli.get_compiler();
    objects.extend(brotli.compile_intermediates());
    let mut archive = cc::Build::new();
    archive.cpp(true);
    for object in objects {
        archive.object(object);
    }
    let config = json!({
        "components": [compiler_config(&compiler), compiler_config(&hb_compiler),
            compiler_config(&woff_compiler), compiler_config(&brotli_compiler)],
        "compiler": compiler.path(),
        "arguments": compiler.args().iter().map(|s| s.to_string_lossy()).collect::<Vec<_>>(),
        "macos_deployment_target": deployment,
        "profile": env::var("PROFILE").ok(), "opt_level": env::var("OPT_LEVEL").ok(),
        "debug": env::var("DEBUG").ok(), "target_features": env::var("CARGO_CFG_TARGET_FEATURE").ok(),
        "build_script_sha256": file_hash(&manifest.join("build.rs"), u64::MAX)?,
        "build_support_sha256": file_hash(&manifest.join("build_support.rs"), u64::MAX)?,
        "shim_sha256": file_hash(&shim, u64::MAX)?,
        "bridge": cfg!(feature = "bridge"),
        "bridge_inputs": if cfg!(feature = "bridge") {
            ["src/bridge.rs", "bridge.h", "bridge.cpp"].iter()
                .map(|p| file_hash(&manifest.join(p), u64::MAX)).collect::<Result<Vec<_>, _>>()?
        } else { Vec::new() }
    });
    archive.compile("verovio");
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
    println!("cargo:rerun-if-env-changed=MACOSX_DEPLOYMENT_TARGET");
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    let target = env::var("TARGET").expect("TARGET");
    let os = env::var("CARGO_CFG_TARGET_OS").expect("target OS");
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    let bundled_enabled = env::var_os("CARGO_FEATURE_BUNDLED").is_some()
        || env::var_os("CARGO_FEATURE_PREBUILT").is_none();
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
