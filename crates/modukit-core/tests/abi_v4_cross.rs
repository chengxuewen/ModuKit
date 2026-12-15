//! D1 / H1 exe cross column: the SAME declared-major-4 fixture walks its
//! runtime-context door inside the real shadow-runner across the exe wall
//! (Supervisor -> ProcessExecutor -> modukit-run -> embedded kernel ->
//! HostAbiV4). The fixture's `start` IS the assertion suite: any context
//! slot disagreement parks a distinct negative start code. Harness
//! discipline mirrors tests/abi_v2_cross.rs (a fixture build failure skips
//! cleanly; the runner is a workspace member and its build failure is fatal;
//! scripts/check-abi-v4.sh requires the PASS marker so a skip cannot green).

// D104 T2.4: test-scaffolding file; the clippy.toml allow-*-in-tests valve
// exempts #[test] fn bodies only, not plain helper fns in a tests/ target
// (clippy 0.1.99), so the exemption lands here. Production stays denied.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::process::Command;

use modukit_core::executor::{ProxyService, Supervisor};
use modukit_core::lifecycle::BundleState;
use modukit_core::manifest::Manifest;

const ID: &str = "com.example.modukit.ctxv4";
const VERSION: &str = "0.1.0";
const SERVICE_ID: &str = "com.example.modukit.ctxv4.svc";

fn require_fixture() -> bool {
    std::env::var_os("MODUKIT_REQUIRE_V4_FIXTURE").is_some()
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("workspace layout: crates/modukit-core")
        .to_path_buf()
}

fn target_dir() -> PathBuf {
    repo_root().join("out").join("abi-v4-cross-target")
}

fn cargo_build(args: &[&str]) -> Option<bool> {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let dir = target_dir();
    let status = Command::new(&cargo)
        .current_dir(repo_root())
        .args(args)
        .arg("--target-dir")
        .arg(&dir)
        .env("CARGO_TARGET_DIR", &dir)
        .status();
    match status {
        Ok(s) => Some(s.success()),
        Err(e) => {
            eprintln!("SKIPPING: cannot spawn cargo: {e}");
            None
        }
    }
}

fn build_ctxv4_so() -> Option<PathBuf> {
    if std::env::var_os("MODUKIT_SKIP_DLOPEN").is_some() {
        if require_fixture() {
            panic!("MODUKIT_SKIP_DLOPEN is set while the abi-v4 gate requires the fixture");
        }
        eprintln!("SKIPPING: MODUKIT_SKIP_DLOPEN is set");
        return None;
    }
    match cargo_build(&["build", "-p", "ctxv4"]) {
        Some(true) => {}
        Some(false) => {
            if require_fixture() {
                panic!("fixture build failed: ctxv4");
            }
            eprintln!("SKIPPING: fixture build failed");
            return None;
        }
        None => {
            if require_fixture() {
                panic!("cannot spawn cargo for fixture build");
            }
            return None;
        }
    }
    let so = target_dir().join("debug").join("libctxv4.so");
    if so.is_file() {
        Some(so)
    } else {
        if require_fixture() {
            panic!("expected artifact {} absent", so.display());
        }
        eprintln!("SKIPPING: expected artifact {} absent", so.display());
        None
    }
}

fn build_runner() -> PathBuf {
    let bin = target_dir().join("debug").join("modukit-run");
    match cargo_build(&["build", "-p", "modukit-runtime"]) {
        Some(true) => {}
        Some(false) => panic!("modukit-runtime must build (workspace member)"),
        None => panic!("cargo must be spawnable to build the runner"),
    }
    assert!(bin.is_file(), "runner missing at {}", bin.display());
    bin
}

fn manifest(so: &Path, runner: &Path) -> Manifest {
    Manifest::from_toml_str(&format!(
        "id = \"{ID}\"\nversion = \"{VERSION}\"\n[entry]\nkind = \"exe\"\n\
         artifact = \"{}\"\nrunner = \"{}\"\n",
        so.display(),
        runner.display()
    ))
    .expect("cross-suite manifest parses")
}

#[test]
fn wall_out_v4_context_door_passes_inside_the_real_runner() {
    let Some(so) = build_ctxv4_so() else {
        return;
    };
    let runner = build_runner();
    let sup = Supervisor::new();
    let m = manifest(&so, &runner);
    let id = m.id.clone();
    sup.kernel().install(m).expect("exe install door");
    sup.kernel()
        .resolve(&id)
        .expect("spawn + HELLO (the runner's shared v4 guard accepts the artifact)");
    sup.kernel()
        .start(&id)
        .expect("the fixture's v4 context walk must hold across the wall");
    assert_eq!(
        sup.kernel().state(&id).expect("tracked"),
        BundleState::Active
    );

    // The context registration crossed as the runner's REGISTER frame; the
    // parent proxy answers the echo method (the child's echo body also logs
    // through the stored context after start).
    let svc = sup
        .kernel()
        .registry()
        .acquire::<ProxyService>()
        .expect("the runner's service proxy");
    assert_eq!(svc.service_id().as_str(), SERVICE_ID);
    let echo = svc
        .invoke("echo", b"v4-cross")
        .expect("proxy call across the wall");
    assert_eq!(echo, b"v4-cross");
    sup.kernel()
        .registry()
        .release(&svc)
        .expect("acquire/release pair");

    sup.kernel().stop(&id).expect("cooperative stop");
    sup.kernel().uninstall(&id).expect("uninstall");
    println!("ABI-V4-CROSS PASS");
}
