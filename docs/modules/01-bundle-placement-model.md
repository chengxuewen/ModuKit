# 01 — Bundle Placement Model

<!-- module-status: partial - dl and exe placements shipped (S2-M1/M5); the wasm placement stays a stage-5 slot -->
D2. Placement is a deployment property; language is orthogonal.

## 1. The closed executor set

| Executor | Where code runs | Artifact | Transport | Ships |
|---|---|---|---|---|
| `dl` | host address space | `bundle.so` | local (in-proc call) | Stage 1 |
| `exe` | supervised child process | same `bundle.so` | wire over socketpair/stdio | Stage 2 (interface in Stage 1) |
| `wasm` | sandboxed instance | `bundle.wasm` | wasmtime host calls | future (wave-3 candidate) |

New placements are added as executors, never as new bundle concepts.

Read-only tooling (`modukit status` / `modukit graph`, B4) accepts dl-only or
exe-only deployments and refuses mixed sets explicitly; `modukit-host` stays
exe-only (no composite executor, D121 O3).

## 2. Shadow-runner

`exe` placement does not require a separate executable per bundle. The host spawns a generic
runner, hands it the artifact path and an inherited fd:

```text
modukit-run <bundle.so> --fd=N
```

The runner `dlopen`s the same `.so` the `dl` executor would have loaded, and pumps the same
contract messages over the fd. One artifact, two placements: this is what makes switching a
configuration change instead of a rebuild.

After `start`, the runner verifies the service's author-code channel (an unknown method must
answer a negative code) and announces the service over the control channel before the ack. It
also *tries* one probe method (`echo`, empty request) and advertises that method only when the
probe answers; a bundle whose service answers a different method name advertises an empty list
and still starts (D116) - ABI v1 carries no method introspection, and calls are answered by the
child's own code, never pre-rejected by the runner.

Prior art: dora operator vs node under one topic contract (`docs/reference/dora.md:48-52`);
ipc-channel inprocess vs cross-process backends of one API (`docs/reference/ipc-channel.md:14,96`);
VST3 Gateway and ROS2 components (industry knowledge, not repo-verified).

## 3. Switchability preconditions

A bundle may switch `dl <-> exe` only if all hold. The first five are code-level; the last two
are lifecycle-level.

1. All host access goes through contract services — no `dlsym` on the host, no host singletons,
   no direct `stdout`/`syslog` assumptions.
2. No ambient authority: the bundle receives no fd, socket, or `Arc` it did not request by name.
3. No raw pointers crossing a service call — messages carry registration ids and handles
   (architecture.md §5, modules/02-service-model.md).
4. No process-global mutation: no signal handlers, no `setenv`, no locale or allocator changes.
   (The `dl` loader refuses known-unsafe shapes where detectable; the rest is review.)
5. No threads that outlive a `stop()` call without joining; `dl` teardown is cooperative,
   `exe` teardown is `kill`.
6. `start()` must not assume an event loop exists yet; `stop()` must be idempotent.
7. Any shared-memory handle it obtains must be released before reporting stopped.

> **Rules 3 + 7 carry the frame clause (D69):** the pool + descriptor channel (07 §3) is the only path frame bytes take to a bundle, any placement; a `dl` bundle mapping the pool is permitted but trusted-tier-only.

> **Host cardinality (D115 ruling 4):** one ambient kernel per process is a
> standing design rule, not an accident of the current implementation. Every
> verb in `contracts/modukit_embed.h` drives that single kernel; there is no
> create/destroy verb and no handle parameter. The rule reopens when a real
> consumer needs two isolated kernels in one process (for example a library
> that ships its own kernel and is then embedded into a program that has
> one); the donor shape for that day is CppMicroServices' `FrameworkFactory`
> (`NewFramework` returns an isolated instance). Until then, split the work
> across processes instead of faking isolation inside one.

> **Runtime context (D115 rulings 1+2):** a `dl` bundle that declares ABI
> major 4 is handed the v4 host table and may call `acquire_context` to get
> a kernel-owned context that stays valid from `start` until `stop` returns.
> This is the one sanctioned exception to rule 2 above: the bundle asks for
> the context by name, the kernel owns the box and releases it (with the
> services registered through it) at stop/uninstall. The context carries
> log, property-carrying service registration, filter query, id-addressed
> call and config read; using it after `stop` returned is undefined.

