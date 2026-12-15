//! D4 / H3: the exe REGISTER path must not impersonate a platform service.
//! The stand-in announces `org.modukit.snapshot`; the shared registry door
//! refuses it, the bundle lands FAILED, and the real platform snapshot stays
//! the only registration under that id.

use super::*;

use modukit_core::registry::RegistryError;

#[test]
fn exe_register_of_reserved_platform_id_is_refused_at_the_shared_door() {
    let Some(dir) = build_standins("reserved") else {
        return;
    };
    let sup = step_supervisor();
    let manifest = parse_manifest(&dir.join("standin-register-reserved"), "");
    let id = manifest.id.clone();
    sup.kernel().install(manifest).expect("install");
    sup.kernel().resolve(&id).expect("spawn + HELLO");

    let err = sup
        .kernel()
        .start(&id)
        .expect_err("a bundle REGISTER in org.modukit.* must be refused");
    assert!(
        matches!(
            &err,
            KernelError::Registry(RegistryError::ReservedServiceId { service_id })
                if service_id == "org.modukit.snapshot"
        ),
        "expected typed ReservedServiceId, got {err}"
    );
    assert_eq!(
        sup.kernel().state(&id).expect("tracked"),
        BundleState::Failed,
        "the refused start lands FAILED"
    );
    let count = sup
        .kernel()
        .registry()
        .snapshot()
        .iter()
        .filter(|s| s.service_id.as_str() == "org.modukit.snapshot")
        .count();
    assert_eq!(count, 1, "the real platform snapshot stays the only one");
    sup.kernel().uninstall(&id).expect("uninstall");
    assert_no_zombie_children();
    std::fs::remove_dir_all(&dir).expect("cleanup scratch");
}
