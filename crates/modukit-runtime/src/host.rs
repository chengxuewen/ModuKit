//! modukit-host — the deferred supervisor binary (S2-M5; modules/01 §1 row 2,
//! the S2-M1 E1 escalation finding whose named home is the host loop here).
//!
//! ```text
//! modukit-host <manifest.toml | deploy-dir> [--clock=step|real]
//! ```
//!
//! Boots `Supervisor` with the `exe` executor pair (`with_clock` wires
//! `ProcessExecutor::paired()` + the kernel-side registry door for REGISTER
//! proxies — that IS the production pair constructor; no separate wiring
//! exists). A single manifest file keeps the original one-bundle path; a
//! directory of `*.toml` manifests (O3 boot DAG) installs them all, orders
//! boot by `start_level` plus declared requires/provides edges, and stops in
//! reverse start order on SIGTERM/SIGINT. Then runs the documented host
//! loop: `drive_until_idle` each pass. On a Real clock the loop parks on
//! `IDLE_PARK` between passes (the loop's wall-time surface: due-job
//! posting and crash re-watch ride the cadence); on Step the loop turns
//! per pass with no sleep (zero-sleep discipline — a Step host has no
//! wall-time surface, and the dial is the supervisor's, S2-M3b).
//! SIGTERM/SIGINT flip a signal-safe flag; the loop exits and takes the
//! EXISTING graceful door (`Kernel::stop`: STOP frame, ack,
//! `STOP_KILL_GRACE` SIGKILL escalation), exit 0.
//!
//! Error posture (bin, application-level; mirrors `modukit-run`): every
//! fallible setup step lands on a nonzero exit code with a one-line stderr
//! note. Exit codes: 2 usage, 3 manifest read/parse, 4 install, 5 resolve,
//! 6 start.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use modukit_core::clock::{Clock, ClockDomain};
use modukit_core::error::KernelError;
use modukit_core::executor::Supervisor;
use modukit_core::identity::BundleId;
use modukit_core::introspect::{HostHeader, LedgerDump, ManifestSnapshot};
use modukit_core::kernel::Kernel;
use modukit_core::lifecycle::BundleState;
use modukit_core::logger::LogLevel;
use modukit_core::manifest::Manifest;

mod log_sink;
mod recorder;
mod replay;
mod root;

/// The checked-in runtime contract fdset the host boots with (O5a).
const RUNTIME_FDSET: &[u8] = include_bytes!("../../../contracts/org.modukit.runtime.proto.fdset");

/// Real-clock idle park between supervisor passes (the host-loop contract's
/// named idle-park constant).
const IDLE_PARK: Duration = Duration::from_millis(100);

/// Flipped by SIGTERM/SIGINT (async-signal-safe: one lock-free store); the
/// main loop observes it and runs the graceful stop on its own thread.
static RUNNING: AtomicBool = AtomicBool::new(true);

extern "C" fn on_signal(_sig: i32) {
    RUNNING.store(false, Ordering::Relaxed);
}

// Minimal `signal(2)` binding: the vendor-lock floor forbids adding a
// signal-handling dependency, and the libc symbol needs no crate — the
// platform C runtime resolves it at link time. SAFETY: signum is one of the
// two constants below; the handler is a plain async-signal-safe store.
unsafe extern "C" {
    fn signal(signum: i32, handler: extern "C" fn(i32)) -> usize;
}

fn usage() -> ! {
    eprintln!(
        "usage: modukit-host <manifest.toml | deploy-dir | --root <host-root>> [--clock=step|real] [--ops=...] [--record=<file>] [--allow-topic=<topic>]..."
    );
    eprintln!(
        "       modukit-host --verify-record=<file> | --replay=<file> [--pacing=realtime|burst|step]"
    );
    std::process::exit(2)
}

struct HostArgs {
    manifest: Option<String>,
    root: Option<String>,
    domain: ClockDomain,
    clock_explicit: bool,
    ops: Option<String>,
    record: Option<String>,
    allow_topics: Vec<String>,
    verify_record: Option<String>,
    replay: Option<String>,
    pacing: String,
    log_file: Option<String>,
    log_stderr: bool,
}

