//! O7 / D8: the stop-based update path exercised in-process over the real
//! `Kernel` / `Supervisor` doors for both placements:
//! stop -> RESOLVED -> install new artifact -> resolve -> start -> ACTIVE.
//! The gate asserts exactly one `Unregistered -> Registered` pair per update
//! AND that the loaded version actually changed (a plain restart would pass
//! only the pair assertion).

#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::process::Command;

use modukit_core::clock::{Clock, ClockDomain};
use modukit_core::events::ObsEvent;
use modukit_core::executor::{DlopenExecutor, Supervisor};
use modukit_core::introspect::Snapshot;
use modukit_core::kernel::Kernel;
use modukit_core::lifecycle::BundleState;
use modukit_core::manifest::Manifest;
use modukit_core::registry::ServiceEvent;

const ID: &str = "com.example.modukit.demo";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(Path::parent)
        .expect("workspace layout")
        .to_path_buf()
}

fn target_dir() -> PathBuf {
    repo_root().join("out").join("dlopen-test-target")
}

fn build(crate_name: &str) -> Option<bool> {
    if std::env::var_os("MODUKIT_SKIP_DLOPEN").is_some() {
        eprintln!("SKIPPING: MODUKIT_SKIP_DLOPEN is set");
        return None;
    }
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let status = Command::new(&cargo)
        .current_dir(repo_root())
        .args(["build", "-p", crate_name, "--target-dir"])
        .arg(target_dir())
        .env("CARGO_TARGET_DIR", target_dir())
        .status();
    match status {
        Ok(status) => Some(status.success()),
        Err(err) => {
            eprintln!("SKIPPING: cannot spawn cargo: {err}");
            None
        }
    }
}

fn build_example_so() -> Option<PathBuf> {
    match build("example") {
        Some(true) => {}
        Some(false) => {
            eprintln!("SKIPPING: fixture build failed");
            return None;
        }
        None => return None,
    }
    let so = target_dir().join("debug").join("libexample.so");
    so.is_file().then_some(so)
}

fn build_runner() -> PathBuf {
    match build("modukit-runtime") {
        Some(true) => {}
        Some(false) => panic!("modukit-runtime must build"),
        None => panic!("cargo must be spawnable"),
    }
    target_dir().join("debug").join("modukit-run")
}

fn scratch(tag: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("modukit-o7-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("scratch");
    dir
}

/// Copy the built fixture and rewrite its same-length bundle version string
/// in place so the artifact self-report really says `0.2.0`.
fn versioned_artifact(src: &Path, dst: &Path, version: &str) -> PathBuf {
    let mut bytes = std::fs::read(src).expect("read fixture");
    let from = b"0.1.0\0";
    let mut to = version.as_bytes().to_vec();
    to.push(0);
    assert_eq!(from.len(), to.len());
    let count = bytes
        .windows(from.len())
        .filter(|window| *window == from)
        .count();
    assert!(count >= 1, "fixture carries its version string");
    let mut replaced = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if index + from.len() <= bytes.len() && &bytes[index..index + from.len()] == from {
            replaced.extend_from_slice(&to);
            index += from.len();
        } else {
            replaced.push(bytes[index]);
            index += 1;
        }
    }
    bytes = replaced;
    std::fs::write(dst, &bytes).expect("write patched artifact");
    dst.to_path_buf()
}

fn manifest_toml(version: &str, artifact: &Path, runner: Option<&Path>) -> String {
    let entry = match runner {
        Some(runner) => format!(
            "[entry]\nkind = \"exe\"\nartifact = \"{}\"\nrunner = \"{}\"\n",
            artifact.display(),
            runner.display()
        ),
        None => format!(
            "[entry]\nkind = \"dl\"\nartifact = \"{}\"\n",
            artifact.display()
        ),
    };
    format!("id = \"{ID}\"\nversion = \"{version}\"\n{entry}")
}

fn version_of(kernel: &Kernel) -> String {
    let snap = kernel
        .registry()
        .acquire::<Snapshot>()
        .expect("snapshot service");
    let version = snap.all().one(ID).expect("bundle row").version.clone();
    kernel.registry().release(&snap).expect("release");
    version
}

