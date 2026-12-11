//! K1 (kernel-gaps-plan): dependency waiting semantics.
//!
//! Three behaviours the volume rules on:
//! - `wait` (the default, R3) parks an absent-dependency consumer on the
//!   `Resolved` tier and the presence edge advances it inside the caller's
//!   stack (the pair case lives in `tests/two_bundle.rs`);
//! - `failfast` (the labelled local extension) takes the FAILED edge and the
//!   presence edge never revives it;
//! - a waiting CHAIN advances in one public call: the provider's registration
//!   wakes the middle bundle, whose own registration wakes the last one, all
//!   under the single `dm_depth` guard - no manual `dm_drain` anywhere.

// D104 T2.4: test-scaffolding file; the clippy.toml allow-*-in-tests valve
// exempts #[test] fn bodies only, not plain helper fns in a tests/ target
// (clippy 0.1.99), so the exemption lands here. Production stays denied.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::process::Command;

use modukit_core::error::KernelError;
use modukit_core::kernel::Kernel;
use modukit_core::lifecycle::BundleState;
use modukit_core::manifest::Manifest;

const PROVIDER_ID: &str = "com.example.modukit.provider.fixture";
/// The service the provider fixture registers at `start`.
const PROVIDER_SERVICE: &str = "com.example.modukit.provider";
/// The service the `example` fixture registers at `start`.
const FIXTURE_SERVICE: &str = "com.example.modukit.demo";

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

fn manifest_toml(id: &str, artifact: &Path) -> String {
    format!(
        "id = \"{id}\"\nversion = \"0.1.0\"\n[entry]\nkind = \"dl\"\nartifact = \"{}\"\n",
        artifact.display()
    )
}

fn require_manifest(id: &str, artifact: &Path, service: &str, policy: Option<&str>) -> String {
    let policy_line = policy.map_or_else(String::new, |p| format!("policy = \"{p}\"\n"));
    format!(
        "{}\n[[requires]]\nservice = \"{service}\"\nrequired = true\n{policy_line}",
        manifest_toml(id, artifact)
    )
}

#[test]
fn failfast_dependency_failure_parks_failed_and_never_advances() {
    let Some(provider_so) = build_fixture("provider", "provider") else {
        eprintln!("SKIPPING: provider fixture build failed");
        return;
    };
    let Some(consumer_so) = build_fixture("example", "example") else {
        eprintln!("SKIPPING: consumer fixture build failed");
        return;
    };
    let kernel = Kernel::new();

    let provider_toml = manifest_toml(PROVIDER_ID, &provider_so);
    let provider = kernel
        .install(Manifest::from_toml_str(&provider_toml).expect("provider manifest parses"))
        .expect("install the provider");
    kernel.resolve(&provider).expect("provider resolves");

    let consumer_toml = require_manifest(
        "com.example.modukit.consumer.fixture",
        &consumer_so,
        PROVIDER_SERVICE,
        Some("failfast"),
    );
    let consumer = kernel
        .install(Manifest::from_toml_str(&consumer_toml).expect("consumer manifest parses"))
        .expect("install the consumer");

    // R3: `failfast` is the local extension - the absent dependency is a
    // failure, not a wait.
    let res = kernel.resolve(&consumer);
    assert!(
        matches!(res, Err(KernelError::DependencyMissing { .. })),
        "failfast resolve reports the missing dependency, got {res:?}"
    );
    assert_eq!(
        kernel.state(&consumer).expect("consumer is tracked"),
        BundleState::Failed,
        "failfast parks FAILED (R3), never Resolved"
    );

    // The provider appearing is not a licence to run a failed bundle.
    kernel.start(&provider).expect("provider starts");
    assert_eq!(
        kernel.state(&consumer).expect("consumer is tracked"),
        BundleState::Failed,
        "the presence edge does not revive a failfast failure"
    );
}

#[test]
fn waiting_chain_advances_every_link_in_one_start_call() {
    let Some(provider_so) = build_fixture("provider", "provider") else {
        eprintln!("SKIPPING: provider fixture build failed");
        return;
    };
    let Some(fixture_so) = build_fixture("example", "example") else {
        eprintln!("SKIPPING: fixture build failed");
        return;
    };
    let kernel = Kernel::new();

    let provider = kernel
        .install(
            Manifest::from_toml_str(&manifest_toml(PROVIDER_ID, &provider_so))
                .expect("provider manifest parses"),
        )
        .expect("install the provider");
    kernel.resolve(&provider).expect("provider resolves");

    // Middle link: waits on the provider's service, registers FIXTURE_SERVICE
    // when it finally starts.
    let mid_toml = require_manifest(
        "com.example.modukit.chain.mid",
        &fixture_so,
        PROVIDER_SERVICE,
        None,
    );
    let mid = kernel
        .install(Manifest::from_toml_str(&mid_toml).expect("mid manifest parses"))
        .expect("install the middle link");
    let mid_wait = kernel.resolve(&mid);
    assert!(
        matches!(mid_wait, Err(KernelError::DependencyMissing { .. })),
        "the middle link waits, got {mid_wait:?}"
    );
    assert_eq!(
        kernel.state(&mid).expect("middle link is tracked"),
        BundleState::Resolved
    );

    // Last link: waits on the service the middle link will register, so it can
    // only advance AFTER the middle link starts - the nested drain case.
    let leaf_toml = require_manifest(
        "com.example.modukit.chain.leaf",
        &fixture_so,
        FIXTURE_SERVICE,
        None,
    );
    let leaf = kernel
        .install(Manifest::from_toml_str(&leaf_toml).expect("leaf manifest parses"))
        .expect("install the last link");
    let leaf_wait = kernel.resolve(&leaf);
    assert!(
        matches!(leaf_wait, Err(KernelError::DependencyMissing { .. })),
        "the last link waits on a service nobody registered yet, got {leaf_wait:?}"
    );
    assert_eq!(
        kernel.state(&leaf).expect("last link is tracked"),
        BundleState::Resolved
    );

    // ONE public call: provider -> middle -> leaf, all inside this stack.
    kernel.start(&provider).expect("provider starts");
    assert_eq!(
        kernel.state(&mid).expect("middle link is tracked"),
        BundleState::Active,
        "the middle link is ACTIVE when the provider start returns"
    );
    assert_eq!(
        kernel.state(&leaf).expect("last link is tracked"),
        BundleState::Active,
        "the last link is ACTIVE too - the chain advanced under the depth guard"
    );
}
