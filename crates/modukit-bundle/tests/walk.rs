//! W2 (bundle-pack-plan): the CLI walk - pack a directory, install it through
//! the D28 installer, then boot the INSTALL TREE through the untouched kernel
//! doors. The decisive properties: the packed manifest survives the install
//! byte-identically, the build tree survives (R4), and the artifact is real
//! enough to resolve/start.

// D104 T2.4: test-scaffolding file; the clippy.toml allow-*-in-tests valve
// exempts #[test] fn bodies only, not plain helper fns in a tests/ target
// (clippy 0.1.99), so the exemption lands here. Production stays denied.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::process::Command;

use modukit_core::kernel::Kernel;
use modukit_core::lifecycle::BundleState;
use modukit_core::manifest::Manifest;
use modukit_core::pack;

const EXAMPLE_ID: &str = "com.example.modukit.demo";

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("modukit-w2-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("scratch dir");
    dir
}

fn build_fixture(crate_name: &str, lib_stem: &str) -> Option<PathBuf> {
    if std::env::var_os("MODUKIT_SKIP_DLOPEN").is_some() {
        eprintln!("SKIPPING: MODUKIT_SKIP_DLOPEN is set");
        return None;
    }
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).parent()?.parent()?;
    let target_dir = repo.join("out").join("dlopen-test-target");
    let status = Command::new(&cargo)
        .current_dir(repo)
        .args(["build", "-p", crate_name, "--target-dir"])
        .arg(&target_dir)
        .env("CARGO_TARGET_DIR", &target_dir)
        .status();
    match status {
        Ok(s) if s.success() => {}
        Ok(s) => {
            eprintln!("SKIPPING: fixture build failed ({crate_name}): {s}");
            return None;
        }
        Err(e) => {
            eprintln!("SKIPPING: cannot spawn cargo: {e}");
            return None;
        }
    }
    let so = target_dir.join("debug").join(format!("lib{lib_stem}.so"));
    so.exists().then_some(so)
}

fn cli(args: &[&str]) -> (i32, String, String) {
    let out = Command::new(env!("CARGO_BIN_EXE_modukit-bundle"))
        .args(args)
        .output()
        .expect("the bin runs");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn write(root: &Path, rel: &str, bytes: &[u8]) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    std::fs::write(&path, bytes).expect("write");
}

#[test]
fn cli_pack_install_then_the_install_tree_boots() {
    let Some(so) = build_fixture("example", "example") else {
        eprintln!("SKIPPING: fixture build failed");
        return;
    };
    let pkg = scratch("pkg");
    write(
        &pkg,
        "bundle.so",
        &std::fs::read(&so).expect("read fixture so"),
    );
    write(&pkg, "resources/note.txt", b"a shipped resource");

    let pkg_arg = pkg.to_string_lossy().into_owned();
    let (code, out, err) = cli(&["pack", &pkg_arg, "--id", EXAMPLE_ID, "--version", "0.1.0"]);
    assert_eq!(code, 0, "pack failed: {err}");
    assert!(out.contains("packed 2 member(s)"), "{out}");
    let packed = std::fs::read(pkg.join(pack::MANIFEST_NAME)).expect("packed manifest");

    let root = scratch("root");
    let root_arg = root.to_string_lossy().into_owned();
    let (code, _out, err) = cli(&["install", "--root", &root_arg, &pkg_arg, "--name", "walk"]);
    assert_eq!(code, 0, "install failed: {err}");

    let installed = root.join("bundles").join(EXAMPLE_ID).join("0.1.0");
    let installed_manifest = installed.join(pack::MANIFEST_NAME);
    assert!(
        installed_manifest.is_file(),
        "the install tree carries the manifest"
    );
    assert_eq!(
        std::fs::read(&installed_manifest).expect("installed manifest"),
        packed,
        "the packed manifest survives the install byte-identically (deterministic bytes)"
    );
    assert!(installed.join("bundle.so").is_file(), "artifact installed");
    assert!(
        installed.join("resources/note.txt").is_file(),
        "resources ride the directory"
    );
    assert!(
        pkg.join("bundle.so").is_file() && pkg.join(pack::MANIFEST_NAME).is_file(),
        "the build tree survives (D28: staging is a copy, the rename consumes the copy)"
    );

    // Boot the install tree through the untouched kernel doors: the on-disk
    // manifest keeps the bundle-relative artifact, so resolve it here exactly
    // as `modukit-host` now does.
    let mut manifest = Manifest::from_toml_str(
        &std::fs::read_to_string(&installed_manifest).expect("read installed manifest"),
    )
    .expect("installed manifest parses");
    manifest.entry.artifact = installed
        .join(&manifest.entry.artifact)
        .to_string_lossy()
        .into_owned();
    let kernel = Kernel::new();
    let id = kernel.install(manifest).expect("kernel install");
    kernel.resolve(&id).expect("resolve");
    kernel.start(&id).expect("start");
    assert_eq!(
        kernel.state(&id).expect("state"),
        BundleState::Active,
        "the packed + installed bundle boots"
    );
    kernel.stop(&id).expect("stop");
    assert_eq!(kernel.state(&id).expect("state"), BundleState::Resolved);
    kernel.uninstall(&id).expect("uninstall");
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&pkg);
}

