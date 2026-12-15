//! D1 / H1: the declared-major-4 handshake through the REAL install door
//! (D115 ruling 1). The fixture declares `ABI_VERSION_V4`, acquires the
//! kernel-owned runtime context, and walks every slot inside `start`; the
//! post-start echo call also proves the context outlives `start`. The
//! layout pin proves HostAbiV4 is the byte-identical HostAbiV3 prefix plus
//! one pointer, and the liar cell proves an unknown major (99) still parks
//! FAILED at the same shared door.
//!
//! Fixture build discipline mirrors tests/abi_v3_door.rs (cdylibs are not
//! built by `cargo test`), with one difference: `MODUKIT_REQUIRE_V4_FIXTURE`
//! (set by scripts/check-abi-v4.sh) turns a fixture-build failure into a
//! hard red instead of a skip - a door suite whose fixture cannot build must
//! not count as acceptance.

// D104 T2.4: test-scaffolding file; the clippy.toml allow-*-in-tests valve
// exempts #[test] fn bodies only, not plain helper fns in a tests/ target
// (clippy 0.1.99), so the exemption lands here. Production stays denied.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::path::{Path, PathBuf};
use std::process::Command;

use modukit_core::abi::{HostAbiV3, HostAbiV4, NativeService};
use modukit_core::error::KernelError;
use modukit_core::identity::BundleId;
use modukit_core::lifecycle::BundleState;
use modukit_core::manifest::Manifest;
use modukit_core::testhost::TestHost;

const ID: &str = "com.example.modukit.ctxv4";
const SERVICE_ID: &str = "com.example.modukit.ctxv4.svc";
const LIAR_ID: &str = "com.example.modukit.liar";

fn require_fixture() -> bool {
    std::env::var_os("MODUKIT_REQUIRE_V4_FIXTURE").is_some()
}

fn build_fixture(crate_name: &str, lib_stem: &str) -> Option<PathBuf> {
    if std::env::var_os("MODUKIT_SKIP_DLOPEN").is_some() {
        if require_fixture() {
            panic!("MODUKIT_SKIP_DLOPEN is set while the abi-v4 gate requires the fixture");
        }
        eprintln!("SKIPPING: MODUKIT_SKIP_DLOPEN is set");
        return None;
    }
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()? // crates/
        .parent()?; // repo root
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
            if require_fixture() {
                panic!("fixture build failed: {crate_name} exited {s}");
            }
            eprintln!("SKIPPING: fixture build failed: {crate_name} exited {s}");
            return None;
        }
        Err(e) => {
            if require_fixture() {
                panic!("cannot spawn cargo for fixture build: {e}");
            }
            eprintln!("SKIPPING: cannot spawn cargo for fixture build: {e}");
            return None;
        }
    }
    let so = target_dir.join("debug").join(format!("lib{lib_stem}.so"));
    if so.exists() {
        Some(so)
    } else {
        if require_fixture() {
            panic!("expected artifact {} absent", so.display());
        }
        eprintln!("SKIPPING: expected artifact {} absent", so.display());
        None
    }
}

fn manifest_toml(id: &str, artifact: &Path) -> String {
    format!(
        "id = \"{id}\"\nversion = \"0.1.0\"\n[entry]\nkind = \"dl\"\nartifact = \"{}\"\n",
        artifact.display()
    )
}

/// Install/resolve/start a declared-major-4 fixture through the real door
/// and hand back the tracking id. Every fixture-internal assertion lands
/// as a distinct negative start code, surfacing here as BundleStartFailed.
fn start_v4_fixture(kernel: &modukit_core::kernel::Kernel, so: &Path) -> BundleId {
    let manifest = Manifest::from_toml_str(&manifest_toml(ID, so)).expect("manifest parses");
    let id = manifest.id.clone();
    kernel
        .install(manifest)
        .expect("v4 install passes the §2 guard");
    kernel
        .resolve(&id)
        .expect("declared major 4 is accepted at the door");
    assert_eq!(kernel.state(&id).expect("resolved"), BundleState::Starting);
    kernel
        .start(&id)
        .expect("the fixture's v4 context walk must pass every cell");
    assert_eq!(kernel.state(&id).expect("started"), BundleState::Active);
    id
}