fn parse_args() -> HostArgs {
    let mut parsed = HostArgs {
        manifest: None,
        root: None,
        domain: ClockDomain::Real,
        clock_explicit: false,
        ops: None,
        record: None,
        allow_topics: Vec::new(),
        verify_record: None,
        replay: None,
        pacing: "burst".to_string(),
        log_file: None,
        log_stderr: false,
    };
    let mut raw_args = std::env::args().skip(1);
    while let Some(arg) = raw_args.next() {
        if let Some(rest) = arg.strip_prefix("--clock=") {
            parsed.clock_explicit = true;
            parsed.domain = match rest {
                "step" => ClockDomain::Step,
                "real" => ClockDomain::Real,
                other => {
                    eprintln!("modukit-host: bad --clock value: {other}");
                    usage()
                }
            };
        } else if let Some(rest) = arg.strip_prefix("--log-file=") {
            if rest.is_empty() {
                usage();
            }
            parsed.log_file = Some(rest.to_string());
        } else if arg == "--log-file" {
            let Some(value) = raw_args.next() else {
                usage()
            };
            if value.starts_with("--") {
                usage();
            }
            parsed.log_file = Some(value);
        } else if arg == "--log-stderr" {
            parsed.log_stderr = true;
        } else if let Some(rest) = arg.strip_prefix("--ops=") {
            parsed.ops = Some(rest.to_string());
        } else if let Some(rest) = arg.strip_prefix("--record=") {
            if rest.is_empty() {
                usage();
            }
            parsed.record = Some(rest.to_string());
        } else if let Some(rest) = arg.strip_prefix("--allow-topic=") {
            if rest.is_empty() {
                usage();
            }
            parsed.allow_topics.push(rest.to_string());
        } else if let Some(rest) = arg.strip_prefix("--verify-record=") {
            if rest.is_empty() {
                usage();
            }
            parsed.verify_record = Some(rest.to_string());
        } else if let Some(rest) = arg.strip_prefix("--replay=") {
            if rest.is_empty() {
                usage();
            }
            parsed.replay = Some(rest.to_string());
        } else if let Some(rest) = arg.strip_prefix("--pacing=") {
            parsed.pacing = rest.to_string();
        } else if let Some(rest) = arg.strip_prefix("--root=") {
            if rest.is_empty() {
                usage();
            }
            parsed.root = Some(rest.to_string());
        } else if arg == "--root" {
            let Some(value) = raw_args.next() else {
                usage()
            };
            if parsed.root.is_some() || value.starts_with("--") {
                usage();
            }
            parsed.root = Some(value);
        } else if arg == "--help" {
            println!(
                "modukit-host <manifest.toml | deploy-dir | --root <host-root>> [--clock=step|real] [--ops=lb|query:<filter>|dm|header]"
            );
            println!("                [--record=<file>] [--allow-topic=<topic>]...");
            println!("                [--log-file=<file>] [--log-stderr]");
            println!("                [--replay=<file> [--pacing=realtime|burst|step]]");
            println!("modukit-host --verify-record=<file>");
            println!("  Supervise one exe bundle, a directory of *.toml manifests, or an");
            println!("  install root (--root <dir>: bundles/<id>/<version> with active/");
            println!("  update.pending markers).");
            println!("  install, resolve, start (boot DAG by start_level + deps), then");
            println!("  drive the supervisor loop (crash-watch, D3 restarts, due-job");
            println!("  posting) until SIGTERM/SIGINT: reverse stop order, exit 0.");
            println!("  --log-file: append structured log records; --log-stderr mirrors them.");
            println!("  --replay=<file>: boot the target deployment, then inject recorded");
            println!("  messages into its live bus (missing consumer = replay gap failure).");
            println!("  --ops: READ-ONLY diagnose mode - boot, run one command over the");
            println!("  live state, print, graceful stop, exit 0 (lb = bundles, query =");
            println!("  property-filter over services, dm = dependency report, header =");
            println!("  the O5a boot header). Mutating ops stay with the host lifecycle,");
            println!("  never this channel.");
            println!("  --record=<file>: write an mcap session with the O5a header; only");
            println!("  --allow-topic topics are subscribed (default nothing, D16).");
            println!("  --verify-record=<file>: headless mcap read-back report, exit 0/1.");
            println!("  --replay=<file> [--pacing=realtime|burst|step]: replay a recorded");
            println!("  mcap through a virtual publisher (kernel clock domain from header).");
            std::process::exit(0);
        } else if arg.starts_with("--") {
            eprintln!("modukit-host: unknown option {arg}");
            usage()
        } else if parsed.manifest.is_none() {
            parsed.manifest = Some(arg);
        } else {
            usage()
        }
    }
    if parsed.manifest.is_some() && parsed.root.is_some() {
        usage();
    }
    if parsed.log_stderr && parsed.log_file.is_none() {
        eprintln!("modukit-host: --log-stderr requires --log-file");
        usage();
    }
    if parsed.verify_record.is_none()
        && parsed.replay.is_none()
        && parsed.manifest.is_none()
        && parsed.root.is_none()
    {
        usage();
    }
    parsed
}

