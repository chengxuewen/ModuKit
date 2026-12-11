//! config_demo - the ConfigAdmin topic example (bundle-management-plan
//! example-volume sweep, ruling B1; the hot-lane + persistence walk).
//!
//! The D29 contract: only keys a bundle DECLARED in its `config_live` are
//! hot-applyable; accepted keys persist across restarts and publish on
//! `config/<bundle-id>` (LatestValue - a late joiner reads the current
//! value). This demo walks the whole grammar:
//!   part 1, a bare ConfigAdmin over a temp root:
//!     declare [interval] -> set interval OK + a subscriber received it
//!     set an UNDECLARED key -> typed NotLive refusal (the liar enforcement)
//!     a NEW admin over the same persistence root reads the value back
//!   part 2, the KERNEL path (K4/K5, kernel-gaps-plan):
//!     a real installed bundle -> its `[config]` default seeds the store
//!     -> set_config publishes `config/<bundle-id>` -> the value persists in
//!     `<data>/<bundle-id>/config.toml` -> uninstall removes the slot + value
//! Gated by `scripts/demo-rs-examples.sh` and `scripts/demo-wave2-config.sh`
//! on the final `CONFIG-DEMO PASS` line.
//!
//! C0 observed-RED lever, documented at exactly ONE named point below
//! (`DEMO_CONFIG_SABOTAGE`): the kernel-path subscriber is never attached, so
//! the `config/<bundle-id>` assertion reds and no PASS line prints:
//!   DEMO_CONFIG_SABOTAGE=1 bash scripts/demo-wave2-config.sh   # expect RED

use std::path::{Path, PathBuf};
use std::process::Command;

use modukit_core::bundle::BundleInstaller;
use modukit_core::bus::Bus;
use modukit_core::clock::{Clock, ClockDomain};
use modukit_core::config::ConfigAdmin;
use modukit_core::executor::DlopenExecutor;
use modukit_core::identity::{BundleId, TopicId};
use modukit_core::kernel::Kernel;
use modukit_core::sha256;
use std::sync::Arc;

/// The `example` fixture's own id (the D7 cross-check requires the deploy
/// tier to agree with the artifact's self-report).
const LANDING_ID: &str = "com.example.modukit.demo";

fn bundle(name: &str) -> BundleId {
    BundleId::new(format!("com.acme.{name}"))
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the examples package lives at <repo>/examples")
        .to_path_buf()
}

/// The dlopen fixture-build pattern (`tests/dlopen_kernel.rs`), minus the
/// skip escape: this binary feeds two standing gates, an unbuilt fixture is
/// fatal.
fn build_so(crate_name: &str, lib_stem: &str) -> PathBuf {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let target = repo_root()
        .join("build")
        .join("scratch")
        .join("dlopen-test-target");
    let status = Command::new(&cargo)
        .current_dir(repo_root())
        .args(["build", "-p", crate_name, "--target-dir"])
        .arg(&target)
        .env("CARGO_TARGET_DIR", &target)
        .status()
        .expect("demo gate: cargo must be spawnable to build fixtures");
    assert!(
        status.success(),
        "demo gate: fixture build failed: {status}"
    );
    let so = target.join("debug").join(format!("lib{lib_stem}.so"));
    assert!(so.is_file(), "demo gate: artifact {} missing", so.display());
    so
}

/// One staged bundle whose manifest carries BOTH `config_live` (the hot keys)
/// and `[config]` (the shipped defaults) - the K5 split under one file.
fn stage_config_bundle(staging: &Path, artifact_src: &Path) -> PathBuf {
    let dir = staging.join("demo");
    std::fs::create_dir_all(&dir).expect("demo gate: staging bundle dir");
    let member = dir.join("bundle.so");
    std::fs::copy(artifact_src, &member).expect("demo gate: copy artifact");
    let hash = sha256::to_hex(&sha256::hash_file(&member).expect("demo gate: hash member"));
    let size = std::fs::metadata(&member)
        .expect("demo gate: stat member")
        .len();
    let toml = format!(
        "id = \"{LANDING_ID}\"\nversion = \"0.1.0\"\nconfig_live = [\"interval\"]\n\
         [entry]\nkind = \"dl\"\nartifact = \"bundle.so\"\n\n[config]\n\
         interval = \"100ms\"\n\n[[files]]\npath = \"bundle.so\"\n\
         sha256 = \"{hash}\"\nsize = {size}\n"
    );
    std::fs::write(dir.join("modukit.toml"), toml).expect("demo gate: write modukit.toml");
    dir
}

