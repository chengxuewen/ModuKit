//! O1 read-only monitors: `modukit status` and `modukit graph` (PLAN §10).
//!
//! Zero kernel growth: both commands are downstream consumers of the
//! shipped introspect trio, registry, bus and counters. Exe-only inputs boot
//! the `Supervisor`; dl-only inputs boot the in-process `Kernel` (B4,
//! adoption-followups). Mixed dl + exe inputs refuse explicitly because the
//! two placements run in separate kernels and no composite executor exists
//! (D121 O3). The boot/one-shot flow is copied from
//! `modukit-runtime/src/host.rs` (same source as host.rs; the runtime has
//! no lib target and its `run_ops` is bin-private).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use modukit_core::bundle::{
    ACTIVE_VERSION_MARKER, PENDING_UPDATE_MARKER, read_version_marker, verify_installed_bundle,
};
use modukit_core::clock::{Clock, ClockDomain};
use modukit_core::error::KernelError;
use modukit_core::executor::Supervisor;
use modukit_core::identity::BundleId;
use modukit_core::identity::validate_reverse_dns;
use modukit_core::introspect::{EdgeView, HostView, Snapshot};
use modukit_core::kernel::Kernel;
use modukit_core::lifecycle::BundleState;
use modukit_core::manifest::{Manifest, PlacementKind};
use modukit_core::version::validate_version;

/// The three D32 graph views; `Diff` is the default.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphView {
    Declared,
    Observed,
    Diff,
}

/// B5 output formats: human text remains the default; `--json`, dot and
/// mermaid are machine outputs. Read-only commands never write files.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OutputFormat {
    Text,
    Json,
    Dot,
    Mermaid,
}

