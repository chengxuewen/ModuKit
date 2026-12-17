# Feature gallery

One page answers "what can ModuKit do, where do I SEE it run, and how do I
use it from my band?" Three columns per capability: **run it** (a standing
local gate leg or an explicit CLI test command - run `bash scripts/check.sh`
for the full gate), **read it** (the canon deep-dive), **use it** (the band
face). Numbers and verb lists live in the
[capability ledger](capability-ledger.md), never here. Learning paths: the
[tutorials](tutorials/README.md).

## Bundle lifecycle

| Capability | Run it | Read it | Use it |
|---|---|---|---|
| Install protocol (D28: stage/verify/commit, tamper RED) | `bash scripts/demo-stage1.sh` | [modules 05](modules/05-manifest-and-deployment.md) | every band's host demo; tutorial 02 |
| Eight-state lifecycle + FAILED edge (D3) | `bash scripts/demo-stage1.sh` | [module 03](modules/03-lifecycle-state-machine.md) | embed verbs `install/resolve/start/state/stop/uninstall` (all bands) |
| exe placement + supervisor + crash/revive budget | `bash scripts/demo-stage2.sh` | [module 01](modules/01-bundle-placement-model.md) §4 | `exe` manifests + the `sup_*` verbs |
| ORPHAN-PROOF (SIGKILL census, zero strays) | `pixi run cargo test -p modukit-core --test pdeathsig` | [module 01](modules/01-bundle-placement-model.md) | automatic; the census is the proof |
| Install-root deployment + update activation (D8/D125 active + pending markers) | `bash scripts/demo-install-root.sh` | [module 05](modules/05-manifest-and-deployment.md) §4; [module 03](modules/03-lifecycle-state-machine.md) §9 | `modukit-host --root <host-root>`; `modukit-bundle update`; tutorial 08 |
| Script-bundle lifecycle (pack -> verify -> install -> run -> update -> uninstall) | `bash scripts/demo-script-lifecycle.sh` | [module 05](modules/05-manifest-and-deployment.md) | `modukit new py` / `modukit new js`; tutorial 06 |
| C library wrap (existing cJSON, out-of-tree package, tamper lever) | `bash scripts/demo-wrap-c.sh` | [tutorial 07](tutorials/07-wrap-your-library.md) | `examples/wrap-c-library/` |
| C++ library wrap (cJSON adapter + `ModuKit::cpp` host) | `bash scripts/demo-wrap-cpp.sh` | [tutorial 07](tutorials/07-wrap-your-library.md) | `examples/wrap-cpp-library/` |
| Python module wrap (script bundle over stdlib `json`) | `bash scripts/demo-wrap-py.sh` | [tutorial 07](tutorials/07-wrap-your-library.md) | `examples/wrap-py-app/` |
| JS module wrap (script bundle over built-in `JSON`) | `bash scripts/demo-wrap-js.sh` | [tutorial 07](tutorials/07-wrap-your-library.md) | `examples/wrap-js-app/` |

## Service model (bundle-management-plan S1-S3)

| Capability | Run it | Read it | Use it |
|---|---|---|---|
| RFC1960-subset property filter query | `bash scripts/demo-stage4-m1.sh` | [module 02](modules/02-service-model.md); ledger section A | embed verb `modukit_embed_find_services` (C/C++/py/js skins) |
| Service events: Registered/Unregistered/Modified | `bash scripts/demo-rs-examples.sh` | [module 02](modules/02-service-model.md) §3 | Rust `subscribe` / `subscribe_filtered` |
| Filtered subscription | `bash scripts/demo-rs-examples.sh` | [module 02](modules/02-service-model.md) §5 | Rust `subscribe_filtered(filter)` |
| ServiceTracker (callback-driven, transition-only) | `bash scripts/demo-rs-examples.sh` | [module 02](modules/02-service-model.md) §5 | Rust `tracker.rs` monitor |
| requires version ranges | `pixi run cargo test -p modukit-core --test manifest_v0` | [module 05](modules/05-manifest-and-deployment.md) §3 | manifest `version = ">=1.2,<2"` |
| DM-lite: on_down drives lifecycle (block/restart-self/fail-self) | `bash scripts/demo-rs-examples.sh` | [module 02](modules/02-service-model.md) §5 | manifest `on_down`; Rust `dm.rs` |
| ConfigAdmin hot lane (D29; S3-2 + K4/K5 landing) | `bash scripts/demo-wave2-config.sh` | [module 05](modules/05-manifest-and-deployment.md) §6 | Rust `set_config/get_config`; manifest `config_live` + `[config]` defaults |
| v4 runtime context for C/C++ bundles (D115) | `pixi run cargo test -p modukit-core --test abi_v4_door` | [module 01](modules/01-bundle-placement-model.md) §3 | bundle-side `acquire_context` -> log / register with properties / find / call / get_config |