/// B5: inject a recorded file into a booted target deployment's live bus.
/// The recorded topics must already have live consumers (bundle subscriptions
/// or a recorder allowlist); a missing consumer is an explicit replay gap
/// failure, never a silent drop.
fn replay_into(
    kernel: &Kernel,
    replay: &mut replay::Replay,
    recorder: &mut Option<recorder::Recorder>,
    log_sink: &mut Option<log_sink::LogSink>,
) -> i32 {
    println!(
        "replay header clock_domain={} pacing={}",
        clock_domain_name(replay.clock_domain()),
        replay.pacing().name()
    );
    let topics = replay.topics();
    let deadline = std::time::Instant::now() + Duration::from_secs(5);
    loop {
        let stats = kernel.bus().topic_stats();
        let mut missing = Vec::new();
        for topic in &topics {
            let live = stats
                .iter()
                .any(|stat| &stat.topic == topic && stat.subscribers > 0);
            if !live {
                missing.push(topic.clone());
            }
        }
        if missing.is_empty() {
            break;
        }
        if std::time::Instant::now() >= deadline {
            for topic in missing {
                eprintln!("modukit-host: replay gap: no live consumer for {topic}");
            }
            return 1;
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    loop {
        let next = match replay.next(kernel) {
            Ok(next) => next,
            Err(err) => {
                eprintln!("modukit-host: replay: {err}");
                return 1;
            }
        };
        let Some(message) = next else {
            break;
        };
        println!(
            "replay message topic={} seq={} qos={} data_hex={}",
            message.topic,
            message.seq,
            message.qos,
            hex_encode(&message.data)
        );
        if let Some(rec) = recorder.as_mut() {
            let now = kernel.clock().now().raw();
            if let Err(err) = rec.pump(kernel, now) {
                eprintln!("modukit-host: record pump: {err}");
                return 1;
            }
        }
        if let Some(sink) = log_sink.as_mut()
            && let Err(err) = sink.pump(kernel)
        {
            eprintln!("modukit-host: {err}");
            return 1;
        }
    }
    if let Some(rec) = recorder.as_mut() {
        let now = kernel.clock().now().raw();
        if let Err(err) = rec.pump(kernel, now) {
            eprintln!("modukit-host: record pump: {err}");
            return 1;
        }
    }
    0
}

fn run_verify_record(path: &str) -> i32 {
    match recorder::verify(Path::new(path)) {
        Ok(report) => {
            println!("record valid=true");
            for (name, map) in &report.metadata {
                for (key, value) in map {
                    println!("record metadata {name} {key}={value}");
                }
            }
            for attachment in &report.attachments {
                println!(
                    "record attachment {} {} {}",
                    attachment.name,
                    attachment.media_type,
                    hex_encode(&attachment.bytes)
                );
            }
            for (topic, count) in &report.messages {
                println!("record messages {topic} {count}");
            }
            for (topic, bytes) in &report.payloads {
                println!("record payload {topic} {}", hex_encode(bytes));
            }
            for gap in &report.gaps {
                println!(
                    "record gap {} dropped={} total={}",
                    gap.topic, gap.dropped, gap.total
                );
            }
            0
        }
        Err(err) => {
            eprintln!("modukit-host: verify-record: {err}");
            1
        }
    }
}

fn finish_recorder(recorder: Option<recorder::Recorder>, kernel: &Kernel) -> bool {
    let Some(recorder) = recorder else {
        return true;
    };
    match recorder.finish(kernel, kernel.clock().now().raw()) {
        Ok(_) => true,
        Err(err) => {
            eprintln!("modukit-host: record finish: {err}");
            false
        }
    }
}

fn finish_log_sink(log_sink: &mut Option<log_sink::LogSink>, kernel: &Kernel) -> bool {
    let Some(sink) = log_sink.as_mut() else {
        return true;
    };
    match sink.finish(kernel) {
        Ok(()) => true,
        Err(err) => {
            eprintln!("modukit-host: {err}");
            false
        }
    }
}

fn pump_log_sink(log_sink: &mut Option<log_sink::LogSink>, kernel: &Kernel) {
    if let Some(sink) = log_sink.as_mut()
        && let Err(err) = sink.pump(kernel)
    {
        eprintln!("modukit-host: {err}");
    }
}

#[allow(clippy::too_many_arguments)]
fn run(
    path: &str,
    domain: ClockDomain,
    ops: Option<String>,
    record: Option<&str>,
    allow_topics: &[String],
    log_file: Option<&str>,
    log_stderr: bool,
    replay_session: Option<replay::Replay>,
) -> i32 {
    if Path::new(path).is_dir() {
        return run_deploy_dir(
            path,
            domain,
            ops,
            record,
            allow_topics,
            log_file,
            log_stderr,
            replay_session,
        );
    }
    let text = match std::fs::read_to_string(Path::new(path)) {
        Ok(text) => text,
        Err(err) => {
            eprintln!("modukit-host: read {path}: {err}");
            return 3;
        }
    };
    let raw_manifest = ManifestSnapshot {
        source: path.to_string(),
        bytes: text.as_bytes().to_vec(),
    };
    let mut manifest = match Manifest::from_toml_str(&text) {
        Ok(manifest) => manifest,
        Err(err) => {
            eprintln!("modukit-host: parse {path}: {err}");
            return 3;
        }
    };
    // R4 (bundle-pack-plan): the build tree and the install tree both carry a
    // manifest whose `entry.artifact` is bundle-relative. Resolve it against
    // the manifest's own directory so either tree boots directly; an absolute
    // path (the installer's in-memory form) passes through untouched.
    if Path::new(&manifest.entry.artifact).is_relative() {
        let base = Path::new(path).parent().unwrap_or_else(|| Path::new(""));
        manifest.entry.artifact = base
            .join(&manifest.entry.artifact)
            .to_string_lossy()
            .into_owned();
    }
    let id = manifest.id.as_str().to_string();
    let pid = BundleId::new(id.clone());

    // The production pair in one constructor (proc_supervisor.rs with_clock).
    let sup = Supervisor::with_clock(Clock::new(domain));
    if let Some(err) = sup.kernel().config_error() {
        eprintln!("modukit-host: config: {err}");
        return 9;
    }
    let mut log_sink = match log_file {
        Some(path) => match log_sink::LogSink::open(Path::new(path), log_stderr) {
            Ok(sink) => Some(sink),
            Err(err) => {
                eprintln!("modukit-host: {err}");
                return 8;
            }
        },
        None => None,
    };
    feed_host_header(sup.kernel(), domain, vec![raw_manifest]);
    let mut recorder = match record {
        Some(record_path) => {
            match recorder::Recorder::open(sup.kernel(), Path::new(record_path), allow_topics) {
                Ok(recorder) => Some(recorder),
                Err(err) => {
                    eprintln!("modukit-host: record: {err}");
                    return 7;
                }
            }
        }
        None => None,
    };
    if let Err(err) = sup.kernel().install(manifest) {
        eprintln!("modukit-host: install: {err}");
        return 4;
    }
    if let Err(err) = sup.kernel().resolve(&pid) {
        eprintln!("modukit-host: resolve (spawn + HELLO): {err}");
        return 5;
    }
    if let Err(err) = sup.kernel().start(&pid) {
        eprintln!("modukit-host: start (START ack / REGISTER): {err}");
        return 6;
    }
    println!("modukit-host: ACTIVE bundle={id}");
    sup.kernel().logger().log(
        LogLevel::Info,
        "org.modukit.host",
        &format!("ACTIVE bundle={id}"),
        Vec::new(),
    );
    if let Some(rec) = recorder.as_mut() {
        let now = sup.kernel().clock().now().raw();
        if let Err(err) = rec.pump(sup.kernel(), now) {
            eprintln!("modukit-host: record pump: {err}");
        }
    }
    pump_log_sink(&mut log_sink, sup.kernel());

    // B5 replay: inject into the booted deployment's live bus once ACTIVE.
    if let Some(mut replay_session) = replay_session {
        let replay_rc = replay_into(
            sup.kernel(),
            &mut replay_session,
            &mut recorder,
            &mut log_sink,
        );
        let stop_rc = match sup.kernel().stop(&pid) {
            Ok(()) => {
                println!("modukit-host: stopped bundle={id}");
                0
            }
            Err(err) => {
                eprintln!("modukit-host: graceful stop failed: {err}");
                1
            }
        };
        let record_ok = finish_recorder(recorder.take(), sup.kernel());
        let sink_ok = finish_log_sink(&mut log_sink, sup.kernel());
        return if replay_rc == 0 && stop_rc == 0 && record_ok && sink_ok {
            0
        } else {
            1
        };
    }

    // S4 ops mode: boot, run ONE read-only command over the live state,
    // print, graceful stop, exit. Mutating ops stay with the host lifecycle
    // (the gate is that this channel never carries them).
    if let Some(cmd) = ops {
        let out = run_ops(sup.kernel(), &cmd);
        print!("{out}");
        let stop_rc = match sup.kernel().stop(&pid) {
            Ok(()) => 0,
            Err(err) => {
                eprintln!("modukit-host: graceful stop failed: {err}");
                1
            }
        };
        let record_ok = finish_recorder(recorder.take(), sup.kernel());
        let sink_ok = finish_log_sink(&mut log_sink, sup.kernel());
        return if stop_rc == 0 && record_ok && sink_ok {
            0
        } else {
            1
        };
    }

    // The host loop (S2-M1 E1's home): one bounded drive per pass; pacing
    // follows the clock domain.
    while RUNNING.load(Ordering::Relaxed) {
        let driven = sup.drive_until_idle(8);
        let r = &driven.report;
        if !r.posted.is_empty()
            || !r.crashed.is_empty()
            || !r.revived.is_empty()
            || !r.parked.is_empty()
        {
            println!(
                "modukit-host: pass passes={} posted={:?} crashed={:?} revived={:?} deferred={:?} parked={:?}",
                driven.passes, r.posted, r.crashed, r.revived, r.deferred, r.parked
            );
        }
        if let Some(rec) = recorder.as_mut() {
            let now = sup.kernel().clock().now().raw();
            if let Err(err) = rec.pump(sup.kernel(), now) {
                eprintln!("modukit-host: record pump: {err}");
            }
        }
        pump_log_sink(&mut log_sink, sup.kernel());
        if domain == ClockDomain::Real {
            std::thread::sleep(IDLE_PARK);
        }
    }
    let stop_rc = match sup.kernel().stop(&pid) {
        Ok(()) => {
            println!("modukit-host: stopped bundle={id}");
            0
        }
        Err(err) => {
            eprintln!("modukit-host: graceful stop failed: {err}");
            1
        }
    };
    let record_ok = finish_recorder(recorder.take(), sup.kernel());
    let sink_ok = finish_log_sink(&mut log_sink, sup.kernel());
    if stop_rc == 0 && record_ok && sink_ok {
        0
    } else {
        1
    }
}

/// One manifest loaded from a deploy directory (O3 boot DAG) or install root.
struct HostEntry {
    manifest: Manifest,
    id: BundleId,
    start_level: i32,
    source: String,
    raw: Vec<u8>,
    /// Present in install-root mode: promote the selected version after a
    /// successful start (write `active`, clear `update.pending`).
    activation: Option<root::Activation>,
}

fn clock_domain_name(domain: ClockDomain) -> &'static str {
    match domain {
        ClockDomain::Real => "real",
        ClockDomain::Sim => "sim",
        ClockDomain::Step => "step",
    }
}

fn machine_hostname() -> String {
    if let Ok(name) = std::fs::read_to_string("/proc/sys/kernel/hostname") {
        let trimmed = name.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    if let Ok(name) = std::env::var("HOSTNAME") {
        let trimmed = name.trim();
        if !trimmed.is_empty() {
            return trimmed.to_string();
        }
    }
    "unknown".to_string()
}

fn feed_host_header(kernel: &Kernel, domain: ClockDomain, manifests: Vec<ManifestSnapshot>) {
    kernel.set_contract_ledger(RUNTIME_FDSET.to_vec());
    kernel.set_host_header(HostHeader {
        manifests,
        host_id: machine_hostname(),
        abi_version: modukit_core::abi::ABI_VERSION_V4,
        clock_domain: clock_domain_name(domain).to_string(),
    });
}

fn hex_encode(bytes: &[u8]) -> String {
    use std::fmt::Write as _;

    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(out, "{byte:02x}");
    }
    out
}

fn load_deploy_dir(path: &str) -> Result<Vec<HostEntry>, String> {
    let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(path)
        .map_err(|e| format!("read directory {path}: {e}"))?
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|file| {
            file.is_file() && file.extension().and_then(|ext| ext.to_str()) == Some("toml")
        })
        .collect();
    files.sort();
    if files.is_empty() {
        return Err(format!("no *.toml manifests in directory {path}"));
    }
    let mut entries = Vec::new();
    for file in files {
        let text =
            std::fs::read_to_string(&file).map_err(|e| format!("read {}: {e}", file.display()))?;
        let mut manifest =
            Manifest::from_toml_str(&text).map_err(|e| format!("parse {}: {e}", file.display()))?;
        let base = file.parent().unwrap_or_else(|| Path::new(""));
        modukit_core::bundle::verify_installed_bundle(base, &text)
            .map_err(|e| format!("verify {}: {e}", file.display()))?;
        if Path::new(&manifest.entry.artifact).is_relative() {
            let base = file.parent().unwrap_or_else(|| Path::new(""));
            manifest.entry.artifact = base
                .join(&manifest.entry.artifact)
                .to_string_lossy()
                .into_owned();
        }
        let id = manifest.id.clone();
        let start_level = manifest.start_level;
        entries.push(HostEntry {
            manifest,
            id,
            start_level,
            source: file.to_string_lossy().into_owned(),
            raw: text.as_bytes().to_vec(),
            activation: None,
        });
    }
    Ok(entries)
}

