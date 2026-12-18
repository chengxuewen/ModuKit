# ModuKit — Decisions

> Format per `.agents/rules/common/lesson-memory.md`: `## D{n}: <title>` + decision + rationale + reference (source, date).
> Numbering starts fresh at `D1` for ModuKit. The PolyOrch-era decisions D1–D29 were not ported; their original lives in `PolyOrch/.agents/memorys/decisions.md`.

<!-- BEGIN:memory-index (generated; row count must equal the section count) -->
| ID | Section |
|---|---|
| D1 | D1: Project license = MIT OR Apache-2.0 dual (2026-10-09) |
| D2 | D2: Unified plugin model — placement is a deployment property (2026-10-10) |
| D3 | D3: Availability grade — in-vehicle B tier, no hard real-time (2026-10-10) |
| D4 | D4: Service model — C+ (static binding + dynamic events + six invariants) (2026-10-10) |
| D5 | D5: Stage-1 scope — solo+AI thin-edge cut (2026-10-10) |
| D6 | D6: Async model — synchronous boundary, explicit jobs, event completion (2026-10-10) |
| D7 | D7: Manifest three-tier residence + cross-check (2026-10-10) |
| D8 | D8: Update semantics — stop-based + declared parallel escape hatch (2026-10-10) |
| D9 | D9: Service identity — canonical reverse-DNS ids, consts, sugar-only aliases (2026-10-10) |
| D10 | D10: Topic bus — second object kind on the unified handle foundation (2026-10-10) |
| D11 | D11: Transport architecture — narrow seam, per-plane slots, bridges not heart-swaps (2026-10-10) |
| D12 | D12: Contract registry — Rust+prost authoring, derived sidecar/fdset, two-lane payloads (2026-10-10) |
| D13 | D13: Contract authoring door — hand-written .proto as single source; protoc plugin emits Rust/C ABI/fdset (2026-10-10) |
| D14 | D14: Descriptor access protocol + carrier-transparent API charter (2026-10-10) |
| D15 | D15: Cargo oneof — two arms, three-sheet definition law, bridge ticket-to-tail (2026-10-10) |
| D16 | D16: Recording & replay — subscriber doctrine, three-part header, virtual-publisher replay (2026-10-10) |
| D17 | D17: Observability & debugging — introspect trio, ModuleLoaded event, tool constitution (2026-10-10) |
| D18 | D18: Edge ledger + pure-function graph analysis (2026-10-10) |
| D19 | D19: Logger — kernel mouth on the shared ring (2026-10-10) |
| D20 | D20: Unified clock + timers as jobs (2026-10-10) |
| D21 | D21: Gate counters — latency & rates on the already-instrumented doorways (2026-10-10) |
| D22 | D22: Resource accounting — exe-only books, enforcement deferred (2026-10-10) |
| D23 | D23: Scaffolding — template standing now, generator later (2026-10-10) |
| D24 | D24: Testhost — the test-support face as first-class public surface (2026-10-10) |
| D25 | D25: Pool backend — iceoryx2 first, exact-pinned; porter-only slots (2026-10-10) |
| D26 | D26: Capability vocabulary — official words gate, vendor words register (2026-10-10) |
| D27 | D27: Error model — two code spaces, one record (2026-10-10) |
| D28 | D28: Bundles — logical install unit, open physical form, verification ladder (2026-10-10) |
| D29 | D29: Configuration - schema in the contract, values in deploy, live keys opt-in (2026-10-10) |
| D30 | D30: Resources - one bundle, two doors, pass-by-trust (2026-10-10) |
| D31 | D31: Resource tree - directory-as-route, manifest-resident checklist, TOML (2026-10-10) |
| D32 | D32: Dependency graph tool - three views, trigger-gated live view (2026-10-12) |
| D33 | D33: Language strategy - three layers, one dividing line (2026-10-12) |
| D34 | D34: Shutdown budget + host lifecycle (2026-10-12) |
| D35 | D35: Boundaries - gates/audit split, no gateway, cluster identity (2026-10-12) |
| D36 | D36: Host identity, name resolution, communication boundaries (2026-10-12) |
| D37 | D37: Configuration layout, ConfigService hot lane, Web admin stance (2026-10-12) |
| D38 | D38: Cordis/DSH study adoptions (2026-10-12) |
| D39 | D39: Unified web-admin blueprint (2026-10-12) |
| D40 | D40: Platform extension points, drain semantics, team tag (2026-10-12) |
| D41 | D41: DSL bridge - port hal-ir as ModuKit crates (2026-10-12; corrected twice) |
| D42 | D42: Tag semantics - envelope by convention, run-values by publishing (2026-10-12) |
| D43 | D43: Tag observation - bays, a history tool, debugger's domain (2026-10-12) |
| D44 | D44: Control panel and monitor ladder (2026-10-12) |
| D45 | D45: Standard domain types - companion proto packs (2026-10-12) |
| D46 | D46: Job progress - one latest-value topic per token (2026-10-12) |
| D47 | D47: Failover pairs - hot standby free via ranking, cold named and gated (2026-10-12) |
| D48 | D48: Protocol documentation automation (2026-10-12; re-filed same day - voted as menu adjudication 40, records lost in a failed batch commit, re-created verbatim per maintainer audit ruling A) |
| D49 | D49: Recording storage tiers, quota, shards (2026-10-12; re-filed same day - voted as menu adjudication 41, records lost in a failed batch commit, re-created per audit ruling A) |
| D50 | D50: Local check gate now, CI at Stage-1 revival (2026-10-12; re-filed same day - voted as menu adjudication 42, records lost in a failed batch commit, re-created per audit ruling A) |
| D51 | D51: Kernel error-code dictionary - 14 entries, domain sentinels (2026-10-12; re-filed same day - voted as menu adjudication 43, records lost in a failed batch commit, re-created per audit ruling A. This entry is the vocabulary instantiation of the D27 error model - mechanism unchanged, only the entry list and value allocation frozen here) |
| D52 | D52: SDK package layout - api/testing/cli three-crate split (2026-10-12; re-filed same day - voted as menu adjudication 44, records lost in a failed batch commit, re-created per audit ruling A) |
| D53 | D53: RESERVED (numbering gap - allocated during the doc-audit F1 discussion, never carried a ruling) |
| D54 | D54: Node/Web plugin capability surface - net-listen, net-connect, workdir (2026-10-12) |
| D55 | D55: Build-to-bundle, dependency privatization, content-addressed dedup (2026-10-12) |
| D56 | D56: ROS 2 DDS network exposure - net-listen grammar extension (2026-10-13) |
| D57 | D57: pixi/conda environments - class four placement, static-injection activation with activate-script escape hatch (2026-10-13) |
| D58 | D58: build recipe delegation - modukit build executes author-declared command strings (2026-10-13) |
| D59 | D59: ROS site settings - deploy-TOML `[ros2]` table (2026-10-13) |
| D60 | D60: ROS lifecycle note + knowledge-placement discipline (2026-10-13) |
| D61 | D61: Foxglove interop - live bridge, gated writeback, per-bridge mapping, SDK residence (2026-10-13) |
| D62 | D62: fallback policy - error-carrying stub semantics (2026-10-13) |
| D63 | D63: bindings three-tier doctrine - generated floor, emitter craft, constrained sugar (2026-10-13) |
| D64 | D64: PolyOrch adoption - immediate policy, submodule landing on maintainer call (2026-10-15) |
| D65 | D65: build-environment split - mise owns host tools, pixi owns build envs (2026-10-15) |
| D66 | D66: root assembly layer - full-shape CMake assembly modeled on VisiaEngine (2026-10-15) |
| D67 | D67: PolyOrch pinning - pure gitlink authority + doctrine boundary ratified (2026-10-15) |
| D68 | D68: media-server base posture - control-plane P1 (2026-10-15) |
| D69 | D69: frame clause - pool-only channel, handle-only contract (2026-10-15) |
| D70 | D70: node factories stay in plugin contracts; work units register ephemerally (2026-10-15) |
| D71 | D71: multi-instance coexistence stays inert - media-base recheck did NOT trigger it (2026-10-15) |
| D72 | D72: capability-vocabulary audit - media needs covered; device entries ride resources{} + soft words (2026-10-15) |
| D73 | D73: integration posture - parallel, not wired; intent declared, direction library-first when the day comes (2026-10-15) |
| D74 | D74: clock authority over the wire - supervisor turns the dial (2026-10-16) |
| D75 | D75: the exe-placement dual run IS the declined external-consumer round (2026-10-16) |
| D76 | D76: vendor-shm boundary - neutral feature, one-module confinement, equivalence tests (2026-10-16) |
| D77 | D77: freeze hearing at S2-M5, door-by-door, IOUs calendared (2026-10-16) |
| D78 | D78: recorder/replay and the CLI - explicit supersession of their Stage-2 scheduling (2026-10-16) |
| D79 | D79: coverage hard gate switches at S2-M5, workspace-wide, 80% (2026-10-16) |
| D80 | D80: parallel_ok routing - schedule superseded, declaration gets a typed deferral (2026-10-16) |
| D81 | D81: cross-process bus clause waits for the freeze hearing - no build-now, no silent bridge (2026-10-16) |
| D82 | D82: ABI v2 direction - plugin-facing bus/clock verbs admitted as the first residents (2026-10-18) |
| D83 | D83: ABI amendment policy - tail-additions by record, breakages by hearing (2026-10-18) |
| D84 | D84: coverage 80 hard gate - bins boundary-exempt, real debt calendared (2026-10-18) |
| D85 | D85: dictionary amendment - supervision domain, tags 23-27 (2026-10-18) |
| D86 | D86: door-front cleanup - hint() paid, probe posture promoted to rule (2026-10-18) |
| D87 | D87: freeze declaration - v1 STABLE, v2 PLANNED (2026-10-18) |
| D88 | D88: Stage-2 accepted and closed (2026-10-18) |
| D89 | D89: Stage-3 kickoff adjudicated one by one - K1-K7 (2026-10-18) |
| D90 | D90: the D84 hook is LIFTED - both debt crates cleared at re-measurement (2026-10-18) |
| D91 | D91: Stage-3 ACCEPTED and closed (2026-10-19) |
| D92 | D92: Static-placement blueprint adjudicated one by one - armed as roadmap candidate, trigger-gated (2026-10-19) |
| D93 | D93: Stage-4 INFRA volume adjudicated and shipped through M2 - in-ledger at audit time, not at minting time (2026-10-21) |
| D94 | D94: Wave-2 opened by maintainer word - the service-call door on the sup face, walked three-by-A (2026-10-21) |
| D95 | D95: Stage-4 INFRA volume ACCEPTED AND CLOSED - DoD four-for-four, §12 amendment applied (2026-10-21) |
| D96 | D96: v2 bus hearing held - signatures drawn six-by-A; mailbox door, transparent wall (2026-10-21) |
| D97 | D97: wave-2 debug-reader door adjudicated one-by-one (A,A,A,A,B) - minimal face LANDED same day (2026-10-21) |
| D98 | D98: wave-2 closeout - reader leg promoted into check.sh (red observed) + cold-census coverage canon, core debt CLEARED (2026-10-21) |
| D99 | D99: CLOCK hearing held - six rulings (B,A,A,A,A,A) drawn; v3 door, schedule+now, bell-on-bus, wall asymmetry named (2026-10-21) |
| D100 | D100: Python bindings hearing held - four rulings (A,A,A,A) drawn; generated-ctypes floor, full 24-verb scope, five-gate parity, core cdylib (2026-10-22) |
| D101 | D101: Python bindings volume ACCEPTED - four-point DoD green; first boundary run on the pinned recipe (2026-10-23) |
| D102 | D102: JS bindings hearing held - four rulings (A,A,A,A) drawn; face-2 scope, generated napi bridge behind a probe, six gates, workspace crate (2026-10-23) |
| D103 | D103: JS bindings volume ACCEPTED - four-point DoD green; modukit-js classified bin-like metric-exempt (2026-10-23) |
| D104 | D104: MediaServo benchmark - discipline tier adopted wholesale; delivery plane stays trigger-gated (2026-10-23) |
| D105 | D105: Benchmark volume ACCEPTED - discipline tier landed, same-day audit swept (2026-10-23) |
| D106 | D106: Plugin-door hearing adjudicated one-by-one (C,A,A,A) - wire-native language plugins; embed road armed (2026-10-23) |
| D107 | D107: Plugin-door volume ACCEPTED - script plugins speak the published wire in python and node (2026-10-27) |
| D108 | D108: Parent-push hearing adjudicated (A,A,A,A,A) - bus-level pump hook; bell gate retired (2026-10-27) |
| D109 | D109: Non-functional surface adopts the VisiaEngine shape (2026-10-29) |
| D110 | D110: Parent-to-child bus push accepted (2026-11-03) |
| D111 | D111: One-word terminology - the managed unit is a bundle (2026-11-25) |
| D112 | D112: MCP browser resolution ladder - out-of-the-box local-playwright (2026-11-25) |
| D113 | D113: The embed call door addresses a service by its canonical id (2026-12-14) |
| D114 | D114: Call answers sized by the caller's buffer; both call doors address by id (2026-12-14) |
| D115 | D115: The runtime-context volume - five API gap rulings (2026-12-14) |
| D116 | D116: The exe start door verifies the wire, not a method name (2026-12-14) |
| D117 | D117: The agent-governance port, round two - roles, teams, shell and five gates (2026-12-14) |
| D118 | D118: docs/ keeps living documents; rounds of record live in docs/plans (2026-12-14) |
| D119 | D119: The port ledger gets a gate, and the deny tool becomes a dependency (2026-12-14) |
| D120 | D120: Architecture scope clarified - governance runtime, two-layer determinism, ops-first sequencing (2026-12-14) |
| D121 | D121: Expert-panel correctness pass + trigger discipline (2026-12-14) |
| D122 | D122: O sub-plan review - mcap dependency enters, D8 update path, replay pacing, restart window (2026-12-15) |
| D123 | D123: O8 MED fixes and the restart-budget time window (2026-12-15) |
| D124 | D124: B-lane Foxglove bridge + manifest export/import gate (2026-12-15) |
| D125 | D125: Install-root markers - active/pending activation contract (2026-12-17) |
<!-- END:memory-index -->

## D1: Project license = MIT OR Apache-2.0 dual (2026-10-09)

- **Decision**: dual license `MIT OR Apache-2.0`. Full texts at repo root (`LICENSE-MIT`, `LICENSE-APACHE`); the Cargo workspace sets `license = "MIT OR Apache-2.0"` under `[workspace.package]` once it exists (Stage-1 trigger); generated binding artifacts ship under the same dual. Contributors must DCO-sign (`git commit -s`) from the first external contribution.
- **Rationale**: embeddable-SDK form (hosts include closed commercial HMI/cockpit software per README/whitepaper positioning) requires non-viral terms; the Apache leg carries a patent grant + termination clause (real SEP exposure in automotive/industrial); the MIT leg covers GPLv2-only and NOTICE-averse legal contexts. Ecosystem default (serde/tokio/wasmtime/iceoryx2 all same dual) = zero downstream surprise. Reference-series evidence: `docs/reference/ctk.md` (Qt LGPL runtime burden), `zenoh.md` (EPL users switch to the Apache leg), `uniffi-rs.md` (MPL discourages enterprise vendoring).
- **Rejected**: MIT alone (no patent clause); Apache alone (strictly narrower — loses MIT-only scenarios); MPL/EPL (weak copyleft conflicts with embed-anywhere doctrine); GPL/AGPL or open-core commercial now (no monetization mandate in canon; the OSS dual grant keeps a future commercial layer additive, not revocable).
- **Reference**: user approval "luodi/landed" 2026-10-09 (chat); sibling precedents .refinfo/VisiaEngine (same dual), MediaServo (Apache-only).
- **Re-review triggers**: (1) a GPL-family dependency becomes a required vendoring; (2) commercial dual-licensing initiative opens; (3) first external contribution lands (verify DCO tooling is live).


## D2: Unified plugin model — placement is a deployment property (2026-10-10)

- **Decision**: one plugin abstraction; executors form a closed set {dl, exe, wasm}; language lives on an orthogonal runner axis (generated SDKs, never new core mechanisms). A plugin ships one `.so`; `dl`/`exe` chosen at deployment via shadow-runner (generic runner dlopens the same artifact in a child). Switching is a tested property (five preconditions + CI dual-placement suite); crash blast radius and cost asymmetries are documented, never hidden. `exe -> dl` is vetoed by trust tier.
- **Rationale**: maintainer adjudication 1 in an options walkthrough; industry convergence (dora operator/node same-contract, ipc-channel inprocess+cross-process backends, CLAP handshake, VST3 Gateway/ROS2 components); device-access shape still uncertain, so the placement axis must stay open.
- **Reference**: `docs/modules/01-plugin-placement-model.md` + `docs/architecture.md` §4; `docs/reference/dora.md:48-52`, `ipc-channel.md:14,96`, `clap-plugin-abi.md:26-37`.
- **Re-review triggers**: first vendor SDK needing isolation (shadow-runner build-out); any plugin failing the exe-placement suite (preconditions too loose/strict); wasm executor arrival.

## D3: Availability grade — in-vehicle B tier, no hard real-time (2026-10-10)

- **Decision**: state machine gains a `Failed` edge with manifest-declared restart policy (backoff/cooldown/max); start levels + parallel dependency-respecting boot; per-dependency consumer policies `wait|failfast|fallback`; required deps validated at resolve; high-rate hardware data planes bypass the plugin bus entirely (orchestration only).
- **Rationale**: adjudication 2; A tier (desktop) cannot honor the crash-restart promises without plugin-API rework later; C tier (safety-adjacent) belongs to system layers, not a framework; D (silent defer) rejected as API-liar discipline.
- **Reference**: `docs/modules/03-lifecycle-state-machine.md`; `whitepaper.md:226` (staged-delivery risk clause); `zellij.md:63-64` (contained-crash presentation).
- **Re-review triggers**: a hard boot-deadline requirement lands on ModuKit (it should not — system-level early apps own that); watchdog/ASIL contract with a real safety vendor.

## D4: Service model — C+ (static binding + dynamic events + six invariants) (2026-10-10)

- **Decision**: dependencies declared in manifest (`required|optional`, `on_down`); typed queries + snapshot/delta event stream; six B-compatible invariants (handles-not-instances, registration ids, case-insensitive properties map, reserved ranking, snapshot+events, acquire/release call shape). LDAP/Tracker/Factory/leases/lazy-activation explicitly unimplemented with structures reserved.
- **Rationale**: adjudication 3 rejected both extremes — static-only cannot model the crash-restart reality D3 promises; full OSGi dynamic has no production precedent across a process wall (CppMS itself declares "no remote story", `cppmicroservices.md:80`) and taxes every consumer; the user's "get it right in one shot" was answered by making the *object model* one-shot (§3 invariants), not the vocabulary.
- **Reference**: `docs/modules/02-service-model.md`; `cppmicroservices.md:30-38,80`; `ctk.md:79` (15-year edge-case ledger).
- **Re-review triggers**: first external (non-kernel) plugin consumer — invariant list is unverified until then (adjudication 4 declined the early-consumer round; logged risk); any need for multi-instance ranking semantics.

## D5: Stage-1 scope — solo+AI thin-edge cut (2026-10-10)

- **Decision**: year-1 builds only: state machine (with Failed/policy types), manifest v0, C+ registry, contract codegen v0 (Rust-only, local transport, locked shapes), DlopenExecutor (parked kernel v0 + three surgery points: executor seam, Failed edge, message-shaped API), dual-executable test suite skeleton. Explicitly out: ProcessExecutor impl, bindings, compositor, SHM plane, C-ABI export freeze, watchdog, OTA, CLI.
- **Rationale**: adjudication 4 (builder mode A, demo-driven); the reference-project origin accounts (CppMS 14y, CTK 15y, dora 5y/6036 commits) show full-OSGi semantics are multi-decade products; thin edge + correct structure is the only schedule that survives solo+AI; whitepaper §9 demands staged delivery.
- **Reference**: `docs/architecture.md` §10; `cppmicroservices.md:9`, `ctk.md:79`, `dora.md:16-17`.
- **Re-review triggers**: app team forms (schedule the declined external-consumer validation round); beachhead demo date becomes binding.

## D6: Async model — synchronous boundary, explicit jobs, event completion (2026-10-10)

- **Decision**: contract methods return `Result` directly or a `JobToken`; long work completes through the registry event stream; `cancel(token)` is a message. No language-level async/await crosses the ABI or the process boundary. The kernel is runtime-agnostic (supervision on std threads; plugins own private runtimes). The `exe` wire transport is internally id-correlated message passing (actor mechanics as transport, never user API). Per-language async surfaces (Rust await sugar, Python asyncio, JS promises) are generated runner-side above the same message shape.
- **Rationale**: adjudication 5 (continued walkthrough). Physics: a C ABI has no runtime to await on — every surviving cross-boundary plugin ABI (COM/WinRT `IAsyncInfo`, VST3/CLAP callbacks, script-engine hosts) is a sync surface + explicit async objects; uniffi built the dedicated async-across-FFI machinery and later withdrew async constructors from Kotlin/Python (`docs/reference/uniffi-rs.md:85-96`) — the costed counter-example. Cross-process protocols (LSP, Wayland, gRPC) win via message-id correlation; the exe transport adopts that internally while users keep direct calls (pure-actor API rejected: learning cliff, structural channel tax, conflicts with D4 handle model). Shared-host-runtime poisoning (full-async option) is unacceptable for a cockpit main loop; a blocking `dl` plugin cannot be preempted — recorded as the honest asymmetry (modules/03 §5) with the job pattern removing the motivation to block. Withdraws the assistant\'s pre-written "Async-first" line in modules/04 §2 (self-audit: Rust-ergonomics bias, never adjudicated).
- **Reference**: `docs/modules/04-contract-and-codegen.md` §2; `docs/modules/02-service-model.md` §4; `docs/modules/03-lifecycle-state-machine.md` §5; `docs/reference/uniffi-rs.md:85-96,204`, `ipc-channel.md:93-94`, `zellij.md:63`; industry shapes COM/WinRT/VST3/LSP/Wayland (general knowledge, not repo-verified).
- **Re-review triggers**: first UI plugin needing backpressure beyond job tokens; volume of Rust-side ergonomics complaints after three internal plugins; component-model futures at the stage-5 wasm executor.

## D7: Manifest three-tier residence + cross-check (2026-10-10)

- **Decision**: deploy tier = external per-bundle `modukit.toml` (ops fields: placement floor, raise-only overrides, start_level/timeout, restart policy, consumer policies, capability requests, min_host); self-report tier = `BundleAbiV1` descriptor fields (id, version, provides+ranking, requires summary — script runners self-report on behalf of their payloads); verification tier = rutis-style pre-dlopen binary parse, stage-5 only, guard not truth source. Resolve enforces deploy<->self-report agreement (liar fixture in the contract suite). Single format TOML; JSON rejected as policy debt. Boot dependency graph builds from the deploy tier alone with zero code loaded.
- **Rationale**: adjudication 6. Each mainstream residence exists because the others hurt somewhere (CLAP hurts boot scanning, external files hurt truthfulness, embedded hurts ops and cannot exist for script plugins); the tier split assigns each pain to its correct layer and welds the lying gap shut with the cross-check. Queue item "header-first vs metadata-first ABI" (docs/reference/00-overview.md §4) narrows: manifest residence is decided, the question survives only for C-ABI surface generation.
- **Reference**: `docs/modules/05-manifest-and-deployment.md` §6; `docs/modules/04-contract-and-codegen.md` §3; `docs/reference/rutis.md:106,183-184`; `clap-plugin-abi.md:26-37,58`; `cppmicroservices.md:9`; `whitepaper.md:65,114`; VST3 scan metadata / OSGi MANIFEST.MF (general knowledge, not repo-verified).
- **Re-review triggers**: first untrusted third-party plugin (builds the verification tier); script-runner SDK pass (defines how runners self-report); marketplace tooling needing machine-readable metadata beyond TOML.

## D8: Update semantics — stop-based + declared parallel escape hatch (2026-10-10)

- **Decision**: year-1 update = stop-based: `dl` stages the new artifact and activates on next host boot (dlclose is not a reload strategy); `exe` swaps during the supervisor's STOPPING->STARTING cycle under restart policy. Consumers see exactly one Unregistered->Registered pair; gap tolerance is the already-adjudicated on_down/policy vocabulary. Author-declared `parallel_ok` services (stateless/idempotent claim, cross-checked between manifest tiers) may later run two versions concurrently in exe placement with version-affinity re-acquire and drained unregister — the declaration field ships inert in year 1; routing is a Stage-2 mechanism. OTA distribution stays outside the kernel. No new states enter the machine.
- **Rationale**: adjudication 7. Full OSGi-style rewire (dual-version always-on) was rejected as the ecosystem's historically hardest, most-often-skipped machinery and conflicts with the single-instance handle world of D4; plain stop-start would strand any service that truly cannot gap. The declaration route puts the risk decision where the knowledge is (author), limits blast radius to stateless services, and costs zero new year-1 structures — version/ranking properties and event streams from D4 already carry the load. Closes the whitepaper §4.1 "update" promise gap against modules/03 (self-found inconsistency; doc-audit class).
- **Reference**: `docs/modules/03-lifecycle-state-machine.md` §6; `docs/modules/02-service-model.md` §5; `docs/modules/05-manifest-and-deployment.md` §6; `whitepaper.md:111`; `clap-plugin-abi.md:37` (init-twice hazard history — why in-place dl reload is not pretended to work); OSGi rewire difficulty (general knowledge, not repo-verified).
- **Re-review triggers**: first service with a hard zero-gap update requirement (exercises parallel_ok early); Stage-2 exe placement build (routes version affinity); marketplace/OTA design pass.

## D9: Service identity — canonical reverse-DNS ids, consts, sugar-only aliases (2026-10-10)

- **Decision**: the true service key is a canonical reverse-DNS string (CLAP id grammar) carried in registration `properties` under `service.id`; versions never embed in the name (invariant 3). Rust plugins get `const SERVICE_ID` (proc-macro `#[modukit_service("...")]` sugar may follow; v0 hand-writes the const). Manifest short names resolve through bundle-scoped `aliases` at parse time — nothing downstream (cross-check, wire, ABI, registry) ever sees a short name. The cross-check (D7) compares canonical strings only.
- **Rationale**: adjudication 8. Short names collide without governance once a marketplace exists; Rust type paths let refactors change protocol identity and are meaningless to non-Rust runners (violates the two-axis model D2); bare reverse-DNS is ergonomically hostile. D9 composes the ergonomic wins of all three while keeping one canonical truth per boundary: reverse-DNS governance (CLAP-proven, `clap-plugin-abi.md:58`), macro ergonomics, alias sugar confined to the manifest parse scope.
- **Reference**: `docs/modules/02-service-model.md` §1; `docs/modules/04-contract-and-codegen.md` §1 (codegen row); `docs/modules/05-manifest-and-deployment.md` §3; `docs/reference/clap-plugin-abi.md:58`; OSGi class-name service keys and their refactor breakage (general knowledge, not repo-verified).
- **Re-review triggers**: first cross-vendor namespace collision report (governance rules may need reservation policy); runner SDK pass (alias handling must stay parse-side); marketplace naming policy design.

## D10: Topic bus — second object kind on the unified handle foundation (2026-10-10)

- **Decision**: cross-plugin communication is one object table with four handle kinds (service, job, topic, descriptor); what crosses any boundary is schema-shaped data, a numeric handle, or an OS descriptor — never a pointer, never a language future. Topics: named canonical ids, typed by the same single-source schemas, per-topic QoS (`latest-value` default — cockpit signal model; `keep-all | lossy(n) | bounded(backpressure)`), three commandments (no request-response, no cross-publisher ordering unless declared, slow subscribers never push through publishers). Registry and bus share snapshot+delta late-join semantics. Year 1 ships the in-process bus only; cross-process arrives through the D11 seam. Recorder/debugger are ordinary bus subscribers (`export`-gated), so recording and inspection add no mechanism. Manifest declares publish/subscribe; cross-check (D7) covers the topic summary.
- **Rationale**: adjudication 9 + the substrate survey (Mojo pipes / Wayland registry+fd / FIDL channels / gRPC inproc / ROS2 typesupport all converge on handle+message+descriptor+one-schema; OSGi EventAdmin proves service-only bus emulation regrows a bus; dora proves named typed streams carry a dataflow host — dora.md:11-13). With D4/D6/D9 already speaking that substrate, topics are not a second concept but the second object kind of one table.
- **Reference**: `docs/modules/06-topics-and-bus.md`; `docs/modules/02-service-model.md` §1; `docs/modules/04-contract-and-codegen.md` §1; `docs/modules/05-manifest-and-deployment.md` §3/§6; `docs/reference/dora.md:11-13`; `whitepaper.md:113`; Mojo/Wayland/FIDL/EventAdmin (general knowledge, not repo-verified).
- **Re-review triggers**: recording/replay pass; cross-process bus build exercising QoS against a real wire; multi-machine topic federation (Stage 4).

## D11: Transport architecture — narrow seam, per-plane slots, bridges not heart-swaps (2026-10-10)

- **Decision**: the kernel owns communication semantics (D10 object table, D9 naming, TL-versioned frames, descriptor kinds); middleware vendors are swappable only behind a ~10-method transport backend trait (frame movement + descriptor negotiation + capability probe + a permanent dummy test double). Slots are per-plane and simultaneous: local frames/pool (year 1: socketpair+memfd self-built; stage 2: vendor-pool decision open per 00-overview §2), remote carrier (zenoh-shaped), streaming link (WebRTC stage 4). Foreign middleware (ROS2/DDS/SOME-IP/existing zenoh meshes) interop as bridge plugins: opt-in export/import lists, per-bridge type-mapping and QoS translation tables, copy boundary — zero-copy never crosses a bridge; default is export nothing. The upgrade to a broader middleware abstraction is triggered only by an OEM contract demanding native graph visibility, and is then answered with a bigger bridge, never a core swap.
- **Rationale**: adjudication 10. rmw proves what happens when a whole middleware worldview is abstracted (least-common-denominator + N bridges). iceoryx2 itself abstracts only OS primitives (`-cal`, iceoryx2.md:37) and its cross-host story is a pluggable carrier shipping zenoh as the factory one (iceoryx2.md:39); zenoh self-limits local zero-copy (>4KiB out of the shm path); dora all-zenoh was the retreat counter-example; industry interop is bridges (zenoh-bridge-ros2dds, iceoryx2 gateway/adapter — general knowledge/WIP respectively). Solo+AI budget: one 10-method trait + dummy beats N worldview bridges by orders.
- **Reference**: `docs/modules/07-transport-architecture.md`; `docs/reference/iceoryx2.md:36-39,47`; `docs/reference/zenoh.md:33,36-40`; `docs/reference/00-overview.md` §2 (form adjudicated, vendor open); `ipc-channel.md:96` (dummy-backend doctrine); rmw history + ROS2 typesupport (general knowledge, not repo-verified).
- **Re-review triggers**: OEM native-graph requirement (big-bridge build); first cross-machine topic link; stage-2 pool backend selection (decision sheet).

## D12: Contract registry — Rust+prost authoring, derived sidecar/fdset, two-lane payloads (2026-10-10)

- **Decision**: single authority = derived registry pair — human-reviewable sidecar `.proto` + machine-readable `fdset` — emitted by our exporter from Rust sources; hand-edit forbidden; CI regen-diff gate; exporter round-trip joins the contract suite. Authoring stays Rust (`#[prost(tag="n")]` explicit field numbers from day one). Three registry rules: tags mandatory; unknown fields decode-and-skip; unknown enum variants map to a sentinel. Envelope lane = protobuf (params/errors/tokens/<1KB); cargo lane = Arrow first (sidecar framing: bill of lading first, IPC bytes last, tail unparsed; raw fd/DMA for media planes; fbs as trigger-based third cargo for heterogeneous zero-read). Scalar whitelist inherits AUDESYS D12's closed 14 (11 scalars + String + Blob + Array subset-mapped onto protobuf scalars, mapping table lives in modules/04). Multi-entry doctrine: year 1 = ONE door (Rust); `.proto` door (external authors, per-interface ownership via registry `owner` field) opens only on first external interface proposal; WIT door at Stage 5 — registry format never changes across doors. Escape hatch recorded: C -> B promotion (sidecar becomes source) is free; reverse is not.
- **Rationale**: adjudication 11 walked against B/A/D/E variants (E = AUDESYS-copy: its zero-read gold lives in the cargo lane; its hand-written-serialization debt and registry-less single-door model are rejected; its 14-type discipline is absorbed as whitelist). User-supplied corroboration during final round: Arrow Flight = production proof that "proto for metadata, Arrow IPC bytes as opaque tail for data" is the official complementarity pattern (sidecar zero-copy technique adopted; gRPC substrate explicitly NOT adopted — D6/D10 doctrine). Transcoder libs noted as bridge-side conveniences with self-reported, unverified benchmarks.
- **Reference**: `docs/modules/04-contract-and-codegen.md` §1-2; `docs/modules/06-topics-and-bus.md` §2; `docs/modules/07-transport-architecture.md` §2-3; `docs/reference/dora.md:166-171` (positional-encoding disaster), `dora.md:60-71` (sample+Arrow dual form), `whitepaper.md:176` ("no codec"); Flight/ptars/pybufarrow/arrowpb (industry knowledge from user-supplied material, not repo-verified).
- **Re-review triggers**: first bulk columnar topic (activates Arrow cargo); slot 3) implementation day (sidecar framing vs TL framing benchmarked against real traffic); recorder/replay (ruling 12) embedding fdset headers; first external interface proposal (opens the `.proto` door + `owner` enforcement); Stage-5 WIT projection; wire-encoding benchmark day once real payloads exist (prost measured vs alternatives).

## D13: Contract authoring door — hand-written .proto as single source; protoc plugin emits Rust/C ABI/fdset (2026-10-10)