fn service_pair_events(kernel: &Kernel, since_seq: u64) -> Vec<&'static str> {
    kernel
        .observatory()
        .tail(since_seq)
        .events
        .iter()
        .filter_map(|record| match &record.event {
            ObsEvent::Registry(ServiceEvent::Registered { service_id, .. })
                if service_id.as_str() == ID =>
            {
                Some("Registered")
            }
            ObsEvent::Registry(ServiceEvent::Unregistered { service_id, .. })
                if service_id.as_str() == ID =>
            {
                Some("Unregistered")
            }
            _ => None,
        })
        .collect()
}

#[test]
fn dl_update_stop_install_resolve_start_changes_version_with_one_pair() {
    let Some(so) = build_example_so() else {
        return;
    };
    let dir = scratch("dl");
    let v2 = versioned_artifact(&so, &dir.join("bundle-v2.so"), "0.2.0");
    assert_eq!(
        DlopenExecutor::probe_self_report(&v2)
            .unwrap()
            .version
            .as_deref(),
        Some("0.2.0"),
        "the v2 artifact really loads with the new self-report"
    );

    let kernel = Kernel::new();
    let m1 = Manifest::from_toml_str(&manifest_toml("0.1.0", &so, None)).unwrap();
    let id = kernel.install(m1).unwrap();
    kernel.resolve(&id).unwrap();
    kernel.start(&id).unwrap();
    assert_eq!(kernel.state(&id).unwrap(), BundleState::Active);
    assert_eq!(version_of(&kernel), "0.1.0");

    let cursor = kernel.observatory().last_seq();
    kernel.stop(&id).unwrap();
    assert_eq!(kernel.state(&id).unwrap(), BundleState::Resolved);
    let m2 = Manifest::from_toml_str(&manifest_toml("0.2.0", &v2, None)).unwrap();
    kernel.install(m2).unwrap();
    assert_eq!(kernel.state(&id).unwrap(), BundleState::Installed);
    kernel.resolve(&id).unwrap();
    kernel.start(&id).unwrap();
    assert_eq!(kernel.state(&id).unwrap(), BundleState::Active);
    assert_eq!(
        version_of(&kernel),
        "0.2.0",
        "loaded version actually changed"
    );
    assert_eq!(
        service_pair_events(&kernel, cursor),
        vec!["Unregistered", "Registered"],
        "exactly one service pair per update"
    );
    kernel.stop(&id).unwrap();
    kernel.uninstall(&id).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn exe_update_stop_install_resolve_start_changes_version_with_one_pair() {
    let Some(so) = build_example_so() else {
        return;
    };
    let runner = build_runner();
    let dir = scratch("exe");
    let v2 = versioned_artifact(&so, &dir.join("bundle-v2.so"), "0.2.0");

    let sup = Supervisor::with_clock(Clock::new(ClockDomain::Step));
    let m1 = Manifest::from_toml_str(&manifest_toml("0.1.0", &so, Some(&runner))).unwrap();
    let id = sup.kernel().install(m1).unwrap();
    sup.kernel().resolve(&id).unwrap();
    sup.kernel().start(&id).unwrap();
    assert_eq!(sup.kernel().state(&id).unwrap(), BundleState::Active);
    assert_eq!(version_of(sup.kernel()), "0.1.0");

    let cursor = sup.kernel().observatory().last_seq();
    sup.kernel().stop(&id).unwrap();
    assert_eq!(sup.kernel().state(&id).unwrap(), BundleState::Resolved);
    let m2 = Manifest::from_toml_str(&manifest_toml("0.2.0", &v2, Some(&runner))).unwrap();
    sup.kernel().install(m2).unwrap();
    assert_eq!(sup.kernel().state(&id).unwrap(), BundleState::Installed);
    sup.kernel().resolve(&id).unwrap();
    sup.kernel().start(&id).unwrap();
    assert_eq!(sup.kernel().state(&id).unwrap(), BundleState::Active);
    assert_eq!(
        version_of(sup.kernel()),
        "0.2.0",
        "loaded version actually changed"
    );
    assert_eq!(
        service_pair_events(sup.kernel(), cursor),
        vec!["Unregistered", "Registered"],
        "exactly one service pair per update"
    );
    sup.kernel().stop(&id).unwrap();
    sup.kernel().uninstall(&id).unwrap();
    assert_eq!(sup.poll(), Vec::<String>::new(), "runner exited cleanly");
    let _ = std::fs::remove_dir_all(&dir);
}
