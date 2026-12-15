//! D2 / H4: a crashed exe child must not leave dead services advertised.
//! The fixture registers one service (REGISTER then crash after the START
//! ack), a dependent declares `on_down = block` on it, and the crash-watch
//! poll REAPS the child. Proxies must leave the registry at reap (one
//! Unregistered event), the dependent's on_down policy must fire, and the
//! crashed handle stays RETAINED in FAILED (the Drop path never runs).

use super::*;

use modukit_core::events::ObsEvent;
use modukit_core::identity::ServiceId;
use modukit_core::registry::ServiceEvent;

const PROVIDER_ID: &str = ID;
const DEPENDENT_ID: &str = "com.example.proc.dependent";
const SERVICE: &str = "com.example.proc.stand-in.svc";

#[test]
fn crashed_exe_child_drops_proxies_at_reap_and_fires_on_down_with_handle_retained() {
    let Some(dir) = build_standins("presence") else {
        return;
    };
    let sup = step_supervisor();

    let provider_toml = format!(
        "id = \"{PROVIDER_ID}\"\nversion = \"{VERSION}\"\n[entry]\nkind = \"exe\"\n\
         artifact = \"{}\"\n",
        dir.join("standin-register-crasher").display()
    );
    let provider = Manifest::from_toml_str(&provider_toml).expect("provider manifest parses");
    let provider_id = provider.id.clone();
    sup.kernel().install(provider).expect("provider install");
    sup.kernel()
        .resolve(&provider_id)
        .expect("provider spawn + HELLO");
    sup.kernel()
        .start(&provider_id)
        .expect("provider START ack + REGISTER proxy");
    let service_id = ServiceId::new(SERVICE.to_string());
    assert!(
        sup.kernel().registry().lookup(&service_id).is_some(),
        "the REGISTERed proxy is advertised while the provider runs"
    );

    let dep_toml = format!(
        "id = \"{DEPENDENT_ID}\"\nversion = \"{VERSION}\"\n[entry]\nkind = \"exe\"\n\
         artifact = \"{}\"\n[[requires]]\nservice = \"{SERVICE}\"\nrequired = true\n\
         on_down = \"block\"\n",
        dir.join("standin-dependent").display()
    );
    let dep = Manifest::from_toml_str(&dep_toml).expect("dependent manifest parses");
    let dep_id = dep.id.clone();
    sup.kernel().install(dep).expect("dependent install");
    sup.kernel().resolve(&dep_id).expect("dependent resolve");
    sup.kernel().start(&dep_id).expect("dependent start");
    assert_eq!(
        sup.kernel().state(&dep_id).expect("dependent active"),
        BundleState::Active
    );

    // Act: the provider self-exits after the START ack; the watcher reaps it.
    assert_eq!(wait_crash(&sup), vec![PROVIDER_ID.to_string()]);

    // Assert: the FAILED handle is still retained in the table (its Drop
    // never ran), the proxy is gone at reap, the Unregistered event landed,
    // and the dependent's on_down policy fired.
    assert_eq!(
        sup.kernel()
            .state(&provider_id)
            .expect("provider trackable"),
        BundleState::Failed,
        "crashed provider stays in FAILED with its handle retained"
    );
    assert!(
        sup.kernel().registry().lookup(&service_id).is_none(),
        "dead child's proxy must not stay advertised after reap"
    );
    let unregistered = sup
        .kernel()
        .observatory()
        .tail(0)
        .events
        .iter()
        .any(|record| {
            matches!(
                &record.event,
                ObsEvent::Registry(ServiceEvent::Unregistered { service_id, .. })
                    if service_id.as_str() == SERVICE
            )
        });
    assert!(
        unregistered,
        "the proxy drop must emit Unregistered (invariant 5)"
    );
    assert_eq!(
        sup.kernel().state(&dep_id).expect("dependent state"),
        BundleState::Resolved,
        "on_down = block stops the dependent when its provider vanishes"
    );
    let err = sup
        .kernel()
        .start(&dep_id)
        .expect_err("the blocked dependent must not start while the dep is absent");
    assert!(
        matches!(err, KernelError::DependencyBlocked { .. }),
        "expected typed DependencyBlocked, got {err}"
    );

    // Cleanup goes through uninstall; the retained handle's Drop runs there.
    sup.kernel()
        .uninstall(&dep_id)
        .expect("dependent uninstall");
    sup.kernel()
        .uninstall(&provider_id)
        .expect("provider uninstall");
    assert_no_zombie_children();
    std::fs::remove_dir_all(&dir).expect("cleanup scratch");
}