/// B5 `modukit status` request: one or more manifests, or an install root.
pub struct StatusRequest {
    pub json: bool,
    pub root: Option<String>,
    pub paths: Vec<String>,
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

fn shutdown_kernel(kernel: &Kernel, ids: &[BundleId]) {
    for id in ids.iter().rev() {
        let _ = kernel.stop(id);
        let _ = kernel.uninstall(id);
    }
}

fn shutdown(sup: &Supervisor, ids: &[BundleId]) {
    shutdown_kernel(sup.kernel(), ids);
}

/// Boot the manifests on the in-process dl kernel (install all, resolve all,
/// then start what is STARTING; waiting dependents advance through the
/// kernel's own DM drain).
fn boot_dl(manifests: &[Manifest]) -> Result<(Kernel, Vec<BundleId>), String> {
    let kernel = Kernel::new();
    let mut ids = Vec::new();
    for manifest in manifests {
        match kernel.install(manifest.clone()) {
            Ok(id) => ids.push(id),
            Err(err) => {
                shutdown_kernel(&kernel, &ids);
                return Err(format!("install {}: {err}", manifest.id));
            }
        }
    }
    for id in &ids {
        if let Err(err) = kernel.resolve(id)
            && !matches!(err, KernelError::DependencyMissing { .. })
        {
            eprintln!("modukit: resolve {id}: {err}");
        }
    }
    for id in &ids {
        if matches!(kernel.state(id), Ok(BundleState::Starting))
            && let Err(err) = kernel.start(id)
        {
            eprintln!("modukit: start {id}: {err}");
        }
    }
    Ok((kernel, ids))
}

/// Classify the placement scope: Ok(true) = dl-only, Ok(false) = exe-only.
/// Unknown placements and mixed dl + exe sets refuse with a clear message.
fn placement_scope(manifests: &[Manifest], tool: &str) -> Result<bool, String> {
    let mut has_dl = false;
    let mut has_exe = false;
    for manifest in manifests {
        match manifest.entry.kind {
            PlacementKind::Dl => has_dl = true,
            PlacementKind::Exe => has_exe = true,
            other => {
                return Err(format!(
                    "{tool} serves dl and exe manifests only (got {other} for {})",
                    manifest.id
                ));
            }
        }
    }
    if has_dl && has_exe {
        return Err(format!(
            "{tool} refuses mixed dl + exe inputs (placements run in separate kernels; \
             pass dl-only or exe-only manifests or an install root of one placement)"
        ));
    }
    Ok(has_dl)
}

struct CapturedHost {
    view: HostView,
    ledger_retained: usize,
    ledger_drops: u64,
}

fn capture_host_view(kernel: &Kernel) -> Result<CapturedHost, String> {
    let snap = kernel
        .registry()
        .acquire::<Snapshot>()
        .ok_or_else(|| "org.modukit.snapshot service unavailable".to_string())?;
    let view = snap.all();
    let _ = kernel.registry().release(&snap);
    let ledger = kernel.edge_ledger();
    Ok(CapturedHost {
        view,
        ledger_retained: ledger.retained(),
        ledger_drops: ledger.drops(),
    })
}

/// The shipped counters + edge-ledger fields, surfaced honestly (O4): no
/// fabricated caller/method attribution (CALL edges are out of O4).
fn observability_lines(host_view: &HostView, retained: usize, drops: u64) -> Vec<String> {
    let mut lines = vec![format!("ledger retained={retained} drops={drops}")];
    let mut edges: Vec<&EdgeView> = host_view.edges.iter().collect();
    edges.sort_by_key(|edge| edge.seq);
    for edge in edges {
        lines.push(format!(
            "ledger seq={} ts={} kind={:?} subject={} detail={}",
            edge.seq, edge.ts_raw, edge.kind, edge.subject, edge.detail
        ));
    }
    let c = &host_view.counters;
    lines.push(format!(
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
    ));
    lines
}

fn resolve_artifact(manifest: &mut Manifest, base: &Path) {
    if Path::new(&manifest.entry.artifact).is_relative() {
        manifest.entry.artifact = base
            .join(&manifest.entry.artifact)
            .to_string_lossy()
            .into_owned();
    }
}

fn load_root_manifests(root: &str) -> Result<Vec<Manifest>, String> {
    let root_path = Path::new(root);
    let bundles_dir = root_path.join("bundles");
    if !bundles_dir.is_dir() {
        return Err(format!(
            "install root {} has no bundles/ directory",
            root_path.display()
        ));
    }
    let mut id_dirs: Vec<PathBuf> = std::fs::read_dir(&bundles_dir)
        .map_err(|e| format!("read {}: {e}", bundles_dir.display()))?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect();
    id_dirs.sort();
    if id_dirs.is_empty() {
        return Err(format!(
            "install root {} carries no installed bundles",
            root_path.display()
        ));
    }
    let mut manifests = Vec::new();
    for id_dir in id_dirs {
        let id_name = id_dir
            .file_name()
            .and_then(|n| n.to_str())
            .ok_or_else(|| format!("unusable bundle directory {}", id_dir.display()))?
            .to_string();
        validate_reverse_dns(&id_name).map_err(|e| format!("bundle directory {id_name:?}: {e}"))?;
        let active = read_version_marker(&id_dir.join(ACTIVE_VERSION_MARKER))
            .map_err(|e| format!("{id_name}: active marker: {e}"))?;
        let pending = read_version_marker(&id_dir.join(PENDING_UPDATE_MARKER))
            .map_err(|e| format!("{id_name}: pending marker: {e}"))?;
        let version = match (pending, active) {
            (Some(v), _) => v,
            (None, Some(v)) => v,
            (None, None) => {
                let mut versions: Vec<String> = std::fs::read_dir(&id_dir)
                    .map_err(|e| format!("read {}: {e}", id_dir.display()))?
                    .filter_map(|entry| entry.ok())
                    .filter_map(|entry| {
                        let path = entry.path();
                        if path.is_dir() && path.join("modukit.toml").is_file() {
                            entry.file_name().into_string().ok()
                        } else {
                            None
                        }
                    })
                    .collect();
                for v in &versions {
                    validate_version(v)
                        .map_err(|e| format!("{id_name}: version directory {v:?}: {e}"))?;
                }
                versions.sort();
                match versions.len() {
                    1 => versions.remove(0),
                    0 => return Err(format!("{id_name}: no installed version")),
                    _ => {
                        return Err(format!(
                            "{id_name}: multiple installed versions {versions:?} and no active marker"
                        ));
                    }
                }
            }
        };
        let version_dir = id_dir.join(&version);
        let manifest_path = version_dir.join("modukit.toml");
        let text = std::fs::read_to_string(&manifest_path)
            .map_err(|e| format!("read {}: {e}", manifest_path.display()))?;
        let mut manifest = Manifest::from_toml_str(&text)
            .map_err(|e| format!("parse {}: {e}", manifest_path.display()))?;
        if manifest.id.as_str() != id_name {
            return Err(format!(
                "{id_name}: manifest id {:?} disagrees with its directory",
                manifest.id.as_str()
            ));
        }
        if manifest.version != version {
            return Err(format!(
                "{id_name}: selected version {version} disagrees with manifest {}",
                manifest.version
            ));
        }
        verify_installed_bundle(&version_dir, &text)
            .map_err(|e| format!("{id_name} {version}: verify installed tree: {e}"))?;
        resolve_artifact(&mut manifest, &version_dir);
        manifests.push(manifest);
    }
    Ok(manifests)
}

fn load_manifests(root: Option<&str>, paths: &[String]) -> Result<Vec<Manifest>, String> {
    if let Some(root) = root {
        return load_root_manifests(root);
    }
    paths
        .iter()
        .map(|path| load_manifest(path))
        .collect::<Result<Vec<_>, _>>()
}

fn json_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn print_status_json(view: &HostView, retained: usize, drops: u64) {
    let mut out = String::from("{\n  \"bundles\": [");
    for (i, b) in view.bundles.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!(
            "\n    {{\"id\":\"{}\",\"state\":\"{}\",\"placement\":\"{}\",\"version\":\"{}\"}}",
            json_escape(&b.id),
            json_escape(&b.state),
            json_escape(&b.placement),
            json_escape(&b.version)
        ));
    }
    out.push_str("\n  ],\n  \"services\": [");
    for (i, s) in view.services.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!(
            "\n    {{\"id\":\"{}\",\"ranking\":{}}}",
            json_escape(s.service_id.as_str()),
            s.ranking
        ));
    }
    out.push_str("\n  ],\n  \"topics\": [");
    for (i, t) in view.topics.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!(
            "\n    {{\"topic\":\"{}\",\"subscribers\":{},\"published\":{},\"delivered\":{},\"dropped\":{},\"retention_dropped\":{},\"queue_high_water\":{}}}",
            json_escape(&t.topic),
            t.subscribers,
            t.published,
            t.delivered,
            t.dropped,
            t.retention_dropped,
            t.queue_high_water
        ));
    }
    out.push_str(&format!(
        "\n  ],\n  \"ledger\": {{\"retained\":{retained},\"drops\":{drops},\"edges\":["
    ));
    for (i, e) in view.edges.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str(&format!(
            "\n    {{\"seq\":{},\"ts\":{},\"kind\":\"{}\",\"subject\":\"{}\",\"detail\":\"{}\"}}",
            e.seq,
            e.ts_raw,
            json_escape(&format!("{:?}", e.kind)),
            json_escape(&e.subject),
            json_escape(&e.detail)
        ));
    }
    out.push_str("\n  ]},\n  \"counters\": {");
    let c = &view.counters;
    out.push_str(&format!(
        "\"registry_acquires\":{},\"registry_releases\":{},\"lifecycle_transitions\":{},\"load_ok\":{},\"load_fail\":{},\"process_crashes\":{},\"process_restarts\":{},\"bus_published\":{},\"bus_delivered\":{},\"bus_dropped\":{}}}",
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
    ));
    out.push('\n');
    out.push('}');
    println!("{out}");
}

