//! O8 restart-budget window: attempts older than `[restart] window` stop
//! counting, so a flapping child that stabilizes can restart again later.

use super::*;

#[test]
fn restart_budget_resets_after_the_manifest_window() {
    let Some(dir) = build_standins("restart-window") else {
        return;
    };
    let sup = step_supervisor();
    let restart = "[restart]\npolicy = \"on-failure\"\nmax_retries = 1\nbackoff = \"1s..4s\"\nwindow = \"5s\"\n";
    let id = install_resolve_start(&sup, &dir.join("standin-crasher"), restart);

    // First crash -> first restart spends the whole budget inside 5s.
    wait_crash(&sup);
    sup.kernel().advance_clock(Duration::from_secs(1));
    assert!(matches!(sup.revive(&id), Ok(Revive::Revived)));

    // Second crash at t=1s: the single attempt is still inside the window.
    wait_crash(&sup);
    sup.kernel().advance_clock(Duration::from_secs(1));
    assert!(
        matches!(sup.revive(&id), Ok(Revive::Parked)),
        "budget is spent while the attempt is inside the 5s window"
    );

    // Advance past the window since the attempt: it ages out, so the budget
    // resets and the bundle may be revived again.
    sup.kernel().advance_clock(Duration::from_secs(5));
    assert!(
        matches!(sup.revive(&id), Ok(Revive::Revived)),
        "an attempt older than the window window stops counting"
    );
    assert_eq!(sup.kernel().counters().process_restarts(), 2);
    assert_eq!(
        sup.kernel().state(&id).expect("active"),
        BundleState::Active
    );
    wait_crash(&sup);
    assert_no_zombie_children();
    let _ = std::fs::remove_dir_all(&dir);
}