/// Kahn topological order over declared requires/provides edges, with
/// `(start_level, bundle id)` as the deterministic ready-queue priority.
/// Dependencies win when they conflict with a level; cycles fall back to
/// `(start_level, id)` for the remaining nodes (the kernel still governs the
/// actual resolve/start outcome).
fn boot_order(entries: &[HostEntry]) -> Vec<usize> {
    let mut providers: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (i, entry) in entries.iter().enumerate() {
        for provides in &entry.manifest.provides {
            providers
                .entry(provides.service.as_str().to_string())
                .or_default()
                .push(i);
        }
    }
    let mut dep_count = vec![0usize; entries.len()];
    let mut dependents: Vec<Vec<usize>> = vec![Vec::new(); entries.len()];
    for (i, entry) in entries.iter().enumerate() {
        let mut deps: BTreeSet<usize> = BTreeSet::new();
        for requires in &entry.manifest.requires {
            if let Some(indices) = providers.get(requires.service.as_str()) {
                for &provider in indices {
                    if provider != i && deps.insert(provider) {
                        dependents[provider].push(i);
                    }
                }
            }
        }
        dep_count[i] = deps.len();
    }
    let key = |i: usize| (entries[i].start_level, entries[i].id.as_str().to_string());
    let mut ready: Vec<usize> = (0..entries.len()).filter(|&i| dep_count[i] == 0).collect();
    let mut done = vec![false; entries.len()];
    let mut order = Vec::with_capacity(entries.len());
    while let Some(pos) = ready
        .iter()
        .enumerate()
        .min_by_key(|&(_, &i)| key(i))
        .map(|(pos, _)| pos)
    {
        let i = ready.remove(pos);
        if done[i] {
            continue;
        }
        done[i] = true;
        order.push(i);
        for &dependent in &dependents[i] {
            dep_count[dependent] = dep_count[dependent].saturating_sub(1);
            if dep_count[dependent] == 0 {
                ready.push(dependent);
            }
        }
    }
    if order.len() < entries.len() {
        let mut rest: Vec<usize> = (0..entries.len()).filter(|&i| !done[i]).collect();
        rest.sort_by_key(|&i| key(i));
        order.extend(rest);
    }
    order
}

