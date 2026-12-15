//! O1 read-only monitors: `modukit status` and `modukit graph` (PLAN §10).
//!
//! Zero kernel growth: both commands are downstream consumers of the
//! shipped introspect trio, registry, bus and counters, booting the exe-only
//! `Supervisor` (dl bundles are not served by O1). The boot/one-shot flow is
//! copied from `modukit-runtime/src/host.rs` (same source as host.rs; the
//! runtime has no lib target and its `run_ops` is bin-private).

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use modukit_core::clock::{Clock, ClockDomain};
use modukit_core::error::KernelError;
use modukit_core::executor::Supervisor;
use modukit_core::identity::BundleId;
use modukit_core::introspect::{HostView, Snapshot};
use modukit_core::kernel::Kernel;
use modukit_core::lifecycle::BundleState;
use modukit_core::manifest::{Manifest, PlacementKind};

/// The three D32 graph views; `Diff` is the default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphView {
    Declared,
    Observed,
    Diff,
}

fn load_manifest(path: &str) -> Result<Manifest, String> {
    let text = std::fs::read_to_string(Path::new(path)).map_err(|e| format!("read {path}: {e}"))?;
    let mut manifest = Manifest::from_toml_str(&text).map_err(|e| format!("parse {path}: {e}"))?;
    // Same source as host.rs: resolve a bundle-relative artifact against the
    // manifest's own directory (absolute installer paths pass through).
    if Path::new(&manifest.entry.artifact).is_relative() {
        let base = Path::new(path).parent().unwrap_or_else(|| Path::new(""));
        manifest.entry.artifact = base
            .join(&manifest.entry.artifact)
            .to_string_lossy()
            .into_owned();
    }
    Ok(manifest)
}

/// Boot the manifests on the exe-only Supervisor (install all, resolve all,
/// then start what is STARTING; waiting dependents advance through the
/// kernel's own DM drain).
fn boot_all(manifests: &[Manifest]) -> Result<(Supervisor, Vec<BundleId>), String> {
    let sup = Supervisor::with_clock(Clock::new(ClockDomain::Real));
    let mut ids = Vec::new();
    for manifest in manifests {
        match sup.kernel().install(manifest.clone()) {
            Ok(id) => ids.push(id),
            Err(err) => {
                shutdown(&sup, &ids);
                return Err(format!("install {}: {err}", manifest.id));
            }
        }
    }
    for id in &ids {
        if let Err(err) = sup.kernel().resolve(id)
            && !matches!(err, KernelError::DependencyMissing { .. })
        {
            eprintln!("modukit: resolve {id}: {err}");
        }
    }
    for id in &ids {
        if matches!(sup.kernel().state(id), Ok(BundleState::Starting))
            && let Err(err) = sup.kernel().start(id)
        {
            eprintln!("modukit: start {id}: {err}");
        }
    }
    Ok((sup, ids))
}

fn shutdown(sup: &Supervisor, ids: &[BundleId]) {
    for id in ids.iter().rev() {
        let _ = sup.kernel().stop(id);
        let _ = sup.kernel().uninstall(id);
    }
}

fn capture_host_view(kernel: &Kernel) -> Result<HostView, String> {
    let snap = kernel
        .registry()
        .acquire::<Snapshot>()
        .ok_or_else(|| "org.modukit.snapshot service unavailable".to_string())?;
    let view = snap.all();
    let _ = kernel.registry().release(&snap);
    Ok(view)
}

/// `modukit status <manifest.toml>`: boot ONE exe bundle and print a
/// one-screen snapshot over the shipped trio/ledger/counters.
///
/// # Errors
///
/// Manifest read/parse/install failures and non-exe manifests.
pub fn status(path: &str) -> Result<(), String> {
    let manifest = load_manifest(path)?;
    if manifest.entry.kind != PlacementKind::Exe {
        return Err(format!(
            "status serves exe manifests only (got {})",
            manifest.entry.kind
        ));
    }
    let (sup, ids) = boot_all(std::slice::from_ref(&manifest))?;
    let captured = capture_host_view(sup.kernel());
    shutdown(&sup, &ids);
    let mut view = captured?;
    view.bundles.sort_by(|a, b| a.id.cmp(&b.id));
    view.services
        .sort_by(|a, b| a.service_id.as_str().cmp(b.service_id.as_str()));
    view.topics.sort_by(|a, b| a.topic.cmp(&b.topic));
    view.edges.sort_by_key(|e| e.seq);
    for b in &view.bundles {
        println!(
            "bundle {} state={} placement={} version={}",
            b.id, b.state, b.placement, b.version
        );
    }
    for s in &view.services {
        println!("service {} ranking={}", s.service_id.as_str(), s.ranking);
    }
    for t in &view.topics {
        println!(
            "topic {} subscribers={} published={} delivered={} dropped={} retention_dropped={} queue_high_water={}",
            t.topic,
            t.subscribers,
            t.published,
            t.delivered,
            t.dropped,
            t.retention_dropped,
            t.queue_high_water
        );
    }
    for e in &view.edges {
        println!(
            "ledger seq={} kind={:?} subject={} detail={}",
            e.seq, e.kind, e.subject, e.detail
        );
    }
    let c = &view.counters;
    println!(
        "counters registry_acquires={} registry_releases={} lifecycle_transitions={} load_ok={} load_fail={} process_crashes={} process_restarts={} bus_published={} bus_delivered={} bus_dropped={}",
        c.registry_acquires,
        c.registry_releases,
        c.lifecycle_transitions,
        c.load_ok,
        c.load_fail,
        c.process_crashes,
        c.process_restarts,
        c.bus_published,
        c.bus_delivered,
        c.bus_dropped
    );
    Ok(())
}