fn versioned_copy(src: &Path, dst: &Path, version: &str) -> PathBuf {
    let bytes = std::fs::read(src).expect("read fixture");
    let from = b"0.1.0\0";
    let mut to = version.as_bytes().to_vec();
    to.push(0);
    assert_eq!(from.len(), to.len());
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    let mut replaced = 0;
    while index < bytes.len() {
        if index + from.len() <= bytes.len() && &bytes[index..index + from.len()] == from {
            out.extend_from_slice(&to);
            index += from.len();
            replaced += 1;
        } else {
            out.push(bytes[index]);
            index += 1;
        }
    }
    assert!(replaced >= 1, "fixture carries its version string");
    std::fs::write(dst, out).expect("write versioned fixture");
    dst.to_path_buf()
}

#[test]
fn cli_update_stages_new_version_and_keeps_installed_tree_and_data() {
    let Some(so) = build_fixture("example", "example") else {
        eprintln!("SKIPPING: fixture build failed");
        return;
    };
    let root = scratch("update-root");
    let root_arg = root.to_string_lossy().into_owned();
    let pkg1 = scratch("update-v1");
    write(
        &pkg1,
        "bundle.so",
        &std::fs::read(&so).expect("read fixture so"),
    );
    let pkg1_arg = pkg1.to_string_lossy().into_owned();
    let (code, _out, err) = cli(&["pack", &pkg1_arg, "--id", EXAMPLE_ID, "--version", "0.1.0"]);
    assert_eq!(code, 0, "pack v1 failed: {err}");
    let (code, _out, err) = cli(&["install", "--root", &root_arg, &pkg1_arg, "--name", "v1"]);
    assert_eq!(code, 0, "install v1 failed: {err}");
    let data_file = root.join("data").join(EXAMPLE_ID).join("keep.txt");
    std::fs::create_dir_all(data_file.parent().expect("data parent")).expect("mkdir data");
    std::fs::write(&data_file, b"runtime state survives an update").expect("write data");

    let pkg2 = scratch("update-v2");
    let v2 = versioned_copy(&so, &pkg2.join("bundle.so"), "0.2.0");
    let _ = v2;
    let pkg2_arg = pkg2.to_string_lossy().into_owned();
    let (code, _out, err) = cli(&["pack", &pkg2_arg, "--id", EXAMPLE_ID, "--version", "0.2.0"]);
    assert_eq!(code, 0, "pack v2 failed: {err}");
    let (code, out, err) = cli(&[
        "update", "--root", &root_arg, &pkg2_arg, "--name", "v2-stage",
    ]);
    assert_eq!(code, 0, "update failed: {out} {err}");

    let id_dir = root.join("bundles").join(EXAMPLE_ID);
    assert!(
        id_dir.join("0.1.0").is_dir(),
        "the running/installed version stays on disk"
    );
    assert!(
        id_dir.join("0.2.0").is_dir(),
        "the new version is staged under the install tree"
    );
    assert_eq!(
        std::fs::read_to_string(id_dir.join("update.pending")).expect("pending marker"),
        "0.2.0\n",
        "the pending marker names the next-boot version"
    );
    assert_eq!(
        std::fs::read(&data_file).expect("data survives"),
        b"runtime state survives an update",
        "update must not delete the bundle data slot"
    );
    assert!(
        !root.join("staging").join("v2-stage").exists(),
        "staging copy was consumed by the update"
    );
    let _ = std::fs::remove_dir_all(&root);
    let _ = std::fs::remove_dir_all(&pkg1);
    let _ = std::fs::remove_dir_all(&pkg2);
}

