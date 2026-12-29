//! Build Verovio in Cargo's OUT_DIR or use the legacy prebuilt feature.
mod build_support;

use build_support::{copy_hashed, library_name, verify_hash};
use serde_json::json;
use std::env;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

const VEROVIO_VERSION: &str = "6.5.0";
const SOURCE_SHA256: &str = "971c3f017749583bd826d20496cc1ecf23a78bc8619faee9975ee04a5985e50a";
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
        let url = format!("https://github.com/music-comp/verovio/archive/{NATIVE_PIN}.tar.gz");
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
    let root = extracted.join(format!("verovio-{NATIVE_PIN}"));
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
        "abi": "fork-guarded-c-cxx-v1", "configuration": config});
    let build_digest = format!(
        "{:x}",
        Sha256::digest(serde_json::to_vec(&build_inputs).unwrap())
    );
    let record = json!({
        "target": target, "verovio_version": VEROVIO_VERSION,
        "source_sha256": source, "abi": "fork-guarded-c-cxx-v1", "mode": mode,
        "archive": archive, "archive_sha256": digest,
        "build_sha256": build_digest, "build_inputs": build_inputs
    });
    fs::write(
        out.join("verovio-build-identity.json"),
        serde_json::to_vec_pretty(&record).unwrap(),
    )
    .map_err(|e| e.to_string())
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

