#[path = "../build_support.rs"]
mod build_support;

use build_support::{copy_hashed, library_name, verify_hash};

#[test]
fn copy_hashed_checks_limit_and_digest() {
    let mut output = Vec::new();
    let digest = copy_hashed(&b"abc"[..], &mut output, 3).unwrap();
    assert_eq!(output, b"abc");
    assert_eq!(
        digest,
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert!(verify_hash(&digest, &digest).is_ok());
    assert!(verify_hash(&digest, &"0".repeat(64)).is_err());
    assert!(verify_hash("", "").is_err());
    assert!(copy_hashed(&b"abcd"[..], Vec::new(), 3).is_err());
    assert!(copy_hashed(&b""[..], Vec::new(), 0).is_ok());
}

#[test]
fn library_name_uses_target_abi() {
    assert_eq!(library_name("windows", "msvc"), "verovio.lib");
    assert_eq!(library_name("windows", "gnu"), "libverovio.a");
    assert_eq!(library_name("linux", "gnu"), "libverovio.a");
    assert_eq!(library_name("macos", ""), "libverovio.a");
}

#[test]
fn manifest_rejects_incompatible_and_bounded_inputs() {
    use build_support::{ARCHIVE_LIMIT, MANIFEST_LIMIT, validate_manifest};
    use serde_json::json;
    let portable = json!({
        "engine": "6.5.0", "native_pin": "pin", "source_sha256": "source",
        "header_identity": "headers", "abi": "abi", "recipe": {"shim": "hash"},
        "target": "target", "runtime": "c++", "deployment": "13.3",
        "cpp": {"arguments": ["-fexceptions"]}, "profile": "debug"
    });
    let manifest = json!({"schema": 1, "portable": portable,
        "archive": {"name": "libverovio.a", "size": 3, "sha256": "a".repeat(64)}});
    let validate =
        |m: &serde_json::Value| validate_manifest(&serde_json::to_vec(m).unwrap(), &portable);
    assert!(validate(&manifest).is_ok());
    for key in [
        "engine",
        "native_pin",
        "source_sha256",
        "header_identity",
        "abi",
        "recipe",
        "target",
        "runtime",
        "deployment",
        "cpp",
        "profile",
    ] {
        let mut bad = manifest.clone();
        bad["portable"][key] = json!("different");
        assert!(validate(&bad).is_err(), "{key}");
    }
    for (key, value) in [
        ("name", json!("../libverovio.a")),
        ("size", json!(0)),
        ("size", json!(ARCHIVE_LIMIT + 1)),
        ("sha256", json!("A".repeat(64))),
        ("sha256", json!("short")),
    ] {
        let mut bad = manifest.clone();
        bad["archive"][key] = value;
        assert!(validate(&bad).is_err(), "{key}");
    }
    let mut bad = manifest.clone();
    bad["schema"] = json!(2);
    assert!(validate(&bad).is_err());
    assert!(validate_manifest(b"{", &portable).is_err());
    assert!(validate_manifest(&vec![b' '; MANIFEST_LIMIT as usize + 1], &portable).is_err());
}

#[test]
fn verified_copy_rejects_truncation_corruption_and_growth() {
    use build_support::copy_verified;
    let digest = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    let mut out = Vec::new();
    assert!(copy_verified(&b"abc"[..], &mut out, 3, digest).is_ok());
    assert_eq!(out, b"abc");
    assert!(copy_verified(&b"ab"[..], Vec::new(), 3, digest).is_err());
    assert!(copy_verified(&b"abd"[..], Vec::new(), 3, digest).is_err());
    assert!(copy_verified(&b"abcd"[..], Vec::new(), 3, digest).is_err());
}

#[test]
fn compiler_identity_normalizes_only_leaf_frame_pointer() {
    use build_support::normalize_compiler_args;
    let args = [
        "-O0",
        "-mno-omit-leaf-frame-pointer",
        "-fno-exceptions",
        "-stdlib=libc++",
    ]
    .map(str::to_owned)
    .to_vec();
    assert_eq!(
        normalize_compiler_args(args),
        ["-O0", "-fno-exceptions", "-stdlib=libc++"]
    );
}

#[test]
fn source_inputs_allow_only_the_regular_generated_header() {
    use build_support::collect_inputs;
    let root = tempfile::tempdir().unwrap();
    let root = root.path();
    std::fs::create_dir_all(root.join("include/vrv")).unwrap();
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::write(root.join("include/vrv/git_commit.h"), "ignored marker").unwrap();
    std::fs::write(root.join("src/score.cpp"), "source").unwrap();
    let mut files = Vec::new();
    collect_inputs(root, &root.join("include"), &mut files).unwrap();
    collect_inputs(root, &root.join("src"), &mut files).unwrap();
    assert_eq!(files, [std::path::PathBuf::from("src/score.cpp")]);
    std::fs::write(root.join("src/git_commit.h"), "shadow").unwrap();
    let error = collect_inputs(root, &root.join("src"), &mut Vec::new()).unwrap_err();
    assert!(error.contains("src/git_commit.h") && error.contains("clean pinned"));
}

#[cfg(unix)]
#[test]
fn source_inputs_reject_links_and_special_files() {
    use build_support::collect_inputs;
    use std::os::unix::{fs::symlink, net::UnixListener};
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    std::fs::create_dir_all(root.join("include/vrv")).unwrap();
    std::fs::create_dir_all(root.join("src")).unwrap();
    std::fs::create_dir_all(root.join("actual")).unwrap();
    std::fs::write(root.join("actual/file"), "content").unwrap();
    for name in [
        "src/extra.cpp",
        "include/vrv/git_commit.h",
        "include/extra.h",
    ] {
        let path = root.join(name);
        symlink(root.join("actual/file"), &path).unwrap();
        let dir = if name.starts_with("src/") {
            "src"
        } else {
            "include"
        };
        let error = collect_inputs(root, &root.join(dir), &mut Vec::new()).unwrap_err();
        assert!(error.contains(name) && error.contains("symlink"), "{error}");
        std::fs::remove_file(path).unwrap();
    }
    symlink(root.join("actual"), root.join("src/linked")).unwrap();
    let error = collect_inputs(root, &root.join("src"), &mut Vec::new()).unwrap_err();
    assert!(error.contains("src/linked") && error.contains("symlink"));
    std::fs::remove_file(root.join("src/linked")).unwrap();
    std::fs::remove_dir(root.join("src")).unwrap();
    symlink(root.join("actual"), root.join("src")).unwrap();
    let error = collect_inputs(root, &root.join("src"), &mut Vec::new()).unwrap_err();
    assert!(error.contains("src") && error.contains("symlink"));
    symlink(root.join("actual"), root.join("libmei")).unwrap();
    let error = collect_inputs(root, &root.join("libmei/dist"), &mut Vec::new()).unwrap_err();
    assert!(error.contains("libmei") && error.contains("symlink"));
    let _socket = UnixListener::bind(root.join("include/socket")).unwrap();
    let error = collect_inputs(root, &root.join("include"), &mut Vec::new()).unwrap_err();
    assert!(error.contains("include/socket") && error.contains("non-regular"));
}

#[test]
fn source_selection_ignores_ambient_metadata_and_respects_explicit_override() {
    let temp = tempfile::tempdir().unwrap();
    let root = temp.path();
    let manifest = root.join("crates/verovioxide-sys");
    std::fs::create_dir_all(&manifest).unwrap();
    let portable = manifest.join("vendor/verovio");
    assert_eq!(
        build_support::source_selection(&manifest, None),
        (portable.clone(), false)
    );

    // A checkout appearing after the first build must not change the default.
    std::fs::write(
        root.join(".gitmodules"),
        "[submodule \"verovio\"]\npath = verovio\n",
    )
    .unwrap();
    let checkout = root.join("verovio");
    std::fs::create_dir_all(checkout.join("src")).unwrap();
    assert_eq!(
        build_support::source_selection(&manifest, None),
        (portable.clone(), false)
    );

    let missing = root.join("missing");
    assert_eq!(
        build_support::source_selection(&manifest, Some(&missing)),
        (missing, true)
    );
    assert_eq!(
        build_support::source_selection(&manifest, Some(&checkout)),
        (checkout, true)
    );
    assert_eq!(
        build_support::source_selection(&manifest, None),
        (portable, false)
    );
}
