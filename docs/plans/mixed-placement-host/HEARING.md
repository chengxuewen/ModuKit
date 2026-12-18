# Mixed-placement host - hearing

> Date: 2026-12-18. Status: ADJUDICATED (A, B, A, A, B); rulings written into
> `docs/plans/mixed-placement-host/PLAN.md` section 1. Question: after the
> adoption-followups round closed the remaining user-facing follow-ups and the
> agent-governance items, should the deferred composite dl+exe executor and
> mixed-placement host be opened now, and how should it be shaped? Baseline
> tree: `c94aad0` (2026-12-18). Online verification was not run for this
> hearing; mainstream-practice rows below are model knowledge and repo anchors
> are first-hand evidence.

The frozen v1 surfaces stay untouched: no manifest grammar change, no C ABI
change, no process-wire `WIRE_VERSION` change, and no new trust tier. Every
batch needs a standing gate and the full local gate must be green at close.

## Roster of adjudications

1. Runtime mechanism and boundary.
2. Cross-placement service calls.
3. Surfaces that accept mixed input.
4. Trust and supervision boundary.
5. Layer for the dl-to-exe call dispatch.

---

# Adjudication 1 / 5: Runtime mechanism and boundary

## Details
Decide how a mixed `dl + exe` deployment runs. Today one `Kernel` holds one
executor: `DlopenExecutor` refuses non-`dl` and `ProcessExecutor` refuses
non-`exe`. `Supervisor` wires only `ProcessExecutor`, and the host/CLI start
paths choose between a dl-only kernel and an exe-only supervisor. The choice
is between one kernel with a kind-dispatching composite executor, two
side-by-side kernels coordinated by the host, or refusing mixed input.

**Lens 1 (community practice)**: plugin hosts usually keep one runtime view
with multiple loader backends; this repo's kernel is already designed so the
executor polices its own kind. Mainstream claim is model knowledge (no online
check today); repo anchors are first-hand.

## Options with Pros/Cons

**A. One kernel + `CompositeExecutor` wrapping `DlopenExecutor` and `ProcessExecutor`, wired through `Supervisor`**
- Pros: one registry, bus, clock, observatory and ledger; boot order, `--ops`,
  record/replay and status/graph see one world; contained core/host/CLI change;
  reversible per batch; matches the kernel's executor-owns-kind design.
- Cons: `Supervisor` broadens from exe supervisor to mixed host shell (while
  crash supervision still covers only exe); `dl` shares the host crash radius;
  cross-placement service calls need adjudication 2.

**B. Two side-by-side kernels (dl kernel + exe supervisor), host merges views**
- Pros: `Supervisor` stays exe-only; registries and buses stay isolated.
- Cons: two registries, buses, clocks and observatories in one host; boot
  order, status/graph, record/replay and shutdown need merging; conflicts with
  the one-ambient-kernel-per-process rule; highest maintenance cost.

**C. Keep refusing mixed input**
- Pros: zero risk; keeps the old D121 O3 boundary.
- Cons: mixed deployment stays impossible and the gap returns next round.

## Sources
- `crates/modukit-core/src/kernel.rs:56-65,179-184,833-869`
- `crates/modukit-core/src/executor.rs:22-27,353-367`
- `crates/modukit-core/src/executor_proc.rs:245-251`
- `crates/modukit-core/src/proc_supervisor.rs:24-30,98-141`
- `crates/modukit-runtime/src/host.rs:8-10,438-439,869-873`
- `crates/modukit-runtime/src/root.rs:170-175`
- `crates/modukit-cli/src/ops.rs:4-10,65-163`
- `docs/modules/01-bundle-placement-model.md:16-18,63-71,88-99`
- `docs/modules/03-lifecycle-state-machine.md:73-75`
- `docs/plans/panel-correctness-pass/PLAN.md:394,568`
- `crates/modukit-core/src/embed_sup.rs:6-13`

## Impact
- **A**: changes core executor/Supervisor, runtime host/root, CLI ops;
  docs/tests/demos follow; C ABI two-rung face unchanged; later `wasm` is one
  more executor arm.
- **B**: largest change and permanent view-merging debt.
- **C**: no changes; mixed deployment remains unavailable.

## Recommendation
**A**. One kernel with a composite executor keeps one source of truth and the
smallest reversible change; cross-placement calls and trust are handled
separately.

## Ruling
**A** (user-adjudicated one by one, 2026-12-18).

---

# Adjudication 2 / 5: Cross-placement service calls

## Details
A bundle registers a service by canonical id. Today dl services are stored as
`NativeService` and exe child services as `ProxyService`; call doors look for
one concrete type only, and the child runner handles parent-to-child CALL
frames only. A mixed host can boot both placements, but cross-placement calls
would not resolve. Decide how far this gap closes in this round.