fn native_config(
    verovio_dir: &Path,
    generated: &Path,
    os: &str,
    target_env: &str,
    deployment: &Option<String>,
    cpp: bool,
    mut build: cc::Build,
) -> cc::Build {
    build.cpp(cpp).include(generated);
    if let Some(target) = deployment {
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
}

// A portable contract for fork host-native GNU/Linux and macOS builds.
// The source digest covers every consumed upstream input and its headers.
const FORK_INPUT_SHA256: &str = "54c4975540233e0c647351ab14b3f9859396a3dd4da2ad41bb231d6cfe3696cb";
const NATIVE_PIN: &str = "86695068bf53dd6f4335b9f8020a0011c14b593a";

fn tool_identity(tool: &cc::Tool, cpp: bool) -> Result<serde_json::Value, String> {
    use std::process::{Command, Stdio};
    let version = tool
        .to_command()
        .arg("--version")
        .output()
        .map_err(|e| e.to_string())?;
    if !version.status.success() {
        return Err("cannot identify compiler".into());
    }
    let version = String::from_utf8(version.stdout)
        .map_err(|e| e.to_string())?
        .lines()
        .next()
        .ok_or("empty compiler version")?
        .to_owned();
    let arguments: Vec<String> = tool
        .args()
        .iter()
        .map(|s| {
            s.to_string_lossy()
                .replace("/__verovioxide__/source", "$SOURCE")
                .replace("/__verovioxide__/generated", "$GENERATED")
        })
        .collect();
    if arguments
        .iter()
        .any(|s| s.contains("/__verovioxide__/") || (s.starts_with('/') && !s.starts_with("/D")))
    {
        return Err("compiler arguments contain unsupported absolute paths".into());
    }
    let arguments = build_support::normalize_compiler_args(arguments);
    let macros = if cpp {
        use std::io::Write;
        let mut command: Command = tool.to_command();
        let mut child = command
            .args(["-dM", "-E", "-x", "c++", "-"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| e.to_string())?;
        child
            .stdin
            .take()
            .ok_or("compiler stdin")?
            .write_all(b"#include <string>\n")
            .map_err(|e| e.to_string())?;
        let result = child.wait_with_output().map_err(|e| e.to_string())?;
        if !result.status.success() {
            return Err("cannot inspect C++ ABI macros".into());
        }
        let text = String::from_utf8(result.stdout).map_err(|e| e.to_string())?;
        let names = [
            "__cplusplus",
            "__GXX_ABI_VERSION",
            "__EXCEPTIONS",
            "__GXX_RTTI",
            "__SIZEOF_POINTER__",
            "_GLIBCXX_USE_CXX11_ABI",
            "__GLIBCXX__",
            "_LIBCPP_ABI_VERSION",
            "_LIBCPP_VERSION",
            "_ITERATOR_DEBUG_LEVEL",
            "_GLIBCXX_RELEASE",
            "__GLIBC__",
            "__GLIBC_MINOR__",
            "__ENVIRONMENT_MAC_OS_X_VERSION_MIN_REQUIRED__",
            "_LIBCPP_HARDENING_MODE",
            "__SIZEOF_LONG__",
            "__BYTE_ORDER__",
        ];
        let mut selected: Vec<&str> = text
            .lines()
            .filter(|line| {
                names.iter().any(|name| {
                    line.strip_prefix("#define ")
                        .and_then(|s| s.strip_prefix(name))
                        .is_some_and(|s| s.starts_with(' '))
                })
            })
            .collect();
        selected.sort_unstable();
        serde_json::json!(selected)
    } else {
        serde_json::Value::Null
    };
    Ok(json!({"version": version, "arguments": arguments, "abi_macros": macros}))
}

// Keep this list shared with Cargo invalidation. cc also accepts HOST_/TARGET_
// and target-suffixed forms of compiler and flag variables.
const PREBUILT_OVERRIDES: &[&str] = &[
    "CC",
    "CXX",
    "AR",
    "CFLAGS",
    "CXXFLAGS",
    "CPPFLAGS",
    "ARFLAGS",
    "CXXSTDLIB",
    "RUSTFLAGS",
    "CARGO_ENCODED_RUSTFLAGS",
    "CPATH",
    "CPLUS_INCLUDE_PATH",
    "C_INCLUDE_PATH",
    "LIBRARY_PATH",
    "SDKROOT",
    "GCC_EXEC_PREFIX",
    "COMPILER_PATH",
    "CCC_OVERRIDE_OPTIONS",
    "CRATE_CC_NO_DEFAULTS",
    "CROSS_COMPILE",
    "CC_KNOWN_WRAPPER_CUSTOM",
    "CC_SHELL_ESCAPED_FLAGS",
    "CC_FORCE_DISABLE",
];

fn track_compiler_environment() {
    let target = env::var("TARGET").unwrap_or_default();
    let underscored = target.replace('-', "_");
    for key in PREBUILT_OVERRIDES {
        for name in [
            (*key).to_owned(),
            format!("HOST_{key}"),
            format!("TARGET_{key}"),
            format!("{key}_{target}"),
            format!("{key}_{underscored}"),
        ] {
            println!("cargo:rerun-if-env-changed={name}");
        }
    }
    // Tool discovery can change even when no explicit compiler is selected.
    for key in ["PATH", "RUSTC_LINKER", "RUSTC_WRAPPER"] {
        println!("cargo:rerun-if-env-changed={key}");
    }
}

fn portable_identity(
    target: &str,
    os: &str,
    target_env: &str,
    deployment: &Option<String>,
) -> Result<serde_json::Value, String> {
    if env::var("HOST").as_deref() != Ok(target)
        || !((os == "macos" && target.ends_with("apple-darwin"))
            || (os == "linux" && target_env == "gnu" && target.ends_with("linux-gnu")))
    {
        return Err("local prebuilts support host-native macOS and GNU/Linux only".into());
    }
    // Custom toolchain flags and runtime selection can alter C++ ABI. Until
    // explicitly modelled, reject them even when a compiler accepts them.
    for (key, value) in env::vars_os() {
        let key = key.to_string_lossy();
        let base = key
            .strip_prefix("HOST_")
            .or_else(|| key.strip_prefix("TARGET_"))
            .unwrap_or(&key);
        if !value.is_empty()
            && PREBUILT_OVERRIDES
                .iter()
                .any(|prefix| base == *prefix || base.starts_with(&format!("{prefix}_")))
        {
            return Err(format!("unsupported prebuilt override {key}"));
        }
    }
    let root = Path::new("/__verovioxide__/source");
    let generated = Path::new("/__verovioxide__/generated");
    let cpp = native_config(
        root,
        generated,
        os,
        target_env,
        deployment,
        true,
        cc::Build::new(),
    )
    .get_compiler();
    let c = native_config(
        root,
        generated,
        os,
        target_env,
        deployment,
        false,
        cc::Build::new(),
    )
    .get_compiler();
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").ok_or("manifest directory")?);
    let mut hashes = serde_json::Map::new();
    for path in [
        "build.rs",
        "build_support.rs",
        "compat.cpp",
        "entry.h",
        "raw_entry.h",
        "src/lib.rs",
        "src/bindings.rs",
    ] {
        hashes.insert(
            path.into(),
            json!(file_hash(&manifest.join(path), u64::MAX)?),
        );
    }
    let cpp = tool_identity(&cpp, true)?;
    let macros = cpp["abi_macros"]
        .as_array()
        .ok_or("missing C++ ABI macros")?;
    let has = |definition: &str| macros.iter().any(|v| v.as_str() == Some(definition));
    if !has("#define __EXCEPTIONS 1")
        || !has("#define __GXX_RTTI 1")
        || (os == "macos" && !has("#define _LIBCPP_ABI_VERSION 1"))
        || (os == "linux" && !has("#define _GLIBCXX_USE_CXX11_ABI 1"))
    {
        return Err("unsupported C++ runtime, exception or RTTI ABI".into());
    }
    Ok(json!({"engine": VEROVIO_VERSION, "native_pin": NATIVE_PIN,
        "source_sha256": FORK_INPUT_SHA256, "header_identity": FORK_INPUT_SHA256,
        "crate_version": env::var("CARGO_PKG_VERSION").map_err(|e| e.to_string())?,
        "abi": "fork-guarded-c-cxx-v1", "recipe": hashes,
        "target": target, "runtime": if os == "macos" { "c++" } else { "stdc++" },
        "deployment": deployment, "profile": env::var("PROFILE").ok(),
        "opt_level": env::var("OPT_LEVEL").ok(), "debug": env::var("DEBUG").ok(),
        "cpp": cpp, "c": tool_identity(&c, false)?}))
}

fn compile_bridge(
    root: &Path,
    generated: &Path,
    os: &str,
    target_env: &str,
    deployment: &Option<String>,
) {
    #[cfg(feature = "bridge")]
    {
        let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
        let mut bridge = native_config(
            root,
            generated,
            os,
            target_env,
            deployment,
            true,
            if cfg!(feature = "test-hooks") {
                cxx_build::bridges(["src/bridge.rs", "src/bridge/test_ffi.rs"])
            } else {
                cxx_build::bridge("src/bridge.rs")
            },
        );
        bridge.include(&manifest).file(manifest.join("bridge.cpp"));
        if cfg!(feature = "test-hooks") {
            bridge.define("VEROVIOXIDE_TEST_HOOKS", None);
            println!("cargo:rerun-if-changed=src/bridge/test_ffi.rs");
        }
        if target_env != "msvc" {
            bridge
                .flag("-Wno-unused-parameter")
                .flag("-Wno-missing-field-initializers");
        }
        bridge.compile("verovioxide_bridge");
        for path in ["src/bridge.rs", "bridge.h", "bridge.cpp"] {
            println!("cargo:rerun-if-changed={path}");
        }
    }
    #[cfg(not(feature = "bridge"))]
    let _ = (root, generated, os, target_env, deployment);
}

fn prebuilt(out: &Path, target: &str, os: &str, target_env: &str) -> Result<(), String> {
    use build_support::{ARCHIVE_NAME, MANIFEST_LIMIT, copy_verified, validate_manifest};
    use std::io::Read;
    let manifest_path = PathBuf::from(
        env::var_os("VEROVIOXIDE_PREBUILT_MANIFEST")
            .ok_or("set VEROVIOXIDE_PREBUILT_MANIFEST to a trusted local manifest.json")?,
    );
    if manifest_path.file_name().and_then(|s| s.to_str()) != Some("manifest.json") {
        return Err("manifest must be named manifest.json".into());
    }
    if !manifest_path.is_absolute() {
        return Err("trusted manifest path must be absolute".into());
    }
    println!("cargo:rerun-if-changed={}", manifest_path.display());
    if let Some(source) = env::var_os("VEROVIO_SOURCE_DIR") {
        let source = dunce::canonicalize(PathBuf::from(source)).map_err(|e| e.to_string())?;
        verify_hash(&source_identity(&source, true)?, FORK_INPUT_SHA256)?;
    }
    let deployment = macos_deployment_target(os)?;
    let expected = portable_identity(target, os, target_env, &deployment)?;
    let mut bytes = Vec::new();
    File::open(&manifest_path)
        .map_err(|e| format!("open manifest {}: {e}", manifest_path.display()))?
        .take(MANIFEST_LIMIT + 1)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    let (size, digest) = validate_manifest(&bytes, &expected)?;
    let dir = manifest_path.parent().ok_or("manifest directory")?;
    let archive = dir.join(ARCHIVE_NAME);
    println!("cargo:rerun-if-changed={}", archive.display());
    let generated = out.join("verovio-include");
    #[cfg(feature = "bridge")]
    {
        let root = PathBuf::from(
            env::var_os("VEROVIOXIDE_HEADER_DIR")
                .ok_or("set VEROVIOXIDE_HEADER_DIR to matching fork source for the CXX bridge")?,
        );
        let root = dunce::canonicalize(root).map_err(|e| e.to_string())?;
        verify_hash(&source_identity(&root, true)?, FORK_INPUT_SHA256)?;
        fs::create_dir_all(&generated).map_err(|e| e.to_string())?;
        fs::write(
            generated.join("git_commit.h"),
            "#define GIT_COMMIT \"[86695068bf53dd6f4335b9f8020a0011c14b593a]\"\n",
        )
        .map_err(|e| e.to_string())?;
        compile_bridge(&root, &generated, os, target_env, &deployment);
    }
    #[cfg(not(feature = "bridge"))]
    let _ = generated;
    let partial = out.join("verified-verovio.partial");
    let result = (|| {
        let input =
            File::open(&archive).map_err(|e| format!("open archive {}: {e}", archive.display()))?;
        let output = File::create(&partial).map_err(|e| e.to_string())?;
        copy_verified(input, output, size, &digest)?;
        fs::rename(&partial, out.join(ARCHIVE_NAME)).map_err(|e| e.to_string())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&partial);
    }
    result?;
    println!("cargo:rustc-link-search=native={}", out.display());
    println!("cargo:rustc-link-lib=static=verovio");
    println!(
        "cargo:rustc-link-lib=dylib={}",
        if os == "macos" { "c++" } else { "stdc++" }
    );
    Ok(())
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
    verify_hash(&source, FORK_INPUT_SHA256)?;
    let generated = out.join("verovio-include");
    fs::create_dir_all(&generated).map_err(|e| e.to_string())?;
    fs::write(
        generated.join("git_commit.h"),
        "#define GIT_COMMIT \"[86695068bf53dd6f4335b9f8020a0011c14b593a]\"\n",
    )
    .map_err(|e| e.to_string())?;
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let shim = manifest.join("compat.cpp");
    println!("cargo:rerun-if-changed={}", shim.display());
    let configure = |cpp, build| {
        native_config(
            &verovio_dir,
            &generated,
            os,
            target_env,
            &deployment,
            cpp,
            build,
        )
    };
    let upstream_warnings = |build: &mut cc::Build| {
        if target_env != "msvc" {
            build
                .flag("-Wno-unused-parameter")
                .flag("-Wno-missing-field-initializers");
        }
    };
    compile_bridge(&verovio_dir, &generated, os, target_env, &deployment);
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
        .include(verovio_dir.join("tools"))
        .file(verovio_dir.join("external/pugixml/src/pugixml.cpp"))
        .file(verovio_dir.join("tools/c_wrapper.cpp"));
    let compiler = build.get_compiler();
    let mut objects = build.compile_intermediates();
    let mut compatibility = configure(true, cc::Build::new());
    compatibility.include(verovio_dir.join("tools")).file(&shim);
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
    let portable = if source == FORK_INPUT_SHA256 {
        portable_identity(target, os, target_env, &deployment).ok()
    } else {
        None
    };
    let config = json!({
        "portable": portable,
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

fn compile_test_hooks() {
    #[cfg(feature = "test-hooks")]
    {
        println!("cargo:rerun-if-changed=test_hooks.cpp");
        cc::Build::new()
            .cpp(true)
            .std("c++20")
            .file("test_hooks.cpp")
            .compile("verovioxide_test_hooks");
    }
}

fn main() {
    track_compiler_environment();
    compile_test_hooks();
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=build_support.rs");
    println!("cargo:rerun-if-env-changed=VEROVIO_SOURCE_DIR");
    println!("cargo:rerun-if-env-changed=VEROVIOXIDE_PREBUILT_MANIFEST");
    println!("cargo:rerun-if-env-changed=VEROVIOXIDE_HEADER_DIR");
    println!("cargo:rerun-if-env-changed=MACOSX_DEPLOYMENT_TARGET");
    for path in [
        "compat.cpp",
        "entry.h",
        "raw_entry.h",
        "src/lib.rs",
        "src/bindings.rs",
    ] {
        println!("cargo:rerun-if-changed={path}");
    }
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR"));
    let target = env::var("TARGET").expect("TARGET");
    let os = env::var("CARGO_CFG_TARGET_OS").expect("target OS");
    let target_env = env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default();
    let bundled_enabled = env::var_os("CARGO_FEATURE_BUNDLED").is_some()
        || env::var_os("CARGO_FEATURE_PREBUILT").is_none();
    if env::var_os("CARGO_FEATURE_PREBUILT").is_some()
        && env::var_os("CARGO_FEATURE_FORCE_REBUILD").is_none()
    {
        if env::var_os("VEROVIOXIDE_PREBUILT_MANIFEST").is_some() {
            prebuilt(&out, &target, &os, &target_env)
                .unwrap_or_else(|e| panic!("Selected prebuilt rejected: {e}"));
            return;
        }
        if !bundled_enabled {
            panic!(
                "Prebuilt unavailable: set VEROVIOXIDE_PREBUILT_MANIFEST to a trusted local manifest.json"
            );
        }
    }
    if bundled_enabled {
        bundled(&out, &target, &os, &target_env)
            .unwrap_or_else(|e| panic!("Verovio build failed: {e}"));
    }
}