fn main() {
    println!("=== ModuKit ConfigAdmin demo ===");
    let dir = std::env::temp_dir().join(format!("modukit-config-demo-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).expect("the demo territory creates");

    let bus = Arc::new(Bus::new());
    let sensor = bundle("sensor");
    let admin = ConfigAdmin::new()
        .with_bus(Arc::clone(&bus))
        .with_persistence(dir.clone());

    // 1. declare: the manifest's config_live = ["interval"] equivalent.
    admin.declare(sensor.clone(), vec!["interval".into()]);

    // 2. a late subscriber to the hot topic (LatestValue: it will receive
    //    the current value the moment it subscribes - after the set below).
    // the hot-lane topic rides the unpublish-validated constructor
    // (config.rs parity: the bus publish path is deliberately unvalidated)
    let topic = TopicId::new(format!("config/{}", sensor.as_str()));
    let mut rx = bus.subscribe(&topic).expect("the topic subscribes");

    // 3. set a declared key: stored, persisted, published.
    admin
        .set(&sensor, "interval", "250ms")
        .expect("a declared key hot-applies");
    assert_eq!(admin.get(&sensor, "interval").as_deref(), Some("250ms"));

    // 4. an undeclared key is refused OUTRIGHT - stored nowhere, published
    //    nowhere. This is the liar-family enforcement point.
    match admin.set(&sensor, "threshold", "high") {
        Err(modukit_core::config::ConfigError::NotLive { key, .. }) => {
            println!("  NotLive refusal for {key:?} (the undeclared key)");
        }
        other => panic!("an undeclared key must be refused, got {other:?}"),
    }
    assert!(
        admin.get(&sensor, "threshold").is_none(),
        "the refusal stored nothing"
    );

    // 5. the hot topic carried the accepted value (LatestValue discipline).
    //    The payload is the line codec: key TAB value NEWLINE
    //    (config.rs publishes format!("{key}\t{value}\n")).
    let v = rx.try_recv().expect("the hot lane delivered");
    assert_eq!(v, b"interval\t250ms\n", "the line-codec payload matches");

    // 6. persistence: a NEW admin over the same root reads the value back -
    //    the deploy source of truth outlives one process.
    let reloaded = ConfigAdmin::new().with_persistence(dir.clone());
    assert_eq!(
        reloaded.get(&sensor, "interval").as_deref(),
        Some("250ms"),
        "the value survives a restart via the persistence root"
    );

    let _ = std::fs::remove_dir_all(&dir);

    // ---- part 2: the kernel path (K4/K5) ----
    println!("=== kernel path: install -> default -> set -> event -> uninstall ===");
    let so = build_so("example", "example");
    let root = std::env::temp_dir().join(format!(
        "modukit-config-landing-demo-{}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("staging")).expect("demo gate: staging root");
    stage_config_bundle(&root.join("staging"), &so);
    let installer = BundleInstaller::open(&root, None).expect("demo gate: deploy config");
    let installed = installer.install("demo").expect("demo gate: clean install");
    let id = installed.id.clone();

    // The kernel KNOWS the install tree: its config root is the installer's
    // data directory (K4), so persistence and uninstall touch the same slot.
    let kernel = Kernel::with_clock_and_executor_at_root(
        Clock::new(ClockDomain::Step),
        Box::new(DlopenExecutor::new()),
        root.join("data"),
    );
    kernel
        .install(installed.manifest.clone())
        .expect("demo gate: kernel install");
    assert_eq!(
        kernel.get_config(&id, "interval").as_deref(),
        Some("100ms"),
        "the manifest's shipped [config] default seeds the store (K5)"
    );

    // C0 lever, ONE named point: with DEMO_CONFIG_SABOTAGE set the subscriber
    // is never attached, so the event assertion below must red.
    let sabotage = std::env::var_os("DEMO_CONFIG_SABOTAGE").is_some();
    let hot_topic = TopicId::new(format!("config/{}", id.as_str()));
    let mut hot_rx = (!sabotage).then(|| {
        kernel
            .bus()
            .subscribe(&hot_topic)
            .expect("demo gate: the kernel bus subscribes")
    });

    kernel
        .set_config(&id, "interval", "250ms")
        .expect("demo gate: declared key hot-applies");
    let delivered = hot_rx.as_mut().is_some_and(|rx| {
        rx.try_recv()
            .is_some_and(|bytes| bytes == b"interval\t250ms\n")
    });
    assert!(
        delivered,
        "the config/<bundle-id> event reached the kernel-bus subscriber"
    );

    let slot = root.join("data").join(id.as_str());
    assert!(
        slot.join("config.toml").is_file(),
        "the value persisted into <data>/<id>/config.toml (K4)"
    );

    kernel.uninstall(&id).expect("demo gate: kernel uninstall");
    assert_eq!(
        kernel.get_config(&id, "interval"),
        None,
        "the in-memory value is dropped"
    );
    installer
        .uninstall(&id)
        .expect("demo gate: installer uninstall");
    assert!(
        !slot.exists(),
        "uninstall removed the data slot WITH the config"
    );
    let _ = std::fs::remove_dir_all(&root);

    println!("CONFIG-DEMO PASS");
}