fn capture_active(
    kernel: &Kernel,
    entries: &[HostEntry],
    order: &[usize],
    started: &mut Vec<BundleId>,
    seen: &mut BTreeSet<String>,
) {
    for &i in order {
        let entry = &entries[i];
        if seen.contains(entry.id.as_str()) {
            continue;
        }
        if matches!(kernel.state(&entry.id), Ok(BundleState::Active)) {
            println!("modukit-host: ACTIVE bundle={}", entry.id);
            seen.insert(entry.id.as_str().to_string());
            started.push(entry.id.clone());
        }
    }
}

fn shutdown_deploy(sup: &Supervisor, started: &[BundleId], installed: &[BundleId]) -> i32 {
    let mut rc = 0;
    for id in started.iter().rev() {
        match sup.kernel().stop(id) {
            Ok(()) => println!("modukit-host: stopped bundle={id}"),
            Err(err) => {
                eprintln!("modukit-host: graceful stop failed: {err}");
                println!("modukit-host: stopped bundle={id}");
                rc = 1;
            }
        }
    }
    for id in installed.iter().rev() {
        let _ = sup.kernel().uninstall(id);
    }
    rc
}

#[allow(clippy::too_many_arguments)]
fn run_deploy_dir(
    path: &str,
    domain: ClockDomain,
    ops: Option<String>,
    record: Option<&str>,
    allow_topics: &[String],
    log_file: Option<&str>,
    log_stderr: bool,
    replay_session: Option<replay::Replay>,
) -> i32 {
    let entries = match load_deploy_dir(path) {
        Ok(entries) => entries,
        Err(err) => {
            eprintln!("modukit-host: {err}");
            return 3;
        }
    };
    run_entries(
        entries,
        domain,
        ops,
        record,
        allow_topics,
        None,
        log_file,
        log_stderr,
        replay_session,
        false,
    )
}