- **Decision**: entry point = one hand-written `.proto` per contract package (messages + `service{}` + `(modukit.*)` stamps). A protoc plugin (the only custom codegen piece; golden-file tested) emits: prost message structs, Rust trait skeletons with `SERVICE_ID` consts, C header + vtable, and `fdset` (protoc-native `--descriptor_set_out`, no exporter). Repo originals = `.proto` + `fdset`; generated skeletons live in `OUT_DIR`. Doctrine: 1) only cross-plugin contract types enter `.proto` — kernel-internal types stay hand-written Rust, never reverse-generated; 2) transport stays our TL frames/slots (gRPC/tonic rejection targeted the substrate, not the authoring); 3) generated trait IS the contract, impl is hand-written. Revises D12's "Rust door + multi-entry" authoring clause; D2-D12 content survives untouched.
- **Rationale**: maintainer diagram challenge ("entry should be the human-authored proto; tooling generates Rust"). Flip moves the custom-risk surface from a fragile reverse exporter (parse own Rust+attributes -> emit standard; uniffi had to build heavy metadata plumbing for the Rust-source road — uniffi-rs.md:85-96,190-193) to standard forward codegen (protoc-plugin pattern, two decades of industrial groove, deterministic AST input). Bonus: fdset obtained natively; the C ABI — the whitepaper's sole cross-language exit — generated from the SAME source as the Rust face (§3.2 finally literal); Python/external authors stand at the front door day one (the "Rust barrier" concern dissolved by removal). Costs: boundary types authored in a ~50-rule DSL (D6/D2 flattening doctrine already made Rust type power non-portable across boundaries, so the loss is ergonomic, not expressive); build pipeline grows protoc+plugin (mise/deny pinned).
- **Reference**: `docs/modules/04-contract-and-codegen.md` §1-2 (pipeline + boundaries); `docs/modules/05` §6 (ledger cross-check); `docs/modules/06` §2 (topic stamps); `docs/architecture.md` §5/§10-11; `docs/reference/arrow-flight.md` (proto-authoring precedent); `uniffi-rs.md:85-96,190-193` (the costly alternative); `dora.md:166-171` (why hand-numbered tags stay).
- **Re-review triggers**: a kernel-internal type appears in `.proto` (boundary erosion — fix by rule, not exception); tonic/gRPC proposals citing "we already use proto" (answer: substrate rejected stands); protoc version upgrades shifting golden files en masse; plugin complexity outgrowing skeleton emission (signal we are accreting a dialect — reopen the DSL-vs-proto question honestly).

## D14: Descriptor access protocol + carrier-transparent API charter (2026-10-10)

- **Decision**: descriptor tokens are self-sufficient — envelopes carry `slot/epoch/layout`, readers compute addresses without any per-frame query. The pool fd transfers exactly once at subscribe-resolve via UDS `SCM_RIGHTS` (slot 1) remains the only fd courier, D7); consumers mmap once, hot path = offset arithmetic + one atomic release. Liveness is typed, not documented: in-host views are borrows (Rust `FrameView<'a>`/Drop, C view+release pair, Python memoryview scope); stale tokens return `EPOCH_EXPIRED` as an ordinary error (never UB); process death auto-reclaims holds via the UDS-disconnect mechanism shared with the supervisor. Generated data-plane views implement two-stage retrieval: `meta` cheap-inline-always vs lazy `plane()/data()` (borrowed locally, owned bytes across hosts) — the API-level fuse against accidental whole-cargo copies. Carrier selection (SHM-first on-host / compressed line / WebRTC / zenoh) is a manifest-side deployment property; the `.proto` type side declares only `encoding` (what the cargo IS), never transport (how it moves). Cross-host zero copy explicitly stops at the host boundary.
- **Rationale**: maintainer's round-15 consolidation — "define once; language interfaces hand me metadata and data directly; locality invisible." Adopted as-is plus three honesty riders (latency→deployment/QoS surface, lifetime→types, loss→uniform Err set). It is the natural top story of the already-adjudicated building block pile (D2 shape lock, D7 fd doctrine, D10 commandments, D11 seam, D12 sidecar framing) — zero new mechanisms, all wiring.
- **Reference**: `docs/modules/07-transport-architecture.md` §3-4; `docs/modules/04-contract-and-codegen.md` §1-2 (view row + two-stage rule); `docs/modules/05-manifest-and-deployment.md` §6; `docs/modules/01-plugin-placement-model.md` §4 (asymmetry table, API edition); `dora.md:60-62` (threshold-split precedent), `iceoryx2.md:36-39` (pool semantics), `arrow-flight.md` §3 (sidecar).
- **Re-review triggers**: GPU/dmabuf slots (layout → offset/modifier; first real GPU composition lane — UI research track revival); stage-2 remote views landing (owned-vs-borrow duality documented in SDK guides); copy-counter telemetry showing `plane()` every frame (fuse not educating — revisit naming/defaults); pool backpressure semantics chosen at slot 2) vendor decision (00-overview §2).

## D15: Cargo oneof — two arms, three-sheet definition law, bridge ticket-to-tail (2026-10-10)

- **Decision**: every descriptor-class payload type is ONE `.proto` message whose cargo appears in exactly one of two `oneof` arms: `local{slot,epoch,layout}` (same-host ticket; bytes stay in the pool, delivery is a 16B reference broadcast) or `tail` bytes (off-host; cargo rides the waybill at the largest field number — the sidecar streaming order, tag 1000). Generated views expose ONE accessor (plane()/data()) that branches internally; the frame object owns the ticket-or-buffer, inner views borrow from the frame itself, and the frame's destructor releases (atomic refcount / free). Bridge exchange: at host exit, a kernel thread rewrites local->tail (one honest copy; line compression = deployment axis, encoding = type axis, never conflated); no ticket ever crosses a network. Three-sheet law: the type face (.proto) says what cargo IS, the ticket (runtime) says where it IS, deployment (pool geometry cell_bytes/depth + routes) says how big/where-bound; pixels never enter .proto. EPOCH_EXPIRED is a normal outcome under LOSSY video QoS (slow readers fast-forward, never block the camera). Language-face honesty: Rust enforces the borrow rule by lifetime, C++ by RAII + debug asserts, C by release pairing — one ledger, three manners; no exceptions across the ABI, Result structs everywhere.
- **Rationale**: maintainer-approved consolidation of the walkthrough's final rounds (verdict: feasible, land it). The two-arm oneof is the minimal mechanical form of the agreed API-transparency goal: shape differs, acquisition identical, lifetime visible (D2 honesty doctrine applied at the type level). The three-sheet law kills the recurring "where is the frame actually defined" confusion (raised twice in-session). Tail-at-tag-1000 matches the Flight precedent (arrow-flight.md §3) while the ticket arm extends beyond Flight's vocabulary into our pool lane.
- **Reference**: `docs/modules/08-end-to-end-walkthrough.md` (worked example); `docs/modules/04-contract-and-codegen.md` §2; `docs/modules/07-transport-architecture.md` §3-4; `docs/modules/05-manifest-and-deployment.md` §6; `whitepaper.md:176` ("no codec" local path); `dora.md:60-62` (threshold split precedent); `arrow-flight.md` (sidecar ordering).
- **Re-review triggers**: first GPU/dmabuf frame path (ticket grows offset/modifier semantics; pool geometry per allocator); C++ false-positive debug asserts in real plugins (consider safe-handle mode); remote-leg ergonomics pressure at Stage-2 (optional "re-materialize as remote pool cell" policy — the D15 inbound default stays tail-only until measured).

## D16: Recording & replay — subscriber doctrine, three-part header, virtual-publisher replay (2026-10-10)

- **Decision**: the recorder is an ordinary, `export`-gated bus subscriber (modules/06 §4 doctrine upheld - section renumbered by D42; a deep-kernel pre-QoS probe is explicitly REJECTED): files carry a three-part header (fdset copy + manifest snapshot + host/ABI stamps) making archives self-describing a decade later; records store waybill + payload bytes exactly as delivered (never re-encoded, tail-skippable per sidecar order); LOSSY drops surface as a separate gap-statistics stream (honest absence). Recording policy: default nothing (allowlist mirrors bridge export gates); dual-encoding doctrine separates archive quality from delivery degradation; full-rate raw is opt-in with an explicit MB/s budget table. Replay = virtual publisher re-entering identical envelopes (consumers cannot tell replay from live); clocks `realtime|burst|step`; content deterministic, timing explicitly NOT (monotonic-offset rule; capture_ts preserved); burst feeds the contract suite as fixtures. Container: mcap-first (verified at adoption), own TL-framed format as fallback; record model container-agnostic. Year 1 = design record only; implementation + dependency land with Stage 2.
- **Rationale**: adjudication 12. The recorder is the acceptance test of the ledger+bus+cargo-oneof trio — if public API can't do it, something was wrong. Prior art: dora's persisted-replay + monot-offset rule (dora.md:40,222); MediaServo's NVR dual-encoding lesson (mediaservo.md:87 — bandwidth ladders must not contaminate archives); Flight sidecar ordering (arrow-flight.md §3 — store bytes, skip cargo). Deep probe rejected as taxing the common path for a minority diagnostic; gap stats cover the visibility need; revisit trigger recorded.
- **Reference**: `docs/modules/09-recording-and-replay.md`; `docs/modules/06-topics-and-bus.md` §4; `docs/reference/dora.md:40,222`; `docs/reference/mediaservo.md:87`; `docs/reference/arrow-flight.md` §3; mcap/Foxglove lineage (general knowledge, verify at adoption).
- **Re-review triggers**: mcap adoption health check (fallback switch); gap-stat insufficiency in real debugging (reopens the pre-QoS probe question honestly); multi-host merged sessions (clock domains, Stage-4 adjacency); compliance/black-box tamper-evidence (file-system/attestation lane, explicitly outside kernel).

## D17: Observability & debugging — introspect trio, ModuleLoaded event, tool constitution (2026-10-10)

- **Decision**: the kernel's entire debug surface is three read-only ordinary services under the reserved namespace `org.modukit.*` — `LedgerDump` (exact fdset bytes loaded + host/ABI stamps), `Snapshot` (full object-table cut: plugins/services/topics-with-drop-counters/jobs/open-slots), `EventStream` (merged monotonic, resumable: lifecycle + registry + QoS + transport stats) — trust-tier filtered for event visibility (D2 table). One new event variant ships year 1: `ModuleLoaded{id, path, base, symbol-hint}` as the pending-breakpoint/symbol trigger for native debug adapters. Three acceptance tests (not tools) define "done": snapshot==fold(events) after churn; step-replay content equality across dl/exe; dump==checked-in fdset. Tool faces are all downstream: CLI (Stage-2, commands map 1:1 to the trio, `--json` everywhere), Foxglove Studio as D16's adoption acceptance target (`serve --ws` = EventStream forwarder), DAP via OFF-THE-SHELF adapters for native dl/exe (kernel ships knife-handles only; exe placement adds fast restart-under-debugger and rr time-travel lanes), runner-owned thin script adapters at Stage 5 behind the reserved `debug_adapter()` hook. Constitutional rule: any tool need the trio + ordinary APIs cannot serve is a wrong tool, not a missing back door; NEVER a bespoke ModuKit debug protocol, NEVER an rqt-style nested UI plugin framework.
- **Rationale**: adjudication 13 (walkthrough: rqt = cautionary tale, Foxglove = positive pattern, Chrome DevTools Protocol = doctrine: kernel ships the protocol surface, UIs are free consumers; sister DAP precedent = protocol-over-app). The accepted C+ shape keeps the D5 thin edge (year 1 ≈ 150-250 lines of read-only services + one event + tests) while making every later tool (CLI/Foxglove/DAP/rr) an unprivileged client — observability completes the D10 "bus is the instrumentation point" doctrine.
- **Reference**: `docs/modules/10-observability-and-debugging.md`; `docs/modules/09` §4 (acceptance target); `docs/modules/06` §4; `docs/reference/audesys.md` §6 (DAP precedent); Chrome DevTools Protocol / codelldb / debugpy / rr (general knowledge, verify at adoption).
- **Re-review triggers**: Foxglove compat failure at Stage-2 adoption (fallback container); script-runner arrival (Stage 5: real DAP subject, adapter budget); any tool proposal requiring a new kernel surface (constitution check in review); production telemetry needs (metrics exporters are a sibling of EventStream, deliberately unbuilt).

## D18: Edge ledger + pure-function graph analysis (2026-10-10)

- **Decision**: the kernel keeps a live sparse ledger `(caller plugin, service, method) -> {count, last-use}`, recorded at the single legitimate doorway — the generated client stub (D13) — as one relaxed atomic add per call. Entries retire with their provider; an `EdgeRemoved` event goes to EventStream; long history belongs to recordings, not RAM. `Snapshot.edges()` exposes the ledger. Together with the declared ledger (manifest requires/provides, D7), the full analysis set becomes pure walks over two ledgers: callers/uses (forward/backward reachability), impact (who starves if X is removed), fan-in/out, orphans (provided-never-called = deprecation evidence; declared-never-used = pruning), cycle report (boot already enforces, D3), and the declared-vs-observed diff. Undeclared runtime use: detect + warn by default; hard rejection is a deployment policy knob (maintainer chose B over B+). The analyzer is an ordinary D17-constitution consumer (CLI `graph` with dot/mermaid/json export, or a library). Full per-call tracing (option C) rejected: no added analysis power, per-call context tax; that lane stays with the counters adjudication (17) and the P2 OTel note.
- **Rationale**: user requested runtime dependency/call-graph analysis matching rqt_graph/Foxglove graph capabilities; static declarations alone leave "who actually uses this" unanswerable, and every requested view reduces to a graph walk once the runtime edge ledger exists (~50-100 kernel lines at an already-adjudicated choke point). Precedent: CppMS tracks per-bundle service use counts for lease semantics (cppmicroservices.md:37) — same ledger, observation rather than refcount.
- **Reference**: `docs/modules/10-observability-and-debugging.md` §6; `docs/modules/02-service-model.md` §1; `docs/modules/05-manifest-and-deployment.md` §3; `docs/reference/cppmicroservices.md:37`; `docs/reference/00-overview.md` CTK row (deprecation policy needs usage evidence); rqt_graph / Foxglove graph panel (general knowledge, not repo-verified).
- **Re-review triggers**: fleet-scale memory pressure on the ledger (cap/LRU policy); first real deprecation cycle (usage evidence goes to production decisions); counters/OTel landing (edge rates fold into the metrics family — one source of truth chosen there).

## D19: Logger — kernel mouth on the shared ring (2026-10-10)

- **Decision**: plugins acquire `Logger` like any other service (the 01 §3 ambient-authority ban implies a formal mouth); records `{level, component=plugin-id, msg, kv[], seq, ts}` enter EventStream's `LogEvent` variant on the same monotonic ring as frames and lifecycle events. Consequences by construction: recordings replay with narration (D16), Foxglove log panel is fed by the bridge, sinks (stdout/rotating file/journald) are ordinary subscribers (D17 constitution), visibility trust-filtered like all events. Per-plugin rate limit with an explicit dropped-counter (overflow visible, never silent). The full-ecosystem alternative was rejected: OTLP/tracing stacks smuggle async runtimes (D6), lack a stable plugin C ABI (so a self-owned mouth gets built anyway — B inside C), have no bus-seq concept for replay, and no plugin-identity/trust model; when a real collector/fleet need arrives (P2), OTLP export becomes a sink-subscriber OF this ring — B is source of truth, C is one of its consumers.
- **Rationale**: adjudication 15. Completes the instrumentation triad (ledger/snapshot/events + logs); without it, step-replay loses its narration track and "whose log is this" stays unanswerable under dl placement; with it, the stdout ban becomes a fair rule instead of a deprivation.
- **Reference**: `docs/modules/10-observability-and-debugging.md` §5; `docs/modules/09` §1; `docs/modules/01` §3; P2 OTel note in D17/D18.
- **Re-review triggers**: real Prometheus/OTLP fleet demand (exporter subscriber design); log-rate defaults mis-sized on target hardware (tune + manifest field at tooling round 19+); plugin template arrives (scaffolding must show "no stdout in production" alongside the logger idiom).

## D20: Unified clock + timers as jobs (2026-10-10)

- **Decision**: one water source for time — built-in `org.modukit.clock` service: `now() -> Timestamp` across domains `real|sim|step`, plus `timer(deadline) -> JobToken` (due arrives as a `done` JobEvent — waiting reuses the D6 job vocabulary, no new mechanism). Kernel's own timers (start_timeout, restart backoff, future QoS deadlines) ride the same source; the replay virtual publisher gains dial-turning authority under step|burst, so frames, logs (D19) and time share one axis. `sim` domain accepts an external time base (rigs/HIL; wiring field deferred to the tooling round). Convention: plugin time comes from the service; high-rate loops use the message's own `capture_ts` (authoritative at capture, zero lookups hot-path); raw wall-clock use reserved for host-owned binaries outside the bus. Rejected: LD_PRELOAD-style interception (co-poisons `dl` hosts, unportable win/mac, fights debuggers); test-only mock clocks (would leave replay lying — two clocks, two truths).
- **Rationale**: adjudication 16. Completes the instrumented triad: events got a ruler (seq), logs got an axis (D19), replay got a projector (step) — time itself was the missing faucet; without it every sleep/timeout/backoff in plugin code lies under replay, and fast-forward testing has no lever. ROS2 `/use_sim_time` + pluggable time source is the decade-old production precedent for exactly this shape (general knowledge, not repo-verified).
- **Reference**: `docs/modules/03-lifecycle-state-machine.md` §6; `docs/modules/02-service-model.md` §4; `docs/modules/09-recording-and-replay.md` §1; `docs/reference/dora.md:11` (timestamped-messages kin); ROS2 sim-time (general knowledge, not repo-verified).
- **Re-review triggers**: measured `now()` cost on target hardware (add cached-read shortcut); real PTP/external-sync requirement (interface to platform time-sync, stays outside kernel); first HIL rig integration (sim time-base wiring; the deferred deployment field); OTel timing lane arrival (P2) — map from this clock, never a second source.

## D21: Gate counters — latency & rates on the already-instrumented doorways (2026-10-10)