/// `modukit status [--json] <manifest.toml>... | --root <host-root>`: boot the
/// dl-only or exe-only bundles and print a snapshot over the shipped
/// trio/ledger/counters.
///
/// # Errors
///
/// Manifest read/parse/install failures, mixed placements, and unsupported
/// placement kinds.
pub fn status(request: StatusRequest) -> Result<(), String> {
    let manifests = load_manifests(request.root.as_deref(), &request.paths)?;
    let dl_only = placement_scope(&manifests, "status")?;
    let captured = if dl_only {
        let (kernel, ids) = boot_dl(&manifests)?;
        let captured = capture_host_view(&kernel);
        shutdown_kernel(&kernel, &ids);
        captured
    } else {
        let (sup, ids) = boot_all(&manifests)?;
        let captured = capture_host_view(sup.kernel());
        shutdown(&sup, &ids);
        captured
    };
    let captured = captured?;
    let mut view = captured.view;
    view.bundles.sort_by(|a, b| a.id.cmp(&b.id));
    view.services
        .sort_by(|a, b| a.service_id.as_str().cmp(b.service_id.as_str()));
    view.topics.sort_by(|a, b| a.topic.cmp(&b.topic));
    view.edges.sort_by_key(|e| e.seq);
    if request.json {
        print_status_json(&view, captured.ledger_retained, captured.ledger_drops);
        return Ok(());
    }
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
    for line in observability_lines(&view, captured.ledger_retained, captured.ledger_drops) {
        println!("{line}");
    }
    Ok(())
}

