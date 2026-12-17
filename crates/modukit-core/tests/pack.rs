//! W1 (bundle-pack-plan): the pack core's contract. Written before the
//! implementation (C0: red observed first - the module did not exist).
//!
//! The decisive property: `pack` NEVER loads the artifact, so a fake body
//! (arbitrary bytes named `.so`) must pack successfully. The manifest bytes
//! are deterministic (re-pack is idempotent), the checklist is complete
//! (every member appears), and the manifest never lists itself.

// D104 T2.4: test-scaffolding file; the clippy.toml allow-*-in-tests valve
// exempts #[test] fn bodies only, not plain helper fns in a tests/ target
// (clippy 0.1.99), so the exemption lands here. Production stays denied.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};

use modukit_core::manifest::{Manifest, PlacementKind};
use modukit_core::pack::{self, PackError};

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("modukit-w1-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("scratch dir");
    dir
}

fn write(root: &Path, rel: &str, bytes: &[u8]) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    std::fs::write(&path, bytes).expect("write");
}

#[test]
fn packs_a_fake_artifact_without_loading_it() {
    let dir = scratch("fake");
    write(&dir, "fake.so", b"definitely not an ELF image");
    write(&dir, "resources/data.txt", b"hello");
    let packed = pack::pack(&dir, "com.example.modukit.fake", "0.1.0", None)
        .expect("a fake artifact packs - pack never loads what it packs");
    assert_eq!(packed.artifact, "fake.so");
    assert_eq!(packed.members, 2, "artifact + one resource member");

    let text = std::fs::read_to_string(dir.join(pack::MANIFEST_NAME)).expect("manifest written");
    let manifest = Manifest::from_toml_str(&text).expect("the written manifest re-parses");
    assert_eq!(manifest.id.as_str(), "com.example.modukit.fake");
    assert_eq!(manifest.version, "0.1.0");
    assert_eq!(manifest.entry.kind, PlacementKind::Dl);
    assert_eq!(manifest.entry.artifact, "fake.so");

    // Checklist completeness: both members appear with their real hashes,
    // and the manifest is never a member of itself (it is the trust root).
    let hash = modukit_core::sha256::hash_file_hex(&dir.join("resources/data.txt"))
        .expect("hash the resource");
    assert!(text.contains("path = \"resources/data.txt\""), "{text}");
    assert!(
        text.contains(&hash),
        "the resource hash is in the checklist"
    );
    assert!(!text.contains("path = \"modukit.toml\""), "{text}");
}

#[test]
fn empty_id_and_bad_grammar_fail_typed() {
    let dir = scratch("typed");
    write(&dir, "body.so", b"bytes");

    let err = pack::pack(&dir, "", "0.1.0", None).expect_err("an empty id is refused");
    assert!(matches!(err, PackError::EmptyId), "{err}");

    let err = pack::pack(&dir, "not-reverse-dns", "0.1.0", None)
        .expect_err("the installer's reverse-DNS grammar applies at pack time");
    assert!(matches!(err, PackError::Grammar { .. }), "{err}");

    let err = pack::pack(&dir, "com.example.modukit.typed", " ", None)
        .expect_err("an empty version is refused");
    assert!(matches!(err, PackError::EmptyVersion), "{err}");
}

#[test]
fn re_pack_is_byte_idempotent() {
    let dir = scratch("idem");
    write(&dir, "body.so", b"bytes");
    write(&dir, "resources/a.txt", b"a");
    pack::pack(&dir, "com.example.modukit.idem", "1.2.3", None).expect("first pack");
    let first = std::fs::read(dir.join(pack::MANIFEST_NAME)).expect("first manifest");
    let second = pack::pack(&dir, "com.example.modukit.idem", "1.2.3", None).expect("second pack");
    let again = std::fs::read(dir.join(pack::MANIFEST_NAME)).expect("second manifest");
    assert_eq!(
        first, again,
        "deterministic bytes: no timestamps, stable order"
    );
    assert_eq!(second.members, 2);
}

#[test]
fn ambiguous_artifact_is_refused() {
    let dir = scratch("ambiguous");
    write(&dir, "one.so", b"1");
    write(&dir, "two.so", b"2");
    let err = pack::pack(&dir, "com.example.modukit.amb", "0.1.0", None)
        .expect_err("two candidates need --artifact");
    assert!(matches!(err, PackError::ArtifactAmbiguous(_)), "{err}");
}

#[test]
fn explicit_artifact_must_be_a_member() {
    let dir = scratch("missing");
    write(&dir, "body.so", b"bytes");
    let err = pack::pack(
        &dir,
        "com.example.modukit.missing",
        "0.1.0",
        Some("absent.so"),
    )
    .expect_err("the named artifact must exist");
    assert!(matches!(err, PackError::ArtifactNotFound(_)), "{err}");
}