**Lens 1 (community practice)**: mainstream plugin frameworks make service
lookup placement-agnostic behind one call interface; this repo still has
typed service storage and a frozen v1 wire with parent-to-child calls only.
Mainstream claim is model knowledge; repo anchors are first-hand.

## Options with Pros/Cons

**A. Full two-way calls (dl to exe and exe to dl/host) in this round**
- Pros: completely symmetric; callers do not care where the provider runs.
- Cons: child-to-parent calls need new frame handling and host receive
  machinery, touching the frozen wire and single-thread host loop; largest
  cost and risk.

**B. One-way parent-side calls only (dl to exe works; exe to dl/host stays out)**
- Pros: covers the common direction (trusted internal C/C++ service calling a
  Python/JS worker); no wire or child-loop change; can land and verify now.
- Cons: asymmetric; must be documented; the other direction needs a later
  round.

**C. No cross-placement service calls; mixed host shares lifecycle/bus/status only**
- Pros: smallest change; no registry or communication change.
- Cons: dependencies look satisfied and bundles start, then calls fail;
  surprising and weakens the mixed-host value.

## Sources
- `crates/modukit-core/src/registry.rs:244-279,334-346`
- `crates/modukit-core/src/abi.rs:114-121`
- `crates/modukit-core/src/proc_proxy.rs:27-38`
- `crates/modukit-core/src/host_v4.rs:242-284`
- `crates/modukit-core/src/kernel.rs:142-163`
- `crates/modukit-core/src/executor_proc.rs:739-776`
- `crates/modukit-core/src/embed.rs:245-275`
- `crates/modukit-core/src/embed_sup.rs:267-294`
- `crates/modukit-core/src/proc_wire.rs:30-80`
- `crates/modukit-runtime/src/main.rs:361-393`

## Impact
- **A**: unified call path plus child-to-parent call forwarding; touches
  frozen wire discipline and host loop; high test cost.
- **B**: parent-side lookup learns to reach exe-provided services; wire and
  child loop unchanged; docs state exe-to-dl/host is out of scope.
- **C**: no call support; mixed deployments rely on the bus only.

## Recommendation
**B**. Close the common dl-to-exe direction now without touching the frozen
wire; leave the reverse direction to a real demand trigger.

## Ruling
**B** (user-adjudicated one by one, 2026-12-18).

---

# Adjudication 3 / 5: Surfaces that accept mixed input

## Details
Decide which entry points accept a mixed dl+exe deployment: the host's single
manifest, deploy directory and `--root` install root; `modukit status` and
`modukit graph`; and the C ABI embed face. Today the host paths are exe-only,
`root.rs` explicitly rejects non-exe, status/graph split dl and exe and refuse
mixed, and the embed face is deliberately two independent rungs.

**Lens 1 (community practice)**: deployment and inspection tools normally show
the same set of components regardless of in-process or out-of-process loading;
the repo's C ABI explicitly documents two separate embed rungs. Mainstream
claim is model knowledge; repo anchors are first-hand.

## Options with Pros/Cons

**A. Host single/dir/root + status/graph accept mixed; C ABI embed face unchanged**
- Pros: deployment and inspection agree; install roots can hold dl bundles;
  changes converge host/root/ops on the composite runtime; C ABI untouched.
- Cons: widens `root.rs`, collapses the two CLI boot branches, updates
  refusal demos and docs; medium change.

**B. Only `modukit-host` accepts mixed; `--root` and status/graph stay single-placement**
- Pros: smallest change.
- Cons: host can run a deployment that status cannot inspect and an install
  root cannot hold; operator path splits and later rework is likely.

**C. Also merge the two embed rungs into a mixed face**
- Pros: most unified end state.
- Cons: breaks the documented two-rung contract and frozen C ABI behavior;
  largest scope and risk.

## Sources
- `crates/modukit-runtime/src/host.rs:8-10,438-439,869-873`
- `crates/modukit-runtime/src/root.rs:170-175`
- `crates/modukit-cli/src/ops.rs:4-10,65-163`
- `crates/modukit-core/src/embed.rs:11-15`
- `crates/modukit-core/src/embed_sup.rs:6-13`
- `scripts/demo-host-deploy.sh`, `scripts/demo-install-root.sh`
- `scripts/demo-ops-status.sh`, `scripts/demo-ops-graph.sh`
- `docs/modules/01-bundle-placement-model.md:16-18`
- `docs/modules/03-lifecycle-state-machine.md:73-75`

## Impact
- **A**: host single/dir/`--root` and status/graph accept dl+exe mixed; wasm
  still refused; demo refusal assertions become mixed acceptance proofs; C
  ABI embed stays unchanged.
- **B**: only host mixed works; other entry points remain single-placement.
- **C**: C ABI semantics, tests and docs all change; out of this round.

## Recommendation
**A**. Deployment and inspection must see the same world; the two-rung embed
face keeps its contract and stays out of scope.