type GraphNodes = Vec<(String, String)>;
type GraphEdges = Vec<(String, String, String)>;

fn graph_model(lines: &[String]) -> (GraphNodes, GraphEdges) {
    let mut nodes: BTreeMap<String, String> = BTreeMap::new();
    let mut edges: Vec<(String, String, String)> = Vec::new();
    for line in lines {
        let tokens: Vec<&str> = line.split_whitespace().collect();
        match tokens.as_slice() {
            ["bundle", id, ..] => {
                nodes.insert((*id).to_string(), "bundle".to_string());
            }
            ["service", id] => {
                nodes.insert((*id).to_string(), "service".to_string());
            }
            ["edge", from, kind @ ("provides" | "requires"), to] => {
                edges.push(((*from).to_string(), (*kind).to_string(), (*to).to_string()));
                nodes
                    .entry((*from).to_string())
                    .or_insert_with(|| "node".to_string());
                nodes
                    .entry((*to).to_string())
                    .or_insert_with(|| "node".to_string());
            }
            [
                "diff",
                "declared-not-observed",
                kind @ ("provides" | "requires"),
                bundle,
                svc,
            ] => {
                edges.push((
                    (*bundle).to_string(),
                    format!("declared-not-observed/{kind}"),
                    (*svc).to_string(),
                ));
                nodes
                    .entry((*bundle).to_string())
                    .or_insert_with(|| "bundle".to_string());
                nodes
                    .entry((*svc).to_string())
                    .or_insert_with(|| "service".to_string());
            }
            ["diff", "observed-undeclared", svc] => {
                edges.push((
                    "?".to_string(),
                    "observed-undeclared".to_string(),
                    (*svc).to_string(),
                ));
                nodes
                    .entry((*svc).to_string())
                    .or_insert_with(|| "service".to_string());
            }
            _ => {}
        }
    }
    let mut node_list: Vec<(String, String)> = nodes.into_iter().collect();
    node_list.sort();
    edges.sort();
    edges.dedup();
    (node_list, edges)
}

fn print_graph_view(
    view: GraphView,
    format: OutputFormat,
    graph_lines: &[String],
    obs_lines: &[String],
) -> Result<(), String> {
    let view_name = match view {
        GraphView::Declared => "declared",
        GraphView::Observed => "observed",
        GraphView::Diff => "diff",
    };
    match format {
        OutputFormat::Text => {
            for line in graph_lines.iter().chain(obs_lines.iter()) {
                println!("{line}");
            }
        }
        OutputFormat::Json => {
            let (nodes, edges) = graph_model(graph_lines);
            let mut out = String::from("{");
            out.push_str(&format!("\"view\":\"{view_name}\",\n  \"nodes\": ["));
            for (i, (id, kind)) in nodes.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&format!(
                    "\n    {{\"id\":\"{}\",\"kind\":\"{}\"}}",
                    json_escape(id),
                    json_escape(kind)
                ));
            }
            out.push_str("\n  ],\n  \"edges\": [");
            for (i, (from, kind, to)) in edges.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&format!(
                    "\n    {{\"from\":\"{}\",\"kind\":\"{}\",\"to\":\"{}\"}}",
                    json_escape(from),
                    json_escape(kind),
                    json_escape(to)
                ));
            }
            out.push_str("\n  ],\n  \"observability\": [");
            for (i, line) in obs_lines.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                out.push_str(&format!("\n    \"{}\"", json_escape(line)));
            }
            out.push_str("\n  ]\n}");
            println!("{out}");
        }
        OutputFormat::Dot => {
            let (nodes, edges) = graph_model(graph_lines);
            println!("digraph modukit_graph {{");
            println!("  graph [label=\"modukit graph view={view_name}\"];");
            for (id, kind) in &nodes {
                println!(
                    "  \"{}\" [shape={}];",
                    json_escape(id),
                    if kind == "bundle" { "box" } else { "ellipse" }
                );
            }
            for (from, kind, to) in &edges {
                println!(
                    "  \"{}\" -> \"{}\" [label=\"{}\"];",
                    json_escape(from),
                    json_escape(to),
                    json_escape(kind)
                );
            }
            println!("}}");
        }
        OutputFormat::Mermaid => {
            let (nodes, edges) = graph_model(graph_lines);
            let mut ids: Vec<String> = Vec::new();
            for (id, _) in &nodes {
                ids.push(id.clone());
            }
            for (from, _, to) in &edges {
                for id in [from, to] {
                    if !ids.iter().any(|known| known == id) {
                        ids.push(id.clone());
                    }
                }
            }
            let index = |id: &str| ids.iter().position(|known| known == id).unwrap_or(0);
            println!("flowchart LR");
            for (i, id) in ids.iter().enumerate() {
                println!("  n{i}[\"{}\"]", json_escape(id));
            }
            for (from, kind, to) in &edges {
                println!(
                    "  n{} -->|\"{}\"| n{}",
                    index(from),
                    json_escape(kind),
                    index(to)
                );
            }
        }
    }
    Ok(())
}