- **Decision**: no new mechanism. D18 edge entries grow latency accumulators `{count, last, sum, max, slow-count}` (threshold deployment-side); bus publish/deliver gates accumulate `{published, delivered, dropped, queue-high-water}` per topic (the 06 §2 drops-visible commandment made mechanical); all relaxed atomic adds on existing choke points, per-gate switchable. Reads: `Snapshot.counters()` + periodic `CountersTick` events onto the shared ring — recorder, Foxglove plots, and future Prometheus/OTLP exporters (P2 subscriber list, with OTLP and time-sync) all consume the same feed. Rejected: in-kernel quantiles (t-digest/HDR belong downstream of the ring); direct OTel-metrics adoption (D19's triple: async smuggling, dependency tree, and OTel would only re-aggregate these numbers).
- **Rationale**: adjudication 17. Slow/blocked/dropping are continuous questions sparse events cannot answer; the doorways are singular and legitimate by construction (D13 stubs, D18 ledger), so "from edges to metrics" costs three atomic adds and no new surface. Sister-project lane proof: Prometheus metrics shipped there (audesys.md §1).
- **Reference**: `docs/modules/10-observability-and-debugging.md` §6.1; `docs/modules/02-service-model.md` §1; `docs/modules/06-topics-and-bus.md` §2; `docs/modules/09-recording-and-replay.md` §1; `docs/reference/audesys.md` §1.
- **Re-review triggers**: measured gate overhead on target hardware (switches exist per gate); first real Prometheus/fleet demand (exporter subscriber design); sustained quantile demand (t-digest lands at the exporter, never in kernel).

## D22: Resource accounting — exe-only books, enforcement deferred (2026-10-10)

- **Decision**: the supervisor keeps per-plugin resource books for `exe` placement only — periodic `/proc/<pid>/stat` sampling plus `wait4` final accounting; `Snapshot` plugin entries gain `{pid, cpu_total, rss_peak}`; `ResourceTick` events join the shared ring (D21 consumers unchanged). `dl` entries read `n/a` by design: shared-address-space accounting is theater, not measurement (01 §4 asymmetry table, now with its accounting row honored). Quota enforcement (cgroup v2 / rlimits) is NOT adopted: P2 trigger = first untrusted vendor plugin shipping; the future manifest `resources{}` field joins the reserved `rt_policy` deployment-field family (05 §2). eBPF/per-thread attribution for dl rejected (attribution is undecidable under shared runtimes; platform-locked; new security surface).
- **Rationale**: adjudication 18. The ledger is a free rider on an already-adjudicated component (the supervisor must sample liveness anyway, 03 §2); Linux-primary sampling costs nothing and answers the production question "who is eating the box"; limits require deployment realities (cgroup delegation layouts, vendor mix) we do not yet have — guessing quotas wrong is worse than having none, and the trigger keeps the door open.
- **Reference**: `docs/modules/10-observability-and-debugging.md` §6.2; `docs/modules/01-plugin-placement-model.md` §4; `docs/modules/03-lifecycle-state-machine.md` §2; `docs/modules/05-manifest-and-deployment.md` §2; `docs/reference/audesys.md` §5.
- **Re-review triggers**: first untrusted vendor plugin (enforcement design + resources{} fields); target-board noise from sampling cadence (tune default); multi-tenant/namespace deployments; Windows/macOS support round (their equivalents decided there, not promised here).

## D23: Scaffolding — template standing now, generator later (2026-10-10)

- **Decision**: year 1 = the example/bad plugin fixtures gain TEMPLATE STANDING: their layout (crate skeleton, `.proto` placement, manifest sample, contract-test stub, the three mouth rules from D19/D20/01 §3) is the official plugin-starting answer; modifying them is a compatibility-weighted documentation act (CI compiles them daily, so the template never rots — the answer to CLAP-style example decay). Year 2+ = `modukit new {contract|plugin-rs|plugin-cpp}` as a Stage-2 CLI subcommand, consuming the ledger (`fdset`) and the D13 plugin's own outputs — it may never carry a private dialect or template fork. Skipping the template step to build the generator first is rejected (molding raw dough).
- **Rationale**: adjudication 19. Copy-from-examples is the de facto path; formalizing it costs half a day and buys CI-enforced template freshness; the generator's correctness presupposes a stable template (B before C, order irreversible). The generator's real customers (third-party SDK day, vendor plugin intake) are Stage-2+ events with reserved lanes (11 §4, 08 §9).
- **Reference**: `docs/modules/08-end-to-end-walkthrough.md` §9; `docs/reference/clap-plugin-abi.md:37` (example/template decay lessons); `docs/modules/04-contract-and-codegen.md` §1 (generation faces the generator must reuse); architecture §10 (CLI stays out of Stage-1).
- **Re-review triggers**: first real external plugin author (generator field-test); template drift complaints (promote HOWTO into the CLI docs build); runner SDKs (per-language templates then, same rule: ledger only).

## D24: Testhost — the test-support face as first-class public surface (2026-10-10)

- **Decision**: the kernel crate ships a public `test-support` facade (`modukit-testhost` idiom): in-process host + dummy transport (D11 slot ⓓ) + step-domain clock with `advance()` (D20's dial) + fold(events)->snapshot checker (D17 §3 machinery) + mcap-fixture feed point (D16 lane). Year 1, same crate — the kernel's own acceptance tests need it; exporting the handle is free. Surface discipline (v1): host construction, clock turning, snapshot/event reads ONLY — no mock services, no API patching; production code path, swapped water sources. Layering: testhost = determinism layer; true-process death/restart/backpressure stories belong to the Stage-2 dual-placement suite (honesty layer).
- **Rationale**: adjudication 20. All four building blocks were already adjudicated — the facade adds a handle, not a mechanism; without it every plugin repo re-buys the set with private mock clocks and fake buses, directly violating the D20 one-clock verdict. Production precedent from a same-lineage channel library: ipc-channel ships an inprocess test backend for exactly deterministic supervision testing (ipc-channel.md:96,205). Template quadruple (08 §9) completes with it: skeleton, proto+manifest, mouth rules, test stub.
- **Reference**: `docs/modules/10-observability-and-debugging.md` §3.1; `docs/modules/08-end-to-end-walkthrough.md` §9; `docs/reference/ipc-channel.md:96,205`; `docs/modules/03-lifecycle-state-machine.md` §6; `docs/modules/09-recording-and-replay.md` §3.
- **Re-review triggers**: pressure to grow testhost beyond the three-piece surface (route to kernel APIs instead); first SDK language wanting fixtures (py/js, Stage-5); fixture-format drift (ledger version bump).

## D25: Pool backend — iceoryx2 first, exact-pinned; porter-only slots (2026-10-10)

- **Decision**: (a) the Stage-2 local zero-copy pool takes **iceoryx2 as its first backend**, exact-pinned to the nearest stable tag at integration time; upgrades are explicit, budgeted changes (deny.toml window), never silent drift. The self-built memfd ring is demoted to trigger-gated fallback: upstream breaks the pin twice consecutively or stalls; port/subscription glue cost against dynamic topics measured above the ring-build budget; win/mac support demanded before PAL maturity. (b) House rule: **slots house porters only** — TransportBackend backends must lack a discovery regime and mandatory serialization; worldview vendors (FastDDS/Cyclone/Connext, and any stack with its own registry+IDL+QoS codex) are bridge-only (L1), never slot residents; an OEM contract demanding native graph visibility is answered with a bigger bridge (per D11), never a core swap. (c) All vendor vocabulary (service/port naming, loan types) stays quarantined inside the adapter: the adapter implements the five verbs (acquire/write/commit/receive/release) + a name-mapping cache; the registry, ledger, and ticket protocol learn no vendor words. Seam (D11) unchanged — switching remains a config-level move if a trigger fires.
- **Rationale**: maintainer override of the deferred-selection default (adjudication 21 → A-with-pin instead of D): solo+AI minimizes workload by buying three years of lock-free crash-consistency for one pinned version plus a ~100-300-line adapter, accepting the upstream tax under a pin; the neutral seam bounds the bet — the fallback clauses are the hedge, exercised only on measured triggers. The house rule codifies what adjudication 10 + the FastDDS discussion (21.5) proved: abstraction succeeds when translation runs our-words->their-API (narrow, enumerable), and dies when reversed (rmw's grave).
- **Reference**: `docs/modules/07-transport-architecture.md` §2; `docs/reference/00-overview.md` §2 (status updated); `docs/reference/iceoryx2.md:16,36-39,47,87`; `docs/reference/ipc-channel.md:17` (fallback scale cred); D11/D14/D15 (seam, ticket, arms); `docs/reference/dora.md:60-62` (zenoh-not-a-pool precedent stands).
- **Re-review triggers**: the three fallback clauses (each is a decision hearing); first port-glue benchmark against dynamic topic churn; vendor-plugin era arriving quotas beyond iceoryx2 (cgroup lane, D22); zenoh-vs-other remote carrier at Stage-2 (unchanged open item).

## D26: Capability vocabulary — official words gate, vendor words register (2026-10-10)

- **Decision**: `capabilities` entries live in two namespaces. `org.modukit.*` is kernel-owned and hard-checked at resolve (missing => failure); the initial vocabulary is one word per already-adjudicated mechanism — shm-pool (D14), gpu-share, dma-buf (D15 trigger lane), input-inject (compositor track), precise-clock (D20), multi-host (D11 carriers), sandbox (wasm executor), rt-sched (resources{}/rt_policy family) — and the word list lives in the ledger (D13), never as string literals in code. `com.vendor.*` is self-registration: the kernel never interprets it; consumers are policy layers (bridge export gates D11, quota engine D22, trust routing D1/D7) — a soft word grants nothing, it is a note that those engines read. Rejected: no vocabulary (install-green/runtime-red, principle 3 dead letter), closed kernel-only list (guaranteed re-adjudication at first vendor hardware), autodetection (guessed permissions violate "declarations beat assumptions" — whitepaper §3.3 verbatim direction).
- **Rationale**: adjudication 22 (C). Three already-adjudicated downstreams (trust gates, export gates, quotas) each lacked a machine-readable application form; this batch issues it. The two-namespace split stops the kernel from pretending omniscience while keeping official words enforceable; ledger-hosting makes additions a doc act (template rules, D23).
- **Reference**: `docs/modules/05-manifest-and-deployment.md` §3; `whitepaper.md:65,114`; `docs/modules/01-plugin-placement-model.md` §5; `docs/modules/07-transport-architecture.md` §5-6; D22. OSGi capability namespaces / Wayland global registry (general knowledge, not repo-verified).
- **Re-review triggers**: first vendor requirement the hard vocabulary cannot express (soft->hard promotion hearing); export/quota engines going live and needing richer predicates (policy mini-language vs flat words — stay flat until forced).

## D27: Error model — two code spaces, one record (2026-10-10)

- **Decision**: errors are data, so they belong to the ledger. Kernel codes = fixed enum in `org.modukit.runtime.proto` (the ledger's first self-registered vocabulary: ABI_MISMATCH, EPOCH_EXPIRED, NOT_RESOLVED, TIMEOUT, CARRIER_UNREACHABLE, ...), machine-decidable, with hint bits (retry-now | retry-after | do-not-retry) feeding adjudicated policy engines (D3 on_down, D6 backoff). Business codes = author-owned proto enums inside their own contract packages, governed by the D12 sentinel rule (3)). Every cross-boundary failure carries the shared body `{code, domain(kernel|service-id), source-plugin, message, kv[], hint}` — message is prose, never a decision input. Error-enum changes are contract changes: the regen-diff + breaking gates guard them like fields. Rejected: string-only errors (comparison logic, un-aggregable); kernel-owned universal code table (domain errors unrepresentable, forces string side-channels — error-code authoritarianism plus rot); gRPC/OTel status codices (no ticket/ledger vocabulary in them; dependency precedents D11/D19 apply).
- **Rationale**: adjudication 23 (C). Errors are the most-traveled payload type; as ledger data they gain codegen, recording/aggregation (D21: codes become count dimensions), cross-language parity — with zero new machinery. Sister-practice proof: per-domain thiserror enums already ship in AUDESYS's compiler crates (audesys-hal-binding-gen lib.rs:12); the D12 three rules already guarantee forward compat for enums.
- **Reference**: `docs/modules/04-contract-and-codegen.md` §2; `docs/modules/08-end-to-end-walkthrough.md` §9; D12 rule 3); D3 §2; D6 job pattern; D21 counters; `.refinfo/AUDESYS/crates/audesys-hal-binding-gen/src/lib.rs:12` (measured); gRPC status codes (general knowledge, as rejected reference).
- **Re-review triggers**: hint taxonomy pressure (new retry semantics beyond three values); error-kv cardinality issues in recordings (retention policy); i18n demands (message localization stays a display concern; codes remain the decision channel — reaffirmed then).

## D28: Bundles — logical install unit, open physical form, verification ladder (2026-10-10)

- **Decision**: the kernel defines what a bundle IS, not what it looks like: logical unit = manifest + artifact(s) + ledger refs + content-hash; install protocol = staging area -> D7 cross-check + hash integrity -> atomic rename into INSTALLED (03 §1 semantics). Physical form accepts both directory (dev rigs) and archive (shipping) — both expand into the SAME pipeline, zero resolve-logic fork. Verification ladder with owners: content-hash + cross-check year 1 (corruption); signature chain at first untrusted-tier plugin (malice; joins D1/D7 trust axis); repository/OTA semantics at production need, split then between platform updater (A/B/swupdi class — general knowledge) and modukit-cli packaging. Explicitly deferred with owners: archive format choice (CLI packaging day), rollback policy (D16 neighborhood), delta distribution.
- **Rationale**: adjudication 24 closure (D over A/B/C). The whitepaper's install/uninstall (§4.1) demands atomic semantics NOW, but a format war has no data yet; directory-only loses shipping self-containment, archive-only loses dev ergonomics, apt-style repository duplicates platform-layer ownership and multiplies the thin-edge budget. Same philosophy as the ledger's multi-door doctrine (D13): one authority of semantics, many portals of form.
- **Reference**: `docs/modules/05-manifest-and-deployment.md` §4 (rewritten); D7; `docs/modules/03-lifecycle-state-machine.md` §1; `whitepaper.md:111`; `docs/modules/04-contract-and-codegen.md` §3 (hash+size guard kinship). OSGi jar / Android apex / zellij dir-plugins (general knowledge, not repo-verified).
- **Re-review triggers**: untrusted vendor arrival (signature rung); CLI packaging day (format pick); OTA requirement (repository-split hearing); any bundle-format divergence found in field logs (would reopen form neutrality).

## D29: Configuration - schema in the contract, values in deploy, live keys opt-in (2026-10-10)

- **Decision**: configuration is data, so it rides existing doors. Schema = a `Config` message in the plugin's own `.proto` (typed, codegen, contract-gated - D13/D12). Values = deploy-TOML, verified by the D7 cross-check at resolve. Change = restart with new values by default (D8 stop-based; the only year-1 lane). Hot lane opt-in: manifest declares `config_live = [...]`; declared keys additionally receive change events as ordinary topics, and the plugin must tolerate mixed old/new values in flight; hot-apply assumptions without declaration = liar fixture (D7 family). Year-1 implementation: schema + value read + cross-check only; hot-lane event spec recorded, built when the first `config_live` plugin arrives. Rejected: full OSGi Config Admin push-everything (collides with D3/D8 predictability); trigger-deferred blank (first needy plugin invents env-var shortcuts, drift lands anyway).
- **Rationale**: adjudication 25 (C). Config Admin was the one Compendium piece NOT in the already-rejected set (modules/02:64-68); filling the vacuum with ledger-native vocabulary costs no new machinery and keeps restart semantics as the predictable default. CppMS ConfigurationAdmin = the C++ precedent that the mechanism is sane; our version is thinner because schema generation already exists.
- **Reference**: `docs/modules/05-manifest-and-deployment.md` §5 (new), §6 renumbered; `docs/modules/06-topics-and-bus.md` §2.1 note; `docs/reference/cppmicroservices.md` (ConfigurationAdmin profile); OSGi Compendium Config Admin (general knowledge).
- **Re-review triggers**: first `config_live` plugin (implement hot-lane event spec); a fleet-management requirement demanding no-restart bulk config (reopen default lane); secret/credential config keys (route to a trust-tier discussion, never plain TOML).

## D30: Resources - one bundle, two doors, pass-by-trust (2026-10-10)

- **Decision**: resources are bundle members per D28 (no second packaging layer, no embedded-array compilation - CppMS-style resource compilers tax every plugin language at build time). Manifest declares `resources[]` (path/size/sha256); the D7 cross-check verifies at install (liar fixtures apply). Reading has one semantic answer across all D2 placements via a ledger-native ResourceService (list/stat/open, introspect-trio shape): fast lane = plain fd handed to trusted in-process `dl` plugins at activation (same process, zero boundary cost); window lane = everyone else (exe - isolation semantics plus irrevocable-fd/accounting concerns; wasm - no filesystem; untrusted; archive-form bundles). Window guards: D26 capability check, D22 quota+accounting, hash-on-first-open. Pool behind the window gate is an implementation note (D6 semantics preserved), built only on measured batch-read latency. Compression strategy (per-entry store-vs-deflate/zstd by type) = packaging-CLI parameter, not a manifest field - same trigger day as archive format (D28). Year 1: directory form + declaration + cross-check only; service/fast-lane/window trigger-gated on first cross-boundary resource consumer. Evaluated and rejected: wasm-module resource packs (format/latency/memory/update taxes on a 99.9%-data payload, zero industry adoption); universal plugin-side direct reads (wasm has no fs; archives need unpacking; breaks the one-answer rule).
- **Rationale**: adjudications 26-27 walked from the OSGi/CTK/CppMS resource brainstorm. Industry convergence: capable plugin ecosystems (Android AssetManager, Chromium, game engines, WASI preopens) all land on host-window + capability-shaped access; library-grade systems (OSGi jar, CppMS embedded) self-read but never cross process or sandbox boundaries. The fd-pass fast lane reuses the D14 attach-once precedent; exe exclusion keeps D2's isolation semantics and D22's ledger complete. The user-proposed "compile resources into a single generic container file shipped alongside the plugin" is subsumed by D28's archive form: the bundle IS the single file; a separate .rsrc layer would be a package inside a package.
- **Reference**: `docs/modules/05-manifest-and-deployment.md` §5 (new; 6-8 renumbered); D28 (bundle membership); D14 (attach-once fd channel); D26 (capability at the gate); D22 (exe-only accounting); `docs/reference/cppmicroservices.md` (embedded-resource profile + weakness); Qt rcc external mode / Android arsc / asar / game .pak (general knowledge, industry four-piece pattern: source list + compiler + container + runtime mount).
- **Re-review triggers**: first cross-boundary resource consumer (implement window + fast lane); measured exe batch-read latency (scoped read-only fd pass hearing: hash-anchored, revoked at bundle unload); packaging-CLI day (archive format + compression strategy in one sitting); i18n fallback-chain discipline (Qt-style lookup, no toolchain) when the first localized plugin lands.

## D31: Resource tree - directory-as-route, manifest-resident checklist, TOML (2026-10-10)

- **Decision**: three sub-rulings walked from the resource brainstorm (adjudication 28, votes C / manifest / TOML). (1) Tree organization: the `resources/` directory tree IS the route table - runtime path = tree path; no prefix/alias remapping layer (`.qrc` style); the only hard rule is that `resources/` is the window's single allowed path prefix. (2) Verification checklist: lives in the manifest's `[resources]` section (path/size/sha256), same file the D7 cross-check reads, same integrity envelope, tool-fillable via `modukit resource scan` (toml_edit keeps hand-written comments); a separate `resources.idx` was rejected as a second truth source that can drift (D28 forbids half-new/half-old), and archive-central-directory-as-index was rejected because directory-form bundles have none. Undeclared resources are invisible across the boundary (year-1 white-list semantics). (3) Manifest format: TOML, already the working language of D7/D29 (deploy-TOML); rationale - human annotations (deployment-floor "why" comments), typed + nested, Cargo-grade parser (toml/serde, toml_edit); INI rejected (cannot nest the resource tree), JSON rejected (no comments), YAML rejected (indentation-sensitive semantics + parser divergence are hazards on a deployment floor).
- **Rationale**: adjudication 28 was walked as one message with three sub-picks (C / manifest-resident / TOML) all converging on "no second source of truth anywhere in the resource path": route = tree, checklist = manifest section, format = the format the checklist already lives in. Qt's .qrc philosophy is taken only for its verification half, not its hand-writing half.
- **Reference**: `docs/modules/05-manifest-and-deployment.md` §5 (tree + declaration amended) and §8 deploy-tier row (format + `resources[]`); D30 (ResourceService, window/fast lanes); D28 (bundle forms, no-half-state); D7 (cross-check, liar family); D29 (config values in deploy-TOML, same-envelope precedent); Cargo.toml / pyproject.toml (TOML precedent), CppMS JSON manifest + schema (contrast), k8s YAML (contrast). **Qt coverage audit (post-adjudication follow-up, same day)**: prefix = subdirectories + bundle root (covered); compression = per-entry, finer than rcc (exceeded); runtime mount deliberately absent (D8 semantics); alias deliberately absent (trigger above); Qt `:/` URI unnecessary for in-bundle refs (relative paths against the caller bundle); cross-bundle refs = the one real gap, trigger-gated as above.
- **Re-review triggers**: a plugin needing runtime path remapping that `git mv` cannot serve (alias layer hearing); resources whose size makes the manifest section unwieldy even tool-filled (naming/packing conventions); i18n locale-chain naming convention (`i18n/<locale>.ftl` candidate) when the first localized plugin lands; first cross-bundle resource need (`org.modukit.share-resources` capability word + policy hearing); first UI-compositor theme mixing (`res://<bundle-id>/...` reference convention, Stage-2 theme day).

## D32: Dependency graph tool - three views, trigger-gated live view (2026-10-12)

- **Decision**: (1) `graph --view declared|observed|diff` over the D18 ledgers - declared = manifest ledger (design, drawable without running), observed = edge ledger (live reality), diff = delta (orphans / undeclared use / dead declarations), **diff is the default view**. Year 1 ships a minimal analyzer bin (dot export over existing Snapshot/ledger, tens of lines); the full `modukit graph` subcommand rides the Stage-2 CLI wagon (D23 wheel); `--diff` as CI gate is configuration, not mechanism. (2) Live animated view (edges light up per event, thickness from D21 counters) is trigger-gated: plugin count > 20 or second team joins, whichever first. Bell-day shape is fixed now: a plain browser page as an ordinary EventStream client (D17 introspect trio) rendering client-side - never framework-embedded, no new kernel code, no bespoke protocol. Stack order at the bell: try a stock Foxglove panel first (zero development if it fits); otherwise single-file HTML + cytoscape.js (graph-dedicated, data-driven styles via mapData, no build chain; d3+dagre and AntV G6 recorded as fallbacks). Never: framework-embedded UI, wasm frontend, hand-rolled layout engine. (3) Replay linkage free via D16 (edge history over recordings).
- **Rationale**: adjudications 27-28 (votes C, C) from the rqt_graph brainstorm. The rqt comparison isolated our structural advantage: rqt has only the runtime view; the declared/observed/diff chain is the D18 soul and answers the three daily questions (what is the design, what is live, what is wrong). The live view respects the D17 constitution by being an EventStream consumer like the analyzer, not a UI living inside the framework; cytoscape was chosen over d3 not as "the best library" but as the thickest option in the intersection {no build chain, graph-dedicated, interaction built-in, data-driven styles}, with the Foxglove-first clause potentially removing even that dependency.
- **Reference**: `docs/modules/10-observability-and-debugging.md` §6 (views + live-view paragraphs added); D18 (two ledgers, analyzer formulas); D17 (constitution, introspect supply); D21 (counters feed edge thickness); D16 (replay linkage); D23 (Stage-2 CLI wagon); Grafana/Jaeger (d3 route), Lens/K8s dashboards, Foxglove (WebGL self-drawn), rqt_graph (Qt-embedded, constitution-excluded) - general knowledge.
- **Re-review triggers**: bell day (plugins > 20 or second team) - Foxglove feasibility probe, then the fixed stack order; a CI system demanding `--diff` semantics beyond warn (hard-gate policy is config, revisit only on false-positive pain); graph scale beyond ~100 plugins (layout engine choice may need re-hearing).

## D33: Language strategy - three layers, one dividing line (2026-10-12)

- **Decision**: languages split by WHO authors the execution artifact, not by syntax. (1) **Handwritten languages** (Lua/LuaJIT, JS/TS via QuickJS, Python via CPython/PyO3): authors write text, engines execute - exe-hosted runners per D2 (semi-trusted tier), no determinism promise, no runner ordering - each triggered by the first real plugin need; the shadow-runner skeleton is extracted when the second runner lands (not before). TS is a development-time language compiling to JS; no separate runner, ever. (2) **Generated/graph languages** (IEC 61131-3: ST/IL/LD/FBD/SFC, plus future blueprint and G frontends): authors draw/design, machines emit execution artifacts - ALL lower to the AUDESYS hal-ir VM (bridged, same-maintainer asset: hal-ir 2,560 lines with 20-opcode VM, five compiler frontends ~5.7k lines, gcode too). The scan cycle maps to the D20 step clock (determinism become promiseable). The VM is plain Rust and can compile into the wasm executor - making industrial DSL programs the ONLY DSL path into the untrusted/wasm tier (script engines cannot follow: LuaJIT has no wasm target). (3) **Blueprints** = generalized FBD frontends emitting the same IR (FBD is industrial blueprint; fbd-compiler 532 lines is the codegen reference). Script downgrade (graph -> Lua/TS text) is an editor EXPORT option for readability, never the execution route. Never: self-built script engines, a general-purpose ModuKit VM, or the full LabVIEW scheduler. G-language scheduling fears are resolved the same way (dataflow -> IR, timing structures -> step clock); G remains the most distant trigger (market-driven only). wasm component model stays the terminal scaling path for handwritten-language breadth (new languages = new compile targets, not new runners).
- **Rationale**: adjudications from the polyglot brainstorm, corrected twice in discussion. First correction: AUDESYS already BUILT the IR path (hal-ir + five IEC frontends measured in .refinfo/AUDESYS), so "never build DSL runtimes" became "bridge the family asset - zero compiler cost, five languages arrive at once". Second correction (maintainer challenge): with layer 2 existing, blueprints downgrading to Lua/TS lost their only real argument (VM cost); the dividing line moved to authorship - human-written text runs on engines, graph-authored programs lower to IR, because graph users read the diagram, not the artifact (UE users never read blueprint bytecode). Performance analysis: the IR choice for layer 2 is justified by PROMISEABLE determinism (fixed instruction count, no GC pauses vs 30-100x engine slowdown missing 1-10ms scan deadlines), not raw speed.
- **Reference**: `.refinfo/AUDESYS/crates/` measured: audesys-hal-ir (2,560 lines: 20 opcodes, vm.rs 506), audesys-hal-binding-gen (2,599: ST frontend), il-compiler/ld-compiler (1,899), fbd-compiler (532, cascade-downgrades-to-IL), sfc-compiler (751), gcode-compiler (same HalProgram target); D2 (runners, trust tiers), D6/D20 (sync boundary, step clock = scan cycle), D13 (proto door unchanged - IR programs are payloads, not contracts), wasm tier (D2 executor set); LuaJIT-no-wasm-target / UE-blueprint-VM / LabVIEW-G-scheduler (general knowledge).
- **Platform matrix (adjudicated same day)**: two artifact forms only - native engine (exe-runner) and wasm component/IR; platform reach follows artifact form. Full-platform lines (native + wasm tier + browser): TS/JS (dev-time TS compiling to JS in browsers natively; to wasm components via jco/ComponentJS when untrusted), Rust/Go (native dl / components), industrial DSL (hal-ir VM native on step clock, VM@wasm in the sandbox). Native-only lines: Lua (LuaJIT - no wasm target exists, plain-Lua@wasmoon would forfeit JIT and fork the engine) and Python (CPython/PyO3 - Pyodide is a 10-20 MB second-start engine, never a plugin path). Priority order adjudicated: JS/TS and wasm-component support first; Lua/Py cross-platform explicitly deferred - wasmoon/Pyodide revisited only if a real need materializes (trigger below); untrusted Lua/Py demand redirects to TS/JS or Rust components; browser page authors may embed anything, but ModuKit does not provide/test/support script engines in wasm (three-nos).
- **Re-review triggers**: first real plugin need per handwritten runner (activation); second runner landing (extract shadow-runner skeleton); first industrial ST/FBD customer (bridge hal-ir: package VM as exe-runner on step clock + optional wasm packaging); blueprint editor project greenlight (generalized-FBD frontend, fbd-compiler as codegen reference); G-language market demand (re-evaluate with blueprint frontend sharing); wasm component-model maturity (handwritten-language breadth shifts from runners to compile targets); a customer naming Lua/Python inside the wasm tier (redirect to TS/JS/Rust components, or a standalone product hearing for Pyodide-class data panels); wasmoon/Pyodide revisit only on that trigger.

## D34: Shutdown budget + host lifecycle (2026-10-12)

- **Decision**: two rulings from the lifecycle-coverage audit (votes C, C), plus seven consistency patches. (1) **stop_timeout** (05 §2): every plugin gets a per-plugin shutdown budget (default 2s, manifest-configurable); on expiry the outcome follows the D2 placement asymmetries exactly - exe = SIGKILL the process (that is what isolation is for), wasm = cancel execution (engine epoch interruption), dl = mark FAILED and move on (in-process code cannot be killed; the host never lets one plugin block the shutdown sequence; dl state consistency on expiry is best-effort by design). (2) **Host lifecycle** (03 §7 new): cold start = observation ring first (D19), deploy-TOML (D29), boot DAG (03 §3); graceful shutdown = SIGTERM/SIGINT -> reverse start_level stop with per-plugin stop_timeout -> host-level total budget, exceeded = unclean exit code; **self-healing belongs to the OS** (systemd Restart= / vehicle supervisor) - the host cooperates with an exit-code vocabulary (clean/config/fatal) and best-effort crash testament (last N ring events persisted; implementation trigger-gated). External watchdogs stay out of scope (03 §4 unchanged). (3) **Patches**: capability set frozen at install, no runtime revocation, restart IS revocation (05 §2); duplicate-id double-bundle install rejected at staging, supersession = UPDATE (05 §2); reverse-order shutdown made explicit (03 §7); publisher-side rate limits not built year 1, enforcement trigger-gated on first topic storm (06 §5); same-machine multi-host discovery rides the zenoh carrier on loopback - no separate local-discovery mechanism ever (07 §2); service-level access control named in Deliberately-not, trigger = first multi-vendor ecosystem (02 §5); hot-update state handover explicitly undefined, year-1 update is cold-state stop-then-start (02 §5).
- **Rationale**: adjudications 29-30 walked one-by-one from the lifecycle/governance audit (the user asked "anything missed?"). The audit grid was the full OSGi-Compendium set x automotive-SOA checklist x the 33 existing rulings: most rows were already covered; the two real holes were the shutdown budget (a hung stop() would hang the whole power-down sequence - safety-grade in-vehicle) and the host's own lifecycle (the most deployment-load-bearing implicit contract, same vacuum shape that produced D29). Both rulings are mirrors of existing decisions: the expiry outcomes are D2's asymmetries applied verbatim; the host lifecycle is D3/D19/D29 mechanics restated for the host process.
- **Reference**: `docs/modules/05-manifest-and-deployment.md` §2 (stop_timeout + freeze + duplicate-id), `docs/modules/03-lifecycle-state-machine.md` §7 (new host lifecycle; old §6 update path unchanged), `docs/modules/06-topics-and-bus.md` §5, `docs/modules/07-transport-architecture.md` §2 table, `docs/modules/02-service-model.md` §5; D2/D3/D8/D19/D21/D29; OSGi stop-without-deadline lesson, systemd Restart=/POSIX signals (general knowledge).
- **Re-review triggers**: first "dl expired mid-stop, state recovery" requirement; first field crash analysis (implement crash testament); first topic-storm incident (rate-limit enforcement hearing); first multi-vendor ecosystem (service-level access control + signature chain family); fleet-update requirement (state handover semantics).

## D35: Boundaries - gates/audit split, no gateway, cluster identity (2026-10-12)

- **Decision**: three positioning rulings from the governance/gateway/discovery/cluster brainstorm (votes C, C, C). (1) **Gate/audit split** (02 §1): policy checks stay at their own gates (install = bundle integrity D28; resource window = path+capability D30; executor = trust tier D2; direct calls = no extra hop), while every allow/deny decision lands as an ordinary event on the observation ring (D19) - audits are pure walks over the ring (D17). Cross-tier call direction unrestricted; callbacks INTO a lower tier pass that tier's capability gate. The unified policy-engine point was rejected (per-call hop taxes D6, single point of failure, wrong abstraction for differently-shaped gates - the service-mesh sidecar lesson). (2) **No gateway** (07 §5 terminology): plugin-to-plugin = direct calls; foreign middleware worlds = bridge plugins of any size (DDS gateway precedent, identity always a plugin under D26); external entry points = bridge plugins too; central traffic policy = deploy more bridges, never a kernel component. (3) **Cluster identity** (01 §6): every machine's host fully sovereign (autonomy = partition resilience); cross-machine access rides the carrier with local-identical syntax (D14); fleet orchestration (placement, version consistency, rolling updates) belongs to the orchestrator (vehicle SM / K8s-class), with ModuKit cooperating via the deploy manifest (packaging unit) and the idempotent install protocol (D28). No logical multi-machine host, no placement scheduler, no split-brain semantics - refused as identity-level scope.
- **Rationale**: adjudications 31-33 walked one-by-one. The recurring pattern: each buzzword (governance, gateway, discovery, cluster) maps to either an already-adjudicated mechanism restated, or a term discipline that prevents future re-litigation. Observability without gateways rides the ring (D19/D21/D18/D16/D17/D32): per-plugin flight recorders instead of door counters; multi-machine observability is sink topology, not infrastructure.
- **Reference**: `docs/modules/02-service-model.md` §1 (gate/audit clause), `docs/modules/07-transport-architecture.md` §5 (no-gateway terminology + observability note), `docs/modules/01-plugin-placement-model.md` §6 (cluster identity; old §6 renumbered to 7); D14 (carrier transparency), D26/D34 (gates/freeze/loopback), D19/D17/D18/D21/D16/D32 (ring-first observability); service-mesh sidecar reflection, Celix RSA complexity (celix.md 4.4), K8s/vehicle-SM boundary (general knowledge).
- **Re-review triggers**: a real fleet/customer requiring central call-time authorization (rehearse unified policy point with measured latency budget); a deployment needing multi-replica same-id services across machines (load balancing = carrier/bridge plugin hearing); an orchestrator integration (K8s Operator / vehicle SM) - documentation-level work, no kernel change.

## D36: Host identity, name resolution, communication boundaries (2026-10-12)

- **Decision**: two rulings from the multi-instance/communication brainstorm (votes C, C). (1) **host_id + qualified names + local-first resolution** (05 §2 host-level field, 02 §1 rules): optional deploy-level `host_id` (default = machine hostname; carrier collision - cloned machines - = startup warning forcing explicit distinct ids). Plugins keep contract names (D9, in `.proto`); cross-host addressing composes `host_id/name` - the prefix is a door plate, not a new contract (D13 single door intact). Resolution: unqualified = this host first, never looks outward when found locally; cross-host access always explicit (qualified) or explicitly wildcarded. Same-app multi-path replicas = same bundle under two host_ids, names never collide. Runtime renaming (ROS-style remapping) REJECTED - names are contract + deployment fact, nothing else; the ROS remapping tradition is the counter-example (softest contracts). Mainstream confirmation: DDS Domain ID, K8s namespace, systemd @-instances, service-mesh cluster names all put identity in deployment config, never in IDL; carrier endpoint config IS our Domain ID (different endpoints = physically unreachable). (2) **Communication boundaries = name discipline, zero machinery** (06 §2): same-host groups = component prefixes (`safety/*`) + subscribe discipline, hard permissions behind the multi-vendor trigger; global broadcast = unqualified names designed fleet-wide (`fleet.telemetry`) - wanting global is the author's explicit decision expressed in the name; same-app clusters = application-prefix namespaces (`app-a/*`); deliberate violation is malice, handled by capability gates/trust tiers (D26/D2), not naming.
- **Rationale**: adjudications 34-35 walked one-by-one from the multi-instance scenario matrix (single-host multi-instance, same-app multi-path, multi-machine). The scenario space collapsed once hosts have names: isolation and interconnection are both configuration and naming, never code. ROS remapping rejected to protect the D13 single-door promise (toolchain blindness to renamed topics); local-first default prevents dev-rig accidental cross-host coupling.
- **Reference**: `docs/modules/05-manifest-and-deployment.md` §2 (host_id field) + §8 deploy tier row; `docs/modules/02-service-model.md` §1 (name composition/resolution); `docs/modules/06-topics-and-bus.md` §2 (boundary discipline); D9/D13/D14/D34/D35; DDS Domain/partition, K8s namespace/DNS composition, systemd template units (general knowledge); ROS remapping (counter-example).
- **Re-review triggers**: first multi-vendor shared host (hard topic-group permissions hearing); host_id collision in a fleet with cloned images (naming convention enforcement); a real need for runtime renaming (re-hear against D13 with concrete toolchain-cost evidence); cross-host wildcard discovery service (explicit-opt-in directory, only if demanded).

## D37: Configuration layout, ConfigService hot lane, Web admin stance (2026-10-12)

- **Decision**: three rulings from the config-management brainstorm (votes C, C, C) plus their follow-up design rounds. (1) **Layout/precedence/effect** (05 §6.1): per-host file tree - runtime.toml (host itself: host_id/endpoints/budgets), deploy.toml (plugin instance values), overlay.toml (field overrides, optional), bundle manifest (author-owned, immutable on-site); precedence overlay > deploy > defaults; effect atomic unit = THE STARTUP OF WHAT IT DESCRIBES (plugin values->plugin restart, overlay edits->next explicit restart, host config->host restart, manifest->bundle replacement); no file watching, no half-applied state. Multi-version: missing keys take proto defaults, surplus stale keys warn (rollback-friendly), type mismatch fails resolve; schema migration is the author's job, no framework migration DSL. Config-sharing across hosts in writing forbidden; blue-green = two host_ids (D36 reuse). (2) **ConfigService hot lane** (05 §6.2, built at D29 trigger): set() gates = schema check (.proto free) + constraint check (proto extensions) + live-key verification + capability check (org.modukit.config-write, D26 +1) + change event publish (org.modukit.* names) + atomic Config snapshot swap (immutable, lockless); async write-back to overlay keeps the FILE as single truth (disk failure = alarm + old value on restart). RBAC deliberately thin: identity = bridge deployment declaration, NO account system year 1, role-to-key-prefix mapping in runtime.toml (prefix = D36 naming discipline as permission boundary); ABAC rejected trigger-gated; bridge identity authenticity rests on filesystem permissions; audit is forensic-grade NOT claimed (compliance-grade = external system trigger). Self-build boundary ~200 lines riding existing machinery, no RBAC framework dependency, no login/token system. (3) **Web admin stance** (05 §6.3-6.4): read-only views = D32 live-view page tabs (introspect only); Web write never in framework - files + version control are the only sanctioned write path (GitOps; K8s/rqt lessons); full Web admin = standalone tool hearing (RBAC+audit+double-confirm+git). AccessBase adjudicated: no submodule (TS stack + domain mismatch), no hosted plugin (authority conflict/file-as-truth + permission translation loss + lifecycle black box), audit-ledger FORMAT adopted (who/what/when/evidence, forwardable note to AccessBase AI); conditional path: external-authority mode (pluggable persistence + pure RBAC + stateless web) = candidate at standalone hearing. Admin web stack when that day comes: Svelte 5 + Vite + TS for form pages; Monaco + react-flow (React cabin) for the online IDE (D33 layers); monitoring/log storage never self-built (Grafana/Loki via our sinks); Foxglove stock panels first (D32); multi-stack allowed preferring separate-page isolation; single-stack collapse to React allowed at project day; never in host (D17).
- **Rationale**: adjudications 36-37 walked one-by-one; the hot-lane/permission/AccessBase/web-stack rounds were design follow-ups folded into the same entry. The recurring principle: configuration truth lives in FILES, effect lives in STARTUPS, permission lives in NAMING (prefixes), identity lives in DEPLOYMENT DECLARATIONS - zero new authorities created. AccessBase's own strength (self-authority product) is exactly what blocks hosting it, while its ledger discipline is exactly what transfers.
- **Reference**: `docs/modules/05-manifest-and-deployment.md` §6.1-6.4; D29 (config semantics/hot lane), D31 (TOML/no-second-truth), D32 (live view trigger/stack), D34 (duplicate-id, blue-green redirect), D35 (bridge/identity/audit), D36 (host_id/naming prefixes), D26 (capability word +1); kustomize/drop-in overlay pattern, K8s dashboard/kubectl division, GitOps posture, rqt-parameter anti-lesson, casbin/Keycloak (evaluated and declined), Grafana/Loki, Monaco/react-flow (de-facto standards, general knowledge).
- **Re-review triggers**: first `config_live` plugin (build ConfigService + RBAC + write-back per §6.2); first ops team refusing CLI (standalone web admin hearing - AccessBase external-authority candidate evaluated then); first real ABAC requirement (attribute-rule hearing); first compliance-grade audit requirement (external compliance system integration); admin web project day (stack collapse decision: Svelte+React cabins vs single React); migration-DSL demand across >=3 plugins (rehear).

## D38: Cordis/DSH study adoptions (2026-10-12)

- **Decision**: six adoptions + one cautionary entry from the Cordis + DeepSeek Harness profiles (docs/reference/cordis.md, deepseek-harness.md). Adopted: (1) `modukit config dump` - resolved effective config tree annotated by source layer (DSH --dump-config affordance), CLI attachment to D32/D37; (2) id-addressed overlay patches (config sections target plugin ids) - the shape fleet orchestrators replay (D35); (3) structured validation-failure format (offending plugin/key path/expected-vs-actual, one line per issue, D27 body as carrier) for D7 cross-check output; (4) "minimal" as a NAMED product profile (DSH sdk-minimal) - Stage-1 thin edge is a product shape, not an unfinished one; (5) plugin-settings UI folded into the D37 cfg-web hearing scope (DSH plugin-manager-as-product-surface); (6) generated config-catalog docs from the registry (DSH config-catalog/gen-doc-graphs) as a D23 CLI candidate. Cautionary entry: config never mounts code (DSH config-rows-mount-code rejected) - executable content arrives only as bundles through the contract door (D28/D13).
- **Rationale**: the study validated the thin-kernel ceiling (Cordis core 1,891 lines), layered-config universality (independent-stack convergence), and durable/live event separation (D16/D19) - all already adjudicated; the six adoptions are cheap affordances on top of existing machinery, and the single cautionary entry protects the D13 contract door from the one genuinely dangerous pattern in the reference set.
- **Reference**: `docs/reference/cordis.md`, `docs/reference/deepseek-harness.md`; D5 (minimal profile), D7/D27 (error format), D13/D28 (contract door vs config-mounts-code), D23/D32/D35/D37 (CLI/config/orchestrator/hearing landing spots).
- **Re-review triggers**: admin web project day (settings-UI scope from hearing #5); fleet orchestration day (id-patch replay format); config-catalog doc generation demand (D23 CLI candidate).

## D39: Unified web-admin blueprint (2026-10-12)

- **Decision**: the full-form admin web (seven sections: plugins/communication/services/debugging/logs/audit/settings) is DESIGNED now as the hearing exhibit for D37's standalone-tool path, built only at its trigger ladder. Shape: IDE skeleton + cockpit bays - fixed seven-section navigation, panel-based interiors; shell = Svelte 5 (nav + RBAC facade + identity bridge); bays = separately-built static packages on separate pages (D37 coexistence principle; microfrontend fallback only). Data law: every bay speaks exactly three protocols (introspect read / EventStream stream / ConfigService live-key write); new panels never add protocols - the web produces viewports, not data, host untouched (D17). Multi-host: host switcher fed by carrier discovery, panels annotated with host_id (D36). Sections map to existing machinery: plugins (D28 install flows), communication (D32 topology + D16 replay + D21 rates), services (D32 three-view graph + D18 edge table), debugging (D33 Monaco+react-flow IDE + D17 DAP shells + D16 replay control; NEW trigger: first remote-debugging need), logs (live via EventStream + historical via external Loki, we ship the sink), audit (ConfigService event replay + D35 governance events), settings (layer-annotated dump + live-key edit under D37 RBAC). Trigger ladder: D32 bell -> shell + three read-only sections; first remote-debugging need -> debugging bay; ops team -> write-path hearing + settings + RBAC; deployment scale -> Loki; compliance export -> audit format. References: DSH plugin-manager (D38), Foxglove-first (D32), Grafana embedded, VS Code Web, Portainer-class light consoles.
- **Rationale**: designed-at-leisure, built-at-need - the blueprint exists so the D37 hearing has a concrete exhibit and nobody re-architects under pressure. The three-protocol data law converts D17's "no bespoke protocols" from a prohibition into a generator: any future panel request must map to existing protocols or justify a new gate.
- **Reference**: `docs/modules/05-manifest-and-deployment.md` §6.5; D37 (stance/stack/coexistence), D32 (live view bell/cytoscape/Foxglove-first), D33 (IDE layers), D28/D16/D18/D19/D21/D35/D36 (section data sources); VS Code Web, Portainer, Foxglove, Grafana, DSH plugin-manager (general knowledge + profiles).
- **Re-review triggers**: trigger-ladder rungs as listed (D32 bell / first remote-debugging / ops team / Loki scale / compliance export); a panel requirement that cannot map to the three protocols (that is a NEW GATE proposal, hearing required); host-count growth making the host switcher a fleet map (orchestrator integration day).

## D40: Platform extension points, drain semantics, team tag (2026-10-12)

- **Decision**: two rulings from the OSGi-difference audit (votes C, C) plus four half-line patches and the OSGi verdict. (1) **Platform extension points = pre-registered platform service interfaces** (02 §4.1): the host registers its extension interfaces (transport factories, runner factories, resource stores - list in the ledger, D26 treatment) on the same handle table at startup; plugins implement them as ordinary provides; boot DAG orders by requires. No second registration channel ever (kernel-framework consensus: later-OSGi guidance, Celix/CppMS/Cordis all practice it; explicit extension-point systems are application-platform products like VS Code - we have <10 extension points, two orders below the threshold). Dependency semantics explicit: side-effect dependencies modeled AS SERVICES (readiness signal), no declarative injection; inter-plugin key-value blackboard REJECTED (shared = service). (2) **STOPPING drain semantics** (03 §1): refuse new calls (handle-table marked), let in-flight complete naturally, bounded by stop_timeout (D34 expiry on overrun) - the industry-converged three-step (Java ExecutorService/gRPC/K8s grace/Axum tonic all identical; OSGi's vague spec wording is the anti-lesson). Start-approval hook named, trigger-gated (03 §3.1). (3) **Team tag** (05 §2.1): optional manifest `team` label (default default) for audit/accounting aggregation only - NO permission semantics (access stays D37 prefix RBAC; label-as-permission explicitly forbidden); cross-check ignores it; introspect/analyzer outputs support group-by-team (query-layer join); organizational platform mode (central plugin-ecosystem governance) declared never-self-built - platform engineering product (D35 orchestrator side). **OSGi verdict**: every OSGi capability we lack is either a deliberate rejection (tracker/weaving/classloader/permission matrices - structurally harder answers exist) or a filed trigger; the two real gaps found are now closed; our supersets (placements, trust tiers, contracts, determinism) are exactly what OSGi cannot do.
- **Rationale**: adjudications 38-39 walked one-by-one after the difference audit. Both rulings are "write down the converged answer": extension points (every kernel framework does service-as-extension-point) and drain semantics (every ecosystem does refuse-new/finish-old/timeout). The team ruling adds a dimension without touching permissions - the K8s label/RBAC separation.
- **Reference**: `docs/modules/02-service-model.md` §4.1 + §5, `docs/modules/03-lifecycle-state-machine.md` §1 + §3.1, `docs/modules/05-manifest-and-deployment.md` §2.1; D4/D6/D13/D22/D26/D28/D34/D35/D36/D37; Java ExecutorService/gRPC graceful/K8s terminationGracePeriod (general knowledge); VS Code extension points vs kernel-framework practice (contrast).
- **Re-review triggers**: platform extension-interface list changes (D13 door, ledger treatment); first governance-policy requirement (start-approval hook authorship); first real ABAC/attribute requirement (D37 trigger stands); org-level plugin-ecosystem governance demand (redirect to platform engineering, D35).

## D41: DSL bridge - port hal-ir as ModuKit crates (2026-10-12; corrected twice)

- **Decision**: adjudication 45 walked A/B/C (recommended C: pinned git dependency); **maintainer first chose vendor (verbatim copy + provenance marker), then CORRECTED to PORT** - hal-ir is absorbed as first-class ModuKit crates at bridge-trigger day: renamed to modukit naming/structure/conventions, maintained as our own code, provenance note stating the AUDESYS origin commit. Rationale for porting over vendoring: a verbatim vendor stays foreign (alien conventions, doc drift, half-owned maintenance burden), while a port becomes genuinely ours - and "survive upstream death" is trivially satisfied when the code is simply ours. NOT a fork-and-track relationship: no upstream-tracking clause, no VENDOR.md - one absorption commit with provenance note, then normal ModuKit maintenance. Bridge wrapper crate (`modukit-dsl-bridge`, ~500 lines: HalProgram -> steppable execution unit) separate from the ported VM. The three trust-tier wrappers carry unchanged (exe-runner on D20 step clock default / wasm-packaged VM for untrusted - feasibility check first / topics for I/O, ring+counters for observability). Trigger unchanged: first industrial ST/FBD customer.
- **Rationale**: the maintainer's override (vendor -> port) is a judgment about AUDESYS's maintenance horizon - the code must be OURS outright, which porting satisfies absolutely (a verbatim vendor stays foreign: alien conventions, doc drift, half-owned maintenance). The C design's mechanics (three wrappers, step-clock, topics-I/O, ring observability, version pinning at merge) were not disputed and carry over; only the ownership form changed (absorbed code instead of pinned reference).
- **Reference**: `.refinfo/AUDESYS/crates/audesys-hal-ir` (2,560 lines, pure Rust); D33 (trigger, three layers), D25 (version-pinning discipline, applied at the absorption commit), D20/D10/D19/D21 (clock/IO/observability), D2 (wasm tier).
- **Re-review triggers**: bridge-trigger day (first industrial customer: execute the port into crates/ + wrapper crate + wasm-feasibility check); AUDESYS publishes hal-ir to crates.io (no effect - the port is already ours; note only); hal-ir upstream gains a ModuKit-needed fix (port the fix as a normal review).

## D42: Tag semantics - envelope by convention, run-values by publishing (2026-10-12)

- **Decision**: SCADA-style point/tag workflows are a topic USAGE discipline, not a mechanism. `modukit-api` (D52) ships `TagEnvelope<T>` {value, quality good|uncertain|bad, capture_ts} with generated TS/Lua/Python counterparts - voluntary envelope (bus never inspects payloads; D13 door is interfaces not policing), but enveloped topics render uniformly across panels/trends/replay. Run-value downlinks = ordinary publishes on the tag topic (D26 capability + D37 RBAC at the gate); config (D29) and run values are two lanes that never merge: transient shout vs durable intent, restarts keep one and forget the other. Deadband/change-filtering = publisher-side discipline; the bus stays dumb and fast. Rejected: central TagServer in the host (resident store + per-publish hop + D17/D5 double violation - center-history is a low-rate-world artifact), and free-for-all payloads (dialect drift, no uniform rendering).
- **Rationale**: adjudication 46 (vote C). The bus + naming discipline already covers name/type/pubsub/permission; only the quality-stamp shape was missing, and a library template closes it with zero kernel surface.
- **Reference**: `docs/modules/06-topics-and-bus.md` §3 (new; former 3-5 renumbered 4-6); D10/D13/D26/D29/D36/D37/D45; OPC UA quality triad, SCADA tag-server contrast (general knowledge).
- **Re-review triggers**: a plugin ecosystem that ignores envelopes long enough to want enforcement (rehear bus-side validation); 1kHz+ tag storms where publisher-side deadband ergonomics demand helpers (template utilities, not kernel).

## D43: Tag observation - bays, a history tool, debugger's domain (2026-10-12)

- **Decision**: tag observation rides named downstream surfaces only. (1) Tag table + trend curves are two BAYS of the D39 web blueprint (live half via EventStream, history half via the tool); (2) historical lookup is a CLI TOOL: `modukit history get <tag> --from --to` reads the mcap containers (D16) and emits CSV/JSON - rides the D23 CLI wagon, the host keeps NO resident history (D17 warehouse-free, rejected the in-host history service that would double the truth-store semantics); (3) tag breakpoints belong to debuggers (D17: DAP for native, runner hooks for scripts) - the bus never grows a stop-the-world hook; value-triggered action = watchdog plugin pattern (ordinary subscriber), never a rule engine (D38 config-mounts-code lesson); (4) single-tag first-step trace (who produces/consumes) = ordinary introspect query over the handle table; full causal chains trigger-gated.
- **Rationale**: adjudication 47 (vote C). Every SCADA-observed behavior mapped to existing machinery: live=bus, history=files+tool, break=debugger, interlock=plugin; the only new artifact is one CLI subcommand.
- **Reference**: `docs/modules/06-topics-and-bus.md` §3; D39 (bays), D16 (containers), D23 (wagon), D17 (constitution/DAP), D38 (cautionary); rqt/SCADA historical plugins, gdb watchpoints (analogies, general knowledge).
- **Re-review triggers**: first panel demand making tool-latency unacceptable (rehear resident-window query); first cross-machine causal-chain demand (trace propagation design); first rule-engine demand (redirect to watchdog plugin pattern).

## D44: Control panel and monitor ladder (2026-10-12)

- **Decision**: (1) **runtime control is a service, not a side door** - ledger-native control panel (03 §8): `start/stop/restart/reap` manual lifecycle ops, each the hand-cranked twin of an adjudicated automation (D3 restart family / D34 placement-specific expiry); `pause-publish` trigger-gated on the first topic-storm incident. Gates: identity (D37 bridge/local declarations) + capability word `org.modukit.control` (D26 +1); every action, denied included, lands as a ring event (D35 audit). Monitors wanting buttons press this exact panel - there is NO second control channel. (2) **monitor ladder**: year 1 ships `modukit status` (one-screen snapshot over the introspect trio, tens of lines) + ctl commands; TUI `modukit watch` (live htop-style states/resources/topology, ratatui - htop/k9s family, general knowledge) lands at the D32 bell; web bays ride the D39 ladder. Data law unchanged: monitors are pure readers of existing ledgers (D3 six-state machine, D22 resource books with honest dl n/a, D32 topology, D19 ring) - no new sensors; the monitor binary itself obeys the 03 §7 host lifecycle (oxmgr lesson: a watcher that ignores shutdown blinds the house).
- **Rationale**: direct maintainer vote (B) on the oxmgr-style monitor brainstorm - adopted without the seven-part walk (single clear verdict; options on the table were none/service/file-drop, file-drop violates D37's no-watching ruling). The control panel closes the last unadjudicated surface: operators could watch everything (D17-D22) but touch nothing manually; every button reuses automatic machinery so the kernel grows a facade, not a mechanism.
- **Reference**: `docs/modules/03-lifecycle-state-machine.md` §8 (new), `docs/modules/10-observability-and-debugging.md` §4 (ladder bullets); D3/D17/D21/D22/D26/D32/D34/D35/D37/D39; oxmgr TERM-ignoring precedent (PolyOrch edit-safety PIT-120/121 lineage, repo-mentioned); ratatui/htop/k9s (general knowledge).
- **Re-review triggers**: first topic-storm incident (build pause-publish); demand for per-plugin dl resource instrumentation (rehear D22 physics); remote hub monitoring across machines (that is a D39 deployment topology, not a new service - verify at bell).

## D45: Standard domain types - companion proto packs (2026-10-12)

- **Decision**: ModuKit publishes domain-standard message packages as NEUTRAL COMPANIONS: `modukit-types-<domain>` (first candidates vision: camera frames aligned to I420 vocabulary and D15 cargo lanes; motion: IMU/odometry aligned to D20 capture_ts discipline; diagnostics later). Each is an ordinary `.proto` package riding every existing gate - D12/D13 versioning/sentinels/fdset/codegen, D7 cross-check when declared in provides/requires - opt-in by authors, zero kernel involvement (whitepaper 6.1 no-business red line; D17 posture). A kernel built-in type table and never-shipping (field-by-field meetings per integration) were both rejected. Maintenance discipline: start each pack at <=5 messages from the first demos' real needs, grow on demand.
- **Rationale**: adjudication 48 (vote C) from the dora/ROS2 gap audit. Both references prove shared vocabularies are what make ecosystems interoperate (sensor_msgs, dora's ready camera/onnx nodes); our counter-move keeps the vocabulary OUT of the kernel while giving it the same contract gates as everything else. Dictionary, not grammar: types travel through the one door (D13).
- **Reference**: `docs/architecture.md` 8 (companion packs paragraph); D12/D13/D15/D20/I420 vocabulary; ROS2 sensor_msgs, dora type ecosystem (general knowledge + profiles).
- **Re-review triggers**: first cross-application integration needing shared messages (cut the vision pack); external contributions wanting pack semantics changes (D12 breaking gate exercise); a pack growing past its demo-driven scope (committee problem surfaces - split or version).

## D46: Job progress - one latest-value topic per token (2026-10-12)

- **Decision**: long-running jobs report mid-flight progress on a DEDICATED latest-value topic named by discipline: `org.modukit.job.<token>` (D36 reserved namespace, third usage precedent after config events D29 and system topics). Payload shape is the plugin's own proto (percent, counters, stage strings - whatever); the kernel routes and NEVER interprets (D17). Completion and cancellation stay on the existing D6 event path; this channel is progress-only. Panels (D39 bays) and watch (D44) resolve progress with one rule: job -> its topic; cross-plugin progress normalization is left to apps that choose compatible shapes. Rejected: no discipline (ten plugins, ten topic names, per-panel config) and kernel progress protocol (the kernel decoding "60%" semantics = business in the kernel).
- **Rationale**: adjudication 49 (vote C) - the gap-audit named job feedback as a half-gap against ROS2 actionlib's goal/feedback/result trio; latest-value QoS (D10) makes late-joiner progress free, so the fix is three lines of naming discipline, zero machinery.
- **Reference**: `docs/modules/02-service-model.md` 4 (progress paragraph); D6 (job token/events/cancel), D10 (latest-value), D36 (reserved names), D17 (route-not-interpret). ROS2 actionlib feedback streams (general knowledge).
- **Re-review triggers**: first panel needing cross-plugin progress bars (shape-convention appendix for common job kinds); jobs with progress storms (rate-cap discussion reuses D34 storm trigger).

## D47: Failover pairs - hot standby free via ranking, cold named and gated (2026-10-12)

- **Decision**: failover splits by cost. HOT standby is free TODAY: two providers of the same service with different ranks (D4's reserved-ranking invariant was designed for exactly this; rank = selection order, not permission - stated to prevent misuse). COLD standby (bring the backup up when the primary hits Failed) is NAMED only, trigger-gated on the first real degraded-topology requirement; at its bell it assembles exclusively from stock parts: D3 Failed event -> a start decision through the same gate family as D40's approval hook -> lazy activation in its purpose-specific form (D33's deferred general knob gets its first legitimate use) -> every switch lands on the ring (D35/D36 audit). A general condition-startup DSL (ROS2-launch style if-this-then-start) is REJECTED outright: config-mounts-logic, twice-ruled (D38 cautionary + D29/D37 lane discipline) - plugins may not hand-roll launch rules engines either.
- **Rationale**: adjudication 50 (vote C) from the ROS2 gap audit. Most real needs are hot primary/backup (already expressible); the cold-start case is genuinely new mechanism, so it gets a construction recipe instead of either extreme (silence or a rules language). Naming kills the "first desperate person builds a DSL" drift.
- **Reference**: `docs/modules/03-lifecycle-state-machine.md` 3 (failover pairs paragraph); D4 (ranking), D3 (Failed event), D40 (start-approval gate), D33 (lazy activation deferred), D35/D36 (audit on ring), D38 (no-logic-in-config precedent). ROS2 launch conditionals (general knowledge, rejected reference).
- **Re-review triggers**: first degraded-topology requirement (build cold standby from the named stock parts); rank semantics used as permission anywhere (correct via this entry); a plugin attempting launch-rule DSL (point to this rejection).

## D48: Protocol documentation automation (2026-10-12; re-filed same day - voted as menu adjudication 40, records lost in a failed batch commit, re-created verbatim per maintainer audit ruling A)

- **Decision**: reference-style documentation is a BUILD ARTIFACT generated from the registry, never hand-maintained: three generators ride the D23 CLI wagon - `modukit doc config` (config catalog: plugin Config schemas, defaults, live-key markers; D37), `modukit doc services` (service/method/error-code reference from the ledger + fdset; D27 codes included), `modukit doc topics` (topics, payload types, QoS discipline). Type definitions ship from the same machine: TS interfaces generated from proto (feeding the D39 admin web and D33 component route - frontend types are proto truth, never hand-written). CI gate: generated artifacts must match the repo copies exactly (regen-diff family, same as the D4 contract gates) - a stale doc fails the build, so an outdated map can never reach main. Each artifact carries a version stamp (proto revision + generation time). Narrative/tutorial docs remain hand-written by deliberate boundary: this ruling covers reference-class output only.
- **Rationale**: adjudication 40 (vote C). Drift between docs and contracts is the classic documentation debt; the registry already holds every fact, so generation is nearly free and the regen-diff gate is existing machinery. DSH config-catalog + generated capability-seam graphs are the industry precedent (adopted as study adoptions D38, now formalized).
- **Reference**: `docs/modules/04-contract-and-codegen.md` (generation section); D13/D12 (fdset), D23 (CLI wagon), D38 (config-catalog candidate), D32 (same-family generated artifacts); DSH config-catalog precedent.
- **Re-review triggers**: narrative-doc demands that generators cannot serve; a doc consumer needing non-markdown formats (add a renderer, not a hand path).

## D49: Recording storage tiers, quota, shards (2026-10-12; re-filed same day - voted as menu adjudication 41, records lost in a failed batch commit, re-created per audit ruling A)

- **Decision**: recording storage gets a three-tier retention ladder with quota budgeting and rolling shards. Tiers on every recording session: `debug` (default, evicted first, days-scale), `evidence` (protected, weeks-scale, manual delete only after review), `golden` (never auto-evicted; incident/acceptance recordings - delete is a deliberate act). Eviction order = lowest tier first, then oldest-first within tier. Quota: total recording budget configured in deploy-TOML (bytes or disk fraction) with per-tier shares; when the budget is exhausted, lowest-tier oldest files are evicted; if nothing evictable remains, recording PAUSES with an alarm event on the ring (D19 - honest absence, the D16 gap philosophy continued); golden is never overwritten by the quota enforcer. Shards: rolling size cap per file (default ~256MB) + session boundaries, so replay/upload never needs to parse a multi-GB file for ten minutes of footage. Implementation is userspace file management (a deletion scheduler + budget counter, hundreds of lines) riding the D16 recorder - no kernel surface.
- **Rationale**: adjudication 41 (vote C). Vehicle disks are small; an unbounded recorder is a system-level incident, while undifferentiated retention loses the golden evidence that justifies recording at all. Black-box tiered retention is century-old industry practice.
- **Reference**: `docs/modules/09-recording-and-replay.md` (policy section extension); D16 (recorder semantics, gap honesty), D19 (alarm events); dashcam/flight-recorder tiered retention (general knowledge).
- **Re-review triggers**: first fleet demand for cross-machine retention sync (orchestrator-side, D35 posture); golden tier growth beyond budget (an explicit capacity decision, not a default).

## D50: Local check gate now, CI at Stage-1 revival (2026-10-12; re-filed same day - voted as menu adjudication 42, records lost in a failed batch commit, re-created per audit ruling A)

- **Decision**: the quality gate lands in two stages. NOW: `scripts/check.sh` - five fast local checks (fmt --check, clippy -D warnings, cargo test, C1 canonical grep, skill-lint), each skipping itself cleanly when its target is absent (empty repo = green), total runtime seconds; it replaces the dangling gate.sh/scan-hardcode.sh references in rules (those files never existed; the gate.sh/scan-hardcode.sh entries of the M7 family retired for real - the ~/.claude and See-skill subfamilies stay open per M7). Coverage tool: cargo-llvm-cov (tarpaulin successor - faster, maintained); coverage gates are STAGED - no hard gate while Stage-1 is parked, 60% soft gate after the first real crate lands, 80% hard gate once interfaces stabilize (prevents metric-chasing tests). CI (GitHub Actions or equivalent) is part of the Stage-1 revival trigger: first crate day wires the same script into CI - one script, zero drift between local and CI. cargo audit rides CI, not local.
- **Rationale**: adjudication 42 (vote C). The 80% rule in testing.md was paper until now; a seconds-local gate gives it teeth immediately, while a full CI rig on a zero-source repo would be theater. Staged coverage avoids the metric-pollution trap.
- **Reference**: `scripts/check.sh` (created by this ruling; realized 2026-10-13 by the doc-audit fix batch - the failed 10-12 batch commit had swallowed the artifacts, audit F1 restored only the record); .agents/rules/common/testing.md (coverage staging), code-review.md + development-workflow.md (staged coverage + inline secret grep), edit-safety.md (gate.sh->check.sh citations); AGENTS.md COMMANDS + status.md Verification row; cargo-llvm-cov (community consensus successor, general knowledge).
- **Re-review triggers**: Stage-1 revival day (wire CI + 60% soft gate); interface-stable milestone (raise to 80% hard); first external contributor (verify CI is live before merge rights).

## D51: Kernel error-code dictionary - 14 entries, domain sentinels (2026-10-12; re-filed same day - voted as menu adjudication 43, records lost in a failed batch commit, re-created per audit ruling A. This entry is the vocabulary instantiation of the D27 error model - mechanism unchanged, only the entry list and value allocation frozen here)

- **Decision**: the kernel dictionary in `org.modukit.runtime.proto` opens with 14 entries, every one a direct translation of an adjudicated mechanism. Lifecycle domain: MANIFEST_INVALID, DEPENDENCY_MISSING, DEPENDENCY_CYCLE, START_TIMEOUT, START_REJECTED (reserved for the D40 start-approval hook), STOP_TIMEOUT. Contract domain: ABI_MISMATCH, CONTRACT_VIOLATION (D7 cross-check failure), SCHEMA_INVALID (D37 config validation failure). Runtime domain: NOT_FOUND, EPOCH_EXPIRED (D14), CARRIER_UNREACHABLE (D11). Resource domain: QUOTA_EXCEEDED (D22), CAPABILITY_DENIED (D26). Naming: SCREAMING_SNAKE, no abbreviations. Allocation: enums contiguous per domain, each domain tail padded with RESERVED_n sentinels; additions only into sentinel slots; deprecated entries keep name+value frozen (marked reserved) - the D12 enum discipline applied to this dictionary, so additions never break ABI and the D27 breaking-gate has a concrete criterion. Values stay in the 16-bit range; author code spaces are separate (D27 two-dictionary rule).
- **Rationale**: adjudication 43 (vote C). A thin, fully-sourced dictionary beats a speculative fat one (dead codes) and an unruled stub (uncontrolled ABI pressure); every entry audits back to its mechanism.
- **Reference**: `docs/modules/04-contract-and-codegen.md` (D27 section - this entry instantiates it); D27 (error model), D7/D11/D14/D22/D26/D34/D37/D40 (each entry's mechanism of origin); proto enum ABI discipline (general knowledge).
- **Re-review triggers**: a 15th mechanism arriving (add via sentinel, list the mechanism here); wasm/multi-host mechanisms landing (their codes join as new domains); a code becoming meaningless (freeze reserved, never reuse).
- **D83 tail-add (2026-12-18, H8):** `CONFIG_INVALID = 28` (header `MODUKIT_CONFIG_INVALID = 28`) appended to the D51 dictionary tail; emitted when persisted config load fails; header comment now says 20-name enum.

## D52: SDK package layout - api/testing/cli three-crate split (2026-10-12; re-filed same day - voted as menu adjudication 44, records lost in a failed batch commit, re-created per audit ruling A)

- **Decision**: the author-facing surface splits into three crates, matching cargo-ecosystem convention. `modukit-api` (the only hard dependency for plugin authors): Config/Event types, derive macros, Context trait, re-exports of generated proto types (the TagEnvelope template D42 and the config derive D29 live here) - seconds-level compile, near-zero deps. `modukit-testing` (dev-dependencies only, never in release artifacts): the D24 testhost face (dummy bus, step clock, fold-checker, fixture feed). `modukit-cli` (standalone bin, not a dependency): the D23 wagon - new/build/graph/doc/inspect/history/ctl. Runtime machinery (runners, C ABI, fdset) is HOST-side - dl plugin authors never touch it. Script-language SDKs (D33 triggers) ride their runners as single-file modules; TS types come from proto generation (D48). Versioning: api and cli version independently; testing follows api.
- **Rationale**: adjudication 44 (vote C). One-fat-crate taxes every plugin with testhost/CLI deps and feature-matrix sprawl; five-fragment-crate taxes authors with version hell. The three-way split is the tokio/axum/serde-family convention (general knowledge) - one dependency, one optional dev-dep, one tool.
- **Reference**: `docs/architecture.md` §11 row (author-side package layout; the §8 crate plan stays untouched - workspace scaffolding is a Stage-1 trigger); D13 (generated re-exports), D23/D24/D32/D42/D48 (contents landing in each crate); tokio/axum crate-split convention (general knowledge).
- **Re-review triggers**: a fourth crate demand (builder/codegen split) when weights justify; wasm plugin authors needing an api subset (feature gate, not a new crate).

## D53: RESERVED (numbering gap - allocated during the doc-audit F1 discussion, never carried a ruling)

- **Status**: RESERVED. The number was temporarily used during the F1 phantom-five adjudication discussion (a provisional assignment that was superseded when the phantom five were re-filed as D48-D52). D53 carries no decision; the next real ruling was D54 (2026-10-12; the earlier "takes D55" wording predates D54 landing and was corrected at the 2026-10-15 audit), and this entry remains as a tombstone so the D-contiguity invariant stays mechanical.


## D54: Node/Web plugin capability surface - net-listen, net-connect, workdir (2026-10-12)

- **Decision**: three capability words (D26 vocabulary 10 -> 13) close the naming gaps that D51's Node-exe-plugin ruling opened, each guarding one verb: (1) `org.modukit.net-listen` - bind a port; port/bind-address live in deploy-TOML `[net] listen` (default 127.0.0.1 loopback; 0.0.0.0 or a routable IP is an explicit ops decision), format verified by the D7 cross-check; multi-instance port conflicts are OS facts (startup FAILS into D3 policy, host does not arbitrate). (2) `org.modukit.net-connect` - outbound calls to third-party APIs; optional target allowlist in deploy config; deliberately SEPARATE from net-listen (minimum-privilege: a read-only telemetry uploader needs connect, a dashboard plugin needs listen - neither implies the other). (3) `org.modukit.workdir` - the host initializes exactly ONE writable directory per plugin, `<data-root>/<plugin-id>/` (location configurable in deploy, boundary not): SQLite, caches, upload staging live here; crossing out = denied; uninstalling the plugin removes the directory (one semantic point); data corruption inside it is the plugin's own business (documented, host does not babysit). All three ride the existing D26 machinery: declared in manifest, frozen at install (D34), audited on the ring allow/deny (D35), minimum grant. Direction clarification (whitepaper tech-stack row): napi-rs's sole sanctioned use is BINDING direction (external JS calling our C ABI, modukit-js) - never EMBEDDING a JS engine into the host (D51 ruled). The three words apply equally to any exe plugin (Rust included) - Node gets no special privilege, the words merely name what every exe placement implicitly needed. Implementation rides the first Node/Web plugin trigger (D51's); the vocabulary rows land now.
- **Rationale**: adjudication 52 (vote C) from the Node/Web integration brainstorm. The alternative shapes fail known tests: no-words dies by minimum-privilege (Obsidian silent-port criticism), one-fat-word dies by granularity (audit becomes porridge). Home Assistant manifest capabilities / K8s explicit Service exposure / Android per-permission requests are the same discipline (general knowledge). Defaults are conservative (loopback, no connect, no workdir without the word) so an undeclared plugin can still run and compute - it just cannot touch the outside.
- **Reference**: `docs/architecture.md` D26 row (grown to 13); D51 (Node exe plugin ruling this implements); D2/D26/D28/D34/D35/D37 (all gates unchanged); Home Assistant/K8s/Android capability declaration precedents (general knowledge); Obsidian silent-port criticism (counter-example).
- **Re-review triggers**: first Node/Web plugin landing (implement the three gate checks); a plugin needing multi-port or UNIX-socket listening (extend net-listen value grammar, not a new word); a legitimate need for cross-plugin shared writable space (that is a service, D40 blackboard rejection stands); filesystem quota per workdir (D22 extension hearing when disk accounting is demanded).

## D55: Build-to-bundle, dependency privatization, content-addressed dedup (2026-10-12)

- **Decision**: the build endpoint for a plugin is a DEPLOY-READY BUNDLE (colcon's install/-shape insight, Android APK / Docker image / Nix store consensus), delivered by a framework PACKAGER - never a framework builder. (1) **`modukit build`** (split out of the D23 CLI wagon, first-class now): detects the author's build system (CMakeLists/Cargo.toml/build.zig...) -> builds into a temp area -> ASSEMBLES the standard bundle layout (modukit.toml + artifact + lib/ + vendor/ + resources/ + proto, per D55/D28 spec) -> locks RPATH ($ORIGIN-relative) -> collects dependencies -> content-addresses large files -> emits hash manifest -> output directly installable by the D28 protocol. The framework is a packager, not a builder: the author's build system remains their territory. (2) **Dependency privatization, four classes**: private/static deps build INTO the plugin (zero conflict); OS base libs (libc/libstdc++/libm - documented whitelist) come from the OS; dynamically-linked third-party libs go into the bundle's `lib/` with RPATH locked to $ORIGIN-relative paths (per-plugin private copies - OpenCV 3 and 4 coexist on one host); script deps (venv/node_modules) sit in the bundle's `vendor/` (Home Assistant venv / Homebridge node_modules precedent). No dependency version ranges (D33) - privatization removes the negotiation need; host/base ABI version (min_host, D7) stays the only declared dependency. (3) **Content-addressed dedup** (Docker layers/Nix/ostree/WinSxS/git consensus): packaging/build tool stores files >1MB by sha256 in `.modukit/objects/<hash>` and leaves hardlinks in bundles - logical privacy, physical sharing (same-inode cross-process code-segment sharing is the OS's free lunch, documented in 07); installed files get read-only bits (444) plus load-time hash re-verification (tamper = D7-family red card); uninstall deletes links, filesystem refcount retires the object. (4) **Versioning interplay unchanged**: duplicate-id install stays rejected (D34); blue-green = two host_ids (D37); parallel_ok remains the Stage-2 exception valve. Cross-machine dedup is the orchestrator's business (D35 posture) - our bundles are dedup-FORMAT-ready. colcon's setup.bash environment-chaining is deliberately absent: the host is the loader and computes its own paths.
- **Rationale**: direct maintainer vote (build-to-bundle question + dependency-conflict brainstorm, single adopted shape). The four-class dependency taxonomy puts every known conflict source either inside a private boundary (classes 1/3/4) or under OS responsibility (class 2 whitelist); content-addressing converts the size tax into a manifest tax and terminates version-negotiation by hash-equivalence (stricter than soname). colcon adoption is the shape, not the machinery: build endpoint = installable artifact is the universal deployment-ecosystem pattern.
- **Reference**: `docs/modules/05-manifest-and-deployment.md` (D28 bundle form + this ruling's layout/detail), `docs/architecture.md` 8; D28/D33/D34/D37/D42 (L1 objects are mcap siblings in spirit), D45; colcon install/ layout, Android APK, Docker layers, Nix/ostree/WinSxS content addressing, Home Assistant venv / Homebridge node_modules (general knowledge + ecosystem consensus).
- **Re-review triggers**: packaging-CLI day (D28's own trigger: `modukit pack` archive format + compression strategy - the directory form is already live); first exotic build system the detector cannot classify (extend detection, never enter the builder); a plugin needing a SECOND writable directory or shared writable space (rejected, D40/D54 posture); per-object disk accounting demand (D22 extension hearing); first statically-linked plugin shipping a broken gc-sections build (L0 discipline hearing - advisory stays advisory).

## D56: ROS 2 DDS network exposure - net-listen grammar extension (2026-10-13)

- **Decision**: DDS-speaking exe plugins (rclcpp and kin) declare their native discovery surface by EXTENDING the `org.modukit.net-listen` value grammar with two new forms: PORT RANGES (`7400-7600` - DDS derives per-participant ports dynamically inside this band; the author cannot name them in advance) and MULTICAST GROUP JOINS (`239.255.0.1`). No new capability word - the vocabulary stays 13; this exercises D54's own re-review clause ("multi-port -> extend the value grammar, never a new word"). Bind-address rules unchanged (default loopback; routable exposure stays an explicit ops decision in deploy `[net] listen`). Coarse per-middleware words (`org.modukit.dds-transport`) rejected: they re-invent the port range behind a name (any enforcement answer is again "the range"), turn audit into porridge, and open a one-word-per-middleware floodgate; implicit allow dies on minimum privilege (D54). Industry cross-check: app platforms (Android INTERNET, snap network-bind) use coarse words because enforcement is a sandbox bit and the reader is an end user; deployment-grade layers put port RANGES in deploy config (Docker `-p` ranges, K8s NetworkPolicy endPort) - our declare+audit model matches the latter tier.
- **Rationale**: multicast join is the same verb as bind (occupying a network endpoint); the grammar extension costs zero new machinery (same D26 gate, same install freeze, same ring audit); a range grant is coarser than a single port - that is DDS's dynamic-port reality, not a design flaw, and it is recorded honestly on the ring.
- **Reference**: `docs/modules/05-manifest-and-deployment.md` 2.2 + 9; D54 (value-grammar clause), D26 (machinery), D25/D11 (kernel never speaks DDS; bridge interop unaffected); RTPS discovery ports 7400-7600 / 239.255.0.1 (spec-level general knowledge, not line-verified); Docker/K8s/snap/Android network-permission shapes (general knowledge).
- **Re-review triggers**: first ROS 2 plugin install (grammar forms land in the D7 cross-check); a middleware needing something beyond bind+join (UNIX sockets are already named in D54's clause).

## D57: pixi/conda environments - class four placement, static-injection activation with activate-script escape hatch (2026-10-13)

- **Decision**: two rulings from the ROS 2/pixi brainstorm (votes: A; A+C dual-track). (a) PLACEMENT: a pixi/conda environment (RoboStack ROS 2, 1-3GB) rides D55's dependency class FOUR - the author-environment-manager output tree lands in the bundle's `vendor/` (pixi-pack/pixi-unpack output shape: `env/` + `activate.sh`, self-contained, no conda needed at the target); `pixi.lock` ships in the bundle as the pin, satisfying no-version-ranges (D33) by construction; GB-size environments are the content-addressed dedup's main stage (D55), never a reason to skip packaging (Docker layers/Nix store consensus: size is a dedup problem, not a don't-package problem). `activate.sh` stays in the bundle but is consumed only by the escape-hatch mode. (b) ACTIVATION: DEFAULT = host STATIC injection - the host computes PATH / LD_LIBRARY_PATH (+DYLD_LIBRARY_PATH on mac) / CONDA_PREFIX / AMENT_PREFIX_PATH / PYTHONPATH from the single conda prefix plus manifest `[env]` declared extras; conda activate.d scripts are NOT run (feasible because RoboStack/conda is single-prefix, unlike overlay-chained native ROS 2). ESCAPE HATCH = manifest `env_mode = "activate-script"` (opt-in, wrapper contents ring-audited per D35): the host generates a wrapper that sources the bundle's activate.sh and execs the plugin - the script runs in the PLUGIN's process, never the host's. PERMANENT EXCLUSION: the host process never executes bundle-borne shell (the "host runs activate.d itself" shape is dead) - mainstream deployers all run activation scripts inside a trusted boundary (container/OS-installed setup.bash); our boundary is the spawn line, and D55's "the host is the loader" stays the default-mode law. A one-time activation-diff experiment is mandatory at the first real ROS 2 plugin (source activate.sh manually, diff against static injection; cosmetic deltas -> static stands; load-bearing activate.d work found -> escape-hatch promotion hearing).
- **Rationale**: static injection is fully enumerable before spawn (the hard currency of a declare+audit host), deterministic across launches, and shell-free on all three platforms; the escape hatch is the honest form of "the plugin carries its own environment semantics" without letting bundle code run inside the host; conda's own tooling (pixi run) proves scripts are the ecosystem's native activation form - we adopt the semantics selectively, never the in-host execution.
- **Reference**: `docs/modules/05-manifest-and-deployment.md` 9; D55 (class four + dedup), D54 (workdir), D34 (signals reach the plugin process directly in default mode), D35 (wrapper audit); pixi-pack README (env/ + activate.sh, target needs no conda - fetched 2026-10-13), RoboStack (linux/macos/windows distro matrix), `pixi run` runs activate.d by design (semantic delta documented for authors).
- **Re-review triggers**: first real ROS 2 plugin (the activation-diff experiment above); a vendor/ environment with practical dedup ratio near 1 (per-bundle duplication cost hearing); Windows activate.d breakage reports from the escape-hatch path.

## D58: build recipe delegation - modukit build executes author-declared command strings (2026-10-13)

- **Decision**: for pixi/colcon (and any future exotic ecosystem: bazel, nix), `modukit build` does NOT grow ecosystem intelligence. modukit.toml `[build]` carries author-declared recipe strings (e.g. `build_cmd = "pixi run colcon build"`, `env_pack_cmd = "pixi-pack ..."`) plus artifact paths; `modukit build` = execute recipe -> assemble the standard bundle (D55 pipeline) -> verify. The framework runs strings; it does not learn colcon workspace shapes, ament package types, or pixi-pack flags - D55's "packager, never a builder" extended: not even a ROS-literate builder wrapper. Recipes ship in D23 templates (`modukit new --template ros2` yields a working pixi recipe); recipe errors are the author's (command output passes through verbatim). Detection still auto-classifies known systems (Cargo.toml/CMakeLists) - the recipe path is the general escape from the detector, not a replacement for it. Full-managed native recipes (detect pixi.toml -> hardcode a colcon pipeline) rejected: colcon workspace diversity (single/multi/nested, symlink-install variants) makes the managed recipe unwriteable-exhaustively and makes every upstream layout change our maintenance bill.
- **Rationale**: recipe delegation keeps the one-command author experience while ecosystem knowledge lives in versioned templates instead of framework code; the same mechanism carries bazel/nix/whatever later for free; error attribution stays with the tool the author actually invoked.
- **Reference**: `docs/modules/05-manifest-and-deployment.md` 6.6 + 9; D55 (packager law - this is its detect-and-invoke clause made explicit), D23 (template wagon); colcon workspace shape diversity (ecosystem knowledge).
- **Re-review triggers**: a recipe need beyond flat strings (env/cwd/step dependencies -> upgrade to a small recipe schema, still zero ecosystem knowledge); ros2-pixi template maintenance ownership.

## D59: ROS site settings - deploy-TOML `[ros2]` table (2026-10-13)

- **Decision**: `ROS_DOMAIN_ID`, `RMW_IMPLEMENTATION`, `ROS_LOCALHOST_ONLY` (and kin) are SITE deployment facts, declared in a deploy-TOML `[ros2]` table and translated by the host into environment variables injected through D57's static path. This is host_id logic (D36) applied to the network domain: an isolation boundary of THIS deployment, chosen by ops, never baked into the bundle (the bundle is an artifact, not config - D37's file-is-truth spirit), never set per-plugin by authors. All ROS plugins on one host share the domain by construction - consistency is the host's guarantee, typo-split fleets impossible. Manifest `[env]` stays for plugin-owned variables and never carries domain-class site values. Bridge plugins read the same `[ros2]` table like any plugin (no special path). Future middleware site-facts (SOME-IP et al.) get their own table or a generalized section when a real second species arrives - named trigger, not now. Manifest-baked defaults with deploy overrides rejected (decision power inverted: the site owns the domain, the author does not); per-author raw `[env]` declarations rejected for this class (static, per-plugin, consistency-unsafe).
- **Reference**: `docs/modules/05-manifest-and-deployment.md` 8 + 9; D36 (identity = deployment fact, runtime renaming rejected), D54 (network exposure in deploy `[net]` - the shape precedent), D57 (injection path), D37 (bundle is artifact); ROS official guidance (domain per site - general knowledge).
- **Re-review triggers**: first multi-domain host (per-plugin domain override demand at the deploy tier); second middleware with site-facts (generalize the table or add a sibling).

## D60: ROS lifecycle note + knowledge-placement discipline (2026-10-13)

- **Decision**: two closures, deliberately NOT new machinery. (a) LIFECYCLE: ROS 2 exe plugins are ordinary exe plugins under D34 - default stop_timeout 2s applies; documented RECOMMENDED deploy override for rclcpp plugins = 3s (graceful DDS participant departure usually takes sub-second to a few seconds - an ops suggestion recorded in docs, not a mechanism; the override channel already exists in deploy config). (b) DISCIPLINE: ROS/domain knowledge lives in templates, recipes, and author declarations - NEVER in the host (the host never links rclcpp, never parses colcon workspaces, never runs activate.d itself). This is D25/D11's bridge-only doctrine mirrored onto the build/deploy side: the host stays middleware-illiterate BY CONSTRUCTION. Recorded at D-level because it gates review of every future ecosystem-integration patch; a standalone "graceful-exit budget" D was rejected as ledger inflation (the content is one advisory line referencing D34), and a docs-only shape was rejected because the five real rulings need D-records anyway.
- **Reference**: `docs/modules/05-manifest-and-deployment.md` 9; D34 (stop_timeout semantics + expiry per placement), D25/D11 (kernel never speaks DDS), D57/D58 (the disciplines this mirrors); rclcpp shutdown/DDS-departure timing (general knowledge, not benchmarked).
- **Re-review triggers**: any integration patch proposing to teach the host a ROS fact (reject at review, cite this record); measured graceful-exit p99 exceeding the advisory at a real site (ops-guidance update, not a D34 change).

## D61: Foxglove interop - live bridge, gated writeback, per-bridge mapping, SDK residence (2026-10-13)

- **Decision**: four rulings (votes A / A / A / C) plus two no-contest boundaries, one record - all four are faces of a single artifact (the foxglove-ws bridge plugin). (a) RECORDING UNCHANGED (vote A): the D16 recorder stays ours (three-part self-describing header, honest gap stats, D49 retention, dual-encoding doctrine all live in OUR header - the Foxglove SDK log-format cannot carry them); encoding layer = the neutral mcap crate; foxglove-sdk never enters the recording path; the D17 acceptance line ("a Stage-2 recording must open in Foxglove Studio") makes Studio a consumer, never the producer. Industry cross-check: every mainstream stack keeps its own recorder over the open mcap/rosbag container (ros2 bag record, Autoware, gstreamer/OBS); Foxglove itself writes mcap via the open library, not a private lock - recording is the legal archive, never outsourced to a viewing tool. (b) LIVE PLANE (vote A): a BRIDGE PLUGIN implements the Foxglove WebSocket protocol by embedding the foxglove-sdk (MIT, Rust) WebSocket server and translating ModuKit topics to Foxglove schemas - the app connects unchanged (ws://host:port) with every stock panel lit. Shape is pre-fabricated by D11/D35: external world = bridge plugin, manifest-gated (net-listen for the WS port + export allowlist), copy boundary (zero-copy never crosses), ring-audited; D32's "Foxglove stock panels first" and modules/10's "Foxglove live bridge" EventStream consumer are the canon hooks this instantiates. Chained-bridge alternative (zenoh-bridge-ros2dds -> DDS -> foxglove bridge) rejected: two hops of DDS serialization tax, only works in ROS-deployed sites, ROS-typing our proto topics resurrects the D25 worldview tax - the SDK server IS the mainstream non-ROS path (Foxglove's own docs name it for custom stacks). (c) WRITEBACK (vote A): every app-originated write (publish / service call / parameter set) crosses as an ORDINARY CLIENT through existing gates - publish through the D10 object table (D26 export/import + rate limits), service calls through normal D4/D9 resolution, parameter writes through the D37 ConfigService four-gate; NO debug exemption (the second control channel D44 rejected); the bridge without declared write capabilities is read-only by construction (which is exactly the "default deny" coarse option, available for free inside the fine-grained gates). Industry cross-check: ROS 2 participants, K8s dashboards, database GUIs - tools hold identities, identities hold permissions, writes go through the front door; local DevTools privileges are locked by physical boundary (localhost), a network bridge has no such boundary. (d) MAPPING TABLE (vote C = A + trigger): each bridge carries its own type-mapping table per D11 verbatim (unmapped topics are not exported - default zero); PROMOTION TRIGGER: the second bridge or second visualization ecosystem appears -> promote the shared mappings into a central dictionary pack (modukit-types-foxglove, D45 dictionary-not-grammar form) before the third copy is written - the OTel "extract after duplication" sequence, pinned. Central pack NOW rejected as YAGNI for a single consumer (D45 already refused that impulse; D52 SDK-face freeze would apply). (e) SDK RESIDENCE (no-contest): foxglove-sdk lives ONLY inside bridge plugins, never in the host link domain - D60's middleware-illiterate-host discipline mirrored; a WS server inside the host would bypass the D26 net-listen gate (host listening is not capability-checked = audit blindness). (f) UPLOAD (no-contest): Foxlet / Data Platform are SITE-side deployments (data-exfiltration decision = ops signature, Grafana/Loki never-self-built law); recorded mcap is an ordinary file outside D30's window - Foxlet reads it, ModuKit is uninvolved. Ledger shape: one record, D37 style - the four rulings are four faces of one bridge; splitting would maximise cross-reference density, not clarity (the D56-D60 five-way split crossed five domains; this one touches one artifact).
- **Rationale**: the bridge instantiates every prior doctrine rather than inventing new machinery (zero kernel changes, zero new capability words); Foxglove becomes a first-class observability consumer exactly as D16/D17/D32/D39 planned, with the app's full panel set lit for free and the trust boundary (spawn line + capability freeze + ring audit) untouched by the fanciest possible consumer.
- **Reference**: `docs/modules/07-transport-architecture.md` (bridge entry + writeback discipline), `docs/modules/09-recording-and-replay.md` (upload boundary line), `docs/modules/10-observability-and-debugging.md` (EventStream consumer row); D16/D17/D32/D39 (canon hooks), D11/D35 (bridge shape), D26/D37/D44/D10 (writeback gates), D45/D52 (dictionary-pack promotion form + SDK freeze), D60 (host-illiteracy); Foxglove docs fetched 2026-10-13 (SDK = stream live + log to mcap, C++/Python/Rust MIT; Foxglove WebSocket = the custom/non-ROS stack path; Foxlet/Data Platform = site-side; feature matrix: SDK server supports publish/service-call/parameters).
- **Re-review triggers**: foxglove-ws bridge landing day (implement mapping table + writeback gates + sdk-vendor-only layout); second visualization ecosystem (dictionary-pack promotion hearing per (d)); remote-access/teleop demand from the app (teleop is explicitly OUT of scope here - high-rate control flow needs its own adjudication); Foxglove WebSocket protocol breaking change (bridge-side absorb, D12 unverified-toolbox honesty).

## D62: fallback policy - error-carrying stub semantics (2026-10-13)

- **Decision**: `fallback` (D3's third per-dependency policy, open since) means: while the required service is absent the consumer's ServiceRef stays ALIVE and callable, and every call returns a standard D27 error record (code SERVICE_UNAVAILABLE, domain service, source = the absent dependency's contract name, hint may carry on_down/restart context) - never blocks, never fabricates. The kernel does NOT cache-stale and does NOT inject-defaults: stale-caching and default-mapping are legitimate CONSUMER-side degradation patterns written atop the honest error (only the consumer knows how stale is survivable for its business); this is D46's kernel-routes-not-interprets posture and D16's honest-absence family law. The generated stub doorway (D13) carries it: per-language skeletons return the error envelope in place of the value for absent deps - table lookup, no host round trip beyond it. Absence lands in D21 counters per code - degradation is observable and alarmable (silent staleness never alarms; that failure mode is what this ruling kills). Composition unchanged: `required=true` + `policy=fallback` still FAILS resolve at boot (D3 deterministic startup) - fallback governs runtime absence only (optional deps, or required deps lost after resolve via the on_down ladder).
- **Rationale**: adjudication 1 (vote C) of the queue-zero brainstorm; maintainer register had carried the three-choice open item since D3. cached-stale (A) ships yesterday's truth without a timestamp - an interlock question answered stale is an incident, not a degradation; default-value (B) is outright fabrication with no author story; C keeps the kernel honest and pushes degradation policy to the only party with context, reusing the entire existing machinery (D27 records, D21 counts, D13 generator). Industry alignment: gRPC UNAVAILABLE status propagation; circuit-breaker OPEN returns errors, not stale (general knowledge).
- **Reference**: `docs/modules/02-service-model.md` §2 (open item closed); `docs/modules/03-lifecycle-state-machine.md` (serves-stale wording corrected); D3 (policy trio born), D27 (error model), D16 (honest absence), D46 (routes not interprets), D13 (generated stub door), D21 (count dimensions); gRPC/circuit-breaker precedents (general knowledge).
- **Re-review triggers**: first consumer shipping a stale-cache sugar (pattern documented, kernel stays hands-off); fallback-storm measurable in counters at a real site (rate-limit valve is D34's existing observe-then-gate posture).

## D63: bindings three-tier doctrine - generated floor, emitter craft, constrained sugar (2026-10-13)

- **Decision**: three rulings in one family record, closing two register items. (a) **Generated floor (A6 ratified, refined)**: contracts are hand-written `.proto` (D13 single door); the C ABI and every language's base binding are OUTPUTS of the same codegen toolchain. Hand-writing a REPLACEMENT of this floor is forbidden - the per-language drift disease (methods missing, semantics diverging between hand-copied faces of one core) is what A6 rejected and this rule keeps killing. (b) **Emitter is the only craft point**: ergonomics of the generated surface (Python context managers, JS promise shapes, C option structs) are fixed CENTRALLY in emitter templates - one fix, every language benefits. Evidence: iceoryx2's type-erasure size/alignment footgun was tamed by ffi-macros in their toolchain, not by hand-porting (`docs/reference/iceoryx2.md:82`); uniffi keeps manual types (CustomTypes/external types) INSIDE the generator's model, not beside it (`docs/reference/uniffi-rs.md:84`). (c) **Constrained sugar layer**: thin per-language idiom wrappers riding ABOVE the generated floor are allowed under three hard rules - (i) they call only the generated floor, never host internals, never bypass the door; (ii) they add no new semantics - anything contract-shaped goes back through `.proto`; (iii) they ship tested against contract fixtures (D23/D24, §4 suite) with the floor - CI red on drift. Consequence: per-language lag (iceoryx2 python surfaces at v0.10, cxx lagging - `docs/reference/iceoryx2.md:83`) is demoted from "rule broken" to "sugar arrives late" - the floor stays complete, honest, version-stamped always. Related ratification: the header-first vs metadata-first queue item is decided - **metadata-first**: `.proto` is the truth, the C ABI is its generated projection and the only binary exit (D13's direction made explicit; whitepaper C-ABI wording read as exit, not source; uniffi profile's polarity challenge closed). Sugar demand arrives with first real plugin need per language (trigger-gated; emitter v1 stays minimal).
- **Rationale**: adjudication 2 (vote B) - re-walked after the maintainer's iceoryx2 usability challenge proved the flat A6 wording ("no hand-written anywhere") a false coin: strict generate-only (A) leaves every language with a C-flavored floor and demonstrably lags surfaces; hand-first (C) is the rejected Visia/PolyOrch disease; the layered answer matches both reference projects' live structure (iceoryx2: cbindgen floor + hand-written cxx sugar above it; uniffi: generated faces + custom types in-model) and preserves the only invariant that actually prevents drift: one floor, one tool.
- **Reference**: `docs/modules/04-contract-and-codegen.md` §6 (new) + §3 line (polarity note); `docs/reference/iceoryx2.md:71,82,83,106`; `docs/reference/uniffi-rs.md:28,78-79,84,132`; D13 (single door), D15 (fdset), D23/D24 (fixtures/contract suite), D45 (dictionary-not-grammar kinship), D52 (SDK crates host the sugar packages), A6 (this refines its wording); whitepaper §5 polyglot row.
- **Re-review triggers**: first per-language sugar package lands (three constraints enforced at review); simultaneous ergonomics demand from two languages (emitter template effort); C-ABI export freeze timing stays its own open queue item (untouched by this ruling).

## D64: PolyOrch adoption - immediate policy, submodule landing on maintainer call (2026-10-15)

- **Decision**: PolyOrch is adopted as ModuKit's repo build-orchestration layer NOW at the policy level (vote A - immediate adoption, explicitly NOT the trigger-gated option): the architecture docs carry it as decided doctrine, so no future resumption re-litigates the stance. Physical integration = **git submodule**, and the landing moment is a maintainer call, not an automatic trigger (open item until then). Boundary: build organization only - runtime architecture (D13 single door, D2/D6/D28 trust tiers, lifecycle canon) is untouched; PolyOrch's example-level two-surface FFI shape is NOT adopted (doctrine line ratified in D67).
- **Rationale**: adjudication 1 of the PolyOrch walkthrough (votes A/A/A/A, user-adjudicated one by one). The whitepaper's polyglot target guarantees second build lanes arrive (modukit-c/py/js/wasm are named in the crate map), so the stance is written down now; the repo is still zero-source, so no machinery is erected ahead of the landing call. Sibling-project ownership removes the vendor-risk objection for a no-tag upstream.
- **Reference**: `docs/reference/polyorch.md` (profile, measured on root checkout 5b5ad89 + VisiaEngine submodule 3cbc155); `docs/architecture.md` §8 (orchestration paragraph), §11 index rows D64-D67.
- **Re-review triggers**: submodule landing day (convert this record's future-tense wording to as-built); first PolyOrch breaking change against our embed floor (cite D66's 3.25 floor).

## D65: build-environment split - mise owns host tools, pixi owns build envs (2026-10-15)

- **Decision**: two managers, one boundary (vote A): `mise.toml` keeps host/agent tooling (node 22 for the OMO lsp MCP, uv) and carries **no build-reproducibility promise** (it is per-repo pins over a user-level install). **pixi owns build-time environments** - Rust toolchain, wasm targets, abi3-Python, napi-Node - with `pixi.toml` + committed `pixi.lock` as the reproducibility pin; the PolyOrch env path is `polyorch_rust_setup(FROM pixi)`, `FROM system` kept only as escape hatch. bootstrap.sh/.bat grow a pixi guarantee at submodule landing, not before.
- **Rationale**: zero migration of already-proven mise config; PolyOrch's invariant 1 (everything build-affecting pinned in-repo) is satisfied by a committed lockfile, which mise does not provide here; the conda-forge toolchain road is VisiaEngine's measured route (their D5); our own deploy side already admitted pixi/conda under D57, so D65 is the build-side mirror, not a new dependency.
- **Reference**: `mise.toml` + `bootstrap.sh/.bat` (AGENTS.md Dev-toolchain row, node>=20 observed green); `PolyOrch/README.md` Stack row ("Pixi environments"); `.refinfo/VisiaEngine/CMakeLists.txt:20` (T-B1 FROM pixi|system) + its `pixi.toml` feature grid; D57. anchor re-check 2026-11-06: the T-B1 line sits at :18 at donor HEAD 2f88608 (refinfo-sync printed), cited text unchanged - original anchor kept per append-only.
- **Re-review triggers**: any proposal moving a build-affecting tool back into mise (reject at review, cite the boundary line); check.sh extension when pixi.toml exists (assert lock committed).

## D66: root assembly layer - full-shape CMake assembly modeled on VisiaEngine (2026-10-15)

- **Decision**: at landing the repo root carries `CMakeLists.txt` + `cmake/ModuKitPolyOrch*.cmake` thin wrappers (vote A - full shape, not lane-local, not half-graph). Assembly order copies VisiaEngine's five-part: cmake_minimum_required / project / SDK resolution / PolyOrch assembly / options + add_subdirectory. Embed floor `cmake_minimum_required(3.25)` (their D39 equivalent). `crates/` stay pure Cargo under the zero-intrusion invariant: CMake **drives** native engines, no PolyOrch-generated file of any kind lands inside a bridged directory. Binding lanes (c/py/node/wasm), examples, install/export ride the single root graph; IDE project files are insight projections, never a second build path; artifact-path (prebuilt) mode retires the build surface wholesale per the VisiaEngine consumer contract.
- **Rationale**: only the full shape keeps VisiaEngine's T-series (T-B crate face / T-C capi face / T-G4 wasm face) portable as a set; lane-local or crates-out-of-graph variants recreate a missing top-level assembler later - a second adjudication paid twice. Daily cargo ergonomics are not harmed because native authority per project is preserved by design (their invariant, D16 reading).
- **Reference**: `.refinfo/VisiaEngine/CMakeLists.txt:1-27` + `cmake/VisiaEnginePolyOrch{,Crates,Wasm}.cmake`; `PolyOrch/docs/architecture.md:20-21` (one build authority, zero intrusion); `docs/reference/polyorch.md` §2/§5; `docs/modules/05-manifest-and-deployment.md:338` (build-to-bundle already author-system-neutral - compatible).
- **Re-review triggers**: Stage-1 resumption build-out (first commit that lands the root three-piece set); any proposal for a root-level build entry besides the assembly layer.

## D67: PolyOrch pinning - pure gitlink authority + doctrine boundary ratified (2026-10-15)

- **Decision**: the submodule **gitlink is the single version authority** (vote A): committed, no `branch=` field in `.gitmodules`, no `--remote` auto-tracking (build-affecting refs must not float - their own invariant-1/O4 lesson class), no secondary version ledger anywhere in docs/memory (double-bookkeeping = the five-literal-debt refusal pattern). Bumps are standalone auditable commits (`chore(deps): bump PolyOrch <old>..<new>`). Doctrine boundary, ratified alongside: adopt orchestration + naming grammar (`LANGUAGE_PRODUCT` host-language artifact names; `-build` mediator targets; CMake `project()` version read from workspace `Cargo.toml`, mismatch = hard configure error); **refuse the cxx+cbindgen parallel-surface FFI model** - our floor stays the D63 `.proto`-generated single projection, with cbindgen acceptable as *the* header emitter inside that pipeline; superbuild safety adopts their sentinel first-wins embed pattern when a superbuild first appears.
- **Rationale**: gitlink IS the lock; every alternative either floats the build (branch tracking against an upstream with no tags and 5+ commits/day velocity) or manufactures a "which copy to believe" argument (second ledger). Naming grammar and version single-source are directly reusable and fix real drift classes seen in the profile.
- **Reference**: `PolyOrch/docs/architecture.md:18,110-111` (invariant 1, gitlink-pinned consumer row, O4 hole); `.refinfo/VisiaEngine` `git submodule status` (3cbc155 pin as live proof of commit-pinning a no-tag repo); `.refinfo/VisiaEngine/CMakeLists.txt` version-single-source comment; `docs/reference/polyorch.md` §3/§8; D63 (floor doctrine this protects).
- **Re-review triggers**: PolyOrch publishes a governed tag (switch commit-pin to tag-pin if governance is real); first superbuild embedding ModuKit (ensure-polyorch sentinel pattern lands then).

## D68: media-server base posture - control-plane P1 (2026-10-15)

- **Decision**: ModuKit, when serving a media server (MediaServo family), is the CONTROL-PLANE base: lifecycle/registry/manifest/supervisor/ABI governance. The media pipeline core stays compiled code; frame-stage extensions host through the transport plane, not through plugin call signatures; GPU inner loops are core, never plugins. The posture is named P1 (vote A of the 2026-10-15 walkthrough, adjudicated one by one). Integration direction is set separately (D73 - parallel, not yet wired).
- **Rationale**: industry measured 7:1 - ZLMediaKit/SRS/OvenMediaEngine/MediaMTX/mediasoup/nginx-rtmp keep frame bytes out of any plugin ABI (extensions = config/webhooks/forked tools/compiled modules); the two that do load-time frame plugins (Janus, OBS) carry documented fragility (version-lockstep "recompile everything", desktop crash tolerance). Our existing kernel machinery already covers the base side; the expensive new machinery (in-process buffer protocol, coexistence routing) is avoidable under P1.
- **Reference**: `docs/modules/11-media-server-base.md` (doctrine card), `docs/reference/mediaservo.md` (sibling facts + borrow lists), session-verified primary sources 2026-10-15 (ZLM README three usage paths; SRS Architecture.md EXEC line; OBS plugins docs; local Janus profile).
- **Re-review triggers**: first real frame-stage demand P1 cannot serve (the exe+pool lane should absorb it; documented failure reopens the P2 hearing).

## D69: frame clause - pool-only channel, handle-only contract (2026-10-15)

- **Decision**: frame bytes reach a plugin, in ANY placement, exclusively through the D14 pool + descriptor channel (on-host; off-host delivery rides the D15 bridge tail-arm exchange - the clause bans raw-frame-pointer arguments in every direction, both planes). Contract messages carry handles, descriptors and registration ids - never raw frame pointers, never ad-hoc malloc'd foreign buffers. A `dl` plugin mapping the pool is allowed but is a TRUSTED-TIER privilege (placement policy may force more isolation, never less). SDK consumers receive frames over the API: pull-model, borrowed-view callbacks, or caller-allocated out-buffers (VisiaEngine-validated shapes). The GStreamer shape (opaque refcounted handle across in-process calls) is absorbed, not refused - as a pool-system handle; what dies is the wild-lifetime buffer.
- **Rationale**: vote A'' (amended after adversarial comparison with GStreamer - the largest living existence proof of in-process frame handles; its hidden ticket is same-language same-build version lockstep plus shared-death blast radius, neither affordable for our multilang/OTA/cocklet premises). This is an UPGRADE, not new machinery: `modules/01 §3` rules 3/7 + `modules/07 §3` (refcounted views, `slot_view/slot_release`, `EPOCH_EXPIRED`) already contain the mechanics.
- **Reference**: promoted clauses land in `docs/modules/07-transport-architecture.md` §3 and `docs/modules/01-plugin-placement-model.md` §3 note; D14/D15/D7/D46; `docs/reference/visiaengine.md` §2 (caller-allocated out-buffers, pull-model); Janus profile lines 46/102/152; gate direction (Stage-1): contract lint forbidding raw frame-pointer fields in any dl contract.
- **Re-review triggers**: per-frame dmabuf handle passing for the Stage-3 GPU lane (named open detail); any contract proposal putting frame bytes in argument position (argue against this record first).

## D70: node factories stay in plugin contracts; work units register ephemerally (2026-10-15)

- **Decision**: the kind+formats+priority capability query lives INSIDE the plugin family's own contract, not in the registry (the OSGi rejection line stands: no filter vocabulary, no ServiceFactory, no ServiceTracker - kernel routes, does not interpret, D46). A plugin's work units (per-session pipeline instances, e.g. one encoder instance per stream) are plain objects by default; a work unit registers an EPHEMERAL service record and deregisters on completion when it needs observation. Default rule recorded: hot-swap-drainable or countable -> must register.
- **Rationale**: vote C. Keeps MediaServo's PluginManager shape (D29 find->create, priority selection) portable 1:1 while preventing media vocabulary from entering kernel lexicon; the one real cost of in-contract factories (instance invisibility for drain/D21 counts) is closed using only existing mechanics - no new registry syntax. Shape generic, mechanism not: our own profile said to copy the declaration shape, not the kernel role (mediaservo.md:150).
- **Reference**: note appended in `docs/modules/02-service-model.md` (after its non-goals block); `.refinfo/MediaServo/docs/modules/06-plugin-system.md` (D28-D30); D46/D21/D8; CppMS reference-not-instance lease (lightweight borrow).
- **Re-review triggers**: a second plugin family implementing the same query shape in registry terms (DRY pressure hearing); 1000+ concurrent work-unit records measured against registry cost (expected trivial; the measurement decides).

## D71: multi-instance coexistence stays inert - media-base recheck did NOT trigger it (2026-10-15)

- **Decision**: the `parallel_ok` escape hatch and multi-instance version routing stay inert through Year-1, unchanged; the media-base walkthrough explicitly rechecked and did not activate them: the base's swap needs ride the two shipped lanes (exe bundle swap via supervisor; dl activation at next host boot). The named triggers remain as written (routing arrives with exe placement / fleet-update demand). New doorbell wording: a real customer needing an in-process plugin hot-swapped WHILE carrying in-flight tasks = a fresh hearing, not automatic enable.
- **Rationale**: vote C. The doorbell is drawn, nobody rang it: placement isolation already solves media OTA (the deck-cdylib OTA desire maps onto the exe lane); coexistence machinery only adds marginal liveness for in-process plugins and carries the Janus-side debt class we just refused in D69.
- **Reference**: `docs/modules/03-lifecycle-state-machine.md` §update-path (:166-179), `docs/modules/02:136-139`; D8/D34/D37; recheck note appended in modules/03.
- **Re-review triggers**: the doorbell above; fleet-update program (named trigger of the field).

## D72: capability-vocabulary audit - media needs covered; device entries ride resources{} + soft words (2026-10-15)

- **Decision**: audited the `org.modukit.*` vocabulary against the media-base posture: existing words cover the pool/GPU/clock/net lanes; the only residual media need - raw device entrances (capture nodes `/dev/video*`, encoder render nodes) - rides deployment `resources{}` plus `com.vendor.*` notes. NO new hard word; the iron rule reconfirmed verbatim: a hard word follows an adjudicated enforcement mechanism, never precedes it.
- **Rationale**: vote C. Words are receipts, not checks; no device-ACL enforcement design exists yet to attach a word to. D56 precedent: when DDS needed ports, the ruling extended the net-listen GRAMMAR instead of minting a word.
- **Reference**: `docs/modules/05-manifest-and-deployment.md` §capabilities (:95-110, audited verbatim 2026-10-15); D26/D56/D22; audit note appended in modules/05.
- **Re-review triggers**: device-ACL enforcement mechanism adjudication day (the word's hearing happens then); Stage-3 PAL device lanes.

## D73: integration posture - parallel, not wired; intent declared, direction library-first when the day comes (2026-10-15)

- **Decision**: the "MediaServo as first external host" relationship is declared INTENT, not coupling (vote C): no dependency is wired in either direction until ModuKit's kernel API stabilizes. When the day comes, the intended direction is LIBRARY-FIRST (modukit-core crates inside MediaServo's own binaries - the only shape compatible with all four of its product forms; host-as-daemon placement is a subset for specific deployments later). The C-ABI export-freeze trigger keeps its current anonymous wording ("before first external binding consumer"); MediaServo is the named candidate, unnamed on the trigger. Costs acknowledged on the record: flagship validation stays future-dated; the borrow-and-retire family precedent (AccessBase) is deliberately NOT followed for a base - a base is long-term by definition.
- **Rationale**: a zero-code project must not issue integration orders to a 947-commit sprinting product, and the reverse coupling holds both schedules hostage. Intent without wiring is the only honest state today.
- **Reference**: `docs/modules/11-media-server-base.md`; `.refinfo/MediaServo` HEAD 6722184 (46 commits in Oct 2026, session-measured); `docs/architecture.md` §11 queue note (freeze trigger wording, untouched); D68/D69 make the future wiring cheap (pools/handles/factories already shaped).
- **Re-review triggers**: kernel API stabilization day (propose the wiring hearing to the MediaServo maintainer); any real media plugin that needs ModuKit today (that demand outranks this deferral).

## D74: clock authority over the wire - supervisor turns the dial (2026-10-16)

- **Decision**: on the test/replay track the supervisor is the SOLE authority advancing the runner's Step/Sim clock over the control socket (advance + due-jobs return, with a timeout guard against a blocked runner); production placements run the Real domain and no dial exists. Extends D20 across the process boundary so dual-placement step-replay content equality (D17 test-2) lands as canon wrote it. Rejected: Real-clock relaxation (replay lies - the two-clocks-two-truths refusal of D20), field-reserved-but-unbuilt (half-built protocol is worse than none).
- **Rationale**: user-adjudicated one by one 2026-10-16 (Stage-2 call sheet A1). The core promise "placement changes nothing" is only verifiable with one hand on both clocks.
- **Reference**: `docs/stage-2-plan.md` S2-M3 + verdict block; clock.rs (advance() dial exists), testhost.rs (zero-sleep discipline proven in-process).
- **Re-review triggers**: measured dial-latency cost on target hardware; a plugin family that legitimately needs runner-local Real timers under replay (first such request = fresh hearing on mixed-domain clocks).

## D75: the exe-placement dual run IS the declined external-consumer round (2026-10-16)

- **Decision**: the shadow-runner counts as the first non-kernel consumer of the C-ABI/contract (separate process, no privileged types, front door only), so the dual-placement acceptance run formally pays the validation round D5 declined in 2026-10-09. The contract-friction log from that run is the evidence package for the freeze hearing (D77). The true-third-party re-review trigger stays alive - this pays the structural debt, not the ecosystem debt.
- **Rationale**: user-adjudicated one by one 2026-10-16 (A2). Outsider-ness is measured by which door you can walk through, not whose repo built you.
- **Reference**: D5 (declined round + accepted risk), D4 trigger wording; `docs/stage-2-plan.md` S2-M2/M5.
- **Re-review triggers**: first genuinely external plugin author (they re-open the round on the untested surface); any friction log entry contradicting an already-frozen door (freeze audit).

## D76: vendor-shm boundary - neutral feature, one-module confinement, equivalence tests (2026-10-16)

- **Decision**: vendor deps enter ONLY behind a non-default, vendor-neutral feature `vendor-shm` on modukit-transport (the factory name never appears in the public seam, types, errors, or docs; the vendor lives in exactly one module + one Cargo dependency line, pinned per D25). The vendor_lock test is amended to assert DEFAULT purity; a second CI lane builds with the feature on; dummy and vendor backends must pass the SAME semantic-equivalence suite. Kernel core stays std-only, period. Supersedes the blanket zero-dep wording of the Stage-1 M5 vendor-lock note for the transport crate only.
- **Rationale**: user-adjudicated one by one 2026-10-16 (A3, with the maintainer's own amendment demanding the switch name stay neutral so a future vendor swap cannot lie). The gate prevents silent sprawl; the equivalence suite is the machine proof that the abstraction is not captive.
- **Reference**: D11 (backend trait + permanent dummy), D25 (iceoryx2-first, exact tag, self-built fallback trigger); `docs/stage-2-plan.md` S2-M4.
- **Re-review triggers**: second vendor backend request (feature grammar re-checked before any naming drift); any import of a vendor type outside the confined module (rejected by review rule, gate if it repeats).

## D77: freeze hearing at S2-M5, door-by-door, IOUs calendared (2026-10-16)

- **Decision**: the C-ABI export freeze happens in a hearing AFTER the dual-placement suite has run (S2-M5). Only doors the suite actually exercised get frozen; everything else keeps a named re-open date/trigger. The hearing settles the three recorded IOUs as agenda items: D51 shared-vocabulary origin (M5 deferral), integrity error codes (M7 deferral, currently riding CONTRACT_VIOLATION), BundleError hint() (M8 deferral); plus an ABI version-bump policy (what permits v1->v2). Rejected: freeze-everything (welding unexercised doors violates C0's observed-red requirement), keep-waiting (contradicts D75 - the witness already walked in).
- **Rationale**: user-adjudicated one by one 2026-10-16 (A4). A freeze's authority comes from every welded door having been pushed by real hands.
- **Reference**: D5, D63, D51; `docs/stage-2-plan.md` S2-M5; the three deferrals quoted verbatim in `docs/stage-1-plan.md` M5/M7/M8 rows.
- **Re-review triggers**: post-freeze discovery that a frozen door was mis-exercised (freeze audit); first external consumer demanding an unfrozen side door (acceleration request goes through a fresh hearing, not a silent build).

## D78: recorder/replay and the CLI - explicit supersession of their Stage-2 scheduling (2026-10-16)

- **Decision**: D16's "implementation + dependency land with Stage 2" and D17/D23's Stage-2 CLI scheduling are SUPERSEDED: neither the recorder nor the CLI ships in Stage-2. No mcap dependency enters. Re-activation triggers: real cross-process traffic exists after S2-M4 and a demo or fleet tooling demands recorded sessions (recorder); an app team or external tool needs the trio face beyond scripts (CLI). Recorded as a schedule change, not a design change - modules/09 doctrine and D17's trio constitution stand untouched.
- **Rationale**: user-adjudicated one by one 2026-10-16 (A5). Building side-lanes with no acceptance pressure dilutes the mainline; a deferred-with-a-date promise beats a half-built one.
- **Reference**: D16, D17, D23, D61 (mcap posture applies whenever the recorder lands); `docs/stage-2-plan.md` S2-M6a/b struck.
- **Re-review triggers**: first real recording demand (beachhead demo, NVR-style feature, or the MediaServo day of D73); first tool built on the trio that a script honestly cannot serve.

## D79: coverage hard gate switches at S2-M5, workspace-wide, 80% (2026-10-16)

- **Decision**: the D50 staged gate reaches its 80% hard step at Stage-2 acceptance (S2-M5), measured across the whole workspace in the same run as demo-stage2.sh (default features only - the vendor-shm lane is CI-tested but not coverage-gated). The codegen crate's 72.7% from Stage-1 must be paid down or carry an explicit recorded exemption at the hearing. Anti-gaming clause: shell tests that touch lines without asserting behavior are surfaced and rejected at every freeze audit (D75's round re-runs on new surface).
- **Rationale**: user-adjudicated one by one 2026-10-16 (A6). 78.6 -> 80 is smaller than the acceptance suite everyone has to write anyway; split accounting (per-door gates) would need a reporting machine worth more than the honesty it buys.
- **Reference**: D50; Stage-1 M8 row coverage table (82.3/80.3/72.7, total 78.6 via pixi cov env); `docs/stage-2-plan.md` S2-M5.
- **Re-review triggers**: two consecutive misses on any crate at a stage boundary (re-scope the gate, do not delete it); first genuine metric-chasing incident (add the missing assertion class as a named rule).

## D80: parallel_ok routing - schedule superseded, declaration gets a typed deferral (2026-10-16)

- **Decision**: the "routing ships Stage-2" scheduling in D8 (and its §11 row + modules/03 note) is SUPERSEDED without implementing the routing mechanism now: no real scenario has pulled D71's doorbell, and designing version-affinity routing with zero demand risks building the wrong shape. But the silent-inert field becomes honest: a plugin that declares parallel_ok and hits the exe hot-swap door gets a TYPED DEFERRAL ("declared, routing not built") - never a silent ignore (M5's refuse-verb precedent). Roughly 100 lines inside S2-M2/M3. Re-activation triggers stand as written in D8 (first hard zero-gap consumer; fleet update demand) - and the deferral's usage data becomes that demand's evidence.
- **Rationale**: user-adjudicated one by one 2026-10-16 (A7, the Momus-caught contradiction between this plan's draft exclusion and three canon scheduling lines - resolved by supersession with a voice, not by omission either way).
- **Reference**: D7/D8 (update semantics, parallel_ok clause), D71 (inert re-check, "routing lands with exe placement" trigger verbatim), D37 (blue-green host_ids); `docs/stage-2-plan.md` S2-M2/M3 + verdict block.
- **Re-review triggers**: first consumer who would have used parallel_ok routing (their friction report = the routing brief); any in-process hot-swap demand with in-flight tasks (D71's drawn doorbell - fresh hearing before any mechanism reuse).

## D81: cross-process bus clause waits for the freeze hearing - no build-now, no silent bridge (2026-10-16)

- **Decision**: the S2-M3 bus clause (cross-process pub/sub, D10 trigger) is NOT resolved by building either candidate now: (A) ABI-v2 host-table bus verbs pulled forward would freeze the door before the first external-consumer round (D75) has produced its full evidence - and D77's own wording routes acceleration requests through a fresh hearing, not a silent build; (B) the runner-bridge machinery would only prove machine-talks-to-machine (self-satisfying, the D79 anti-gaming class) and gets half-rewritten whichever way the hearing lands. The clause transfers to the S2-M5 hearing agenda as IOU-5 with the friction log (§9 items 8-9) as evidence; the D10 trigger is recorded as NOT yet exercised - honestly open, not quietly dropped.
- **Rationale**: user-adjudicated one by one 2026-10-16 (the single-option walkthrough after M3b; option C). The hearing exists precisely for decisions whose evidence is still accumulating; spending the wait on M4 (transport seam, pool equivalence - no bus dependency) keeps the critical path moving.
- **Reference**: S2-M3b escalation (HostAbiV1 = register_service only, abi.rs; kernel.rs bus doc names a handle plugins never receive); modules/06 §5 (Stage-2 topics over the seam); D77 agenda; docs/stage-2-plan.md §9.
- **Re-review triggers**: the S2-M5 hearing itself (ABI-v2 bus/clock verbs vs runner-bridge posture, decided with the dual-placement friction in hand); first real plugin that needs topics cross-process (that demand accelerates the hearing, it does not bypass it); M4 discovering the vendor pool path secretly requires the bus (it should not - descriptors ride the seam, D69).

## D82: ABI v2 direction - plugin-facing bus/clock verbs admitted as the first residents (2026-10-18)

- **Decision**: the freeze hearing opens the v2 door as a DIRECTION, not a shape: publish, subscribe, and schedule-timer become the first plugin-facing host-table verbs of a future ABI v2; v1 (register_service, byte-identical) stays frozen and is declared STABLE for ecosystem use. v2 verb signatures are explicitly NOT drawn (ruling 6: intent is not a frozen door). The M3 bus clause (D81) converts from "waiting" to "direction admitted - implementation arrives with the v2 door"; the D10 trigger gets its honest execution path; the runner-side shortcuts (friction 8-9: markers, probe naming) become the migration seeds.
- **Rationale**: user-adjudicated one by one (hearing ruling 1). Runner-bridge was refused a second time (dl-arm symmetry break); open-ended waiting was refused (hearing exists for exactly this).
- **Reference**: D81, D77, friction log items 8-9; abi.rs HostAbiV1; ruling 6 verdict.
- **Re-review triggers**: first real plugin needing topics/timers (accelerates the v2 door); codegen round for v2 shapes (drawing day = fresh hearing on signatures).

## D83: ABI amendment policy - tail-additions by record, breakages by hearing (2026-10-18)

- **Decision**: from v2 onward: APPENDING a verb (or a trailing field) to the host table needs only a ledger record to enter the next version candidate; MODIFYING or REMOVING any existing verb/field requires a fresh hearing; a semantic change to an unchanged signature counts as a breakage. v1 remains exempt from additions until v2 lands (ruling 1 keeps v1 byte-identical).
- **Rationale**: user-adjudicated (ruling 2). A policy must be one sentence to survive; hearing inflation kills discipline, deregistration kills credit.
- **Reference**: ruling 1 structure (add-only v2), D63 (single projection cost asymmetry), semver practice.
- **Re-review triggers**: first attempted semantic-edit attempt (policy test); binding-generator design day (policy feeds the generator contract).

## D84: coverage 80 hard gate - bins boundary-exempt, real debt calendared (2026-10-18)

- **Decision**: D79 executes SPLIT: (a) modukit-runtime bins and fixture crates are measurement-boundary (llvm-cov cannot attribute spawned-process coverage; M8 fixture precedent) - excluded from the denominator, recorded as boundary not gap; (b) the REAL debt is calendared: core 78.42 -> 80 and codegen 73.19 -> 80 (the M8-era 72.7 debt) must both clear at the STAGE-3 KICKOFF GATE re-measurement; (c) anti-second-delay hook: if either crate misses at that gate, Stage-3 acceptance blocks new features until cleared. The 80% hard line itself is NOT relaxed.
- **Amendment (2026-10-23, tail-note per the explicit-supersession habit cf. D78)**: the bin-like family widened - modukit-js (pure generated face, proofs run node-side) joins runtime bins + fixtures as boundary-exempt, ruled at D103; the metric lives in scripts/coverage-boundary.sh.
- **Rationale**: user-adjudicated (ruling 3). Ruler problems and debt problems are different animals; punishing physics manufactures fake tests (ruling 6's return-the-goods clause), ignoring debt kills the gate (C refused).
- **Reference**: M5a coverage table (71.76 total / 78.42 / 73.19 / 80.78 / 0% bins), M8 precedent row, ruling 6 anti-gaming text.
- **Re-review triggers**: Stage-3 kickoff measurement (the calendar fires); any new bin crate joining the workspace (boundary scope re-checked).

## D85: dictionary amendment - supervision domain, tags 23-27 (2026-10-18)

- **Decision**: the D51 dictionary grows 14 -> 19 by APPEND-ONLY tail: new supervision domain PROCESS_CRASHED(23) IDENTITY_MISMATCH(24) SERVICE_CALL_FAILED(25) DEFERRAL_DECLINED(26) CLOCK_DIAL_REFUSED(27); the 14 frozen names byte-identical (no renames, no renumbers, reserved slots stay reserved). INTEGRITY_FAILED enters as the BUNDLE-door tier name (BundleError hash/size family), not a kernel enum member - the door's integrity failures were the original borrower. Execution landed same-day: error.rs code() remapped, bundle INTEGRITY_FAILED split, hint() shipped (one human line per variant), parity/golden/fdset recast, tests upgraded to assert true codes.
- **Rationale**: user-adjudicated (rulings 4+5+7). A frozen dictionary's dignity is "changes have a door", not "never changes"; borrowing forever teaches future borrowers to default.
- **Reference**: M7/M1/M3b deferral quotes; friction 6; ruling 2 policy (tail-addition = record tier); commit "feat(dict): supervision codes and hints (M5b execution)".
- **Re-review triggers**: next dictionary demand rides D83 policy (record, not hearing); any consumer assuming CONTRACT_VIOLATION for these five cases (migration note in the parity test).

## D86: door-front cleanup - hint() paid, probe posture promoted to rule (2026-10-18)

- **Decision**: (a) BundleError::hint() lands - the M8 white slip is paid at the second hearing, one stable human line per variant (asserted in the tamper test); (b) the M5a cross_check probe deviation is promoted from ESCALATE to RULE: the install probe reads the descriptor as dl ALWAYS (probe = dlopen read, no code runs), identity verification lives at HELLO per placement - the executor's dl-kind policing is untouched, mirrors the runner internal_manifest precedent. "Bundle natively admits exe" (widening DlopenExecutor's door for an unbuilt bundle shape) is refused per ruling 2 policy.
- **Rationale**: user-adjudicated (ruling 5). A three-line slip must not survive two milestones; a verified workaround becomes law by writing down WHY it works.
- **Reference**: M8 hint deferral; S2-M5a IOU-6 candidate; bundle.rs cross_check comment; dual_placement full-chain verification.
- **Re-review triggers**: a bundle shape that genuinely embeds a runner (self-contained exe bundles) opens the native-admission hearing with D83's tail-addition policy in hand.

## D87: freeze declaration - v1 STABLE, v2 PLANNED (2026-10-18)

- **Decision**: THE FREEZE. Declared stable (all doors the external-consumer round and the full suite actually exercised): ABI v1 host table (register_service), the proc_wire v1 envelope (TL-versioned, 9 frame kinds, both directions), the D28 install protocol + bundle manifest grammar, the supervisor verb surface (spawn/STOP/dial/revive/typed-deferral), the ProxyService dispatch face, and the D51 dictionary as amended by D85. Ecosystem code may be written against these; changes now route through D83. Declared PLANNED (explicitly NOT frozen, no shape): ABI v2 bus/clock verbs (D82). The ABI amendment policy (D83) takes effect today.
- **Rationale**: user-adjudicated (ruling 6, the closing gavel). Only pushed doors get welded; intent hangs a sign, not a frozen door.
- **Reference**: D77 door-by-door principle; D75 external-consumer round; hearing evidence package (dual-placement byte-equality, ORPHAN-PROOF, 9 friction items, sabotage RED).
- **Re-review triggers**: any attempt to modify a stable surface (routes through D83 hearing); v2 signature drawing day (fresh hearing, D82 trigger).

## D88: Stage-2 accepted and closed (2026-10-18)

- **Decision**: Stage-2 is ACCEPTED against the plan's five-point Definition of Done: (1) dual-placement suite green in one run + D17 test-2 byte-equality (M3b); (2) crash-injection host-alive with observable policy (M1/M3b, crowned by the M5a ORPHAN-PROOF); (3) vendor pool behind vendor-shm, default CI unchanged, D69 re-verified (M4); (4) hearing record + per-ruling D-entries + delta rows (D82-D87, this batch); (5) all gates green (check.sh, both demo PASS-gates falsifiable), coverage per D84, memories synced, push decision with the maintainer. The v2 verbs are PLANNED-signage, not a blocker (D87). Stage-3 scoping may open on the maintainer's word.
- **Rationale**: user-adjudicated (ruling 8, final). A hearing ends by adjourning, not by scheduling another one.
- **Reference**: docs/stage-2-plan.md §8 DoD; rulings 1-8 one-by-one ledger; D79/D84; the M0-era push decision (with the maintainer).
- **Re-review triggers**: Stage-3 kickoff gate (D84 calendar fires); any stable-surface breakage report from the first external consumer (freeze audit, D77 trigger).

## D89: Stage-3 kickoff adjudicated one by one - K1-K7 (2026-10-18)

- **Decision**: seven call-sheet verdicts, user-adjudicated one by one (plain-language re-renders on demand): **K1=A** gate-then-build, full serial - the D84 calendar is honored to the letter on its first due date (measure, hook arms, debt is the first work; even non-feature lanes queue behind it, self-imposed discipline bought the clean precedent). **K2=A** UI tier stays OUT, the §12-3 demotion fence stands verbatim, re-open trigger named (first beachhead UI demand). **K3=A** Zenoh stays trigger-gated (first cross-machine topic link); the vendor-shm template being ready is a reason NOT to pre-pull, not one to pull. **K4=A** v2 signatures stay PLANNED (drawing day = its own hearing per D82; zero consumers do not get shapes drawn). **K5=A** minimal truth-set: README as-built + module-card as-built notes + demo gallery; no docs site, no hand-copied API reference. **K6=A** PolyOrch freshness policy unchanged (tip-following, routine bumps; zero drift, zero incidents). **K7=C** the D73 trigger question resolved as the middle path: the v1-STABLE FACT gets communicated to the MediaServo maintainer, but NO wiring-hearing proposal is opened yet - the proposal trigger stays ARMED with this record as its stepping stone.
- **Rationale**: each verdict walked one by one with paired pros/cons; the recurring principle across K2/K3/K4: work with no creditor does not enter the stage; K7's C trades a little honesty-slack (B's literalism avoided) for a lighter opening (A's full proposal deferred).
- **Reference**: docs/stage-3-plan.md call sheet + verdicts section; D84 (K1 executes it), D73/D87 (K7), D82 (K4), D11/§12-2 (K3), C2/D67 (K6), §12-3 (K2).
- **Re-review triggers**: K2's fence - first beachhead UI demand; K7's armed proposal - maintainer word or first MediaServo signal; K1 - the gate measurement itself is M3S-G, the first work of the stage.

## D90: the D84 hook is LIFTED - both debt crates cleared at re-measurement (2026-10-18)

- **Decision**: the anti-second-delay hook (D84c) is LIFTED: core measured 85.52 and codegen 85.24 against the 80 line (orchestrator-grade parser, independent re-verification), both crates having cleared at re-measurement. The D50 staged gate returns to its steady posture: 80% hard applies going forward, measured at stage/acceptance boundaries as before. Note for the record: the orchestrator rejected the agent-run's 81.33 core figure (different aggregation) at re-verify and paid MORE, not less - the hook was never lifted on a soft number. New features are unfrozen; Stage-3 lanes (M3S-1/2/3) may open on maintainer go.
- **Rationale**: the calendar fired (M3S-G measured both crates below the line), the hook armed, the debt was paid as the first work of the stage exactly per K1's gate-then-build serial order - the mechanism ran end-to-end without a single waiver.
- **Reference**: D84 (the armed hook), K1 (serial gate), the M3S-G row in docs/stage-3-plan.md (measurement + lane outcomes), D85/D27/D86 (the contracts the new tests pin).
- **Re-review triggers**: the NEXT stage-boundary measurement (steady 80 hard applies); any crate dropping below 80 at a boundary re-arms the same hook automatically.

## D91: Stage-3 ACCEPTED and closed (2026-10-19)

- **Decision**: Stage-3 (stability + docs re-scoping per D89) is ACCEPTED against its finalized Definition of Done: (1) D84 gate measured, debt paid, hook lifted (D90) and RE-VERIFIED post-lanes: core 85.80, codegen 85.24, transport 80.78 - all >= 80, runtime bins boundary-exempt per D84a; (2) every Tier-0 lane closed with evidence or recorded honest no-ops (M3S-1 incl. flake follow-up: async-close theory proven, spawn-door retry shipped, zero ETXTBSY under instrumented load; M3S-2 docs as-built; M3S-3 runnable-examples gallery); (3) doc-audit 2026-10-19 findings all dispositioned (clusters A-F), doc-liveness leg live and already earning catches (plugins/ backtick case); (4) memories synced, numbering gate at D1-D91, pin fresh (5945f2a), push decision explicit - still with the maintainer. UI tier remains demoted per D89-K2 with its named trigger; no new surfaces shipped, so no demo-style gate was owed beyond the existing ones.
- **Rationale**: the stage did what the rulings said, in the K1 order, without a single waiver; acceptance is bookkeeping, not celebration.
- **Reference**: docs/stage-3-plan.md (M3S rows + DoD); D88 precedent; final coverage run + check.sh tails in history.
- **Re-review triggers**: any regression of the 80-line at the next stage boundary (same hook, rearmed); first beachhead UI demand (D89-K2 demotion lift); any stable-surface breakage report (D77 freeze audit).
- **Amendment (2026-10-21, PIT-23)**: DoD-item-1's recorded coverage figures were measured with a defective denominator (instrumented run executed 25 of 47 suites; cargo-llvm-cov silently skipped the prebuilt integration binaries). The honest rerun after wave-2 N1/N2 is core 66.95 / transport 80.78 / codegen 84.25. The acceptance STANDS on its other limbs (evidence, freeze audit, docs closure); the coverage limb now shows a named debt: core's exe-placement family (proc_wire 54.7%, executor_proc 42.2%, supervisor 49.0%) - to be paid at the next boundary gate, hook rearmed at the true baseline.

## D92: Static-placement blueprint adjudicated one by one - armed as roadmap candidate, trigger-gated (2026-10-19)

- **Decision**: the build-time (static) plugin scenario - plugins linked into the host binary, no artifact shelf at runtime - was brainstormed against prior art, then six rulings taken one by one, none opened for implementation: **(1=A)** registration = explicit generated list checked into the repo, covered by the regen-diff gate; no linker-section magic (linkme/inventory order semantics unspecified per their own docs - memory-grade; the systems mainstream converges on generate-and-check-in: nginx/LLVM/CMS explicit-import). **(2=B)** same-workspace Rust static plugins register as native trait objects under a machine-checked single-version gate (Cargo.lock discipline); the C ABI shade stays reserved as the identity anchor for prebuilt foreign artifacts - a D83 tail-add opening, not drawn today; the TypeId duplicate-core hazard is mechanism-level reasoning (no primary source fetchable on this egress-less box). **(3=A)** manifest stays text: include_str embeds the same TOML through the one Manifest::from_toml_str door (D7); early syntax errors via a full-set parse test, never a second build-time parser (CMS local primary: manifest.json embedded as resource bytes, parsed at runtime in BundlePrivate.cpp). **(4=A)** uninstall on static plugins = capability removal + full state-machine walk, code residency documented as fact - which kernel.rs:362 already implements; POSIX dlclose best-effort semantics and CMS Bundle.cpp:148 (no static special case) are the precedent set. **(5=A)** third standalone executor answering only kind static (kernel untouched; one-executor-one-placement per D5); future mixed placement unifies at the REGISTRY level with per-placement bridges (ProxyService already demonstrates the pattern), NOT via a router executor (nginx loader-layer unification is the documented-tax cautionary). **(6=B)** no lane: blueprint parked as docs/architecture.md §12 item 6 (candidate, not a stage); trigger = first real consumer demand (single-file delivery, no-dlopen target, read-only rootfs host, or fixture-side pain); re-check against the then-frozen surfaces (D87/D83) before any lane opens - anti-rot clause.
- **Rationale**: cheapest extension family in the repo (the executor seam was pre-cut for exactly this), but zero creditors today; the recurring K-series rule - work without a creditor does not enter a stage - applies as written. The six rulings make trigger-day planning cost near zero.
- **Reference**: prior-art survey in this session's discussion (Qt, CppMicroServices, Linux y/m, Zephyr, LLVM, nginx/Apache, Go database/sql, containerd, mlua, OpenDAL, Bevy; confidence tiers marked - local .refinfo primary: static_bundles.rst, Bundle.cpp:148, BundlePrivate.cpp:727); repo anchors executor.rs:30, kernel.rs:59/409, manifest.rs:130, D5/D7/D83/D87; docs/architecture.md §12-6.
- **Re-review triggers**: first §12-6 demand signal; any hearing re-shaping lifecycle/executor verbs (blueprint recheck); a real foreign-prebuilt static consumer appearing (draws the C ABI shade path).

## D93: Stage-4 INFRA volume adjudicated and shipped through M2 - in-ledger at audit time, not at minting time (2026-10-21)

- **Decision**: the bindings line of the INFRA volume was adjudicated seven-by-one (I1=A+narrowed to the C/C++ line, I2, C++-1..C++-5, I7=A - full call sheet and transcript in `docs/stage-4-plan.md` §1/§4/§8) and shipped through two milestones on 2026-10-20, then entered into this ledger by the 2026-10-21 doc-audit (the audit's CRITICAL finding: adjudications shipping ahead of the ledger leave the D83/D87 doctrine citing code as canon). What shipped, additively on the frozen v1 surface (D87 held - gate review verified zero touched): **contract originals** `contracts/modukit_embed.h` (HostEmbedV1: 16 dl verbs + 7 sup_* tail-adds per D83 = 23) and `contracts/modukit_bundle.h` (BundleAbiV1/HostAbiV1, three-way parity vs `abi.rs` machine-gated); generate-not-handwrite C++ emitters on the existing golden + regen-diff regime; M1 = same-process rung (ambient kernel, catch_unwind at every FFI edge, D51 neg channels, falsifiable demo leg); M2 = exe rung (second ambient Supervisor, two-rung wall asserted from both faces, ORPHAN-PROOF demo under a C++-authored host). Recorded on the same rail: the three first-family dialect landmines (RTLD_NODELETE residency, to_snake wire naming, runner self-check de-shrine) and the honest gap that cpp x exe byte-fidelity is gated nowhere until the §6 service-call door lands.
- **Rationale**: whitepaper §1 core promise (polyglot bindings) repaid as an opening debt (I7=A creditor); the ledger-now-not-before shape follows the D89 precedent (volume rulings enter as one record at closure, transcript lives in the plan of record).
- **Reference**: docs/stage-4-plan.md (§4 rulings table, §5 M1/M2 evidence rows, §6 wave-2, §7 amendment draft, §8 transcript); contracts/modukit_embed.h + contracts/modukit_bundle.h; crates/modukit-core/src/embed{,_sup,_abi,_codec}.rs; bindings/cpp/; scripts/demo-stage4-{m1,m2}.sh; docs/capability-ledger.md; history-archive 2026-10-19/20 entries; gate review bg_e8d83f04 + second-pass fix c20aa16.
- **Re-review triggers**: volume acceptance hearing (applies the §7 §12-amendment + sweep); service-call door landing (fills the cpp x exe fidelity gap); Python bindings or v2 verbs opening on maintainer word (same adjudication rail).

## D94: Wave-2 opened by maintainer word - the service-call door on the sup face, walked three-by-A (2026-10-21)

- **Decision**: maintainer word ("open wave-2") lifted the §6 trigger; three rulings taken one by one: **W1=A** the opening carries the door only - Python bindings, the v2 bus/clock hearing, and the debug reader CLI stay armed in §6 unchanged. **W2=A** one verb, `modukit_sup_service_call`, contract mirroring the dl face (id/service/method/bytes-in -> bytes-out); no introspection eye until a creditor asks (the failure codes of the call itself answer the "does it exist" question for now) - D83 tail-add, embed.h 23->24. **W3=A** the byte-fidelity stage lands INSIDE the existing M2 demo (`host_sup_demo.cc`, m2 leg unchanged in count), with its OWN named sabotage hook, red observed before trusted (C0); no new demo script, no new check.sh leg.
- **Rationale**: this pays the volume's only named debt - the 2026-10-20 gate review recorded that cpp x exe payload fidelity was gated nowhere until the door lands; the rs family stays gated by dual_placement in the meantime, unchanged. Smallest additive shape that makes the claim checkable; breadth lines keep their own future rulings.
- **Reference**: docs/stage-4-plan.md §5 (M3 row), §6 (door row annotated OPENED); precedent chain: embed.rs dl-face service_call (M1) -> embed_sup.rs seven-verb tail-add (M2) -> this door; contracts/modukit_embed.h parity trio (abi.rs mirrors, check-embed-parity.sh, capability ledger); dual_placement as the fidelity-gate grammar; walkthrough this session, replies A/A/A.
- **Re-review triggers**: M3 landing (fidelity stage goes green AND its sabotage hook goes red, both logged); next wave-2 lane opening on maintainer word (own ruling round); any creditor appearing for service introspection (reopens W2 with named demand).

## D95: Stage-4 INFRA volume ACCEPTED AND CLOSED - DoD four-for-four, §12 amendment applied (2026-10-21)

- **Decision**: the volume (C/C++ bindings line: M1 embed face 16 verbs, M2 sup rung +7 tail-adds with ORPHAN-PROOF, M3 service-call door with the byte-fidelity gate) is accepted against its four-point DoD: (1) **goals evidenced** - every milestone row in `docs/stage-4-plan.md` §5 carries first-red + demo-leg proof, the volume got an external gate review (PASS WITH FINDINGS, all six dispositioned, second-pass fix independently re-measured) and the §6-named fidelity debt is now paid by its own door + sabotage hook; (2) **frozen surface held** - whole-volume diff audit: zero touch on the D87 set (abi.rs/kernel.rs/proc_wire/manifest grammar/executor_proc), everything additive per D83; (3) **coverage boundary gate (D79/D84a/D90) measured at this boundary**: line-metric core 82.39, transport 80.78, codegen 85.14 - all >= 80 (core's drift from 85.8 is the embed family entering the denominator honestly, not a regression hidden by exclusions); (4) **docs system closed** - the §7 amendment is applied verbatim (architecture §12 items 4/5 re-scoped and renumbered, banner retired to record status), README roadmap + dev-status synced, 00-overview §4 items 6/7 carry the numbering qualifier, plan header §12-N citations rewritten, and the old Stage-5 polyglot-ecosystem seat dissolves into plan §6 (JS dual-face row added there; product decisions D33/D51/D54 already closed). Wave-2 §6 stays armed, not open: Python, v2 hearing, debug CLI, regen tooling nit. Push and K7 remain maintainer-owned tails; they do not gate acceptance (stage-3 precedent).
- **Rationale**: acceptance is bookkeeping (D91's line, kept): the volume shipped what its rulings said, paid its named debts with machines behind them, and the roadmap now says what is true today. The ledger-after-shipping correction (D93) is fully retired by this record - nothing this volume decided lives outside the ledger anymore.
- **Reference**: docs/stage-4-plan.md §5 milestone rows + volume-acceptance row; DoD evidence chain: gate review (M1/M2), M3 lane re-measurement (226/47, ctest 9/9 fresh, FIDELITY + both sabotage hooks red-proved), coverage run 2026-10-21 (/tmp/cov-*.txt, line metric per D84a), frozen-audit grep over origin..HEAD name list; D88/D91 acceptance precedents.
- **Re-review triggers**: any §6 candidate opening on maintainer word (own ruling round first); v1-stability breakage report (D87 audit re-arms); next stage boundary (coverage hook, same metric definition).

## D96: v2 bus hearing held - signatures drawn six-by-A; mailbox door, transparent wall (2026-10-21)

- **Decision**: the hearing D82/§0 owed ("signatures ARE this volume's hearing, the hearing lands as its own record") was held on maintainer word; six adjudications walked one by one, all A: (1) scope = publish/subscribe + cross-process topic wire now, schedule-timer deferred to its own named agenda (no silent drop); (2) version door = separate HostAbiV2 table negotiated by declared ABI major at handshake, HostAbiV1 byte-identical forever - D83's "next version candidate" sentence executed verbatim, D87 kept literal, zero reinterpretation precedents set; (3) transport = two new frame talkers on the existing TL control connection, no second pipe, no data plane (K3 untouched); (4) compatibility = capability field tail-added to the HELLO proto message, bus talkers spoken only to capable peers, WIRE_VERSION stays 1 (the K7 public claim holds); (5) plugin-facing shape = the mailbox grammar mirroring the host face exactly (publish / subscribe->queue-id / recv(buf,cap->need) / unsubscribe), zero reverse-direction function pointers, doorbell ergonomics demoted to plugin-side sugar per D63's tier; (6) wall semantics = transparent (same-name=same-topic, publisher self-echo, retained-latest snapshot on subscribe across the wall, per-mailbox drop counters), verified by ONE assertion suite run wall-in AND wall-out (dual_placement grammar). The record of the hearing lives in docs/stage-5-plan.md §1; landing lanes N1 (door) / N2 (crossing) are SPEC'd there, NOT open.
- **Rationale**: every branch chosen was "execute the existing law, don't reinterpret it" - the door's two structural risks (v1 breakage, machinery explosion) were killed by rulings 2/4 (compat) and 3/5 (surface area) at design time; the timer split follows I3's own mechanism argument (pub/sub and wire are one mechanism; timers are another).
- **Reference**: walkthrough this session (replies A x6; second presentation pass corrected to plain speech per PIT-21); docs/stage-4-plan.md §1 I3/I4 materials + §6 slots; D82 direction trio; D83 policy sentences verbatim; D87 freeze set (append-only rule for abi.rs restated in N1); D63 three-tier contract; IOU-5 (D81) clause now has its drawn implementation; host-face four-verb grammar (embed.h + demo) as the mirror source; dual_placement as the equivalence-gate pattern.
- **Re-review triggers**: N1/N2 opening on maintainer word (lane briefs exist in stage-5-plan §2); the timer hearing (its own word, drawn against this door's mailbox grammar); real large-flow topic demand appearing (that opens the data-plane/K3 discussion, NOT this door); v2 breakage report (freeze audit rearms, D87); a sugar-layer doorbell request (library-side only, never ABI - ruling 5).

## D97: wave-2 debug-reader door adjudicated one-by-one (A,A,A,A,B) - minimal face LANDED same day (2026-10-21)

- **Decision**: five adjudications walked one by one: (1) round scope = priority adjudication only, no code; (2) priority criterion = smallest adjudicable door; (3) selected door = the debug reader CLI / tooling floor (over the timer hearing and Python bindings - both stay armed); (4) boundary = reader-only, NO live attach, no dump-file protocol; (5) asset form = one bin under `modukit-runtime` (not an examples/ script, not a new `modukit-cli` crate). The plan doc (`docs/wave-2-debug-reader-plan.md`) was reviewed by the Momus plan critic (OKAY, zero mandatory fixes) BEFORE implementation. The face LANDED the same day: `modukit-debug-reader` boots TestHost, reads the existing introspect trio read-only (snapshot / event tail / ledger dump), prints `debug-reader: PASS`, with a `MODUKIT_DEBUG_READER_SABOTAGE=1` red path and four integration tests; zero ABI/wire/contract change.
- **Rationale**: the debug data plane shipped at Stage-1/2 (D17/D18/D21) and only its face was missing - the smallest door with the strongest evidence, per the round's own criterion; live attach would have opened a new guard-able entry point, which the boundary ruling explicitly defers.
- **Reference**: walkthrough this session (replies A/A/A/A/B); docs/stage-4-plan.md §6 (door slot) + I6 (three-letter range, letter A taken); docs/wave-2-debug-reader-plan.md (plan of record incl. review result); stage-5-plan §3 pointer corrected (the regen nit is CLOSED there too).
- **Re-review triggers**: a live-attach request (new hearing - socket/protocol/guard surface, I6-B size 3x); a dump-file consumer (mcap lane, D16/D43 lineage); promotion of the PASS-line gate into scripts/check.sh (needs a planted red in its own eyes, C0); any feature creep toward modukit-cli (crate opens when there is a family, not a face).

## D98: wave-2 closeout - reader leg promoted into check.sh (red observed) + cold-census coverage canon, core debt CLEARED (2026-10-21)
- **Decision**: the two armed closeout items landed per five one-by-one maintainer rulings (A,A,C,A,A; plan docs/wave-2-closeout-plan.md, Momus OKAY): (1) scripts/demo-wave2-reader.sh wraps the debug-reader self-check in the n2 grammar as the SIXTH demo leg of check.sh; the sabotage lever was observed RED in the leg (exit 1, no PASS line, gate takes its FAIL branch), restored green - D97's promotion trigger closed per C0; (2) coverage re-measured cold with a suite census: 50/50 suites executed under instrumentation (matches the gate log), core 84.15 / transport 80.78 / codegen 84.25, region metric D84a. The P3-C calendar clause went unused - the named core debt is CLEARED on this tree (66.95 was the stale pre-N2 reading from a short run); runtime 12.02 + bare fixture regions ride the D84 boundary, recorded as boundary not gap.
- **Rationale**: measurement round with the metric definition part of the claim (D84/PIT-23 - the census was the point, not the percentage); the face already shipped, only its gate was missing; no test was invented - the N1/N2/debug-reader integration suites moved the honest number over 80 by themselves.
- **Reference**: docs/wave-2-closeout-plan.md (rulings, review, outcome rows); scripts/demo-wave2-reader.sh header (observed-red note); docs/stage-4-plan.md §5 TAIL-CORRECTION resolved row; census logs /tmp/cov-closeout.txt + /tmp/check-closeout.txt (50/50); numbering gate widened to D1-D98 same day with the probe red observed; PIT-26 filed the same session (walkthrough voice corrections x2); README/AGENTS/status/architecture §11 swept to the six-leg count.
- **Re-review triggers**: next stage boundary (the D84 coverage hook re-fires against that tree); any change to the reader face's PASS grammar (both the leg and its cargo test go red together); the six-leg claims live in AGENTS.md/README/status.md - keep them synced on the next leg.

## D99: CLOCK hearing held - six rulings (B,A,A,A,A,A) drawn; v3 door, schedule+now, bell-on-bus, wall asymmetry named (2026-10-21)
 - **Decision**: the D82 trio's deferred third seat got its named agenda
   (docs/wave-2-clock-hearing.md; Momus three-pass: REJECT-3 -> REJECT-2 ->
   OKAY - the passes turned the landed wall asymmetry and the Lossy-replay
   truth into written fact). Six rulings walked one by one: (R1=B) TWO
   plugin-facing verbs this round - schedule-timer AND clock-read; the doc
   recommended schedule-only, the walk surfaced that an absolute-deadline
   timer is unspeakable by a plugin that cannot read the clock - corrected
   on the record. (R2=A) HostAbiV3: V2 prefix byte-identical + the two tail
   slots, declared-major negotiation per D83/D96-r2. (R3=A) verbs mirror
   landed host-side shapes exactly - timer_schedule(deadline_ns u64, label)
   -> status + token out (clock.rs timer() shape, landed ~:207 after T1/T2 -
   re-cited by doc-audit 2026-10-23; line 181 drifted into now()) and clock_now(out ns) -> status
   (embed.h:212 shape); relative-delta and recurring die on §3 no-invention.
   (R4=A) due rides the bus on a PER-PLUGIN topic org.modukit.timer.<plugin-id>,
   payload token u64 LE + label UTF-8 (origin retired with reason stated),
   QoS Lossy(16) with late-join replay ACCEPTED and PINNED (every year-1 word
   replays - bus.rs:205-213, 284-288; no seventh QoS word invented); cleanup
   by a NEW per-plugin timer register following the v1 authority-law GRAMMAR
   (register is new state, named); cross-revive token aliasing named with a
   generation-field candidate to pin at landing; NO cancel verb. (R5=A)
   local schedule on the kernel hosting the door (dl->parent clock,
   exe->own D74 child clock); the due posting is routed through the EXISTING
   frames BOTH ways - child side via the bridge FWD_PUB call the door verb
   already makes, parent side via a NEW call site of the ParentFanout deliver
   loop; zero new frame types, zero new talkers, two new call sites each with
   its own planted red. The hearing DISCOVERS and NAMES: parent-originated
   publishes never live-push to children today (deliver fires only from
   bus_wire.rs:142 inbound-child and :167 snapshot) - timers carry their own
   leg; the general pump for ordinary publishes is a named stage-5-plan §3
   row, not smuggled. (R6=A) two lanes - T1 door (v3 + verbs + bell + register
   + mirror/parity/ledger/codegen + wall-in suite), then T2 crossing (two
   wiring sites + wall-out leg + demo + sabotage), each its own go order per
   the N1/N2 precedent.
 - **Rationale**: R1's flip: two readable mirrored verbs beat one unusable
   absolute one - the mirror already ships clock_now on the embed face, so B
   invents nothing and makes the door sayable. R4/R5: the due event was ruled
   ordinary bus traffic, so it borrows the landed fan-out law and crossing
   grammar; only the absent half gets new call sites, each falsifiable on its
   own. The three-pass review is the mechanism that turned "claimed free" into
   "named and priced" - the agenda is stronger for the two rejections.
 - **Reference**: docs/wave-2-clock-hearing.md (agenda + §7 review trail + §8
   results); walkthrough this session (replies B,A,A,A,A,A); stage-5-plan §3
   follow-up row; numbering gate widened D1-D99 with probe red observed;
   Momus passes REJECT(3)/REJECT(2)/OKAY logged in the doc.
 - **Re-review triggers**: T1/T2 go orders (each lands on its own round);
   recurring/cancel demand (fresh hearing on the HOST grammar first - §3);
   the general parent->child pump row (fires with a second ordinary-publish
   consumer); capability-ledger + plugin.h/codegen rows arrive WITH the T1
   landing, never before.
 - **Amendment (2026-10-30 doc-audit)**: D99 R5-A's delivery clause is
   SUPERSEDED by D108. D108 batch 0 landed only; the ordinary parent->child
   pump remains deferred until D108 batches 1-2.
 - **Update (2026-11-03)**: superseded by D110 — D108 batches 0-2 landed and
   the parent-to-child push volume is accepted/closed.

## D100: Python bindings hearing held - four rulings (A,A,A,A) drawn; generated-ctypes floor, full 24-verb scope, five-gate parity, core cdylib (2026-10-22)
- **Decision**: the armed Python door opened on maintainer word 2026-10-22 (the D93
  re-review trigger answered). Four items walked one by one: (R1=A) FULL embed face -
  all 24 verbs (16 rung-0 + 8 sup), delivered as two milestones mirroring the C++
  volume's M1/M2 split; the equal-capability premise (docs/stage-4-plan.md:17-18)
  outranks a smaller first cut, and an 8-row deferral without a trigger is the
  silent-debt class this repo bans. (R2=A) the floor is GENERATED ctypes over the
  frozen C header - the same single door, zero new installs on the offline box; the
  whitepaper tech-table's PyO3 row (docs/whitepaper.md:144) is SUPERSEDED for the
  bindings floor, recorded as a named delta against the :64 single-exit principle
  (whitepaper itself stays verbatim per correction policy); pybind11 raised by the
  maintainer mid-walk - considered, RECORDED NOT ADOPTED (no offline source; idiomatic
  use is a hand-written glue layer the generated-floor rule D63 forbids; generating it
  would add a second compiled lane for zero capability); re-entry needs measured
  ctypes-overhead data on a hot path. (R3=A) five-gate parity with the cpp volume:
  goldens byte-compare + structural pins against the ledger consts + eighth check.sh
  demo leg (full verb walk, PY-DEMO PASS) + documented sabotage lever +
  capability-ledger planned->generated flips; instruments stdlib-only (no pytest on
  this box - the env fact picks the executor, not the strength). (R4=A) the
  dlopen-able libmodukit_core.so comes from ONE crate-type line on modukit-core
  (exact precedent: the staticlib bump b89f7b9 for the cpp band); no shim crate, no
  naming round; the five fixture cdylibs export only the plugin-side entry and stay
  untouched.
- **Rationale**: full grill + increment recheck (both fresh sessions, PIT-27 discipline)
  re-verified every §2 anchor tree-true and all four forks real; every doctrine in
  force (single C exit, generated floor, no-silent-gap ledgering, falsifiable gates)
  pointed at the same letter A on every item; the B-family options were known debt
  without an alarm clock, C the unrequested-polish class.
- **Reference**: docs/wave-2-python-hearing.md (DRAWN; review trail in its §6); volume
  plan docs/wave-2-python-volume-plan.md follows the standard rail.
- **Re-review triggers**: python-SCRIPT plugins (Python-authored plugins) remain the
  separate case (docs/stage-4-plan.md:134) - own hearing only; per-language asyncio
  sugar stays runner-side per D6; pybind11 re-entry = measured overhead numbers;
  v1/frozen surfaces untouched - any drift rearms this hearing (D87 class).

## D101: Python bindings volume ACCEPTED - four-point DoD green; first boundary run on the pinned recipe (2026-10-23)
- **Decision**: the volume (D100 rail: M0 cdylib one-liner, M1 generated-ctypes floor over the 16 rung-0 verbs, M2 sup rung + byte-fidelity + orphan census, nine-leg gate) is accepted on the D95 four-point template: (1) goals evidenced - every demo state re-measured by the orchestrator's own hands (green/red/restore x3 legs, census cross-checked 57 suites/280 tests plain-vs-instrumented); (2) frozen surface held - whole-volume audit: zero touch on contracts/ and core production lines (one crate-type line + cfg(test)-only edits); (3) coverage boundary MEASURED ON A NEW PINNED RECIPE - scripts/coverage-boundary.sh is now the single source of the D84a metric (mawk-proven parser, census + zero-FAILED + 3-row table guards, synthetic red observed): core 86.18 / transport 88.29 / codegen 85.74, all >= 80 (transport was 79.11 on the unpinned hand-parse the same day - the recipe fixed both the number and the drift); (4) docs swept - lane rows, ledger 24 flips, gallery, PIT-29 takeover lesson.
- **Rationale**: maintainer "he" verdict after the A-package (patch to line + pin the recipe + EINTR sentinel hardening); the false-green found in the first boundary-script draft was fixed same-day behind a guard whose red was observed - C0 honored.
- **Reference**: docs/wave-2-python-volume-plan.md §7; stage-5 lane rows; commits efbb24a..796e6ee.
- **Re-review triggers**: metric-definition changes must amend coverage-boundary.sh itself (never a side parser); Python sugar layers (asyncio, D63(c)) or script-host open their own hearings; v1 drift rearms D100.

## D102: JS bindings hearing held - four rulings (A,A,A,A) drawn; face-2 scope, generated napi bridge behind a probe, six gates, workspace crate (2026-10-23)
- **Decision**: the armed JS door opened on maintainer word (the stage-4 §6 "own word and
  round" rail, and the D54 wait-for-trigger implementation clause answered). Four items
  walked one by one: (R1=A) FACE 2 ONLY - a JS program embedding the kernel through the C
  door, all 24 embed verbs in two milestones mirroring the cpp/python volumes; face 1
  (JS-authored plugins, embedding a script engine) stays the script-host separate case -
  D54's direction law quoted verbatim at the walk. (R2=A) the technique is a GENERATED
  napi bridge + JS facade, both emitted by the codegen pipeline from the same frozen
  header; the bridge body may only dlopen libmodukit_core.so (libloading, already a core
  dependency since Stage-1) and forward the C symbols - no Rust-ABI side door; HARD
  CONDITION: a day-one probe (M0) must prove the bridge compiles from the offline cache
  AND the produced .node loads into the measured node v22.23.3; probe failure stands the
  volume down honestly (a valid outcome, not a defeat) and the door stays armed.
  (R3=A) six-gate mirror: dual goldens, dual structural pins, a node:test harness
  (measured present in the stdlib) pinning facade against the real .node, demo legs ten
  + eleven with sabotage levers, byte-FIDELITY asserting the SAME pinned constant the cpp
  and python stanzas use (first tri-language byte agreement), and the capability ledger
  GAINS the JS column - four header rows + honest per-row cells; the checker script stays
  untouched (it is existence-only by design, scripts/check-capability-ledger.sh:9-10).
  (R4=A) the bridge is a workspace member `crates/modukit-js` - the name is already on the
  whitepaper's planned register (:43), so this settles a planned letter, not a new naming
  round; single lockfile and all cargo machinery inherited.
- **Rationale**: full grill + increment recheck (both fresh sessions per PIT-27) caught
  two overstatement blockers in the draft's measured claims and forced them straight
  (checker misdescription; libloading "unreferenced" error) - the fixed fact base then
  verified clean; every fork's A-option is the copy-of-precedent path, the non-A options
  are environment-dead (koffi), doctrine-dead (hand-written floor), or door-crossings
  (face 1, child-process shape).
- **Reference**: docs/wave-2-js-hearing.md (DRAWN; review trail §6); volume plan
  docs/wave-2-js-volume-plan.md follows the rail.
- **Re-review triggers**: M0 probe RED = stand-down with a named evidence row (no
  silent retry loops); the bridge enters the coverage denominator as a lib region at
  acceptance (D84a classification - revisit if it resists the 80-line honestly); face 1
  opens ONLY as its own script-host hearing (stage-4-plan.md:134); node ABI pin (modules
  =127, v22) re-arms R2 if the toolchain moves under us.

## D103: JS bindings volume ACCEPTED - four-point DoD green; modukit-js classified bin-like metric-exempt (2026-10-23)
- **Decision**: the volume (M0 martial probe, M1 generated bridge+facade over the 16
  rung-0 verbs, M2 sup rung with tri-language byte-fidelity, legs ten + eleven) is
  accepted on the D95 template: (1) goals evidenced - probe green incl. the type-shape
  de-risking (no tuples, no u64: create_object + i64), every demo state re-measured by
  the orchestrator (three levers observed RED, restorations green, pin_test 4/4);
  (2) frozen surface held - zero touch (contracts/, core src), Cargo.lock purely
  additive, the supply-chain fence caught the napi slip RED and was amended per its own
  admission rule (exact probe pins, one-door confinement); (3) coverage boundary -
  core 84.79 / transport 88.29 / codegen 86.43 all >= 80, and the named js question
  answered by CLASSIFICATION, not exception-by-mood: modukit-js is bin-like (D84a
  family with the runtime bins) - a generated 426-line shell whose proofs run
  node-side; the boundary table still REQUIRES and PRINTS the js row (visibility,
  not a vote), synthetic reds prove the exemption cannot shelter a shirking sibling;
  (4) docs swept - lane row, ledger 24 JS cells generated, plan §7 at landing.
- **Rationale**: unit-testing generated code re-tests the emitter (already measured
  inside codegen's 86.43); the bridge's live truth is the legs - the same evidentiary
  shape the runtime bins carry. Maintainer word: exempt (ruled at the verdict sheet).
- **Reference**: docs/wave-2-js-volume-plan.md §7; scripts/coverage-boundary.sh
  exemption block; stage-5 JS lane row.
- **Re-review triggers**: the exemption covers modukit-js ONLY while it remains a pure
  generated shell over the C door - any hand-written logic landing there voids it and
  re-arms the region; with egress someday, real Rust-side tests may retire the
  exemption honestly; metric-definition changes amend coverage-boundary.sh itself
  (D101 rule stands).

## D104: MediaServo benchmark - discipline tier adopted wholesale; delivery plane stays trigger-gated (2026-10-23)
- **Decision**: four adjudications walked one-by-one with the maintainer (protocol:
  adjudication-walkthrough; record docs/wave-2-benchmark-hearing.md). Rulings:
  (1) scope E - adopt MediaServo's engineering-discipline layer across three batches:
  batch 1 retires the supplier-private-function reads in the cmake lane file by
  minting ctest entries through the CTEST keyword at our pin (the twin project
  retired this pattern citing our repo as its precedent); batch 2 lands the shim
  version floor, --self-test planted-defect hooks on the reconciliation scripts, a
  new lane-table reconciler (cmake lanes vs Cargo members), clippy.toml,
  rustfmt.toml, rust-toolchain.toml; batch 3 lands environment authority (see 2/4).
  NOT adopted: the delivery plane (frontend/docker/deploy CLI/SDK install face -
  demand-triggered per the demotion lineage) and four regressions we refuse (keep
  llvm-cov, the 80 hard line, the single check.sh entry, centralized workspace deps).
  (2) interpreters B - pixi declared sole authority; demo legs probe-and-announce
  their interpreter origin; silent skip becomes a violation; the switch itself is
  egress-armed (no fake greens on this offline box). (3) format leg B - KEEP
  whole-workspace checking + style pin file; the changed-files-only scheme cures a
  large-team disease we don't have and our diff baseline trails unpushed work;
  explicit recorded deviation from the twin, re-openable. (4) bootstrap A - thin
  host wrapper on BOTH platforms delegating to PolyOrch/scripts/pixi-init.sh/.bat
  (auditable installer, pinned version, no-op when satisfied, lock-drift retry);
  host keeps submodule guard + mise + git-hook stages + a reserved mirror-policy
  slot; Windows first-run verification recorded as debt (owed either way).
- **Rationale**: same-family twin, same pin, same governance grammar - the
  discipline layer is portable fact; the delivery layer is somebody else's demand.
- **Reference**: docs/wave-2-benchmark-hearing.md (full contract + open ledger);
  verified anchors inside.
- **Re-review triggers**: repo outgrows the solo line -> revisit ruling 3 (and the
  incremental-fmt decline); egress returns -> warm pixi locks, install cargo-deny,
  flip interpreter authority, arm advisory leg; any Windows-capable run -> settle
  the .bat first-run debt; first external SDK consumer -> open the delivery-plane
  hearing (install face, SOVERSION posture).

## D105: Benchmark volume ACCEPTED - discipline tier landed, same-day audit swept (2026-10-23)
- **Decision**: the benchmark volume (D104 hearing E/B/B/A + plan calibers A/A/A +
  batches 1-3) is accepted on the D95/D101/D103 template: (1) goals re-measured by
  the orchestrator - twelve items plus two acceptance-QA additions (rs shelf banding,
  maintainer-ruled A; emitter root cure), every new gate observed red on the real
  gate before trusted (CTEST-keyword census byte-identical at 9 entries, RUNNER
  sabotage, guard-hidden supplier, floor 99.0 FATAL, presets version 999, four
  self-test hooks, planted unwrap and fmt); (2) frozen surface held - contracts/
  zero-touch since volume start; production Rust delta = four behavior-preserving
  lint fixes plus one emitter template line (verified via the leg's own re-emission
  byte-identity); v1 surface untouched (D87); (3) coverage boundary - fresh run at
  the acceptance edge: codegen 86.44 / core 84.41 / transport 88.29 all >= 80, js
  row printed and vote-skipped per D103; (4) docs swept - the same-day full
  doc-audit (5 dims; 45 raw findings -> 26 merged -> all landed in 8 commits) fixed
  the drift this volume itself caused and closed the unguarded bindings/ shelf.
- **Rationale**: the volume's thesis - checks must bite - applies to its own paper
  trail; accepting without the audit sweep would ship exactly the staleness class
  the volume exists to retire.
- **Reference**: docs/wave-2-benchmark-plan.md §9-§12 landing notes + audit entries;
  docs/wave-2-benchmark-hearing.md.
- **Re-review triggers**: plan §7 debts (egress-armed switches, Windows first-run of
  the bat twin, China-mirror slot - maintainer register items 9/10); incremental-fmt
  decline re-opens if the team or repo outgrows the solo line; the floor bump-note
  rule binds every future PolyOrch bump (body bullet or the gate floor is stale).

## D106: Plugin-door hearing adjudicated one-by-one (C,A,A,A) - wire-native language plugins; embed road armed (2026-10-23)
- **Decision**: four adjudications walked one by one (record:
  docs/wave-2-plugin-door-hearing.md). (1) DOOR = wire-native: Python/Node plugins
  are language processes speaking the EXISTING process wire through the inherited
  control fd - zero new deps, zero kernel change (exe arm always ate arbitrary
  executables; manifest.runner already plumbed; HELLO = the plugin's own
  self-report per modukit-run's header). The embedded-interpreter road (.so
  hosting CPython/QuickJS) is armed with named offline blockers (no Python.h,
  no JS engine crate cached; pyo3 family in cache is moot without headers).
  (2) WIRE PROMOTED to published contract: frame ledger + golden frame vectors
  into contracts/ (fdset grammar); Rust-side parity leg in check.sh's FAST
  section (never interpreter-skippable) with built-in --self-test; both skins'
  conformance tests read the SAME vectors; amendment rides D83 (WIRE_VERSION byte
  per frame, tail-append, break = hearing). (3) SKIN = bindings/py + bindings/js
  plugin-side runtimes, HAND-WRITTEN (event loop is the substance; generator
  armed until the ledger is hammered); plugin artifact = executable script
  (shebang); test-plugins bands complete: rs cpp py js. (4) ACCEPTANCE = two
  layers: env-free frame-parity leg + two demo legs (wave2-plugin-py/js:
  conformance stage → lifecycle end-to-end with the SAME fidelity constant →
  embedded orphan census; sabotage levers), capability ledger gains its
  plugin-direction table, leg-count prose syncs at landing.
- **Rationale**: the whitepaper's polyglot claim ships 3 embed languages but only
  Rust+C++ plugin sides; the process wire is the only door this offline box can
  build today with zero kernel surface growth - and promotion to golden-vector
  contract is what makes three-party shaking-on-one-stone auditable.
- **Reference**: hearing doc (roster, options, verified sources incl. the
  stand-in-executable precedent modules/01 §2 and manifest.rs:49).
- **Re-review triggers**: egress lands (headers/engine crates) or a real
  same-process fast-lane need -> open the embed-road hearing; frame ledger churn
  after the first real plugin -> skin emitter proposal; first cross-bundle
  resource desire -> res:// + share-resources hearing (D30); plan doc pending:
  docs/wave-2-plugin-door-plan.md (Momus review before code).
- **Amendments (2026-10-23, post-review round, maintainer-adjudicated one by
  one)**: A1 - the bundle door's unconditional dlopen probe made "zero kernel
  change" false for script artifacts; ruled: runner-bearing entries skip the
  probe only (hash envelope, grammar, id cross-check stay) - 3-line amendment +
  tests + reds, batch 0 of the plan. A2 - plan v1's silent scope cut (bus
  roundtrip dropped from the legs) reversed: hearing acceptance sentence is
  contract, both skins carry the full 11-kind scope; clock = clean DIAL refusal
  only. Full text: hearing doc "Post-hearing amendments" + plan v2.
## D107: Plugin-door volume ACCEPTED - script plugins speak the published wire in python and node (2026-10-27)
- **Decision**: the plugin-door volume (D106, batches 0-3) accepted on the
  four-step battery. (1) Gate: full check.sh green twice over the volume tail
  (THIRTEEN demo legs; the second run after the fdpass cold-flake family hit).
  (2) Frozen surface: contracts/ grew ONLY additions - modukit_wire.h + 14
  golden vectors + index (planned promotion per D106 ruling A); existing
  contracts byte-untouched (diff name-status = 16 adds, 0 modifications);
  embed/wire/ledger parity legs all green. (3) Coverage boundary re-measured
  with wire_golden.rs in the codegen region: core 84.28 / transport 88.76 /
  codegen 84.75 - all >= 80 (bins + fixtures excluded per D84/D103).
  (4) Plan §6 ledger: every row evidenced in-batch (double-red batch 0, parity
  self-tests batch 1, leg levers both doors) + two gap plants run at
  acceptance: E-table row drop -> ledger leg RED; golden byte corrupt ->
  conformance RED before any launch; both restored green, tree clean.
- **Surfaces**: skins bindings/py/plugin_runtime.py + bindings/js/plugin_runtime.mjs
  (hand-written, stdlib-only, all 11 kinds each); fixtures py/js echo+liar;
  legs demo-wave2-plugin-py.sh / demo-wave2-plugin-js.sh (twelve + thirteen);
  contracts/modukit_wire.h published; E table 32 cells generated.
- **Deviations recorded**: batch-3 §7 (ctypes host face, readlink runner
  resolution, underscore fixture names, E-table flip residue); ctest-stage4
  cold flake family 3 hits / capture hardening worked on the 3rd.
- **Reference**: docs/wave-2-plugin-door-plan.md v3 (§5-§7, §9); history
  2026-10-23 + 2026-10-27 entries; D106 hearing + A1/A2 amendments.

## D108: Parent-push hearing adjudicated (A,A,A,A,A) - bus-level pump hook; bell gate retired (2026-10-27)
- **Decision**: five adjudications walked one by one (record
  docs/wave-3-parent-push-hearing.md; the gap was NAMED at stage-5-plan
  section 3). (1) The drain hook lives INSIDE `Bus::publish`, after the
  fan-out and outside the topics lock - one doorway for every origin, and
  `kernel.bus().publish()` stops being a silent bypass (the freeze makes the
  kernel-door alternative's bypass permanent). `on_publish`'s explicit drain
  loop is deleted. (2) The bell-only pump (`pump_local_bell`) and its
  TIMER_V2 DELIVERY gate retire: bell topics follow ordinary subscription
  law; D99 R5-A's delivery clause is SUPERSEDED by this record; the
  capability bit keeps its DIAL-eligibility job and the wire contract is
  untouched. (3) Child control sockets go non-blocking; would-block is a
  COUNTED SHED for that child (registration kept), hard errors deregister -
  commandment 3 holds for every publisher. (4) DELIVER carries the publish's
  own `qos_to_i32` code (the `on_publish` mirror); deferred topics are a
  no-op (subscribe already refused them with -26). (5) Verification: a HOST
  PUSH stanza on legs twelve and thirteen (host-side driver publishes through
  the in-process trampoline; the child must receive via `seen`) plus the
  single-point lever `MODUKIT_HOST_PUSH_OFF=1` at the hook-install site, and
  three unit tests (outside-lock firing, counted shed on a filled socket,
  deferred no-op).
- **Surfaces**: crates/modukit-core/src/bus.rs (hook field + install), bus_wire.rs
  (drain consolidation, `pump_local_bell`/timer set/`note_timer_child` deleted),
  kernel/supervisor wiring at the existing attach seam, counters (wall-shed),
  scripts/demo-wave2-plugin-py.sh + -js.sh, docs/modules/06.
- **Reference**: docs/wave-3-parent-push-hearing.md (five rulings + closure);
  stage-5-plan section 3; enforcement rules D87 (surfaces stay additive).
- **Amendment (2026-10-30 doc-audit)**: only batch 0 landed (hook field +
  fire-after-lock); the Surfaces text above is the intended end state, not the
  current tree. `pump_local_bell` / `note_timer_child` remain in
  `bus_wire.rs` and are called by `wiring.rs`; `set_publish_hook` is installed
  only in tests. Production install, pump deletion, the HOST PUSH stanza, and
  `MODUKIT_HOST_PUSH_OFF` are batches 1-2 in `docs/wave-3-parent-push-plan.md`.
- **Amendment (2026-11-03 doc sync; implementation landed 2026-11-02)**:
  batches 0-2 landed. The hook is installed at the supervisor seam; the bell
  pump and timer gate are deleted; writes ride the bounded outbox with
  STALL/SHED/LOSS counters; legs 12/13 show `HOST PUSH PASS`, and the lever
  reds only host-origin traffic while child-origin stays green. Batch 3
  acceptance (coverage boundary, frozen-surface audit, ledger walk, verdict
  sheet) remains.
- **Update (2026-11-03)**: the Batch 3 verdict was accepted and minted as
  D110; the parent-to-child push volume is closed.

## D109: Non-functional surface adopts the VisiaEngine shape (2026-10-29)

- **Decision**: the non-functional surface - root config, build assembly, pixi, script
  framework, agent config, docs skeleton, directory layout, CI, hooks, IDE adapters,
  and gitignore - follows VisiaEngine (VE). Functional code, contracts, binding
  implementations, demo assertions, and project memory entries stay ModuKit-owned.
  Sixteen adjudications were walked one by one: ten at the hearing, two follow-ups
  (MSRV method = measured-lowest; qoder = per-surface probe), and four P0 review
  rulings (bootstrap agent-sync = advisory + B4 after B2; AGENTS single-source section
  in B2; gate-abi in B3 + cmake-smoke in B4; CONSTRAINTS source = check.sh only,
  `ci` is an alias).
- **Rationale**: maintainer ruling 2026-10-29 ("everything non-functional follows
  VE"); VE's no-dead-file and no-dangling-reference disciplines bound the copy.
- **Impact**: B0-B7 batches in `docs/ve-parity-plan.md`; B8 deferred; pixi becomes
  single-track (mise/rust-toolchain retired after pixi node lands); MCP has one
  canonical source generating root `.mcp.json` plus the opencode `mcp{}` merge.
- **Reference**: `docs/ve-parity-plan.md` (plan of record); `.refinfo/VisiaEngine`
  (read-only donor).
- **Re-review triggers**: MSRV lands at 1.99 only; qoder project-level MCP
  unreadable; install-tree milestone opens.
- **Amendment (2026-10-30)**: B8 opened on maintainer word. H0a
  (`gate-rules` / `spec-trace` legs), H0b (optional CodeBuddy target), H1
  (`rules-links.py` / `skills-links.py`), and H2a (`skill-authoring`) landed;
  H3 restart, H2b budget, and H4 closeout remain. The original "B8 deferred"
  impact stays as the 2026-10-29 record.
- **Amendment (2026-11-02)**: H3 passed the fresh CodeBuddy host probe, H2b
  selected full 41-skill activation, and H4 closed the batch. B8 is COMPLETE
  (host plan revision 8; VE-parity revision 14).

## D110: Parent-to-child bus push accepted (2026-11-03)

- **Decision**: accept the D108 execution verdict and close the volume. Batches
  0-2 are the accepted behavior: one post-fan-out publish hook drives the wall
  pump; bell-only delivery and its TIMER_V2 gate are retired; child writes use
  the bounded outbox with STALL/SHED/LOSS counters; legs 12/13 prove host-origin
  push; `MODUKIT_HOST_PUSH_OFF` suppresses only host-origin traffic.
- **Accepted evidence**: 36-leg `ci` green; pinned coverage core 84.58%,
  transport 88.29%, codegen 87.30% (JS exempt per D103); 59 suites / 304 tests
  passed; frozen surface zero-touch; old bell symbols absent from `crates/`;
  HOST PUSH and host-origin-only lever proven on both plugin legs.
- **Named residuals**: the outbox's defensive `Ok(0)`/`WriteZero` branch is not
  naturally reachable through the suite; STALL/SHED/LOSS counters stay on
  `ParentFanout` instead of `Snapshot.counters()`; retry occurs only on the next
  publish to that child (no timer thread). Each is trigger-gated, not silent debt.
- **Impact**: parent-origin publishes no longer bypass subscribed exe children;
  the parent-side wall registration outlives the START ack and retires at stop;
  when the exe rung is active, `modukit_bus_publish` routes to the supervisor
  bus. `contracts/`, `bindings/`, `wire.h`, and goldens remain untouched.
- **Reference**: `docs/wave-3-parent-push-plan.md` §11 (accepted verdict sheet);
  `docs/modules/06-topics-and-bus.md` §8 (as-built).
- **Re-review triggers**: fold wall counters into `Snapshot.counters()`; add
  periodic/timer-driven outbox drain; open post-start child-to-child overlap.


## D111: One-word terminology - the managed unit is a bundle (2026-11-25)

- **Decision**: the managed unit carries ONE user-facing word: **bundle**
  (manifest + artifact + lifecycle + services). `plugin` retires from the
  user-facing vocabulary (it and `bundle` were near-synonyms for one referent
  - the measured confusion source); `service` stays (distinct job); `module`
  stays quarantined to documentation deep-dives and language import units.
  Ruled with sunk costs explicitly EXCLUDED (two frozen-lens panels: the
  terminology census and the two-tier first-principles review). The design
  law: the taught word equals the written symbol - the ABI face renames with
  the vocabulary. Execution waves W0-W6 live in docs/bundle-unification-plan.md
  (A1-A6 mechanics ARMED there); nothing executes before those close.
- **Accepted evidence**: panel census (plugin 39 files vs bundle 15 - noted
  and deliberately NOT decisive); first-principles verdict (bundle denotes
  the self-contained managed module = our core; plugin denotes the host-
  socket role = our deliberately minimal face); native OSGi precedent 2:1
  (CppMS + celix chose bundle at their own greenfield; CTK chose plugin);
  scale survey ~2860 hits / 260 files.
- **Consequences**: D87 amendment rides the plan's A1 (break style); history
  surfaces stay append-only (this entry; plan bodies get rev-notes only);
  the morning `plugins/` output-dir half-work was reverted (superseded by
  the one-word ruling - the build dir becomes `bundles/<name>/` per A4).


## D112: MCP browser resolution ladder - out-of-the-box local-playwright (2026-11-25)

- **Decision**: `mcp setup` resolves a WORKING browser for `local-playwright`
  on every host the repo touches, through a ladder whose first rung is
  Playwright's OWN installer: the pin's managed build, **including its
  dropped-host fallback** (`PLAYWRIGHT_HOST_PLATFORM_OVERRIDE`, measured to
  work on Ubuntu 20.04 / glibc 2.31: the same 154.0.8037.0 build the pin
  wants, downloaded to the standard cache, then proven by a real
  `browser_navigate`). Rung 2 is a live system browser (absolute path +
  `--version` proof); rung 3 is nothing usable -> WARN, strict reds it.
  The outcome is written ATOMICALLY to `out/mcp-browser.json` and handed to
  the server through the official envs, never through spec args (CLI flags
  outrank envs and would pin one mode, blocking the ladder).
- **Adjudicated**: NINE points walked one by one (2026-11-25): (1) version-
  exact fallback before system browsers, (2) env-driven handoff, (3) record
  in `out/`, (4) auto-headless + `MODUKIT_MCP_FORCE_HEADLESS` escape,
  (5) `mcp latest` as the only registry-facing surface, (6) full platform
  segment coverage, (7) a read-only browser leg in `gate-mcp`, (8) integrity
  check on downloaded artifacts, (9) zip/dir cache pairing under one GC rule.
  Points 6/8/9 were overtaken by measurement (see Consequences) - the
  rulings' INTENT (version-exact, integrity, bounded cache) survives, the
  mechanism they assumed does not.
- **Measured corrections to the plan (rev 3 -> as-built)**: Chrome-for-
  Testing publishes NO sha256 (known-good JSON carries `url` only; the
  `.sha256` sidecar 404s), so point 8's official-hash source does not exist
  and the whole self-built download path became unnecessary: Playwright's
  own installer already carries the fallback build, which collapses points
  6 and 9 (no per-platform URL table to maintain, no zip pairing to GC).
  Recorded as the reason the ladder is three files, not three hundred lines.
- **Consequences**: `mcp-servers.json` loses `args` and keeps the
  declarative `browser` field; `gate-mcp` grows a read-only browser leg
  (SKIP-yellow on an unresolved record, same convention as a missing npm
  package, never downloading or launching anything); `mcp latest` reports
  only - the pin NEVER floats, so launcher drift stays fail-fast
  (review #4/#16); the launcher prepends its own node dir to PATH (an
  `env node` shim otherwise resolves a v10 system node and dies);
  `bash scripts/mcp-browser-probe.sh` (task `mcp-probe`) is the C0 leg that
  proves a page actually opens. Residual risks recorded in
  `docs/mcp-browser-plan.md` §5 (trust boundary of the record, single-dev
  tree). Plan of record: `docs/mcp-browser-plan.md`.

## D113: The embed call door addresses a service by its canonical id (2026-12-14)

- **Decision**: `modukit_service_call` reaches the service whose canonical
  id the caller named, through a new by-id typed acquire
  (`Registry::acquire_by_service_id`). Several native services may be live
  at once and each is reachable. Among same-id entries the
  ranking-then-registration-order tie-break is unchanged.
- **Adjudicated**: ONE point walked one by one (2026-12-14), ruling B over
  A (document the limit, kernel untouched) and C (log as debt). The point
  came out of the code review of the WP6 commit `d30d146`:
  `examples/two-bundle-app/host.c` said a direct consumer call "would
  answer NOT_FOUND by design". A probe measured -14 while both bundles were
  ACTIVE and a 39-byte answer once the provider stopped.
- **Superseded**: the `embed.rs` module comment's design decision 7
  ("service-lookup limit, honest gap, reported not hacked") is closed by
  this ruling; the comment now records D113.
- **Surface reading**: the verb's signature, return codes and header text
  are unchanged. The header already promised id addressing
  (`contracts/modukit_embed.h`, `modukit_service_call`), so this is a
  behavior correction inside the frozen contract, not an ABI amendment:
  no header edit, no parity regen.
- **Consequences**: `Registry` gains one additive public method; `acquire`
  and it share one hold path. Regression guard:
  `embed::tests::service_call_addresses_each_live_service_by_id` (red
  observed at -14 before the fix). `demo-two-bundle` asserts the consumer
  answers by its own id while the provider is live; tutorial 08 reads true.
  Callers that only ever reached the first-registered service are
  unaffected.

## D114: Call answers sized by the caller's buffer; both call doors address by id (2026-12-14)

- **Decision**: 1) `modukit_service_call` gives the provider the room the
  caller offered: the kernel sizes the bundle's output buffer as
  `max(response_cap, input, 64) + 64` (`NativeService::invoke_with_room`);
  the old floor is kept for callers that offer nothing. 2)
  `modukit_sup_service_call` addresses proxies through
  `acquire_by_service_id` (D113 applied at the second entry point).
- **Source**: the 2026-12-14 API gap analysis of the C/C++ SDK (compendium
  and OSGi comparison). Measured before the fix: a 300-byte answer to an
  empty request failed with SERVICE_CALL_FAILED(-25) although the host
  offered a 512-byte buffer; a later-registered proxy answered
  NOT_FOUND(-14) while it was live.
- **Surface reading**: verb signatures, return codes and the cap
  discipline (fail rather than truncate against the caller's
  `response_cap`) are unchanged. One bundle-header comment gained the
  size rule; no verb was added or removed, so no parity regen.
- **Consequences**: regression guards
  `service_call_answer_fits_the_callers_response_buffer` (dl) and
  `sup_service_call_addresses_each_live_proxy_by_id` (sup, a stand-in
  child answered over a control socketpair), both red before the fix.
- **Open (not decided here)**: the shadow runner's START handler probes
  one hard-coded method (`"echo"`, `modukit-runtime` `PROBE_METHOD`) and
  advertises only that method; a bundle whose service does not answer
  `echo` cannot start under `exe` placement. *(Closed by D116, 2026-12-14.)*

## D115: The runtime-context volume - five API gap rulings (2026-12-14)

- **Decision**: the five open items of the 2026-12-14 C/C++ SDK gap
  analysis were adjudicated one by one (2026-12-14): 1) a v4 host table
  adds an `acquire_context` slot so a dl bundle can obtain a runtime
  context by name after `start()` returns (D83 tail-add; v1-v3 untouched;
  the context is kernel-owned, valid until `stop`, released by the
  kernel); 2) service properties ride that context as one tab-separated
  `key=value` text (numeric values parse as integers so `>=`/`<=` and the
  reserved `ranking` work; the existing text grammar of
  `find_services` is the precedent); 3) the host learns about events
  through a readable descriptor verb - the kernel writes one byte per
  event, the host reads events with the existing resumable cursor
  (callback delivery was rejected: the one big lock makes host callbacks
  a deadlock class); 4) ONE ambient kernel per process is a standing
  design rule with a trigger (a real need for two kernels in one
  process reopens it; CppMS `NewFramework` is the donor shape); 5) the
  `modukit_host_embed_v1` bookkeeping struct is DELETED from
  `contracts/modukit_embed.h` - the header must not declare a surface
  with no access verb.
- **Adjudicated**: ONE at a time; rulings B, A, B, A, A in that order.
- **Consequences**: item 3 is an additive embed verb (header + mirror +
  ledger row + parity); items 1 and 2 are one append-only v4 table in
  `contracts/modukit_bundle.h` with the codegen face following; item 4 is
  prose (module 01 + the header's ambient note); item 5 removes ~40
  declared lines and the `embed.rs` decision note that explained why no
  accessor ships.
- **As built (2026-12-14, same day)**: item 5's premise was corrected
  during execution - the struct was NOT pure bookkeeping: the Python
  emitter parsed it to emit a ctypes layout pin, so the slice deleted the
  struct AND the emitter's vtable mirror (goldens, `py_emitter` vtable
  test, and the `embed.rs` note all followed). Item 3 landed as
  `modukit_event_fd` (a `UnixStream` pair; the ring gained a platform-
  neutral `attach_notify` hook; Unix only, CONTRACT_VIOLATION elsewhere).
  Items 1+2 landed as `HostAbiV4` + `RuntimeContextV1`
  (`crates/modukit-core/src/host_v4.rs`): log / property-carrying
  registration / find / id-addressed call with a depth bound / config
  read, kernel-owned until stop, registrations released at stop/uninstall
  (`ConfigAdmin` became `Clone` over shared `Arc<Mutex>` state).
  Regression guards: `event_fd_turns_readable_when_the_ring_gains_an_event`
  and `v4_context_survives_start_and_releases_at_stop` (post-start context
  validity is asserted after `Kernel::start` returns). Pins bumped
  deliberately: embed verb count 25 -> 26, rung-0 17 -> 18, ledger
  section F (HOST4_ABI_FIELDS) + its gate block.
- **Open**: the shadow runner's hard-coded `echo` self-check (D114 note)
  stays open; the v4 context gives a dl bundle no say over it.
  *(Closed by D116, 2026-12-14.)*
- **Clarification (2026-12-15, D6/M13, append-only)**: ruling 4's "one
  ambient kernel per process" is scoped **one ambient kernel per rung**.
  The shipped embed face runs two ambient kernels by design - the dl rung
  kernel in `embed.rs` and the exe rung Supervisor in `embed_sup.rs`
  (`contracts/modukit_embed.h` block "TWO RUNGS, TWO AMBIENT KERNELS").
  A second kernel inside a single rung (or per verb face) still reopens
  the ruling; the original wording above and its `docs/modules/01`
  citation stay as the historical ruling text.

## D116: The exe start door verifies the wire, not a method name (2026-12-14)

- **Decision**: the runner's post-start probe no longer gates START. Two
  checks remain, in this order: 1) the author-code channel must answer an
  unknown method with a negative code - a method-name-agnostic guard that
  never names a method of the bundle's own contract; 2) the `echo` probe is
  best-effort and only decides the advertised method list - a bundle that
  answers a different method (for example the `provider` fixture's `ping`)
  announces an EMPTY list and starts normally.
- **Source**: the open bullets of D114 and D115, found while testing the
  sup call door: installing the `provider` fixture (answers only `ping`)
  over the exe rung failed with a runner-side -1, so a legitimate bundle
  could never start under `exe` placement.
- **Surface reading**: no C ABI change. The REGISTER frame keeps its
  `methods` field (the parent stores it informationally and never
  pre-rejects a call); a bundle that answers `echo` still advertises
  `["echo"]`, so the dual-placement proof reads unchanged.
- **Consequences**: regression guard
  `exe_bundle_answering_a_non_echo_method_starts_and_answers` (sup face,
  the `provider` fixture, `ping` round-trips verbatim). Module 01 §2 reads
  true.
- **Open (not decided here)**: the runner still probes exactly one name;
  generated contracts advertising real method lists remain the codegen
  lane's job (04 §1).

## D117: The agent-governance port, round two - roles, teams, shell and five gates (2026-12-14)

- **Decision**: ModuKit adopts the OpenDIADS governance shape it discarded in
  round one, on the condition the donor states itself: a role is one acceptance
  command. Six role cards (`.agents/agents/`), three orchestration-intent maps
  (`.agents/teams/`), three shell docs (`.agents/shell/`) and five gate scripts
  land as one batch. Roles: rust-core, contract-keeper, agent-infra,
  code-reviewer, evidence-critic, release-captain.
- **Source**: `.refinfo/OpenDIADS` (read-only donor). Round one ported its skills
  and rules under GB-1..GB-12 and recorded "discarded: agents/teams role tree
  (no substrate)". The maintainer's benchmark-port word re-opens that discard;
  the substrate is the acceptance line plus a lint, not a host runtime.
- **Surface reading**: no product surface moves. Roles and teams document who
  signs what; they are not a generated host layer and add nothing to
  `.opencode/opencode.json` `instructions[]`.
- **Gates adopted**, each carrying a `--self-test` that plants its own defect
  (C0): `scripts/agents/agent-lint.py` (role frontmatter, the `My acceptance:`
  line, `## Forbidden`; team members resolve to real roles; shell triad
  present), `scripts/check-ruling-evidence.sh` (from D117 on, a coverage claim
  in this ledger names its evidence), `scripts/check-doc-recon.sh` (a normative
  doc may not freeze a count a live source measures), `scripts/check-entry.sh`
  (front-door exit codes, and every task the USAGE block promises exists in
  `pixi.toml`), `scripts/check-license.sh` (the four license surfaces agree).
  All five are legs of `check.sh` and their red replays ride
  `run-selftests.sh`.
- **Discarded, with reasons** (do not re-propose): `gate-memory-digest` (ModuKit
  generates its digest and `gate-agents` compares it), `check-commit-shape`
  (owned since C3), `gate-deps` (the `cargo-deny` leg), `gate-plant` /
  `gate-provenance` / `gate-p1-*` (batch-and-quota machinery with no batch
  ledger here), and a `targets.json` mount for roles (a role is read by an
  agent, never injected by a generator).
- **Consequences**: round one's discard sentence is superseded here and
  annotated in `docs/agent-governance-borrow-plan.md` GB-13. Landing census:
  `scripts/check-doc-recon.sh` measured the normative docs clean, and
  `scripts/check-license.sh` found the four surfaces already in agreement.
- **Open**: a role card is documentation until a host supports mounting one;
  `.agents/teams/*` carries routing intent only and is not a gate. Neither
  claims work on its own.

## D118: docs/ keeps living documents; rounds of record live in docs/plans (2026-12-14)

- **Decision**: `docs/` root carries only living documents (whitepaper, architecture,
  modules, env, features, capability ledger, codegraph note, `reference/`, `sdd/`,
  `tutorials/`). Every round of record moves to `docs/plans/<slug>/PLAN.md`, a hearing
  that ruled the round sits beside it as `HEARING.md`, and a delivered round is
  `git mv`-ed to `docs/plans/_archive/<slug>/` - nothing is deleted. `docs/plans/README.md`
  is the single status table, and it also carries the old-flat-path map for memory records
  written before the move. A dated analysis is not a plan: it lands in `docs/reference/`
  with an `audit`-type roster row.
- **Source**: maintainer directive (2026-12-14) to consolidate a docs/ root that had grown
  27 `*-plan.md`, 6 `*-hearing.md` and one dated snapshot beside six living documents, with
  `.refinfo/ms_rtc/docs` named as the shape to follow (`plans/<slug>/PLAN.md`, `_archive/`,
  a status index).
- **Surface reading**: documentation only. The arrangement follows the donor; the local
  constraints it must respect are append-only plans, gate-liveness and the D111 vocabulary
  guard - all three keep working with one prefix (`docs/plans/`) in the vocab allowlist.
- **Consequences**: `.agents/shell/docs-convention.md` section 1/2 carries the new
  placement and move rule; `book/toc.toml` sources and `scripts/gen-llms-txt.sh` point at
  the new paths; `docs/state-gap-analysis-2026-12-11.md` became
  `docs/reference/state-gap-analysis-2026-12-11.md` and gained a roster row. Landing
  census: `bash scripts/check-doc-refs.sh` 0 dead, `scripts/check-bundle-vocab.sh` clean
  under `MODUKIT_VOCAB_ENFORCED=1`, `bash scripts/gate-docs.sh` green.
- **Open**: which of the three remaining active rounds closes next is unchanged by this
  ruling; the index names them.

## D119: The port ledger gets a gate, and the deny tool becomes a dependency (2026-12-14)

- **Decision**: two repo-audit findings closed as mechanisms, not prose. 1)
  `scripts/check-provenance.py` checks the port ledger three ways - every adopted
  destination in `docs/reference/visiaengine.md` exists, every donor side resolves under
  the `.refinfo/VisiaEngine` clone (loud SKIP without it), and every skill whose
  frontmatter names VisiaEngine is registered by a ledger row. 2) `cargo-deny` joins
  `[feature.tools.dependencies]`, so the deny leg runs instead of skipping.
- **Source**: repo-audit Full 2026-12-14 #2, findings F2 (the leg skipped on "this
  offline box cannot install it", a stale network belief) and F3 (a 58-row ledger with no
  gate). Donor precedent: `.refinfo/OpenDIADS/scripts/gate-provenance.sh`, which makes the
  same three checks so a ledger cannot drift silently.
- **Surface reading**: no product surface moves. The deny leg changes from SKIP to a real
  run (`bans ok, licenses ok`, two unmatched-allowance warnings); the provenance gate is
  documentation-integrity only.
- **Consequences**: the gate found real drift on first run and it was repaired rather than
  silenced - five ledger rows were missing (`adjudication-walkthrough`, `ecosystem-scan` as
  the alias stub, `lesson-review`, `skill-router`, `think-before-act`) and two destinations
  still pointed at the pre-B8 `scripts/` path instead of `scripts/agents/`. The leg census
  grew by one (`provenance`), the self-test replay set to 22, and `CONSTRAINTS.md` was
  regenerated by `agents sync`.
- **Open**: the reverse check covers the skills band only; a non-skill port that forgets
  its row is caught by the forward and donor checks but not by a reverse sweep. Widening it
  needs a defined donor scope, which this ruling does not invent.

## D120: Architecture scope clarified - governance runtime, two-layer determinism, ops-first sequencing (2026-12-14)

- **Context**: maintainer scope correction - ModuKit is not merely a "node-level" bundle
  loader; it owns service governance, orchestration, ops/topology/tracing, and a controllable
  deterministic data-communication layer. Four adjudications walked one by one
  (user-adjudicated one by one, A/C/A/A).
- **Decision**:
  1) Orchestration = intra-host tail-add (boot DAG, failover D47, control panel D44);
     cross-machine service reach rides the Stage-5 zenoh carrier (planned); fleet placement
     scheduling stays with the external orchestrator (`modules/01:110` identity refusal stands).
  2) Determinism is two-layer: logical replay determinism (step clock D20 HAVE, recorder D16
     drawn) + bounded outbox (D108/D110 HAVE) on the bus, soft-RT; zero-copy predictable latency
     on the bus is DRAWN not have - the bus byte-copies today (bus.rs clones per subscriber;
     core has no modukit-transport dependency; pool/descriptor unintegrated; iceoryx2 vendor-shm
     lives in the transport crate, not on the bus production path). Hard-RT bounded latency/ordering lives in
     a system-layer real-time plane OUTSIDE the bundle bus (VSOA pattern: SylixOS hard-RT under
     the soft bus). Clock sync (PTP/gPTP/EtherCAT DC/PROFINET PTCP/TSN) is system-layer, per the
     D20 re-review trigger "interface to platform time-sync, stays outside kernel". The
     system-layer boundary HEARING is authorized but NOT held; D3 "no hard RT" STANDS until that
     hearing (D83 break-by-hearing).
  3) Ops/topology/tracing = single-host faces tail-add first (D32 watch/graph/live-topology,
     D44 ctl/CLI, D16 recorder/Foxglove, DAP); cross-node observability is sink topology
     (designed, not identity-refused), OTLP/Prometheus P2 sink gated on a real fleet/collector
     need; distributed trace-context is absent and waits for a real consumer.
  4) Sequencing: ops faces + D8 update verb land first (foundational kernel-gaps/bundle-pack
     already executed); the #2 hearing runs as independent deliberation; Stage-5 carrier opens
     on a real cross-machine creditor + D84 80; trigger-gated items (D47/D40/D34/D20-PTP) open
     on real need.
- **Source**: four adjudications this session; VSOA first-hand (docs.acoinfo.com/vsoa,
  acoinfo.com/product/system/sylixos, cloudnative_architecture - fetched 2026-12-14); EtherCAT
  DC (docs.etherlab.org IgH 3.5), PROFINET IRT/PTCP (ethercat.org
  Industrial_Ethernet_Technologies.pdf), IEEE 1588/gPTP/TSN (tsn.readthedocs.io, arxiv
  2211.14138/2306.03691) - fetched 2026-12-14; repo anchors `modules/01:110`,
  `modules/03:70-71,94-95,103`, `modules/06:90-91`, `modules/10:92,146`, D3/D19/D20/D83/D87.
- **Surface reading**: no product surface moves. D3 text unchanged; `modules/01:110` identity
  refusal unchanged; v1 frozen surfaces (D87) untouched. The ruling clarifies scope and names a
  hearing trigger; it does not amend the availability grade.
- **Consequences**: `docs/architecture.md` 6/11/12 + `modules/01/03/06/10` carry D120
  cross-refs; high-water D119->D120 synced across AGENTS/status/architecture prose.
- **Open**: #2 system-layer hard-RT boundary hearing NOT held (D3 re-review trigger,
  `modules/03:94-95`); D20 PTP-interface trigger gated; Stage-5 carrier needs creditor;
  cross-node OTLP P2 gated; distributed trace-context absent; zero-copy-on-bus DRAWN not have
  (M3: pool/descriptor unintegrated, bus byte-copies today, Stage5+ integration); Linux hard-RT
  UNPROVEN (M4: OS substrate + latency/ordering budget belong to the not-yet-held hearing,
  SylixOS->Linux transfer unmeasured); D47/D40/D34 by real need;
  closeout tails (Windows naming/scaffold run, architecture + state-gap maintainer review).
- **Corrections (lesson-memory)**: (a) state-gap 3 cited as "armed NOT STARTED" was stale -
  kernel-gaps/bundle-pack executed 2026-12-11 (plans/README live table); (b) the prior "B
  internally contradictory" framing overstated - C is viable, VSOA exemplifies the two-layer split (vendor-self-reported live fetch, SylixOS->Linux cross-substrate transfer unproven; hard-RT on Linux belongs to the not-yet-held hearing);
  (c) the "node-level runtime" label undersold the governance/orchestration/ops surfaces the
  repo already draws.

## D121: Expert-panel correctness pass + trigger discipline (2026-12-14)

- **Context**: five-role isolated expert panel (R1 correctness, R2 evidence/devil's-advocate,
  R3 ABI/portability/tailorability, R4 ops/robustness/security, R5 extensibility/scenario/long-term)
  reviewed the architecture post-D120; eight adjudications walked one by one
  (user-adjudicated one by one). Panel verdict: bones correct and honestly gated, but the
  identity outruns the shipped surface, plus real code defects and doc-truth holes. D120 is
  internally consistent (R1) and stands; the problems are as-built/prose drift, not D120 conflicts.
- **Decision (eight rulings)**: 1) B - D120 truth correction EXECUTED (zero-copy-on-bus
  have->drawn, bus byte-copies today; VSOA proves->exemplifies, cross-substrate unproven; M3/M4
  open items added). 2) A - correctness/security defects FIRST: H1 v4 dead door -> H4 crash
  presence -> H5 bus rung -> H3 namespace guard, TDD (failing fixture first for H4/H5); H2 install
  probe into the first-untrusted hearing; then ops faces per D120 ruling 4, bridge after.
  3) A - H2 severity HIGH (conditional: exe rung + shipped script bundles already cross the trust
  boundary the probe ignores); untrusted-trigger wording must name the install probe explicitly
  alongside signing/capability-hard-check/trust-veto/quotas as ONE piece; deadline before first
  untrusted bundle. 4) B - gate blind-spot fix (C0 observe red) + cheap truth now; file rename as
  an independent careful sweep pass completing D111 S4. 5) B - modules/04:42 false prose corrected
  (by-id stops at the registry); CALL service-id frozen-wire hearing gated on a real multi-service
  exe-child by-id consumer. 6) B - system-layer hard-RT boundary hearing gated on an industrial
  motion-control creditor; D20 PTP interface gated. 7) B - Windows honest wording now (native
  kernel not compilable, PAL project required); PAL gated on a Windows creditor / after ops faces;
  macOS explicitly out. 8) A - UI K2 demotion stands + trigger made fireable (name the concrete
  beachhead UI demand + owner, so the HMI beachhead is not starved by its own discipline).