## Communication and time

| Capability | Run it | Read it | Use it |
|---|---|---|---|
| Topic bus v1 (LatestValue, late-join) | `bash scripts/demo-stage1.sh` | [module 06](modules/06-topics-and-bus.md) | embed verbs `bus_publish/subscribe/recv/unsubscribe` |
| Bus v2 mailbox doors (D96) | `bash scripts/demo-stage5-n2.sh` | [module 06](modules/06-topics-and-bus.md); ledger section C | v2 host table slots (bundle-side) |
| Clock v3 + timer bell (D99; no cancel - the kernel releases tokens) | `bash scripts/demo-wave2-clock.sh` | [module 03](modules/03-lifecycle-state-machine.md) clock section | v3 host table `timer_schedule/clock_now` |
| Parent-to-child push (D108/D110, bounded outbox) | `bash scripts/demo-wave2-bundle-py.sh` | [plans/wave-3-parent-push](plans/_archive/wave-3-parent-push/PLAN.md); ledger section D | parent fanout pump |

## Process wall and transport

| Capability | Run it | Read it | Use it |
|---|---|---|---|
| proc-wire TL frames (11 wire kinds, D87-frozen) | `bash scripts/demo-stage2.sh` | [module 07](modules/07-transport-architecture.md) | the skin per band (tutorial 06) |
| Transport seam: socketpair/memfd + SCM_RIGHTS + iceoryx2 + vendor-shm | `pixi run vendor-test` | [module 07](modules/07-transport-architecture.md) §2-4 | `modukit-transport` crate |
| Script bundle doors (D106/D107: py/js children speak the wire) | `bash scripts/demo-wave2-bundle-py.sh` | [module 04](modules/04-contract-and-codegen.md); tutorial 06 | `bindings/{py,js}/bundle_runtime.*` skins |

## Observability and ops