#[allow(clippy::too_many_arguments)]
fn run_root(
    root_path: &str,
    domain: ClockDomain,
    ops: Option<String>,
    record: Option<&str>,
    allow_topics: &[String],
    log_file: Option<&str>,
    log_stderr: bool,
    replay_session: Option<replay::Replay>,
) -> i32 {
    let root_entries = match root::load_root(Path::new(root_path)) {
        Ok(entries) => entries,
        Err(err) => {
            eprintln!("modukit-host: root: {err}");
            return 3;
        }
    };
    let entries: Vec<HostEntry> = root_entries
        .into_iter()
        .map(|entry| HostEntry {
            manifest: entry.manifest,
            id: entry.id,
            start_level: entry.start_level,
            source: entry.source,
            raw: entry.raw,
            activation: Some(entry.activation),
        })
        .collect();
    let data_root = Path::new(root_path).join("data");
    run_entries(
        entries,
        domain,
        ops,
        record,
        allow_topics,
        Some(&data_root),
        log_file,
        log_stderr,
        replay_session,
        true,
    )
}

#[allow(clippy::too_many_arguments)]
fn run_entries(
    entries: Vec<HostEntry>,
    domain: ClockDomain,
    ops: Option<String>,
    record: Option<&str>,
    allow_topics: &[String],
    data_root: Option<&Path>,
    log_file: Option<&str>,
    log_stderr: bool,
    replay_session: Option<replay::Replay>,
    strict_root: bool,
) -> i32 {
    let order = boot_order(&entries);
    let sup = if let Some(data_root) = data_root {
        Supervisor::with_clock_at_root(Clock::new(domain), data_root.to_path_buf())
    } else {
        Supervisor::with_clock(Clock::new(domain))
    };
    if let Some(err) = sup.kernel().config_error() {
        eprintln!("modukit-host: config: {err}");
        return 9;
    }
    let mut log_sink = match log_file {
        Some(path) => match log_sink::LogSink::open(Path::new(path), log_stderr) {
            Ok(sink) => Some(sink),
            Err(err) => {
                eprintln!("modukit-host: {err}");
                return 8;
            }
        },
        None => None,
    };
    feed_host_header(
        sup.kernel(),
        domain,
        entries
            .iter()
            .map(|entry| ManifestSnapshot {
                source: entry.source.clone(),
                bytes: entry.raw.clone(),
            })
            .collect(),
    );
    let mut recorder = match record {
        Some(record_path) => {
            match recorder::Recorder::open(sup.kernel(), Path::new(record_path), allow_topics) {
                Ok(recorder) => Some(recorder),
                Err(err) => {
                    eprintln!("modukit-host: record: {err}");
                    return 7;
                }
            }
        }
        None => None,
    };
    let mut installed: Vec<BundleId> = Vec::new();
    for &i in &order {
        let entry = &entries[i];
        if let Err(err) = sup.kernel().install(entry.manifest.clone()) {
            eprintln!("modukit-host: install {}: {err}", entry.id);
            for id in installed.iter().rev() {
                let _ = sup.kernel().uninstall(id);
            }
            return 4;
        }
        installed.push(entry.id.clone());
    }
    if let Some(data_root) = data_root {
        for entry in &entries {
            let persisted = match modukit_core::config::read_persisted_values(data_root, &entry.id)
            {
                Ok(values) => values,
                Err(err) => {
                    eprintln!("modukit-host: config {}: {err}", entry.id);
                    for id in installed.iter().rev() {
                        let _ = sup.kernel().uninstall(id);
                    }
                    return 9;
                }
            };
            for (key, value) in persisted {
                if let Err(err) = sup.kernel().set_config(&entry.id, &key, &value) {
                    eprintln!("modukit-host: persisted config {} {key}: {err}", entry.id);
                }
            }
        }
    }
    let mut started: Vec<BundleId> = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut failure: Option<i32> = None;
    for &i in &order {
        let entry = &entries[i];
        let id = &entry.id;
        let mut started_ok = false;
        match sup.kernel().resolve(id) {
            Ok(()) => match sup.kernel().start(id) {
                Ok(()) => started_ok = true,
                Err(err) => {
                    eprintln!("modukit-host: start bundle={id}: {err}");
                    if strict_root {
                        failure = Some(6);
                        break;
                    }
                }
            },
            Err(KernelError::DependencyMissing { service }) => {
                eprintln!("modukit-host: parked bundle={id} (missing dependency {service})");
                if strict_root {
                    failure = Some(5);
                    break;
                }
            }
            Err(err) => {
                eprintln!("modukit-host: resolve bundle={id}: {err}");
                if strict_root {
                    failure = Some(5);
                    break;
                }
            }
        }
        if strict_root && started_ok && !matches!(sup.kernel().state(id), Ok(BundleState::Active)) {
            eprintln!("modukit-host: root: bundle={id} did not become ACTIVE");
            failure = Some(6);
            break;
        }
        if started_ok {
            sup.kernel().logger().log(
                LogLevel::Info,
                "org.modukit.host",
                &format!("ACTIVE bundle={id}"),
                Vec::new(),
            );
        }
        capture_active(sup.kernel(), &entries, &order, &mut started, &mut seen);
        if started_ok
            && let Some(activation) = &entry.activation
            && let Err(err) = activation.promote()
        {
            eprintln!("modukit-host: root promote {}: {err}", entry.id);
            failure = Some(1);
            break;
        }
    }
    if let Some(code) = failure {
        let _ = shutdown_deploy(&sup, &started, &installed);
        let _ = finish_recorder(recorder.take(), sup.kernel());
        let _ = finish_log_sink(&mut log_sink, sup.kernel());
        return code;
    }
    if let Some(rec) = recorder.as_mut() {
        let now = sup.kernel().clock().now().raw();
        if let Err(err) = rec.pump(sup.kernel(), now) {
            eprintln!("modukit-host: record pump: {err}");
        }
    }
    pump_log_sink(&mut log_sink, sup.kernel());

    if let Some(mut replay_session) = replay_session {
        let replay_rc = replay_into(
            sup.kernel(),
            &mut replay_session,
            &mut recorder,
            &mut log_sink,
        );
        sup.kernel().logger().log(
            LogLevel::Info,
            "org.modukit.host",
            "stopping deployment",
            Vec::new(),
        );
        let stop_rc = shutdown_deploy(&sup, &started, &installed);
        let record_ok = finish_recorder(recorder.take(), sup.kernel());
        let sink_ok = finish_log_sink(&mut log_sink, sup.kernel());
        return if replay_rc == 0 && stop_rc == 0 && record_ok && sink_ok {
            0
        } else {
            1
        };
    }

    if let Some(cmd) = ops {
        let out = run_ops(sup.kernel(), &cmd);
        print!("{out}");
        sup.kernel().logger().log(
            LogLevel::Info,
            "org.modukit.host",
            "stopping deployment",
            Vec::new(),
        );
        let stop_rc = shutdown_deploy(&sup, &started, &installed);
        let record_ok = finish_recorder(recorder.take(), sup.kernel());
        let sink_ok = finish_log_sink(&mut log_sink, sup.kernel());
        return if stop_rc == 0 && record_ok && sink_ok {
            0
        } else {
            1
        };
    }

    while RUNNING.load(Ordering::Relaxed) {
        let driven = sup.drive_until_idle(8);
        let report = &driven.report;
        if !report.posted.is_empty()
            || !report.crashed.is_empty()
            || !report.revived.is_empty()
            || !report.parked.is_empty()
        {
            println!(
                "modukit-host: pass passes={} posted={:?} crashed={:?} revived={:?} deferred={:?} parked={:?}",
                driven.passes,
                report.posted,
                report.crashed,
                report.revived,
                report.deferred,
                report.parked
            );
        }
        if let Some(rec) = recorder.as_mut() {
            let now = sup.kernel().clock().now().raw();
            if let Err(err) = rec.pump(sup.kernel(), now) {
                eprintln!("modukit-host: record pump: {err}");
            }
        }
        pump_log_sink(&mut log_sink, sup.kernel());
        if domain == ClockDomain::Real {
            std::thread::sleep(IDLE_PARK);
        }
    }
    sup.kernel().logger().log(
        LogLevel::Info,
        "org.modukit.host",
        "stopping deployment",
        Vec::new(),
    );
    let stop_rc = shutdown_deploy(&sup, &started, &installed);
    let record_ok = finish_recorder(recorder.take(), sup.kernel());
    let sink_ok = finish_log_sink(&mut log_sink, sup.kernel());
    if stop_rc == 0 && record_ok && sink_ok {
        0
    } else {
        1
    }
}

