//! O8 M2: manifest `start_timeout` / `stop_timeout` are honoured by the exe
//! executor (previously the constants were used and the manifest fields were
//! inert).

use super::*;

fn manifest_with(exe: &Path, extra: &str) -> Manifest {
    let text = format!(
        "id = \"{ID}\"\nversion = \"{VERSION}\"\n{extra}\n[entry]\nkind = \"exe\"\nartifact = \"{}\"\n",
        exe.display()
    );
    Manifest::from_toml_str(&text).expect("fixture manifest must parse")
}

#[test]
fn start_timeout_from_manifest_bounds_the_start_ack() {
    let Some(dir) = build_standins("start-timeout-manifest") else {
        return;
    };
    let sup = step_supervisor();
    let manifest = manifest_with(&dir.join("standin-slow-start"), "start_timeout = \"1s\"");
    let id = manifest.id.clone();
    sup.kernel().install(manifest).expect("install");
    sup.kernel().resolve(&id).expect("spawn + hello");

    let at = Instant::now();
    let err = sup
        .kernel()
        .start(&id)
        .expect_err("START ack past the manifest start_timeout must fail");
    let waited = at.elapsed();
    assert!(matches!(err, KernelError::ProcessCrashed { .. }), "{err}");
    assert_eq!(
        sup.kernel().state(&id).expect("state"),
        BundleState::Failed,
        "start timeout lands the FAILED edge"
    );
    assert!(
        waited < Duration::from_millis(1900),
        "1s manifest start_timeout must beat the 2s child sleep, waited {waited:?}"
    );
    assert_no_zombie_children();
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn stop_timeout_from_manifest_bounds_stop_ack_wait() {
    let Some(dir) = build_standins("stop-timeout-manifest") else {
        return;
    };
    let sup = step_supervisor();
    let manifest = manifest_with(&dir.join("standin-slow-stop"), "stop_timeout = \"3s\"");
    let id = manifest.id.clone();
    sup.kernel().install(manifest).expect("install");
    sup.kernel().resolve(&id).expect("spawn + hello");
    sup.kernel().start(&id).expect("start");

    let at = Instant::now();
    sup.kernel()
        .stop(&id)
        .expect("a 1.5s stop ack fits inside the manifest stop_timeout of 3s");
    let waited = at.elapsed();
    assert_eq!(
        sup.kernel().state(&id).expect("state"),
        BundleState::Resolved
    );
    assert!(
        waited >= Duration::from_millis(1400),
        "the child really slept past the old 1s constant, waited {waited:?}"
    );
    assert_no_zombie_children();
    let _ = std::fs::remove_dir_all(&dir);
}
