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