- **Panel HIGH findings (evidence)**: H1 v4 runtime-context door unreachable through the real dl
  handshake (`executor.rs:227-259` no v4 arm; `host_v4.rs:533-544` FakeExecutor bypasses validate;
  R1 ran `unknown_major_4` live = passes asserting rejection; commit 1014949 touched no executor.rs;
  `modukit_bundle.h:279-281` promises majors 1..4). H2 install-time dlopen probe runs untrusted
  native code in the installer, forces Dl kind regardless of declared exe, RTLD_NODELETE residency
  (`bundle.rs:358-365`, `executor.rs:121-123,136-147`). H3 `org.modukit.*` reserved namespace has no
  enforcement; shipped py/js script bundles can impersonate platform services (`registry.rs:162-199`,
  `executor_proc.rs:659-680`). H4 exe crash leaves dead child services advertised, on_down never
  fires at crash (`proc_supervisor.rs:184-192`, `executor_proc.rs:548-555,627`). H5 cross-rung bus
  asymmetric: publish migrates to supervisor bus, subscribe always dl ambient -> mixed-placement bus
  partitioned (`embed.rs:305-313,330`, `embed_sup.rs:43,56,83`). H6 kernel Unix-hardwired, zero
  cfg(windows) in core/runtime/transport, cannot compile on Windows (`proc_wire.rs:16`,
  `executor_proc.rs:20,228`, `bus_wire.rs:25`, `seam.rs:11`, `fdpass.rs:23`).
