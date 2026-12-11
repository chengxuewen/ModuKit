//! K2 (kernel-gaps-plan): the two-bundle harness the repo never had.
//!
//! ONE kernel installs a provider fixture AND a consumer fixture; the
//! consumer's required service does not exist yet, so `resolve` parks it on
//! the `Resolved` tier (R1) instead of failing. Starting the provider through
//! the public verb must advance the waiting consumer to `ACTIVE` BY THE TIME
//! `start` RETURNS (R4: advancement inside the caller's stack) - the test
//! deliberately never calls `dm_drain` itself, so a missing verb-tail drain
//! reddens the decisive assertion.

// D104 T2.4: test-scaffolding file; the clippy.toml allow-*-in-tests valve
// exempts #[test] fn bodies only, not plain helper fns in a tests/ target
// (clippy 0.1.99), so the exemption lands here. Production stays denied.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::process::Command;

use modukit_core::error::KernelError;
use modukit_core::identity::ServiceId;
use modukit_core::kernel::Kernel;
use modukit_core::lifecycle::BundleState;
use modukit_core::manifest::Manifest;

const PROVIDER_ID: &str = "com.example.modukit.provider.fixture";
const CONSUMER_ID: &str = "com.example.modukit.consumer.fixture";
/// The service the provider fixture registers at `start` and the consumer
/// fixture requires (test-bundles/rs/provider/src/lib.rs).
const PROVIDER_SERVICE: &str = "com.example.modukit.provider";
/// The service the consumer fixture (`example`) registers at `start`.
const CONSUMER_SERVICE: &str = "com.example.modukit.demo";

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

#[test]
fn provider_start_activates_a_waiting_consumer_before_it_returns() {
    let Some(provider_so) = build_fixture("provider", "provider") else {
        eprintln!("SKIPPING: provider fixture build failed");
        return;
    };
    let Some(consumer_so) = build_fixture("example", "example") else {
        eprintln!("SKIPPING: consumer fixture build failed");
        return;
    };
    let kernel = Kernel::new();

    // The provider bundle first: resolved with no dependencies of its own.
    let provider_toml = manifest_toml(PROVIDER_ID, &provider_so);
    let provider = kernel
        .install(Manifest::from_toml_str(&provider_toml).expect("provider manifest parses"))
        .expect("install the provider");
    kernel.resolve(&provider).expect("provider resolves");

    // The consumer bundle requires a service nobody has registered yet.
    let consumer_toml = format!(
        "{}\n[[requires]]\nservice = \"{PROVIDER_SERVICE}\"\nrequired = true\n",
        manifest_toml(CONSUMER_ID, &consumer_so)
    );
    let consumer = kernel
        .install(Manifest::from_toml_str(&consumer_toml).expect("consumer manifest parses"))
        .expect("install the consumer");

    // R1: the missing required dependency parks the consumer on the Resolved
    // tier (resolved-but-not-started), never on Failed.
    let wait = kernel.resolve(&consumer);
    assert!(
        matches!(wait, Err(KernelError::DependencyMissing { .. })),
        "resolve reports the missing dependency, got {wait:?}"
    );
    assert_eq!(
        kernel.state(&consumer).expect("consumer is tracked"),
        BundleState::Resolved,
        "a missing required dependency parks the bundle Resolved (R1)"
    );

    // R2: a manual start while waiting is refused with the existing code and
    // leaves the parking untouched.
    let refused = kernel.start(&consumer);
    assert!(
        matches!(refused, Err(KernelError::DependencyMissing { .. })),
        "start while waiting is refused with DEPENDENCY_MISSING, got {refused:?}"
    );
    assert_eq!(
        kernel.state(&consumer).expect("consumer is tracked"),
        BundleState::Resolved,
        "the refusal keeps the waiting bundle parked"
    );

    // R4: the provider's start returns services AND drains the monitor inside
    // this call stack - the waiting consumer must be ACTIVE right here.
    kernel.start(&provider).expect("provider starts");
    assert_eq!(
        kernel.state(&consumer).expect("consumer is tracked"),
        BundleState::Active,
        "the consumer is ACTIVE when provider start() returns, with no manual dm_drain"
    );
    assert!(
        kernel
            .registry()
            .lookup(&ServiceId::new(CONSUMER_SERVICE.to_string()))
            .is_some(),
        "the consumer's own start() ran and registered its service"
    );
}