/// The three READ-ONLY ops commands (S4; the celix shell shape, bounded).
/// Mutating commands (start/stop/install from an ops channel) are
/// deliberately not carried here - they stay with the host lifecycle and
/// the supervisor's own doors; a consumer with a real need opens that
/// ruling separately.
fn run_ops(kernel: &modukit_core::kernel::Kernel, cmd: &str) -> String {
    let mut out = String::new();
    if cmd == "lb" {
        // bundle listing rides the snapshot service (D17), the same answer
        // introspection gives - one source of truth.
        if let Some(snap) = kernel
            .registry()
            .acquire::<modukit_core::introspect::Snapshot>()
        {
            for p in &snap.all().bundles {
                out.push_str(&format!("{}\t{}\t{}\n", p.id, p.state, p.placement));
            }
        }
        if out.is_empty() {
            out.push_str("(no bundles installed)\n");
        }
        return out;
    }
    if let Some(filter) = cmd.strip_prefix("query:") {
        match kernel.registry().find(filter) {
            Ok(hits) => {
                if hits.is_empty() {
                    out.push_str("(no matching services)\n");
                }
                for s in hits {
                    out.push_str(&format!("{}\t{}\n", s.service_id.as_str(), s.ranking));
                }
            }
            Err(err) => out.push_str(&format!("bad filter: {err}\n")),
        }
        return out;
    }
    if cmd == "dm" {
        let rows = kernel.dm_report();
        if rows.is_empty() {
            out.push_str("(no required dependencies declared)\n");
        }
        for r in rows {
            out.push_str(&format!(
                "{}\t{}\t{}\tpresent={}\n",
                r.bundle, r.service, r.on_down, r.present
            ));
        }
        return out;
    }
    if cmd == "header" {
        if let Some(ledger) = kernel.registry().acquire::<LedgerDump>() {
            let dump = ledger.clone_inner();
            let _ = kernel.registry().release(&ledger);
            let header = dump.header();
            out.push_str(&format!("header host_id {}\n", header.host_id));
            out.push_str(&format!("header abi_version {}\n", header.abi_version));
            out.push_str(&format!("header clock_domain {}\n", header.clock_domain));
            out.push_str(&format!(
                "header fdset_hex {}\n",
                hex_encode(&dump.contract_ledger())
            ));
            for snapshot in &header.manifests {
                out.push_str(&format!("header manifest_source {}\n", snapshot.source));
                out.push_str(&format!(
                    "header manifest_hex {}\n",
                    hex_encode(&snapshot.bytes)
                ));
            }
        } else {
            out.push_str("(ledger dump service unavailable)\n");
        }
        return out;
    }
    out.push_str("unknown ops command (lb | query:<filter> | dm | header)\n");
    out
}