/// The layout law the v4 cast rides on: HostAbiV4's first nine fields are
/// the byte-identical HostAbiV3 prefix, and acquire_context rides the tail
/// (D115 ruling 1 - v1/v2/v3 stay byte-identical).
#[test]
fn v4_table_is_the_v3_prefix_plus_acquire_context() {
    assert_eq!(
        HostAbiV3::expected_size(),
        std::mem::size_of::<HostAbiV3>() as u32
    );
    assert_eq!(
        HostAbiV4::expected_size(),
        std::mem::size_of::<HostAbiV4>() as u32
    );
    macro_rules! same {
        ($($field:ident),+ $(,)?) => {
            $(
                assert_eq!(
                    std::mem::offset_of!(HostAbiV4, $field),
                    std::mem::offset_of!(HostAbiV3, $field),
                    concat!("HostAbiV4.", stringify!($field), " moved off the v3 prefix")
                );
            )+
        };
    }
    same!(
        size,
        user,
        register_service,
        bus_publish,
        bus_subscribe,
        bus_recv,
        bus_unsubscribe,
        timer_schedule,
        clock_now,
    );
    assert_eq!(
        std::mem::size_of::<HostAbiV4>(),
        std::mem::size_of::<HostAbiV3>() + std::mem::size_of::<usize>(),
        "exactly one appended acquire_context pointer and nothing else"
    );
    assert_eq!(
        std::mem::offset_of!(HostAbiV4, acquire_context),
        std::mem::size_of::<HostAbiV3>(),
        "acquire_context is the tail slot"
    );
}

/// The full v4 walk through the real dl door: the fixture itself asserts
/// every context slot inside `start`, then the host observes the
/// registration (properties filter), invokes the echo service (which logs
/// through the stored context after `start` returned), and observes the
/// registration release at stop.
#[test]
fn declared_major_4_walks_the_real_door_and_the_context_is_live() {
    let Some(so) = build_fixture("ctxv4", "ctxv4") else {
        return;
    };
    let host = TestHost::new();
    let kernel = host.kernel();
    let id = start_v4_fixture(kernel, &so);

    // Properties registration from the context is filterable host-side.
    let hits = kernel.registry().find("(tier=gold)").expect("filter");
    assert_eq!(hits.len(), 1, "one context registration with tier=gold");
    assert_eq!(hits[0].service_id.as_str(), SERVICE_ID);

    // The echo service came through the context and still answers after
    // start - the body also logs through the stored context.
    let svc = kernel
        .registry()
        .acquire::<NativeService>()
        .expect("echo service from the v4 context");
    assert_eq!(svc.service_id().as_str(), SERVICE_ID);
    let echo = svc
        .invoke("echo", b"v4-door")
        .expect("v1-shaped call over the v4 context");
    assert_eq!(echo, b"v4-door");
    kernel
        .registry()
        .release(&svc)
        .expect("acquire/release pair");

    kernel.stop(&id).expect("stop");
    let hits = kernel.registry().find("(tier=gold)").expect("filter");
    assert!(hits.is_empty(), "stop releases the context registrations");
    kernel.uninstall(&id).expect("uninstall");
    assert_eq!(
        kernel.state(&id).expect("uninstalled"),
        BundleState::Uninstalled
    );
    println!("ABI-V4-DOOR PASS");
}

/// The liar guard stays RED-worthy after the door widened: declaring major
/// 99 is ABI_MISMATCH at resolve and a FAILED parking, with no code run.
#[test]
fn declared_major_99_still_parks_failed_at_the_v4_door() {
    let Some(so) = build_fixture("liar", "liar") else {
        return;
    };
    let kernel = modukit_core::kernel::Kernel::new();
    let manifest =
        Manifest::from_toml_str(&manifest_toml(LIAR_ID, &so)).expect("liar manifest parses");
    let id = manifest.id.clone();
    kernel
        .install(manifest)
        .expect("install passes the §2 guard");

    let err = kernel
        .resolve(&id)
        .expect_err("ABI v99 must never be accepted silently");
    assert!(
        matches!(err, KernelError::AbiMismatch { found, .. } if found == 99),
        "expected typed AbiMismatch(found=99), got: {err}"
    );
    assert_eq!(
        kernel.state(&id).expect("still tracked"),
        BundleState::Failed,
        "unknown ABI version -> FAILED at RESOLVING (04 §3), never a partial start"
    );
}
