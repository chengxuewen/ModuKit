//! K4 (kernel-gaps-plan): the config store's landing place.
//!
//! The decisive claim: a value set through the KERNEL persists into the
//! bundle's data slot (`<data>/<bundle-id>/config.toml`), a restarted kernel
//! reads it back from there, and an uninstall removes the slot WITH the
//! config. Before K4 the store lived at a hardcoded shared path
//! (`build/config-live`) that no uninstall could reach.

// D104 T2.4: test-scaffolding file; the clippy.toml allow-*-in-tests valve
// exempts #[test] fn bodies only, not plain helper fns in a tests/ target
// (clippy 0.1.99), so the exemption lands here. Production stays denied.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::process::Command;

use modukit_core::bundle::BundleInstaller;
use modukit_core::clock::{Clock, ClockDomain};
use modukit_core::config::ConfigError;
use modukit_core::executor::DlopenExecutor;
use modukit_core::kernel::Kernel;
use modukit_core::sha256::{hash_file, to_hex};

const EXAMPLE_ID: &str = "com.example.modukit.demo";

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

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("modukit-k4-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("scratch root");
    dir
}

fn write_at(root: &Path, rel: &str, bytes: &[u8]) {
    let path = root.join(rel);
    std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
    std::fs::write(&path, bytes).expect("write");
}

/// Assemble one staged bundle whose manifest declares `config_live`.
fn stage_bundle(staging: &Path, name: &str, id: &str, artifact_src: &Path) -> PathBuf {
    let dir = staging.join(name);
    std::fs::create_dir_all(&dir).expect("staging bundle dir");
    write_at(
        &dir,
        "bundle.so",
        &std::fs::read(artifact_src).expect("read fixture so"),
    );
    let hash = to_hex(&hash_file(&dir.join("bundle.so")).expect("hash member"));
    let size = std::fs::metadata(dir.join("bundle.so"))
        .expect("size")
        .len();
    let toml = format!(
        "id = \"{id}\"\nversion = \"0.1.0\"\nconfig_live = [\"interval\"]\n\
         [entry]\nkind = \"dl\"\nartifact = \"bundle.so\"\n\n[config]\n\
         interval = \"100ms\"\n\n[[files]]\n\
         path = \"bundle.so\"\nsha256 = \"{hash}\"\nsize = {size}\n"
    );
    std::fs::write(dir.join("modukit.toml"), toml).expect("write manifest");
    dir
}

fn rooted_kernel(data_root: &Path) -> Kernel {
    Kernel::with_clock_and_executor_at_root(
        Clock::new(ClockDomain::Step),
        Box::new(DlopenExecutor::new()),
        data_root.to_path_buf(),
    )
}

#[test]
fn config_lands_in_the_data_slot_and_uninstall_takes_it_away() {
    let Some(so) = build_fixture("example", "example") else {
        eprintln!("SKIPPING: fixture build failed");
        return;
    };
    let root = scratch("landing");
    std::fs::create_dir_all(root.join("staging")).expect("staging");
    stage_bundle(&root.join("staging"), "demo", EXAMPLE_ID, &so);
    let installer = BundleInstaller::open(&root, None).expect("deploy config");

    let installed = installer.install("demo").expect("clean install");
    let id = installed.id.clone();
    let data_slot = root.join("data").join(id.as_str());

    // The host boots a kernel that KNOWS the install tree (the K4 seam).
    let kernel = rooted_kernel(&root.join("data"));
    kernel
        .install(installed.manifest.clone())
        .expect("kernel install");

    // K5: the manifest's shipped `[config]` default seeds the store ...
    assert_eq!(
        kernel.get_config(&id, "interval").as_deref(),
        Some("100ms"),
        "the shipped default is readable before any host set"
    );

    kernel
        .set_config(&id, "interval", "250ms")
        .expect("a declared key applies");
    assert_eq!(kernel.get_config(&id, "interval").as_deref(), Some("250ms"));
    let persisted = data_slot.join("config.toml");
    assert!(
        persisted.is_file(),
        "the value lands in <data>/<id>/config.toml, not a shared path"
    );
    let text = std::fs::read_to_string(&persisted).expect("persisted text");
    assert!(
        text.contains("interval") && text.contains("250ms"),
        "the slot file carries the value: {text}"
    );

    // A restarted kernel over the same root reads the value back off the slot.
    let restarted = rooted_kernel(&root.join("data"));
    assert_eq!(
        restarted.get_config(&id, "interval").as_deref(),
        Some("250ms"),
        "the store seeds from <data>/<id>/config.toml at boot"
    );

    // Uninstall: the kernel drops its in-memory value, the installer removes
    // the data slot - the config dies with it.
    kernel.uninstall(&id).expect("kernel uninstall");
    assert_eq!(
        kernel.get_config(&id, "interval"),
        None,
        "the in-memory value is dropped at uninstall"
    );
    installer.uninstall(&id).expect("installer uninstall");
    assert!(
        !data_slot.exists(),
        "uninstall removes <data>/<id> WITH the persisted config"
    );
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn kernel_set_config_refuses_an_undeclared_key() {
    let Some(so) = build_fixture("example", "example") else {
        eprintln!("SKIPPING: fixture build failed");
        return;
    };
    let root = scratch("undeclared");
    std::fs::create_dir_all(root.join("staging")).expect("staging");
    stage_bundle(&root.join("staging"), "demo", EXAMPLE_ID, &so);
    let installer = BundleInstaller::open(&root, None).expect("deploy config");
    let installed = installer.install("demo").expect("clean install");
    let id = installed.id.clone();

    let kernel = rooted_kernel(&root.join("data"));
    kernel
        .install(installed.manifest.clone())
        .expect("kernel install");
    let err = kernel
        .set_config(&id, "threshold", "high")
        .expect_err("the kernel door keeps the liar-family refusal");
    assert!(
        matches!(&err, ConfigError::NotLive { key, .. } if key == "threshold"),
        "{err}"
    );
    assert_eq!(
        kernel.get_config(&id, "threshold"),
        None,
        "refused = stored nowhere"
    );
    let _ = std::fs::remove_dir_all(&root);
}