fn main() {
    let args = parse_args();
    if let Some(path) = args.verify_record.as_deref() {
        std::process::exit(run_verify_record(path));
    }
    let HostArgs {
        manifest,
        root,
        domain,
        clock_explicit,
        ops,
        record,
        allow_topics,
        replay,
        pacing,
        log_file,
        log_stderr,
        ..
    } = args;
    let mut domain = domain;
    let replay_session = if let Some(path) = replay.as_deref() {
        if manifest.is_none() && root.is_none() {
            eprintln!(
                "modukit-host: replay requires a deployment target (manifest.toml, deploy-dir, or --root <host-root>)"
            );
            std::process::exit(2);
        }
        let pacing = match replay::Pacing::parse(&pacing) {
            Ok(pacing) => pacing,
            Err(err) => {
                eprintln!("modukit-host: replay: {err}");
                std::process::exit(2);
            }
        };
        let session = match replay::Replay::open(Path::new(path), pacing) {
            Ok(session) => session,
            Err(err) => {
                eprintln!("modukit-host: replay: {err}");
                std::process::exit(1);
            }
        };
        if !clock_explicit {
            domain = session.clock_domain();
        }
        Some(session)
    } else {
        None
    };
    // SAFETY: see the extern declaration above — two fixed signums, one
    // async-signal-safe handler.
    unsafe {
        signal(15, on_signal); // SIGTERM
        signal(2, on_signal); // SIGINT
    }
    let code = if let Some(root_path) = root.as_deref() {
        run_root(
            root_path,
            domain,
            ops,
            record.as_deref(),
            &allow_topics,
            log_file.as_deref(),
            log_stderr,
            replay_session,
        )
    } else {
        let path = manifest.unwrap_or_else(|| usage());
        run(
            &path,
            domain,
            ops,
            record.as_deref(),
            &allow_topics,
            log_file.as_deref(),
            log_stderr,
            replay_session,
        )
    };
    std::process::exit(code);
}

#[cfg(test)]
mod ops_tests {
    use super::*;
    use modukit_core::kernel::Kernel;

    #[test]
    fn lb_on_a_fresh_kernel_notes_the_empty_table() {
        let k = Kernel::new();
        let out = run_ops(&k, "lb");
        assert!(out.contains("no bundles installed"), "got: {out:?}");
    }

    #[test]
    fn query_finds_a_platform_service_by_filter() {
        let k = Kernel::new();
        let out = run_ops(&k, "(service.id=org.modukit.snapshot)");
        // the ops test hands query without its prefix by mistake on purpose:
        // the unknown-command note must fire, never a silent pass.
        assert!(out.contains("unknown ops command"));
        let out = run_ops(&k, "query:(service.id=org.modukit.snapshot)");
        assert!(out.contains("org.modukit.snapshot"), "got: {out:?}");
    }

    #[test]
    fn dm_on_a_fresh_kernel_notes_the_empty_report() {
        let k = Kernel::new();
        let out = run_ops(&k, "dm");
        assert!(out.contains("no required dependencies declared"));
    }

    #[test]
    fn unknown_ops_command_notes_the_vocabulary() {
        let k = Kernel::new();
        let out = run_ops(&k, "install:something");
        assert!(out.contains("unknown ops command"));
    }
}