- **Surface reading**: no frozen surface moved (D87); D120 rulings stand (truth-corrected by #1);
  D3 text unchanged. The defects are as-built/prose drift, not identity conflicts.
- **Consequences**: architecture.md 7/11/12 + modules/04/05/10 + README/env carry the panel
  corrections; high-water D120->D121. Defect code volume (H1/H3/H4/H5) is TDD, not yet executed.
- **Open**: defect code volume (TDD, failing fixture first); gate-blind-spot + rename COUPLED pass
  approach pending (rename file->bundle makes append-only decisions.md Reference anchors dead paths
  - discovered complication, needs a ruling: rename + anchor re-check notes vs revert 7 links to
  the actual plugin filename); hearings gated (H2 first-untrusted, CALL by-id consumer, hard-RT
  industrial creditor, Windows PAL creditor, K2 beachhead UI demand); ops faces + D8 update need a
  plan-of-record + DoD after defects (D120 ruling 4, R2 F7); bridge after ops (Foxglove-ws D61
  cheapest); M3 zero-copy-on-bus integration Stage5+; remaining panel MED/LOW dispositions pending
  (M2 timeouts, M7 trust enforcement, M8 DM lossy channel, M9 wall pump, M11 pdeathsig, M12 panic
  wall callback direction, M13 one-per-rung prose, stale counts).
- **Corrections (lesson-memory)**: panel found D120 "zero-copy have" / "VSOA proves" overclaims
  (fixed by #1); the prior features overview overstated edge-ledger D18 / counters D21 / resource
  books D22 / boot-DAG as shipped - they are DRAWN (edge_ledger.rs records presence/transition not
  caller-service-method; no CountersTick/ResourceTick; start_level parsed not consumed; host hosts
  ONE manifest). Demo legs verified genuinely falsifiable (19 standing, 17 sabotage levers,
  plugin-door replays RED inline); parity gates verified real multi-layer self-tested (R3 ran live).
- **Follow-up (2026-12-14, Adjudication 9 ruled A, EXECUTED)**: gate blind-spot fixed
  (`check-doc-refs.sh` awk no longer skips `../` relative links; PATH+LINK first-segment guards
  resolve against the file dir; C0 red->green observed: 5 dead links exposed pre-rename, then
  391 checked 0 dead, self-test OK). D111 S4 rename completed (`git mv
  01-plugin-placement-model.md -> 01-bundle-placement-model.md`; features.md:30 link updated,
  vocab marker removed; all live links resolve). decisions.md append-only Reference anchors left
  as historical snapshots (not gate-scanned, never rewritten per anchor-drift protocol).
- **Follow-up (2026-12-14, Adjudication 10 ruled B)**: HIGH defects first (#2 A); MED
  (M2 timeouts inert, M8 DM lossy channel + lookup/acquire selection mismatch, M9 wall pump
  duplicate/reorder + outbox sheds control frames, M12 panic-wall callback direction) into the
  v2 ops wave with test scenarios; cheap fold-ins to the defect volume (M11 pdeathsig one-liner,
  M13 one-per-rung prose, stale counts); M12 rated LOW + the single-direction asymmetry to be
  documented as deliberate (dl trusted tier, abort is not UB).

## D122: O sub-plan review - mcap dependency enters, D8 update path, replay pacing, restart window (2026-12-15)

- **Context**: a four-role isolated panel (R1 correctness BLOCK, R2 evidence, R3 ABI, R4 ops)
  reviewed the O1-O8 sub-plan (`docs/plans/panel-correctness-pass/PLAN.md` §10); fourteen
  findings re-verified against the tree; ten adjudications walked one by one
  (user-adjudicated one by one, A,A,B,A,A,A,A,A,A,A; `PLAN.md` §11, `HEARING.md` §8). Four
  rulings touch the decision ledger; the rest are plan-level detail.
- **Decision**:
  1) **mcap dependency enters**: D78's "No mcap dependency enters" is superseded for the O5b
     recorder - D78's own re-activation trigger is met (real cross-process traffic exists; the
     ops wave demands recorded sessions). The paperwork lands FIRST, before any mcap code: the
     `APPROVED_CRATES_IO` vendor baseline amendment (`vendor_lock.rs:29-52` reds on any new
     crates.io package), a `deny.toml` license line, and an exact pin (D25). The own TL-framed
     fallback container stays the fallback (modules/09 §4), never the first choice.
  2) **D8 update path clarified**: the exe update runs the legal stop -> RESOLVED -> install
     (allowed over RESOLVED, `kernel.rs:326-331`) -> resolve -> start path. No `Stopping ->
     Starting` edge exists (`lifecycle.rs:62-78`), so D8's "STOPPING->STARTING cycle" wording
     and `modules/03:189`'s "existing §2 edges" are corrected in the module doc (the sentence
     was false against its own table). Entry point: `modukit-bundle update <dir>` (none exists
     today). Consumers still see exactly one Unregistered->Registered pair; the gate must also
     assert the version actually changed.
  3) **Replay pacing vs kernel clock domain**: replay pacing is a replay-layer knob
     (`realtime|burst|step`); the kernel clock domain remains the shipped three
     (`Real|Sim|Step`, `clock.rs:53-61`) and the file header records which was in force. No
     burst clock variant is added.
  4) **Restart budget becomes a time-window reset**: not lifetime-cumulative (attempts never
     reset today, `proc_supervisor.rs:313,322`); scheduled in O8. Also correct the
     self-contradicting `modules/03:57` row ("any" from-column vs three-state note; the code
     allows any -> UNINSTALLED, `lifecycle.rs:62-64`, `kernel.rs:688-696`).
