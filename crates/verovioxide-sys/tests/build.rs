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
