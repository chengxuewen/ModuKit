# 10 — Observability & Debugging

<!-- module-status: implemented - observatory ring, logger, counters, introspect trio and the debug-reader bin shipped (M6 and wave-2) -->
D17. The kernel publishes itself; every tool is a downstream consumer. No custom UI, no
custom protocol, no back doors.

## 1. Introspect trio (year 1, ordinary services, reserved namespace `org.modukit.*`)

| Service | Returns | Consumed by |
|---|---|---|
| `LedgerDump.dump()` | the exact fdset bytes this host loaded (`contract_ledger()`), manifest snapshots + host/ABI stamps + clock domain (`header()`, O5a) | CLI `ledger`, recorder header (09), bridge type-mapping self-check |
| `Snapshot.all(filter)/one(handle)` | object-table cut: bundles (state/placement/version/restart counts), services (provider/properties/ranking), topics (pubs/subs + **drop counters**), in-flight jobs, open slots + holders | CLI `ps`/`inspect`, dashboards, debug launch presets |
| `EventStream.tail(since_seq)` | merged ring: lifecycle transitions, registry events, QoS drops, bridge/transport stats — monotonic seq, resumable | CLI `tail`, Foxglove live bridge (D61: foxglove-ws bridge bundle), gap-audit tools |

Read-only, side-effect-free; events are trust-tier filtered (D2 table) — a vendor bundle never
sees the cockpit's full wiring. **Constitutional rule: if a tool wants data that these three
services and ordinary bus APIs cannot give, the tool is wrong, not the kernel.**

**Wake-up without polling (D115 ruling 3):** the embed face's `modukit_event_fd` returns a
readable descriptor that the kernel pokes once per emit; the host waits on it, then drains
`EventStream.tail` with the resumable cursor. The descriptor carries no payload and is
kernel-owned (never close it); a full descriptor simply means "events pending".

## 2. `ModuleLoaded` event (year 1, one enum variant)

`{bundle id, artifact path, load base, symbol hint}` — the cheap trigger that lets native
debug adapters do pending breakpoints at the exact right moment, and lets the CLI print a
symbol inventory for attach flows. Five lines, disproportionate payoff.

## 3. Acceptance tests, not tools (year 1)

- **churn**: 200 install/resolve/fail/restart cycles — `Snapshot` must equal the fold of
  `EventStream` since genesis (tables and events may never disagree);
- **step-replay**: identical content sequence, same fixture, `dl` and `exe` placements
  (timing NOT promised — D16 determinism claim);
- **ledger equality**: `LedgerDump` bytes == checked-in `fdset` (same bytes the CI
  regen-diff gate already enforces).

### 3.1 The test host (D24)