**Switchability is a tested property.** The contract suite (04 §4) runs against the bundle under
both placements; a bundle claims dl/exe-switch only after both passes. Documentation-only claims
are not accepted.

## 4. Asymmetries the abstraction never hides

| | `dl` | `exe` |
|---|---|---|
| Blast radius of UB/crash | host corruption; process dies whole | bundle dies; host survives, `Failed` edge fires (03) |
| Crash blast radius is | identical to the host's | bounded and observable |
| Cost per call | in-proc | wire hops, serialization |
| Hot placement switch | needs restart of host | supervisor respawns with new policy |
| fd/allocator/signal namespace | shared | private |
| Debug | one debugger | two, plus the wire |

The state machine, the registry and the contract deliberately do **not** paper over the
crash-radius difference. `dl` has no `Failed` edge: if the bundle corrupts the host there is
nothing left to report to.

## 5. Trust veto

Trust tier (architecture.md §7) sets the floor:

- untrusted third-party -> `exe` minimum, `wasm` default;
- `dl` is permitted only for reviewed internal code.

**Panic wall is one-directional (D121 M12, deliberate):** the embed FFI edge
(`embed_codec::guard`) catches kernel panics so they never unwind into host
C frames; host-table callbacks into `dl` bundle code (`start`, `stop`,
service calls) are deliberately unguarded because `dl` is the trusted tier -
a bundle panic may abort the host process, and `exe` placement isolates it
in a child process instead of hiding the trust choice.

Switch direction is policed: `dl -> exe` (more isolated) is free at deploy time;
`exe -> dl` is vetoed by the host — reducing isolation is not a deployment decision, it is a
security decision.

## 6. Cluster identity (D35)

ModuKit is a single-machine framework with carrier-transparent reach. Three statements: (1) every machine's host is fully sovereign - it installs/runs/supervises its own bundles and keeps working through network partitions (autonomy IS partition resilience); (2) cross-machine service access rides the carrier (zenoh discovery/transport) with call syntax identical to local - distance is a deployment fact (D14); (3) fleet orchestration (what ships where, version consistency, rolling updates) is the orchestrator's job (vehicle SM / K8s-class); ModuKit's two cooperation surfaces are the deploy manifest (packaging unit) and the idempotent install protocol (D28 - safe to replay). No logical multi-machine host, no placement scheduler, no split-brain semantics - refused as identity-level scope.

**Scope cross-ref (D120, 2026-12-14)**: orchestration ruling A confirms this boundary —
intra-host lifecycle orchestration (boot DAG, failover D47, control panel D44) is ModuKit's;
cross-machine service reach rides the Stage-5 carrier (statement 2); fleet placement
scheduling stays external (statement 3). The identity refusal above stands unchanged.

## 7. Deliberately not in year 1

ProcessExecutor implementation, the shadow-runner binary, cgroup/rlimit supervision,
witness-based liveness. Interfaces exist (so the closed set is real); implementations land in
Stage 2 with a real untrusted bundle to justify them.

## 8. As built (2026-10-19, S2 shipped)

The `exe` arm is BUILT, not sketched. The control socketpair's child end rides as **fd 0 / stdio** — std cannot hand an arbitrary fd across exec — while the runner's `--fd=N` argv convention of §2 shipped exactly as drawn (`executor_proc.rs`); SCM_RIGHTS passes buffer fds riding the channel and never renumbers the control fd. Frame grammar is the TL-versioned envelope of 07. Early tests spawned stand-in executables; the real shadow-runner landed as `modukit-run` (`crates/modukit-runtime`) and dlopens the same `.so` the `dl` arm loads — one artifact, two placements, proven by the dual-placement suite under both placements (§3's tested-property rule honored). Host-side supervision lives in `Supervisor::step` / `Supervisor::drive_until_idle` (`proc_supervisor.rs`), driven in production shape by the `modukit-host` binary. Orphan-proof (`scripts/demo-stage2.sh`): SIGKILL the host, the runner sees EOF on the control channel and self-kills; the census after the kill is zero stray runners — §4's crash-radius row holds in both directions. §7's "not in year 1" list is history: ProcessExecutor, the shadow-runner binary, and supervision all landed in Stage 2 (D88). cgroup/rlimit confinement and witness-based liveness stay unbuilt (trigger-gated, unchanged).