#[test]
fn manifest_mode_packs_script_bundle_and_is_idempotent() {
    let dir = scratch("manifest");
    write(&dir, "echo.py", b"print('never actually run by pack')\n");
    write(&dir, "bundle_runtime.py", b"# runtime skin\n");
    let manifest_path = dir.join("modukit.toml");
    std::fs::write(
        &manifest_path,
        "id = \"com.example.modukit.script\"\nversion = \"0.2.0\"\n\n\
         [entry]\nkind = \"exe\"\nartifact = \"echo.py\"\nrunner = \"/usr/bin/python3\"\n",
    )
    .expect("write input manifest");
    let first = pack::pack_manifest(&dir, &manifest_path).expect("manifest-mode pack");
    assert_eq!(first.artifact, "echo.py");
    assert_eq!(first.members, 2);
    let text = std::fs::read_to_string(&manifest_path).expect("manifest");
    let manifest = Manifest::from_toml_str(&text).expect("reparse");
    assert_eq!(manifest.id.as_str(), "com.example.modukit.script");
    assert_eq!(manifest.version, "0.2.0");
    assert_eq!(manifest.entry.kind, PlacementKind::Exe);
    assert_eq!(manifest.entry.artifact, "echo.py");
    assert_eq!(manifest.entry.runner.as_deref(), Some("/usr/bin/python3"));
    assert!(text.contains("path = \"bundle_runtime.py\""), "{text}");
    assert_eq!(pack::verify(&dir).expect("fresh script bundle verifies"), 2);
    let second = pack::pack_manifest(&dir, &manifest_path).expect("second manifest-mode pack");
    assert_eq!(second.members, 2);
    assert_eq!(
        text,
        std::fs::read_to_string(&manifest_path).expect("re-packed manifest"),
        "manifest-mode re-pack is deterministic"
    );
}

#[test]
fn manifest_mode_refuses_missing_artifact() {
    let dir = scratch("manifest-missing");
    write(&dir, "bundle_runtime.py", b"# runtime\n");
    let manifest_path = dir.join("modukit.toml");
    std::fs::write(
        &manifest_path,
        "id = \"com.example.modukit.script\"\nversion = \"0.2.0\"\n\n\
         [entry]\nkind = \"exe\"\nartifact = \"absent.py\"\nrunner = \"/usr/bin/python3\"\n",
    )
    .expect("write input manifest");
    let err = pack::pack_manifest(&dir, &manifest_path).expect_err("missing artifact refused");
    assert!(matches!(err, PackError::ArtifactNotFound(_)), "{err}");
}

#[test]
fn verify_rejects_an_artifact_absent_from_the_checklist() {
    let dir = scratch("unlisted");
    write(&dir, "echo.py", b"echo");
    write(&dir, "bundle_runtime.py", b"runtime");
    let manifest_path = dir.join("modukit.toml");
    std::fs::write(
        &manifest_path,
        "id = \"com.example.modukit.unlisted\"\nversion = \"0.1.0\"\n\n\
         [entry]\nkind = \"exe\"\nartifact = \"echo.py\"\nrunner = \"/usr/bin/python3\"\n",
    )
    .expect("write input manifest");
    pack::pack_manifest(&dir, &manifest_path).expect("pack");
    // Copy the manifest and remove the artifact's [[files]] block.
    let text = std::fs::read_to_string(&manifest_path).expect("manifest");
    let blocks: Vec<&str> = text.split("\n[[files]]\n").collect();
    assert!(blocks.len() >= 3, "expected two files blocks: {text}");
    let mut rewritten = String::new();
    for (index, block) in blocks.iter().enumerate() {
        if index > 0 && block.starts_with("path = \"echo.py\"") {
            continue;
        }
        if index == 0 {
            rewritten.push_str(block);
        } else {
            rewritten.push_str("\n[[files]]\n");
            rewritten.push_str(block);
        }
    }
    std::fs::write(&manifest_path, rewritten).expect("rewrite manifest");
    let err = pack::verify(&dir).expect_err("unlisted artifact must redden");
    assert!(matches!(err, PackError::ArtifactNotListed(_)), "{err}");
}

#[test]
fn verify_rehashes_the_checklist_and_reddens_on_a_stale_member() {
    let dir = scratch("verify");
    write(&dir, "body.so", b"bytes");
    write(&dir, "resources/a.txt", b"a");
    pack::pack(&dir, "com.example.modukit.verify", "0.1.0", None).expect("pack");
    assert_eq!(pack::verify(&dir).expect("the fresh checklist verifies"), 2);
    // A tampered member must redden - the m1 leg's stale-pair guard.
    write(&dir, "resources/a.txt", b"b");
    let err = pack::verify(&dir).expect_err("a stale member must be refused");
    assert!(matches!(err, PackError::Checklist(_)), "{err}");
}