The kernel ships these acceptance-test building blocks as a public `test-support` face (the idiom
`modukit-testhost`): in-process host + dummy transport (D11 slot ⓓ) + step-domain clock
with `advance()` (D20's dial) + the fold(events)->snapshot checker + the mcap-fixture feed
point (D16). v1 surface discipline: **only** host construction, clock turning, and
snapshot/event reads — no mock services, no patching APIs; production code path, swapped
water sources. Bundle authors import it like any crate; the example template (§9, 08) ships
its stub. True-process e2e (death/restart/backpressure) stays with the Stage-2
dual-placement suite — this is the determinism layer, not the honesty layer.

  [precedent: ipc-channel ships exactly an inprocess test backend for deterministic
  multi-process logic — ipc-channel.md:96,205]

## 4. Tool faces by stage (all downstream, none privileged)

- **Landed read-only faces (B5/B4 updated)**: `modukit status [--json] <manifest>... | --root
  <host-root>` (text default, JSON machine output; multiple manifests and installed root
  accepted; exe-only inputs boot the Supervisor, dl-only inputs boot the in-process kernel,
  mixed dl + exe inputs refuse explicitly); `modukit graph [--view ...]
  [--format text|json|dot|mermaid] <manifest>... | --root <host-root>` (same placement rule;
  declared/observed/diff views); `modukit-host --ops=lb|query:<filter>|dm|header`;
  `modukit-debug-reader`; host `--record=<file> --allow-topic=<topic>`,
  `--verify-record=<file>` (now prints `record payload <topic> <hex>`), and
  `--replay=<file> --pacing=...` against a booted deployment.
- **Year 1 design-only (not landed)**: `modukit ctl start|stop|restart|reap <bundle>` -
  manual lifecycle through the control panel (03 §8; gates: D37 identity, D26
  `org.modukit.control`, ring-landed audit D35). Live attach/control stays P2.
- **TUI (D32 bell, design-only)**: `modukit watch` - live htop-style tree of
  states/resources/topology (ratatui; htop/k9s family - general knowledge), same data law:
  it reads §1 services and subscribes EventStream, zero privileges; obeys 03 §7 lifecycle
  like any tool.
- **CLI (Stage 2 design)**: `ps / inspect / ledger dump|diff / tail / topic stats / record /
  play / call / serve --ws` — every command maps 1:1 to §1 services or ordinary clients;
  `--json` everywhere (unix composability). Only the landed faces named above exist today;
  JSON output and dot/mermaid export are tracked in `docs/plans/adoption-last-mile/PLAN.md`.
- **Foxglove (Stage 2; D16 acceptance target)**: a recording must open in Foxglove Studio
  (mcap + protobuf encoding + fdset-in-schema-header); `serve --ws` is just an
  EventStream forwarder. Failure at adoption triggers the own-container fallback (09 §4).
- **DAP**:
  - *native bundles (dl & exe)* — **off-the-shelf adapters** (codelldb/gdb/debugpy) wrap
    real debuggers; the kernel ships only the §2 event + presets/launch-configs generated
    from introspect data. exe placement additionally gets fast restart-under-debugger
    (crash isolation is a debug feature) and **rr time-travel** for free (its DAP entry
    exists; pairs with D16 replay doctrine).
  - *script runners (wave-2 / post-Stage-4)* — thin engine adapters (lua hooks, QuickJS debugger) behind
    the reserved `debug_adapter()` runner hook point; VS Code/Zed F5 for script authors.
  - *documented limits*: no cross-boundary stepping script<->native frames; DAP shows
    process state, never bus semantics (that is §1's job).
- **Never**: a bespoke ModuKit debug protocol; an rqt-style UI-bundle-framework-inside-the-
  bundle-framework (its maintenance ledger is the warning label).

## 5. The bundle mouth — logger (D19)

Bundles `acquire::<Logger>()` — the same posture as acquiring any service (01 §3 forbids
ambient authority; the ban on stray `printf` implies a formal mouth). A log record =
`{level, component = bundle id, msg, kv[], seq, ts}` and lands in the EventStream's
`LogEvent` variant — the **same monotonic ring as frames and lifecycle events**, so:
recordings replay with narration (D16), `graph --diff` has an audit trail, and the
Foxglove log panel fills from the bridge for free (mcap log encoding; general knowledge,
verify at adoption). **As built (B5, 2026-12-17):** the in-memory event ring is the kernel floor;
`Logger` writes `LogEvent`s into it and keeps per-component counts. `modukit-host` exposes
an explicit host-owned file sink (`--log-file=<path>`, optional `--log-stderr`): it opens
the file at boot (unwritable path fails clearly), drains new log records from the ring, and
appends one JSON line per record with `level`, `seq`, `time`, `component`, `message`,
flushed on shutdown. Rotation is external (logrotate/systemd/journald); there is no in-host
rotation and no attach channel. Per-bundle rate limiting and trust-tier filtering remain
design-only policy points (the ring is bounded and drop-oldest counted).
OTLP export, when a real fleet/collector need arrives (P2), becomes a sink-subscriber of
this ring: the OpenTelemetry world consumes B; B never depends on it.

**Ops sequencing cross-ref (D120, 2026-12-14)**: ruling A lands the single-host ops faces
first (D32 watch/graph/live-topology, D44 ctl/CLI, D16 recorder/Foxglove, DAP) — drawn but
mostly unlanded (state-gap §4.7). Cross-node OTLP/Prometheus stays P2 sink-gated on a real
fleet/collector need (the trigger above stands); distributed trace-context is absent and waits
for a real consumer. The kernel constitution (never depends on OTel, zero bespoke protocol)
holds in all cases.

## 6. Two ledgers, one analyzer (D18)

The kernel keeps one live ledger: `(caller bundle, service, method) -> {count, last-use}`,
recorded at the single legitimate doorway — the generated client stub (D13): one relaxed
atomic add per call. Entries retire with their provider (`EdgeRemoved` event; long history
belongs to recordings, never to RAM). `Snapshot.edges()` exposes it.

Paired with the **declared ledger** (manifest `requires`/`provides`, 05 §3), every graph
question becomes a pure walk over the two ledgers:

- `callers(service)` / `uses(bundle)` — the daily "will I break anything?" answer;
- `impact(bundle)` — declared minus observed: who starves if it is removed;
- orphans: provided-but-never-called (deprecation evidence), declared-but-never-used (pruning);
- **declared-vs-observed diff** — dead dependencies vs. undeclared use. D18 stance:
  detect and warn (`graph --diff`); hard rejection of undeclared use is a deployment
  policy knob (maintainer chose B over B+, default = warn);
- cycles: already a boot-time error (D3 §3); the analyzer only re-reports for humans.

The analyzer is a §1-class consumer (CLI `graph` exporting dot/mermaid/json, or a library)
— zero privileged access, zero kernel growth beyond the ledger itself.

**Three views, one truth chain (D32)**: `graph --view declared|observed|diff`.
`declared` = the manifest ledger (design view, drawable without running);
`observed` = the edge ledger (live reality); `diff` = the two ledgers' delta
(orphans, undeclared use, dead declarations) - **the default view**, the daily
rot detector. `modukit graph [--view declared|observed|diff] <manifest>...` landed in
`modukit-cli` (O1, 2026-12-15): `declared` reads manifest files without booting,
`observed`/`diff` boot the single-placement deployment (exe Supervisor or dl in-process
kernel, B4) and read the registry/edge ledger (zero kernel growth); mixed dl + exe inputs
refuse explicitly. **As built (B5):** text output remains the default; `--format json|dot|
mermaid` and `--json` provide machine exports (fields: view, nodes, edges,
observability); `--root <host-root>` resolves installed manifests read-only.
`--diff` as a CI gate is a configuration, not a mechanism (D18 already left the stance).

**Live view = trigger-gated (D32)**: an animated graph (edges light up per event,
thickness from D21 counters) is NOT built now. Trigger: bundle count > 20 or a
second team joins, whichever first. When it rings, the shape is fixed today: a
plain browser page acting as an ordinary EventStream client (introspect trio,
§1) rendering the graph client-side - never embedded in the framework, no new
kernel code, no bespoke protocol (D17 constitution). Bell-day stack order: try a
stock Foxglove panel first (zero development if it fits); if not, a single-file
HTML page with cytoscape.js (graph-dedicated, interaction built-in,
data-driven styles via mapData; no build chain - d3+dagre and AntV G6 recorded
as fallbacks). Never: framework-embedded UI, wasm-frontend, hand-rolled layout
engine. Replay linkage is free via D16 (edge history over a recording).

### 6.1 Counters at the gate (D21)

No new doorway — the existing ones get richer:

- edge entries grow `{count, last}` -> `{count, last, sum-latency, max-latency, slow-count}`
  (threshold per deployment; all relaxed atomic adds on the D18 stub path);
- the bus publish/deliver gates accumulate `{published, delivered, dropped, queue-high-water}`
  per topic — the 06 §2 "drops must be visible" commandment made mechanical;
- reads: `Snapshot.counters()` + periodic `CountersTick` events onto the shared ring, so
  recorder, plots and future exporters (Prometheus/OTLP — P2 subscriber list) all eat the
  same feed; per-gate counting is switchable deployment-side.
- Rejected in D21: in-kernel quantiles (t-digest/HDR belong downstream of the ring) and
  direct OTel-metrics adoption (same async-smuggling/dependency-tree verdict as D19 — and
  OTel would only re-aggregate these very numbers).

### 6.2 The resource books (D22)

The supervisor piggybacks: periodic `/proc/<pid>/stat` sampling plus `wait4` final
accounting for `exe`-placed bundles — `Snapshot` bundle entries gain
`{pid, cpu_total, rss_peak}` and `ResourceTick` events join the shared ring (D21's
consumers eat them identically). `dl` entries read **`n/a` by design**: shared-address
accounting is theater, not measurement (01 §4). Quota enforcement (cgroup/rlimit) is a
P2 trigger item — the bell rings with the first untrusted vendor bundle; the manifest
`resources{}` field will sit beside the reserved `rt_policy` family (05 §2).

## 7. Division of labor

Timeline of the bus -> §1 services + 09 recordings. Process state -> DAP/lldb lanes.
Performance -> perf/tracy lane (out of scope, stays out). Files -> Foxglove. The kernel's
own debug surface is complete the day §1+§2+§3 exist — which is year 1.