| Capability | Run it | Read it | Use it |
|---|---|---|---|
| Introspect trio (snapshot/events/ledger, documented codecs) | `bash scripts/demo-stage4-m1.sh` | [module 10](modules/10-observability-and-debugging.md) | embed verbs `introspect_snapshot/events`; platform services |
| Logger (event ring, D19; explicit file sink via `--log-file`, optional `--log-stderr`) | `bash scripts/demo-ops-logs-config.sh` | [module 10](modules/10-observability-and-debugging.md) | the `modukit.logger` platform service; `modukit-host --log-file=<file>` |
| ConfigAdmin operator path (offline `modukit config set/get/list --root`; boot event/persistence) | `bash scripts/demo-ops-logs-config.sh` | [module 05](modules/05-manifest-and-deployment.md) §6 | `modukit config ... --root <host-root>`; `modukit-host --root` boot load |
| Debug reader (observability floor) | `bash scripts/demo-wave2-reader.sh` | [module 10](modules/10-observability-and-debugging.md) | the `modukit-debug-reader` bin |
| Ops face: lb / query / dm / header (read-only) | `bash scripts/demo-host-deploy.sh` | [module 03](modules/03-lifecycle-state-machine.md); `kernel.rs` `dm_report` | the `modukit-host --ops=<cmd>` binary |
| Read-only status snapshot (`modukit status [--json]` manifests or `--root`; dl-only or exe-only inputs, mixed refused) | `bash scripts/demo-ops-status.sh` | [module 10](modules/10-observability-and-debugging.md) §6 | `modukit status ...` |
| Dependency graph views (`modukit graph` declared/observed/diff; text/json/dot/mermaid; dl-only or exe-only inputs) | `bash scripts/demo-ops-graph.sh` | [module 10](modules/10-observability-and-debugging.md) §6 | `modukit graph [--view ...] [--format ...] ...` |
| Boot header / manifest snapshot (O5a) | `bash scripts/demo-ops-header.sh` | [module 09](modules/09-recording-and-replay.md) §1 | `modukit-host --ops=header` |
| Recording (mcap, explicit topic allowlist, gap stats) | `bash scripts/demo-ops-record.sh` | [module 09](modules/09-recording-and-replay.md) §1 | `modukit-host --record=<file> --allow-topic=<topic>` |
| Replay against a booted deployment (virtual publisher on the live bus, realtime/burst/step pacing) | `bash scripts/demo-ops-replay.sh` | [module 09](modules/09-recording-and-replay.md) §3 | `modukit-host <manifest|--root> --replay=<file> --pacing=<mode>` |
| Foxglove WebSocket bridge (mapped channel, export/import gate) | `bash scripts/demo-ops-bridge.sh` | [module 07](modules/07-transport-architecture.md); D124 | the `foxglove-bridge` bundle |
| Coherent composed example (C++ native band: service + bus + config/timer + ops + record/replay + update) | `bash scripts/demo-composed.sh` | [tutorial 15](tutorials/15-composed-example.md) | `examples/composed-app/run.sh` |

## Build and toolchain

| Capability | Run it | Read it | Use it |
|---|---|---|---|
| Official preset family (2 routes x 3 types, hidden bases) | `pixi run configure` | [env.md](env.md) preset section | presets; `MODUKIT_BUILD_CPP` / `MODUKIT_BUILD_C` options |
| One-key demo gallery | `pixi run demo` | README Quickstart | `scripts/demo.sh` |
| Contract and codegen (proto single door, emitted faces + goldens) | `bash scripts/gate-abi.sh` | [module 04](modules/04-contract-and-codegen.md) | `modukit-codegen` |
| Installed package + scaffold + doctor (`modukit new`, `doctor`, `version`) | `bash scripts/demo-cli.sh` | [env.md](env.md) package section | `modukit` CLI; tutorial 01 |
| Rust author path (`modukit new rs`: cdylib handshake, C host, pack/install/boot) | `bash scripts/demo-rs-scaffold.sh` | [tutorial 16](tutorials/16-rust-author-path.md) | `modukit new rs <dir>`; legacy `modukit-bundle pack` flags |
| Out-of-tree Python/JS host embedding (installed `bindings/` faces + external hosts) | `bash scripts/demo-external-hosts.sh` | [env.md](env.md) package bindings section; tutorial 05 | `<prefix>/bindings/{py,js}` + `modukit_embed`; `examples/external-{py,js}` |
| Generated embedding API reference (C, C++, Python, JS from the contract header + goldens) | `bash scripts/check-api-reference.sh` | [reference/api/README.md](reference/api/README.md) | `python3 scripts/gen-api-reference.py` |

## Deliberately NOT here (trigger-gated)

Update-in-place hot swap (A4), ServiceFactory (D4), RSA cross-machine (A6),
lazy activation (A3), Zenoh remote carrier / I420 media face (D89-K3),
online attach/live control, watch/TUI, retention tiers, and the video-frame
walkthrough (module 08 is design-only). Each names its trigger in the plan
of record or architecture §12; the P2 table in
[plans/adoption-last-mile](plans/adoption-last-mile/PLAN.md) sections 4 and 9
carries the current trigger list.