#[test]
fn cli_manifest_mode_mixes_with_flags_as_usage_error_and_verify_script_bundle() {
    let dir = scratch("script-cli");
    write(&dir, "echo.py", b"# script body\n");
    let manifest_path = dir.join("modukit.toml");
    std::fs::write(
        &manifest_path,
        "id = \"com.example.modukit.script\"\nversion = \"0.1.0\"\n\n\
         [entry]\nkind = \"exe\"\nartifact = \"echo.py\"\nrunner = \"/usr/bin/python3\"\n",
    )
    .expect("write manifest");
    let dir_arg = dir.to_string_lossy().into_owned();
    let manifest_arg = manifest_path.to_string_lossy().into_owned();

    let (code, _out, _err) = cli(&[
        "pack",
        &dir_arg,
        "--manifest",
        &manifest_arg,
        "--id",
        "com.example.modukit.script",
    ]);
    assert_eq!(code, 2, "mixing manifest mode with identity flags is usage");

    let (code, out, err) = cli(&["pack", &dir_arg, "--manifest", &manifest_arg]);
    assert_eq!(code, 0, "manifest-mode pack failed: {err}");
    assert!(out.contains("packed 1 member(s)"), "{out}");
    let (code, out, err) = cli(&["verify", &dir_arg]);
    assert_eq!(code, 0, "script verify failed: {out} {err}");
    assert!(out.contains("script runner door checked at spawn"), "{out}");

    // Tamper the member: verify must redden on the checklist.
    write(&dir, "echo.py", b"# tampered\n");
    let (code, _out, err) = cli(&["verify", &dir_arg]);
    assert_eq!(code, 1, "tampered script member must redden");
    assert!(
        err.contains("checklist mismatch") || err.contains("hash"),
        "{err}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cli_pack_refuses_a_bad_id_and_verify_skips_an_unloadable_body() {
    let dir = scratch("fake");
    write(&dir, "fake.so", b"not an ELF image");
    let dir_arg = dir.to_string_lossy().into_owned();

    let (code, _out, err) = cli(&[
        "pack",
        &dir_arg,
        "--id",
        "not-reverse-dns",
        "--version",
        "0.1.0",
    ]);
    assert_eq!(code, 1, "a bad identity must fail");
    assert!(err.contains("reverse-DNS"), "{err}");

    let (code, out, err) = cli(&[
        "pack",
        &dir_arg,
        "--id",
        "com.example.modukit.fake",
        "--version",
        "0.1.0",
    ]);
    assert_eq!(code, 0, "a fake body still packs: {err}");
    assert!(out.contains("packed 1 member(s)"), "{out}");

    let (code, out, err) = cli(&["verify", &dir_arg]);
    assert_eq!(code, 0, "verify on a cross-built body succeeds: {err}");
    assert!(
        out.contains("skipped: artifact not loadable here"),
        "the skip note is printed, never a silent pass: {out}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