- **Rationale**: D78's re-activation trigger fired; the new dependency follows the repo's own
  rule ("must go through its own decision, not slip into a milestone", `vendor_lock.rs:1-16`).
  D8's sentence and the module doc claimed a transition the state table forbids; the planned
  path is the legal one and yields the same consumer-visible outcome. The wall-clock timing
  difference in replay is D16's own "content deterministic, timing explicitly NOT".
- **Reference**: `docs/plans/panel-correctness-pass/PLAN.md` §10-§11; `HEARING.md` §8;
  `.agents/memorys/decisions.md` D8, D16, D25, D78;
  `docs/modules/03-lifecycle-state-machine.md` §2;
  `docs/modules/09-recording-and-replay.md` §3-§4.
- **Clarification (2026-12-15, attach ruling B, append-only)**: the O2 "attach" reading
  was answered by the maintainer as the LOOSE reading - boot-and-read is what O1 already
  delivers (`modukit status` / `modukit graph`). O2 collapses into O1 and closes with no
  hearing and no admin channel; live control of an already-running host is deferred to a
  future real creditor and its own hearing under D17/D44/D92 (`PLAN.md` §10-§11,
  `HEARING.md` §10).

## D123: O8 MED fixes and the restart-budget time window (2026-12-15)

- **Decision**: O8 landed the scheduled MED fixes with red-first fixtures:
  1) **Restart budget window (D83 tail-add)**: `[restart] window = "<duration>"` is an
     optional manifest field; attempts older than the window stop counting
     (`DEFAULT_RESTART_WINDOW = 1h` in `lifecycle.rs`; `RestartPolicy::OnFailure` carries
     `window`, `Supervisor::revive` prunes attempt timestamps). The `modules/03` `any ->
     UNINSTALLED` row now states the guard the code actually has (uninstall allowed from
     any state).
  2) **M8 DM lossy channel selection**: `DependencyMonitor` reconciles its available set
     against a registry snapshot at the end of every drain, so a bounded-stream overflow
     cannot lose a presence transition; `Registry::lookup` uses the same ranking-then-
     registration-order tie-break as `acquire` (metadata and handle agree).
  3) **M2 manifest timeouts**: `ProcPlugin` reads `start_timeout` / `stop_timeout` from the
     manifest for its exe control-socket read bounds (constants remain the fallback).
  4) **M9 outbox control-frame survival**: the wall outbox never sheds a STOP frame or a
     partially written head; data frames are shed instead.
  5) **QoS declaration stickiness**: a topic's first declared QoS stays the contract across
     later publishes (`TopicState::qos_declared`), so a subscriber's ring capacity cannot
     be rewritten by a stray publisher.
