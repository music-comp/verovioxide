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