/// `modukit graph [--view declared|observed|diff] <manifest.toml>...`
///
/// # Errors
///
/// Manifest read/parse/install failures and non-exe manifests for the
/// observed/diff views (declared reads files without booting and accepts
/// manifest files as written).
pub fn graph(view: GraphView, paths: &[String]) -> Result<(), String> {
    let manifests = paths
        .iter()
        .map(|path| load_manifest(path))
        .collect::<Result<Vec<_>, _>>()?;
    if view == GraphView::Declared {
        for line in declared_lines(&manifests) {
            println!("{line}");
        }
        return Ok(());
    }
    for manifest in &manifests {
        if manifest.entry.kind != PlacementKind::Exe {
            return Err(format!(
                "graph observed/diff serves exe manifests only (got {} for {})",
                manifest.entry.kind, manifest.id
            ));
        }
    }
    let (sup, ids) = boot_all(&manifests)?;
    let captured = capture_host_view(sup.kernel());
    shutdown(&sup, &ids);
    let host_view = captured?;
    let lines = match view {
        GraphView::Declared => unreachable!("handled above"),
        GraphView::Observed => observed_lines(&manifests, &host_view),
        GraphView::Diff => diff_lines(&manifests, &host_view),
    };
    for line in lines {
        println!("{line}");
    }
    Ok(())
}

fn declared_lines(manifests: &[Manifest]) -> Vec<String> {
    let mut sorted: Vec<&Manifest> = manifests.iter().collect();
    sorted.sort_by(|a, b| a.id.as_str().cmp(b.id.as_str()));
    let mut lines = Vec::new();
    for manifest in sorted {
        lines.push(format!("bundle {}", manifest.id));
        let mut provides: Vec<&str> = manifest
            .provides
            .iter()
            .map(|p| p.service.as_str())
            .collect();
        provides.sort_unstable();
        for service in provides {
            lines.push(format!("edge {} provides {service}", manifest.id));
        }
        let mut requires: Vec<&str> = manifest
            .requires
            .iter()
            .map(|r| r.service.as_str())
            .collect();
        requires.sort_unstable();
        for service in requires {
            lines.push(format!("edge {} requires {service}", manifest.id));
        }
    }
    lines
}

type DeclaredSets = (
    BTreeMap<String, Vec<String>>,
    BTreeMap<String, Vec<String>>,
    BTreeSet<String>,
);

fn declared_sets(manifests: &[Manifest]) -> DeclaredSets {
    let mut provides = BTreeMap::new();
    let mut requires = BTreeMap::new();
    let mut all_provides = BTreeSet::new();
    for manifest in manifests {
        let bundle = manifest.id.as_str().to_string();
        let mut p: Vec<String> = manifest
            .provides
            .iter()
            .map(|entry| entry.service.as_str().to_string())
            .collect();
        p.sort();
        for service in &p {
            all_provides.insert(service.clone());
        }
        provides.insert(bundle.clone(), p);
        let mut r: Vec<String> = manifest
            .requires
            .iter()
            .map(|entry| entry.service.as_str().to_string())
            .collect();
        r.sort();
        requires.insert(bundle, r);
    }
    (provides, requires, all_provides)
}

fn observed_service_ids(host_view: &HostView) -> BTreeSet<String> {
    host_view
        .services
        .iter()
        .map(|service| service.service_id.as_str().to_string())
        .collect()
}

fn observed_lines(manifests: &[Manifest], host_view: &HostView) -> Vec<String> {
    let (provides_by_bundle, _, declared_provides) = declared_sets(manifests);
    let services = observed_service_ids(host_view);
    let mut lines = Vec::new();
    let mut bundles: Vec<_> = host_view.bundles.iter().collect();
    bundles.sort_by(|a, b| a.id.cmp(&b.id));
    for bundle in bundles {
        lines.push(format!(
            "bundle {} state={} placement={} version={}",
            bundle.id, bundle.state, bundle.placement, bundle.version
        ));
    }
    for service in &services {
        lines.push(format!("service {service}"));
    }
    for (bundle, provides) in &provides_by_bundle {
        for service in provides {
            if services.contains(service) {
                lines.push(format!("edge {bundle} provides {service}"));
            }
        }
    }
    for service in &services {
        if !service.starts_with("org.modukit.") && !declared_provides.contains(service) {
            lines.push(format!("edge ? provides {service}"));
        }
    }
    lines
}

fn diff_lines(manifests: &[Manifest], host_view: &HostView) -> Vec<String> {
    let (provides_by_bundle, requires_by_bundle, declared_provides) = declared_sets(manifests);
    let services = observed_service_ids(host_view);
    let mut lines = Vec::new();
    for (bundle, provides) in &provides_by_bundle {
        for service in provides {
            if !services.contains(service) {
                lines.push(format!(
                    "diff declared-not-observed provides {bundle} {service}"
                ));
            }
        }
    }
    for (bundle, requires) in &requires_by_bundle {
        for service in requires {
            if !services.contains(service) {
                lines.push(format!(
                    "diff declared-not-observed requires {bundle} {service}"
                ));
            }
        }
    }
    for service in &services {
        if !service.starts_with("org.modukit.") && !declared_provides.contains(service) {
            lines.push(format!("diff observed-undeclared {service}"));
        }
    }
    if lines.is_empty() {
        lines.push("diff none".to_string());
    }
    lines.sort();
    lines
}