- **Rationale**: O8 adjudication 10-A scheduled the restart window and the `modules/03:57`
  wording fix; the remaining MEDs were the four test-scenario fixes named by the panel
  (PLAN §10 O8). Each new behavior was observed red before its fix.
- **Reference**: `docs/plans/panel-correctness-pass/PLAN.md` §10 O8, §11 ruling 10;
  `docs/modules/03-lifecycle-state-machine.md` §2/§5; `docs/modules/05-manifest-and-deployment.md`;
  `crates/modukit-core/src/{dm.rs,registry.rs,bus.rs,bus_wire.rs,executor_proc.rs,proc_supervisor.rs,manifest.rs,lifecycle.rs}`;
  fixtures `crates/modukit-core/tests/process_executor/{timeouts.rs,window.rs}` and the
  unit tests in `dm.rs`, `registry.rs`, `bus_wire.rs`, `tests/bus_topics.rs`.

## D124: B-lane Foxglove bridge + manifest export/import gate (2026-12-15)

- **Decision**: the B lane lands one bridge bundle end-to-end:
  1) **foxglove-sdk enters bridge-bundle-only**: crate `foxglove = "=0.32.2"`
     (`default-features = false`, `features = ["websocket"]`) lives only in
     `test-bundles/rs/foxglove-bridge`, never the host link domain (D61).
     Its transitive tree (including tokio) is fenced in the vendor lock test;
     `mcap` is reached only via modukit-runtime and this bridge tree.
  2) **Manifest export/import gate (D83 tail-add)**: optional top-level
     `export = [...]` / `import = [...]` lists on `Manifest` (D11/D26). Absent
     means legacy non-bridge wall behaviour; present opts the bundle into the
     host-side gate where present-but-empty means NOTHING crosses. The gate
     refuses undeclared subscriptions (export) and publishes (import) at the
     wall fan-out.
  3) **Demo leg `demo-ops-bridge`**: a bridge exe bundle embeds the SDK
     WebSocket server, advertises the mapped channel `/modukit/bridge/signal`
     with schema `modukit.BridgeSignal` and QoS metadata, and a raw
     `foxglove.sdk.v1` client receives the exact published JSON bytes; a
     present-but-empty export list is refused by the host gate.