## Ruling
**A** (user-adjudicated one by one, 2026-12-18).

---

# Adjudication 4 / 5: Trust and supervision boundary

## Details
In a mixed host dl code runs in the host address space while exe runs in
child processes. Today dl is the trusted tier only, third-party code requires
exe, `Supervisor::step` only catches and revives `PlacementKind::Exe`, and dl
has no crash restart path. Decide whether mixed host adds an explicit opt-in
flag for dl or keeps the existing trust rules and documents the blast radius.

**Lens 1 (community practice)**: plugin hosts document in-process plugins as
trusted code whose crash takes the host down, and isolate untrusted plugins in
processes rather than adding a coarse boolean switch. Mainstream claim is
model knowledge; repo trust rules and supervisor filter are first-hand.

## Options with Pros/Cons

**A. Keep existing trust rules; accept dl+exe directly; document blast radius and add a regression test**
- Pros: no frozen grammar or C ABI change; consistent with existing dl
  support in status/graph; simplest; the trust model already has a written
  rule.
- Cons: an operator who packs untrusted code as dl can still crash the host;
  enforced by documentation and review, not a new mechanical gate.

**B. Add an explicit flag (for example `--allow-dl`), default refuse host dl**
- Pros: more conservative default; reduces accidental trusted-code placement.
- Cons: new CLI surface and compatibility burden; host/status/graph defaults
  diverge; single dl and mixed paths all need the extra flag; cannot isolate
  dl crashes anyway.

**C. Add a manifest trust field or in-process isolation for dl**
- Pros: looks policy-like.
- Cons: touches frozen manifest grammar (D87); in-process isolation is not
  real isolation; false sense of safety.

## Sources
- `docs/modules/01-bundle-placement-model.md:88-99,101-117`
- `crates/modukit-core/src/proc_supervisor.rs:98-141,219-231`
- `docs/modules/03-lifecycle-state-machine.md:22-33`

## Impact
- **A**: no trust/supervision semantic change; docs state the mixed blast
  radius and exe-only supervision; add a regression proof that a failed dl
  record is never revived.
- **B**: new flag and consistent defaults across host/status/graph; wider
  change to demos and docs.
- **C**: frozen manifest grammar or impossible isolation promise; not advised.

## Recommendation
**A**. The trust rule is already explicit; this round makes mixed deployment
work and states its crash boundary honestly rather than adding a redundant
switch.

## Ruling
**A** (user-adjudicated one by one, 2026-12-18).

---

# Adjudication 5 / 5: Layer for the dl-to-exe call dispatch

## Details
Ruling 2 selected one-way dl-to-exe calls. dl services are `NativeService`,
exe services are `ProxyService`, and typed lookup returns one concrete type.
Decide whether the bridge lives in the one call site, in a common core
lookup/call entry, or by merging the two service storage types.

**Lens 1 (community practice)**: frameworks usually expose one call-by-name
entry point in the service layer and keep callers unaware of backend type.
Mainstream claim is model knowledge; the repo's typed registry and call sites
are first-hand.

## Options with Pros/Cons

**A. Add a fallback at the dl call site only (try `NativeService`, then `ProxyService`)**
- Pros: smallest diff; no registry API change.
- Cons: duplicated logic at future call sites; same-id services across types
  can disagree on ranking; each new executor requires editing call sites.

**B. Add a common core "call service by canonical id" entry that selects the top-ranked service across both types**
- Pros: one rule for all call sites, consistent ranking, one place to extend
  for wasm or future service types; long-term direction.
- Cons: touches registry/core public surface and tests more than A; must pin
  error and counter semantics.

**C. Merge `ProxyService` and `NativeService` into one storage type**
- Pros: most unified type model.
- Cons: `NativeService` is a bare function pointer with no context for a
  stateful proxy; a hard merge needs global state or frozen ABI shape change;
  risky and large.

## Sources
- `crates/modukit-core/src/registry.rs:244-279,334-346`
- `crates/modukit-core/src/abi.rs:114-121`
- `crates/modukit-core/src/proc_proxy.rs:27-38`
- `crates/modukit-core/src/host_v4.rs:242-284`
- `crates/modukit-core/src/embed.rs:245-275`
- `crates/modukit-core/src/embed_sup.rs:267-294`

## Impact
- **A**: one fallback in the dl call path; rules stay near the call site and
  may duplicate later.
- **B**: core adds a unified by-id call helper while keeping existing typed
  access; dl v4 call and any reusable call path use it; ranking, counters and
  errors tested once; future executors extend one place.
- **C**: remodels service storage; highest risk.

## Recommendation
**B**. Put the cross-placement lookup rule in one core entry so ranking and
extension stay consistent; keep the existing typed API intact.

## Ruling
**B** (user-adjudicated one by one, 2026-12-18).
