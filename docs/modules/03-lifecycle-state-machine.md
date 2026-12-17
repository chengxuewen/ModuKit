# 03 — Lifecycle State Machine

<!-- module-status: implemented - D3 as-built in modukit-core (stages 2-3); no hard-RT or fn-safety surface by ruling -->

D3. Eight states: the six OSGi states, a ModuKit `RESOLVING` tier, and the `Failed` edge;
availability grade in-vehicle-B: tiered parallel boot, supervised restart with backoff,
consumer policies (02 §2) — and explicitly no hard real-time and no functional-safety
surface.

## 1. States

```text
UNINSTALLED -> INSTALLED -> RESOLVING -> STARTING -> ACTIVE -> STOPPING -> RESOLVED/UNINSTALLED
                                  |           |          ^
                                  v           v          | restart (policy, backoff)
                               FAILED  -------------------+
```

- `INSTALLED`: artifact known, identity + manifest parsed, not yet validated.
- `RESOLVING`: contract/link/placement prerequisites checked; required dependencies validated
  (a missing one parks the bundle per policy - `wait` -> `RESOLVED` waiting, `failfast` ->
  `FAILED` - before any bundle code executes).
- `STARTING` / `ACTIVE` / `STOPPING`: `start()` / running / cooperative `stop()`.
  STOPPING drain semantics (D40, the industry-converged three-step): new calls are
  REFUSED (handle-table marked), in-flight calls complete naturally (bounded by the
  bundle's `stop_timeout`, D34 expiry rules on overrun) - refuse new, finish old, with
  an alarm.
- `FAILED`: a REAL failure only - ABI mismatch, missing symbol, `start()` crash, stop timeout -
  reached from `RESOLVING`/`STARTING` (setup error) or — process placement only —
  from `ACTIVE` on supervised death or heartbeat loss. A missing dependency is not a failure
  under the default `wait` policy.
- `RESOLVED`: stopped-but-resolved, cheap restart origin. It is also the parked
  waiting tier (K1): a required dependency was absent at resolve, so the bundle is
  resolved-but-not-started until the provider appears (`--ops=dm` shows
  `present: false`).

`dl` placement has **no** transition out of host corruption (01 §4): if a native bundle
segfaults the host, no state machine survives to record it. `exe` placement is where
`Failed` + restart actually protects the system.

## 2. Transition rules

| From | To | Guard |
|---|---|---|
| `UNINSTALLED` | `INSTALLED` | manifest valid, artifact present |
| `INSTALLED` | `RESOLVING` | install policy / explicit |
| `RESOLVING` | `STARTING` | required deps present; ABI handshake passes (04 §3) |
| `RESOLVING` | `FAILED` | any validation error |
| `RESOLVING` | `RESOLVED` | a required dependency is absent - parks waiting (K1) |
| `RESOLVED` | `RESOLVING` | the dependency appeared; the monitor advances the waiter (K1) |
| `STARTING` | `ACTIVE` | `start()` returns ok within `start_timeout` |
| `STARTING` | `FAILED` | `start()` error or timeout |
| `ACTIVE` | `STOPPING` | stop / restart / placement switch |
| `STOPPING` | `RESOLVED` | clean stop |
| `STOPPING` | `FAILED` | stop timeout (process placement: kill path) |
| `FAILED` | `RESOLVING` | restart policy allows (`on-failure`, backoff, cooldown, `max_retries` within `window`) |
| any | `UNINSTALLED` | uninstall allowed from any state |

Restart budget exhaustion parks in `FAILED` and emits an event — an operator-visible
"stopped trying", not a silent loop. Attempts older than the manifest `[restart] window`
(default 1h, D123) stop counting, so a stabilized bundle regains budget.

## 3. Boot orchestration

- **start levels**: integer in manifest; boot proceeds level by level, parallel within a level.
- **dependency edges** (02 §2) add ordering inside/between levels; the host computes a tiered
  DAG and starts it. A cycle at resolve = install-time error.
- **As built (O3, 2026-12-15)**: `modukit-host <deploy-dir>` reads every immediate `*.toml`
  manifest in the directory (single-manifest path unchanged), boots in Kahn order over the
  declared `requires`/`provides` edges with `(start_level, bundle id)` as the ready-queue
  priority, and stops started bundles in reverse start order on SIGTERM/SIGINT. A bundle
  whose provider failed parks `RESOLVED` rather than starting; `--ops` remains usable over
  the multi-bundle host. No composite executor: the deploy DAG is exe-only.
  The read-only `modukit status` / `graph` tools accept dl-only or exe-only
  inputs and refuse mixed sets explicitly (B4, adoption-followups).
- **consumer policy at boot**: `wait` (the default) parks the *dependent* on the `Resolved`
  tier (resolved-but-not-started) — the boot graph reports who waits on whom, and the presence
  edge advances it; `failfast` fails the dependent.
- Boot is not a latency contract: high-rate hardware data planes bypass the bus entirely
  (architecture.md §6); no microsecond promises here.

**Failover pairs (D47, named - mechanism at its bell)**: hot standby is FREE today -
two providers of the same service with different ranks (D4's reserved ranking was
designed for exactly this; consumers select by rank, it is not a permission). Cold
standby (start the backup on primary Failed) is named and trigger-gated on the first
real degraded-topology requirement; when it rings, it assembles ONLY from stock parts:
D3 Failed event -> 03 §3.1's sibling gate (start approval) -> lazy activation in its
purpose-specific form (D33's deferred general knob), with every switch landing on the
ring (D35/D36 audit discipline). A general condition-startup DSL is rejected (D38: no
logic in config, twice-ruled) - nobody may hand-roll a launch rules engine in a bundle.

## 3.1 Start-approval hook (named, trigger-gated - D40)

A runtime policy checkpoint at RESOLVING ("this id may not start until audited") is named
but not built: the gate exists (resolution order), the policy author is undefined -
trigger-gated on the first governance-policy requirement. Fits the D35 gate/audit split
(decisions land on the ring).

## 4. Watchdog and safety neighbor (out of scope, boundary stated)

External safety monitors that want "HMI alive" heartbeats read the same event stream
(01 supervisor, 02 registry events); ModuKit does not own watchdog feeding, ASIL claims, or
boot-time deadlines — those belong to system layers (D3 rationale; if a hard boot-deadline
requirement ever lands on ModuKit, that is a D3 re-review trigger, not a kernel feature).

**Determinism cross-ref (D120, 2026-12-14)**: ruling C draws the two-layer split — logical
replay determinism (D20 step clock + D16 recorder) on the bus is soft-RT and have/drawn;
hard-RT bounded latency/ordering belongs to a system-layer real-time plane OUTSIDE the bundle
bus (VSOA pattern: SylixOS hard-RT under the soft bus). The D3 re-review trigger above anchors
the authorized-but-NOT-held system-layer boundary hearing; D3 "no hard RT" stands until it.
`dl` native code cannot be preempted (§5 below), so hard-RT cannot ride the bundle bus. Clock
sync (PTP/gPTP/EtherCAT DC/PROFINET PTCP/TSN) is system-layer per the D20 trigger.

## 5. Blocking and timeouts (the honest asymmetry, D6)

Contract calls are synchronous at the boundary (04 §2), so a bundle may block inside a call:

| Placement | Caller timeout | Host defense |
|---|---|---|
| `dl` | none — native code cannot be preempted | review + contract rules + external watchdog; a blocked bundle blocks the host |
| `exe` | caller abandons the correlation id; supervisor kills/restarts per §2 policy | full: timeout -> `FAILED` -> restart path |

For `exe`, the START ack and STOP ack reads are bounded by the manifest `start_timeout`
and `stop_timeout` (O8 landing; the named constants remain the fallback when a field is
absent), and the post-timeout reap/kill grace keeps `STOP_KILL_GRACE`.

The job pattern (02 §4) removes the long-tail motivation to block: short sync `submit`,
completion by event.

## 6. Clock & timers (D20)

One water source for time: the built-in `org.modukit.clock` service —

```text
trait Clock { fn now(&self) -> Timestamp; }      // domains: real | sim | step
fn timer(clock, deadline) -> JobToken            // fires as a `done` JobEvent (02 §4)
```

- Kernel-side timers — `start_timeout`, restart backoff (§2), future QoS deadlines — ride
  this same source; the replay virtual publisher (09 §3) gains the right to turn the dial
  under `step|burst`, so frames, logs (D19) and time stay one axis.
- `sim` domain accepts an external time base (test rigs/HIL; wiring field deferred to the
  tooling round).
- Convention: bundle time comes from the service; **high-rate loops use the message's own
  `capture_ts`** (authoritative at capture, zero lookups on hot paths); raw wall-clock use
  is reserved for host-owned binaries (CLI/daemons) that sit outside the bus.
- Rejected alternatives (D20): LD_PRELOAD-style interception (co-poisons the host under
  `dl`, unportable to win/mac, fights debuggers); test-only mock clocks (replay would keep
  lying — two clocks, two truths).

## 7. The host's own lifecycle (D34)

The host is a long-lived process; its own lifecycle is three statements, all mirrors of
existing bundle-side rulings:

1. **Cold start**: bring up the observation ring first (D19 - the host's own logs ride it),
   read deploy-TOML (D29), then load bundles along the boot DAG (03 §3).
2. **Graceful shutdown**: on SIGTERM/SIGINT, stop bundles in REVERSE start_level order;
   each bundle gets its `stop_timeout` (05 §2, D34) with the per-placement expiry outcome;
   the host itself has a total shutdown budget - exceeded, it exits with a code that says
   "unclean".
3. **Self-healing belongs to the OS**: host crash/keepalive is the OS service manager's job
   (systemd `Restart=`, vehicle power-mode supervisor - general knowledge). The host
   cooperates with two courtesies: an exit-code vocabulary (clean / config error / fatal,
   for Restart policies to key on) and best-effort crash testament (last N ring events
   persisted for post-mortem; implementation trigger-gated on the first field crash
   analysis need). External watchdogs stay out of scope (03 §4 boundary unchanged).

## 8. The control panel (D44)

Manual lifecycle operations, a ledger-native service: `start / stop / restart / reap`.
Every button is a hand-cranked twin of an already-adjudicated automatic mechanism - no
new machinery:

| Op | Automatic twin |
|---|---|
| start / stop / restart | D3 restart family |
| reap | D34 placement-specific expiry (SIGKILL / epoch-cancel / mark-and-move) |
| pause-publish | trigger-gated (D21 storm observation gives it reason; first incident builds it) |

Gates: every ctl call passes identity (D37 bridge/local declarations) + capability word
`org.modukit.control` (D26 vocabulary); accepted AND denied actions land as ring events
(D35 audit). Monitors wanting a button press this panel through the same gates - there
is no second control channel.

Honest limits: dl per-bundle resource remains n/a (D22 physics, not laziness - panels
show aggregates, not illusions); the monitor binary itself obeys this section's sibling
(§7 host lifecycle) - the oxmgr lesson: a watcher that ignores shutdown blinds the house.



## 9. Update path (D8, D125)

**Status: stop-based path landed (O7, 2026-12-15; install-root activation B4,
2026-12-17) - `modukit-bundle update` stages the new version and writes
`update.pending`; `modukit-host --root <host-root>` validates the pending target,
starts it, and only then promotes it to `active` and clears `update.pending`.
The in-process fixture `crates/modukit-core/tests/update_path.rs` exercises the
kernel sequence for `dl` and `exe`, and `scripts/demo-install-root.sh` proves the
install-root activation, rollback and refusal paths. Online control of a running
host stays deferred to a future hearing (D44).**

Install-root marker contract (D125):
- `<host-root>/bundles/<id>/active` names the version the next boot starts;
  `modukit-bundle install` establishes it atomically at install time.
- `<host-root>/bundles/<id>/update.pending` is the staged next-start candidate
  written atomically by `modukit-bundle update`; it does not change `active`.
- Host boot selection: valid `update.pending` wins; else valid `active`; else
  exactly one installed version is selected and recorded. A missing, empty,
  path-traversing or wrong-target marker, or multiple versions with no marker,
  refuses boot and never falls back to an older version.
- Promotion (write `active`, then remove `update.pending`) happens only after the
  bundle starts successfully; a crash between the two writes re-runs the same
  idempotent promotion. A failed start keeps the old `active` and the pending
  marker for diagnosis/rollback.
- Host shutdown stops bundles but leaves the disk install tree intact; disk and
  data removal stays with `modukit-bundle uninstall` (which removes both marker
  files with the id directory).

The whitepaper lifecycle includes update (§4.1, `whitepaper.md:111`); year-1 semantics are
**stop-based with a declared parallel escape hatch**:

| Placement | Mechanism | States traversed |
|---|---|---|
| `dl` | new artifact staged (pending marker at `INSTALLED`), activated on next host boot | none for the running instance — the host restart cycle does the swap (01 §4: dlclose is not a reload strategy) |
| `exe` | the same legal stop-based path: `ACTIVE -> STOPPING -> RESOLVED`, install the new artifact over `RESOLVED`, resolve, start -> `ACTIVE` | existing §2 edges, no new states and no `STOPPING -> STARTING` edge |

- Consumers observe exactly one `Unregistered -> Registered` event pair; surviving the gap is
  governed by the already-adjudicated `on_down` / `policy` fields (02 §2). No silent behavior
  change: a consumer that chose `wait(timeout)` waits; one that chose `fallback` gets error
  records and decides its own degradation (D62).
- **`parallel_ok` escape hatch (declared, implementation Stage-2)**: an author may declare a
  provided service stateless/idempotent; only such services, only in `exe` placement, may run
  two versions concurrently — new registers (version property carries `major`), consumers
  re-acquire by version affinity, drained old instance unregisters. Year 1: the declaration
  field exists, is cross-checked (05 §6), and is inert — no multi-instance routing ships.
- OTA distribution (fetch/verify/rollback of bundles) remains outside the kernel
  (architecture.md §10 out-of-scope list).

- **Media-base recheck (D71, 2026-10-15):** the control-plane-base swap needs ride the two lanes above (exe bundle swap; dl next-boot) - the inert `parallel_ok` routing was explicitly re-examined and NOT activated. Doorbell: a real customer needing an in-process bundle hot-swapped WHILE carrying in-flight tasks = a fresh hearing, not automatic enable.