- **Rationale**: B's DoD is one bridge running end-to-end as a standing demo
  leg proving the bridge-only interop doctrine before a real OEM creditor.
  The bridge boundary copies; writeback is absent (read-only by construction).
- **Reference**: `docs/plans/panel-correctness-pass/PLAN.md` §8; D11, D15,
  D26, D61, D122/D123; `docs/modules/07-transport-architecture.md` §5;
  `crates/modukit-core/src/{manifest.rs,bus_wire.rs,executor_proc.rs}`;
  `test-bundles/rs/foxglove-bridge/`; `scripts/demo-ops-bridge.sh`.

## D125: Install-root markers - active/pending activation contract (2026-12-17)

- **Decision**: install-root deployment uses two host-owned markers beside the
  version directories under `<host-root>/bundles/<id>/`:
  1) `active` names the version the next boot starts; `modukit-bundle install`
     writes it atomically (temp file + rename) and an initial single version
     with no marker is selected and recorded by the host.
  2) `update.pending` is the validated next-start candidate; `modukit-bundle
     update` writes it atomically and leaves `active` untouched.
  3) `modukit-host --root <host-root>` selects a valid `update.pending` over
     `active`, else a valid `active`, else a single installed version; a
     missing, empty, path-traversing or wrong-target marker, ambiguous
     multi-version state, missing artifact, or failed start refuses boot and
     never silently falls back. Promotion (write `active`, clear pending)
     runs only after a successful start and is idempotent across the
     promotion-crash window.
  4) Host shutdown stops bundles and leaves the disk install tree intact;
     disk and data removal stays with `modukit-bundle uninstall`, which
     removes both markers with the id directory.
- **Rationale**: the D8 update path needs a deterministic answer to "which
  version starts next" and a safe promotion/crash story; the markers keep the
  D28 directory layout and make rollback a pointer switch.
- **Reference**: `docs/plans/adoption-last-mile/PLAN.md` section 9 (adjudication
  3-A); `crates/modukit-core/src/bundle.rs`; `crates/modukit-runtime/src/root.rs`;
  `scripts/demo-install-root.sh`, `scripts/demo-script-lifecycle.sh`.