/// `modukit graph [--view declared|observed|diff] [--format ...] <manifest>... | --root <host-root>`
///
/// # Errors
///
/// Manifest read/parse/install failures, mixed placements, and unsupported
/// placement kinds.
pub fn graph(
    view: GraphView,
    format: OutputFormat,
    root: Option<&str>,
    paths: &[String],
) -> Result<(), String> {
    let manifests = load_manifests(root, paths)?;
    let dl_only = placement_scope(&manifests, "graph")?;
    if view == GraphView::Declared {
        let lines = declared_lines(&manifests);
        return print_graph_view(view, format, &lines, &[]);
    }
    let captured = if dl_only {
        let (kernel, ids) = boot_dl(&manifests)?;
        let captured = capture_host_view(&kernel);
        shutdown_kernel(&kernel, &ids);
        captured
    } else {
        let (sup, ids) = boot_all(&manifests)?;
        let captured = capture_host_view(sup.kernel());
        shutdown(&sup, &ids);
        captured
    };
    let captured = captured?;
    let mut host_view = captured.view;
    host_view.bundles.sort_by(|a, b| a.id.cmp(&b.id));
    host_view
        .services
        .sort_by(|a, b| a.service_id.as_str().cmp(b.service_id.as_str()));
    host_view.topics.sort_by(|a, b| a.topic.cmp(&b.topic));
    host_view.edges.sort_by_key(|e| e.seq);
    let host_view = &host_view;
    let lines = match view {
        GraphView::Declared => unreachable!("handled above"),
        GraphView::Observed => observed_lines(&manifests, host_view),
        GraphView::Diff => diff_lines(&manifests, host_view),
    };
    let obs = observability_lines(host_view, captured.ledger_retained, captured.ledger_drops);
    print_graph_view(view, format, &lines, &obs)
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    use modukit_core::edge_ledger::EdgeKind;
    use modukit_core::identity::{ServiceId, TopicId};
    use modukit_core::introspect::EdgeView;
    use modukit_core::registry::{Properties, PropertyValue};
    use modukit_core::topic::QoS;

    fn props(id: &str) -> Properties {
        let mut props = Properties::new();
        props.insert("service.id", PropertyValue::Str(id.to_string()));
        props
    }

    #[test]
    fn observability_lines_pin_every_surfaced_counter_and_edge_field() {
        let kernel = Kernel::with_clock(Clock::new(ClockDomain::Step));
        kernel.clock().advance(std::time::Duration::from_millis(3));
        let rid = kernel
            .registry()
            .register(
                Arc::new(ServiceId::new("com.test.ops.churn".to_string())),
                props("com.test.ops.churn"),
            )
            .expect("register churn service");
        kernel.clock().advance(std::time::Duration::from_millis(4));
        kernel.registry().unregister(rid).expect("unregister churn");
        let clock_ref = kernel
            .registry()
            .acquire::<Clock>()
            .expect("clock service registered at boot");
        kernel
            .registry()
            .release(&clock_ref)
            .expect("release clock handle");

        let topic = TopicId::new("com.test.ops.topic".to_string());
        let _rx = kernel.bus().subscribe(&topic).expect("subscribe lossy");
        for i in 0..5u8 {
            kernel.bus().publish(&topic, QoS::Lossy(1), vec![i]);
        }

        let dir = std::env::temp_dir().join(format!("mk-ops-unit-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("scratch dir");
        let artifact = dir.join("placeholder.so");
        std::fs::write(&artifact, b"x").expect("placeholder artifact");
        let manifest = Manifest::from_toml_str(&format!(
            "id = \"com.test.ops.unit\"\nversion = \"0.1.0\"\n\
             [entry]\nkind = \"dl\"\nartifact = \"{}\"\n",
            artifact.display()
        ))
        .expect("manifest parses");
        let bundle = manifest.id.clone();
        kernel.install(manifest).expect("install placeholder");
        kernel.uninstall(&bundle).expect("uninstall placeholder");
        let _ = std::fs::remove_dir_all(&dir);

        let host_view = HostView {
            bundles: Vec::new(),
            services: kernel.registry().snapshot(),
            topics: kernel.bus().topic_stats(),
            edges: kernel
                .edge_ledger()
                .since_seq(0)
                .into_iter()
                .map(|e| EdgeView {
                    seq: e.seq,
                    ts_raw: e.ts.raw(),
                    kind: e.kind,
                    subject: e.subject,
                    detail: e.detail,
                })
                .collect(),
            counters: kernel.counters_view(),
        };
        let ledger = kernel.edge_ledger();
        let lines = observability_lines(&host_view, ledger.retained(), ledger.drops());
        let text = lines.join("\n");

        let c = &host_view.counters;
        assert_eq!(c.registry_acquires, 1);
        assert_eq!(c.registry_releases, 1);
        assert_eq!(c.lifecycle_transitions, 2);
        assert_eq!(c.bus_published, 5);
        // 4 retention-ring evictions on the topic + 4 subscriber-queue sheds.
        assert_eq!(c.bus_dropped, 8);
        for (name, value) in [
            ("registry_acquires", c.registry_acquires),
            ("registry_releases", c.registry_releases),
            ("lifecycle_transitions", c.lifecycle_transitions),
            ("load_ok", c.load_ok),
            ("load_fail", c.load_fail),
            ("process_crashes", c.process_crashes),
            ("process_restarts", c.process_restarts),
            ("bus_published", c.bus_published),
            ("bus_delivered", c.bus_delivered),
            ("bus_dropped", c.bus_dropped),
        ] {
            assert!(
                text.contains(&format!("{name}={value}")),
                "counters line lacks {name}={value}: {text}"
            );
        }

        let registered = host_view
            .edges
            .iter()
            .find(|e| e.kind == EdgeKind::Registered && e.subject == "com.test.ops.churn")
            .expect("registered edge in churn");
        assert_eq!(registered.ts_raw, 3_000_000, "edge stamp rides the dial");
        let edge_line = lines
            .iter()
            .find(|line| {
                line.contains("subject=com.test.ops.churn") && line.contains("kind=Registered")
            })
            .expect("registered edge line");
        assert!(edge_line.contains(&format!("seq={}", registered.seq)));
        assert!(edge_line.contains(&format!("ts={}", registered.ts_raw)));
        assert!(edge_line.contains("detail="));
        assert!(
            text.contains(&format!("ledger retained={}", ledger.retained())),
            "ledger summary lacks retained: {text}"
        );
        assert!(
            text.contains(&format!("drops={}", ledger.drops())),
            "ledger summary lacks drops: {text}"
        );
        assert!(
            !text.contains("caller="),
            "no fabricated caller attribution"
        );
        assert!(
            !text.contains("method="),
            "no fabricated method attribution"
        );
    }
}

#[cfg(test)]
mod h9_ops_tests {
    use super::*;

    #[test]
    fn load_root_manifests_rejects_bad_bundle_directory_id() {
        let root = std::env::temp_dir().join(format!("modukit-ops-h9-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("bundles").join("Bad")).unwrap();
        let err = load_root_manifests(root.to_str().unwrap()).expect_err("bad id must fail");
        assert!(err.contains("bundle directory"), "{err}");
        let _ = std::fs::remove_dir_all(&root);
    }
}

#[cfg(test)]
mod h7_ops_tests {
    use super::*;

    #[test]
    fn load_root_manifests_rejects_tampered_checklist_member() {
        let root = std::env::temp_dir().join(format!("modukit-ops-h7-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let ver = root.join("bundles").join("com.acme.b").join("1.0.0");
        std::fs::create_dir_all(&ver).unwrap();
        std::fs::write(ver.join("run.sh"), b"tampered").unwrap();
        let manifest = format!(
            "id = \"com.acme.b\"\nversion = \"1.0.0\"\n[entry]\nkind = \"exe\"\nartifact = \"run.sh\"\n[[files]]\npath = \"run.sh\"\nsha256 = \"{}\"\nsize = {}\n",
            "0".repeat(64),
            b"tampered".len()
        );
        std::fs::write(ver.join("modukit.toml"), manifest).unwrap();
        let err = load_root_manifests(root.to_str().unwrap()).expect_err("tampered must fail");
        assert!(err.contains("verify installed tree"), "{err}");
        let _ = std::fs::remove_dir_all(&root);
    }
}
