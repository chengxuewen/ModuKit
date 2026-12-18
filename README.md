# ModuKit

> **ModuKit Runtime** — an OSGi-style **bundle** and **service** framework with a polyglot extension toolkit.  
> Rust core · C ABI · in-process & multi-process bundles · service registry · script hosts · roadmap: optional UI composition / media data plane / remote WebRTC

ModuKit is a **modular bundle host framework** for large-scale projects — large HMI, smart cockpit, multi-process UI hosts, remote streaming composition.

- **Core**: bundle lifecycle management (in-process and multi-process), service registry, polyglot bindings, script extension.
- **Optional extensions (roadmap)**: multi-process UI composition, the `modukit-transport` media/large-payload data plane, multi-machine remote WebRTC streaming.

It does not try to be a single "do-it-all engine". A layered architecture decouples the core bundle framework from the optional UI/streaming extensions: embed it as a lightweight bundle system, or build a complete distributed HMI host.

Full rationale, architecture, risks and references: **[whitepaper](docs/whitepaper.md)** (v1.0).
Adjudicated architecture baseline (2026-10-15, records specific post-v1.0 deltas — delta table: its §9): **[architecture](docs/architecture.md)** · [module docs](docs/modules/00-overview.md) · decision ledger (full index: architecture.md §11).

## Quickstart

```bash
./bootstrap.sh          # one-time: pixi + pinned toolchain (Linux; WSL on Windows)
pixi run demo stage1    # 60-second full bundle lifecycle - no cmake needed
pixi run modukit new c my-bundle   # scaffold a project (c | cpp | py | js); build, pack, run
```

- **Learn by doing**: the [tutorials](docs/tutorials/README.md) - first run,
  your first bundle (C/C++/Python/JS bands), the bus, the process wall,
  embedding from your language, script bundles. The one-command path
  (`modukit new`, `doctor`, `version`) is chapter 01's quickstart; the
  read-only monitors `modukit status <manifest>` and
  `modukit graph [--view declared|observed|diff] <manifest>...` read a live
  exe host; standing proofs are `bash scripts/demo-cli.sh` and the
  `demo-ops-*` legs.
- **See everything it can do**: the [capability ledger](docs/capability-ledger.md)
  (verb/capability map; counts live there, never in prose).
- **Deep dives**: the [module docs](docs/modules/00-overview.md) and the book
  (`book/toc.toml`; build with `pixi run book-build`).
- **Platform**: macOS is not a pixi platform today (linux-64/win-64); the bash
  demo legs run under WSL on Windows. Details: [docs/env.md](docs/env.md).

## Key capabilities

This table is the per-capability view; `## Development status` below is the
authoritative as-built narrative.

### Shipped today

| Capability | Notes |
|---|---|
| Bundle lifecycle | install / start / stop / uninstall; unified model for in-process (`cdylib` + C ABI) and multi-process bundles (supervisor-managed, crash isolation, auto-restart) |
| Service registry | type-safe service discovery and dependency injection |
| Control-plane IPC | frozen `proc_wire v1` plus the current copy bus; `modukit-transport` (socketpair/memfd, SCM_RIGHTS, optional vendor-shm) is the future media/large-payload data plane, not wired into core; remote transport is roadmap (below) |
| Capability discovery | manifest capability declaration is shipped; platform checks (windowing, input injection, GPU sharing) are roadmap |
| Polyglot bindings | C/C++ native · Python (generated ctypes, D100) · JS/Node (generated napi bridge, D102) - all generated from the C ABI; C# remains an unchosen option |

### Roadmap (not shipped)

| Capability | Notes |
|---|---|
| Remote transport | cross-machine transport; not implemented (Stage 5 territory) |
| Script & sandbox | Lua (mlua) · embedded JS (QuickJS/Boa) · WASM sandbox (wasmtime) for untrusted bundles |
| UI composition | main HMI as compositor; child processes submit frames via Wayland/X11 or SHM (I420), input events routed back |
| Remote streaming | WebRTC (webrtc-rs); the whitepaper-era name `getstream-rtc` is an audited mis-citation — the crate is `getstream`, a vendor cloud-SFU SDK candidate, not an open-source transport lib (`docs/reference/webrtc-rust-state.md`); receiver decodes to I420 and hands frames to the host over SHM |

## Architecture layers

```mermaid
flowchart TD
    L1[Core layer - Rust] --> L2[Host layer] --> L3[Ecosystem layer]
    L1 -. optional .-> L4[Extension capabilities] --> L2
```

- **Core**: bundle lifecycle, service registry, frozen `proc_wire v1` control plane + current copy bus, config & capability discovery
- **Host**: stable C ABI, binding generation, script engine hosts, process supervision
- **Ecosystem**: native / managed / sandboxed / script bundles
- **Extensions**: multi-process UI compositor, future media/large-payload data plane through `modukit-transport`, remote WebRTC streaming

## Crate map

Shipped — workspace under `crates/` (v1 surface frozen STABLE, `docs/architecture.md` §11 / D87):

```text
crates/modukit-core        # kernel: lifecycle, registry, manifest, bundle, bus, clock, logger,
                           #   executors (dl + exe) with supervisor, TL-versioned proc wire
crates/modukit-runtime     # host binaries: modukit-run (shadow runner) · modukit-host (supervisor loop)
crates/modukit-transport   # future media/large-payload data-plane seam: socketpair/memfd, SCM_RIGHTS fd-passing, optional vendor-shm (iceoryx2)
crates/modukit-codegen     # protoc plugin (protoc-gen-modukit): Rust skeletons, C ABI shades, fdset decoder
crates/modukit-js           # generated napi bridge crate (D102; bin-like metric-exempt, D103)
crates/modukit-bundle       # pack/install/uninstall/verify CLI (WP2); -bundle-identity = build.rs helper
crates/modukit-cli          # `modukit` scaffolding + doctor + version (WP4)
```

Planned (whitepaper §2.3 namespace; naming authority `docs/whitepaper.md` §2/§4; live view - the whitepaper table stays the frozen v1.0 snapshot, increments land here until a canon revision):

```toml
modukit-compositor    # multi-process UI compositor (extension)

modukit-c             # C ABI export
modukit-py            # crate name unused; Python ships as bindings/py (D100/D101)
modukit-cs            # C# bindings
(modukit-js - SHIPPED since D102, see the Shipped block above)
modukit-wasm          # WASM host & sandbox
modukit-script-lua    # Lua extension host
modukit-script-js     # QuickJS/Boa extension host

modukit-platform-linux / win / macos
```

## Roadmap

Five stages per the whitepaper implementation path:

- [x] **Stage 1** — in-process bundle kernel: OSGi-style lifecycle & service registry — closed 2026-10-16 ([plan of record](docs/plans/_archive/stage-1/PLAN.md))
- [x] **Stage 2** — multi-process bundles & transport seam: SCM_RIGHTS fd-passing + optional vendor-shm (iceoryx2) seam; control plane stays `proc_wire v1` + copy bus — closed 2026-10-18 (Zenoh remote carrier and the I420 media plane stay trigger-gated per D89-K3) ([plan of record](docs/plans/_archive/stage-2/PLAN.md))
- [x] **Stage 3** — re-scoped to stability & docs hardening (UI composition demoted to research tier per D89-K2) — accepted and closed 2026-10-19 ([plan of record](docs/plans/_archive/stage-3/PLAN.md))
- [x] **Stage 4** — INFRA volume: bindings / communication / debugging — C/C++ line shipped M1+M2+M3 (embed face, sup rung, service-call door); accepted and closed 2026-10-21 ([plan of record](docs/plans/_archive/stage-4/PLAN.md))
- [ ] **Stage 5** — remote WebRTC: encode, stream, route input back (renumbered by the §12 amendment; the polyglot & script ecosystem line dissolved into stage-4 wave-2 candidates)

## Platform support

Live view - the whitepaper §7 platform table stays the frozen v1.0 snapshot; increments land here until a canon revision.

| Platform | Local IPC | UI composition | Input injection | Notes |
|---|---|---|---|---|
| **Linux** | iceoryx2 / memfd | Wayland / X11 | uinput / XTest | primary validation platform (Ubuntu 20.04 first) |
| **Windows** | iceoryx2 / shared memory | Win32 (`SetParent`) | SendInput | native kernel NOT yet compilable (Unix-hardwired, zero cfg(windows)); PAL project required (D121); demos run under WSL |
| **macOS** | iceoryx2 / shm_open | Cocoa (restricted) | CGEventPost | cross-process UI tightly limited; prefer pixel-stream |

## Development status

As-built: eight shipped crates — `crates/modukit-core`, `crates/modukit-runtime`, `crates/modukit-transport`, `crates/modukit-codegen`, `crates/modukit-js`, `crates/modukit-bundle`, `crates/modukit-bundle-identity`, `crates/modukit-cli` (v1 API surface frozen STABLE per `docs/architecture.md` §11, D87; test totals are volatile and live in the plans of record) — plus the Stage-4/wave-2 bindings line: `contracts/modukit_embed.h` (the embed face over two rungs; verbs and counts live in `docs/capability-ledger.md`), `contracts/modukit_bundle.h`, the generated C++ faces and the `bindings/cpp` shelf (M1/M2/M3 closed; the volume was accepted and closed 2026-10-21, D95), the generated Python ctypes floor `bindings/py` (D100/D101) and the generated napi bridge `crates/modukit-js` (D102/D103). Stages 1-4 are closed (D88, D91, D95); wave-2 volumes accepted through D107; wave-3 parent-push accepted by D108/D110; VE-parity B0-B8 complete (D109). Crate naming and layout authority: `docs/whitepaper.md` §2 and §4.

First-time machine setup (user-level, pixi only; idempotent): `./bootstrap.sh` (Linux; macOS is NOT a pixi platform today - `pixi.toml` declares linux-64/win-64 only) or `bootstrap.bat` (Windows native). Pins live in `pixi.toml` + `pixi.lock`; mise is retired. The demo gallery is bash-shaped (LD_PRELOAD, /proc): on Windows run the legs under WSL - the cmake/build face works natively via the presets.

## Runnable examples

The stage demos are the gallery - runnable ground truth, no docs-only promises.
One command runs any of them: `pixi run demo <leg>` (bare = `stage1`, the
60-second lifecycle; an unknown leg lists the gallery), e.g. `pixi run demo stage4-m1`:

| Demo | Proves | Run |
|---|---|---|
| [stage1_demo](examples/rs/stage1_demo.rs) | in-process (`dl`) chain end to end: cdylib -> bundle -> D28 install -> lifecycle walk -> service echo -> bus late-join -> uninstall; negatives: tampered refused at the install door, ABI-lie parks FAILED | `bash scripts/demo-stage1.sh` (needs `pixi` on PATH) |
| [stage2_demo](examples/rs/stage2_demo.rs) | process placement on the frozen v1 surface: `exe` bundle -> HELLO cross-check -> proxy echo kernel-side -> wire dial -> crash/revive budget -> ORPHAN-PROOF (SIGKILL the host, the runner self-dies, zero strays) | `bash scripts/demo-stage2.sh` |
| [cpp-host-demo](examples/cpp/host_demo.cc) | Stage-4 M1 embed face from C++: one host embedding the kernel via the generated C++ wrapper + the real built `cpp-example` .so -> install/resolve/start/service_call/bus/clock/introspect (both opaque codecs parsed)/stop/uninstall, a rung-0 walk of the face the ledger lists (counts live in `docs/capability-ledger.md`) | `bash scripts/demo-stage4-m1.sh` (needs `pixi` + the pinned-env protoc; SKIPs cleanly when the cpp band auto-skips) |
| [cpp-host-sup-demo](examples/cpp/host_sup_demo.cc) | Stage-4 M2 exe rung from C++: `sup_*` verbs install -> dial -> READY walk, then host SIGKILL -> runner self-reap census = ORPHAN-PROOF under a C++-authored host | `bash scripts/demo-stage4-m2.sh` (same auto-skip rules; sabotage hook documented) |
| [py-host-demo](examples/py/host_demo.py) | Wave-2 D100 M1 embed face from Python: a generated ctypes floor (`bindings/py/modukit_embed.py`, re-emitted from `contracts/modukit_embed.h` at gate time - nothing hand-written) drives the same rung-0 walk over the same `cpp-example` .so: install/resolve/start/service_call/bus/clock/introspect (both opaque codecs parsed)/stop/uninstall, scenes [1]-[11] mirrored one-for-one | `bash scripts/demo-wave2-py.sh` (auto-SKIPs without python3 / toolchain / pinned protoc / the cpp fixture; sabotage hook `DEMO_PY_SABOTAGE=1` documented) |
| [py-host-sup-demo](examples/py/host_sup_demo.py) | Wave-2 D100 M2 exe rung from Python: the same generated floor's `sup_*` arm (the full embed face) walks sup_install -> dial -> READY -> sup_service_call with the FIDELITY stanza byte-pinned to the cpp constant, then host SIGKILL -> /proc census runner self-reap = ORPHAN-PROOF under a Python-authored host | `bash scripts/demo-wave2-py-sup.sh` (same auto-skip rules; two sabotage levers `DEMO_PY_M2_SABOTAGE=1` / `DEMO_PY_M3_SABOTAGE=1` documented) |
| [js-host-demo](examples/js/host_demo.js) | Wave-2 D102 M1 embed face from JS: a generated napi bridge (`crates/modukit-js`, re-emitted from `contracts/modukit_embed.h` at gate time - nothing hand-written) dlopens the same `libmodukit_core.so` C door through the generated facade (`target/js/modukit_embed.js`) and drives the same rung-0 walk over the same `cpp-example` .so: install/resolve/start/service_call/bus/clock/introspect (both opaque codecs parsed)/stop/uninstall, scenes [1]-[11] mirrored one-for-one | `bash scripts/demo-wave2-js.sh` (auto-SKIPs without node / toolchain / pinned protoc / the cpp fixture; sabotage hook `DEMO_JS_SABOTAGE=1` documented; the fixture chain rides the pinned-env libstdc++ via the leg's `LD_PRELOAD`, documented in the leg header) |
| [js-host-sup-demo](examples/js/host_sup_demo.js) | Wave-2 D102 M2 exe rung from JS: the same generated bridge/facade's `sup_*` arm (the full embed face) walks sup_install -> dial -> READY -> sup_service_call with the FIDELITY stanza byte-pinned to the same cpp constant, then host SIGKILL -> /proc census runner self-reap = ORPHAN-PROOF under a JS-authored host | `bash scripts/demo-wave2-js-sup.sh` (same auto-skip rules; two sabotage levers `DEMO_JS_M2_SABOTAGE=1` / `DEMO_JS_M3_SABOTAGE=1` documented; rides the same pinned-env libstdc++ `LD_PRELOAD` as the JS embed leg) |
| [js-plugin-door](test-bundles/js/js_echo.mjs) | Wave-2 D106 batch-3 script bundles from node (the python door's node twin): the hand-written ESM `bindings/js/bundle_runtime.mjs` skin walks all 11 wire kinds as a kernel-spawned node child - the same conformance-before-launch (14 goldens + 2 hostile plants through the ESM codecs), FIDELITY / BUS ROUNDTRIP / DIAL refusal (-27) / cooperative STOP / liar typed-error / /proc orphan-census grammar as leg twelve, byte-faithful Buffer framing (BigInt u64), full-duplex `net.Socket({fd:0})` control channel | `bash scripts/demo-wave2-bundle-js.sh` (auto-SKIPs without node / toolchain / pinned protoc; the `DEMO_BUNDLE_JS_SABOTAGE=1` lever is proven red inline on every green run; plugin child is pure stdlib ESM, no `.so`, no `LD_PRELOAD`, no npm) |
| [py-plugin-door](test-bundles/py/py_echo.py) | Wave-2 D106 batch-2 script bundles across the exe wall: the hand-written `bindings/py/bundle_runtime.py` skin walks all 11 wire kinds as a kernel-spawned python3 child - conformance (14 golden frames re-encoded byte-exact + two hostile plants) BEFORE any launch, then sup_install -> FIDELITY (the cross-volume constant byte-verbatim) -> caps -> BUS ROUNDTRIP (seed crosses out via FORWARD, self-echo crosses back via DELIVER, the derivative returns through `seen`) -> DIAL clean refusal (-27, child alive) -> cooperative STOP -> liar answers typed ServiceCallFailed twice while staying ACTIVE -> driver SIGKILL -> /proc census = ORPHAN-PROOF over the kernel child's own EOF path | `bash scripts/demo-wave2-bundle-py.sh` (auto-SKIPs without python3 / toolchain / pinned protoc; the `DEMO_BUNDLE_PY_SABOTAGE=1` lever is proven red inline on every green run; plugin child is pure stdlib, no `.so`, no `LD_PRELOAD`) |

All demo legs - the gallery rows above plus the Stage-5 N2 cross-wall demo (`scripts/demo-stage5-n2.sh`), the wave-2 debug-reader face (`scripts/demo-wave2-reader.sh`), the wave-2 clock crossing (`scripts/demo-wave2-clock.sh`), the wave-2 Python embed face (`scripts/demo-wave2-py.sh`), its sup rung (`scripts/demo-wave2-py-sup.sh`), the wave-2 JS embed face (`scripts/demo-wave2-js.sh`), its sup rung (`scripts/demo-wave2-js-sup.sh`), the wave-2 bundle-door python leg (`scripts/demo-wave2-bundle-py.sh`) and its node twin (`scripts/demo-wave2-bundle-js.sh`) - are wired as standing legs of the local gate (`bash scripts/check.sh --list` is the live census), and each is falsifiable by design (stage2, stage4-m1/m2, stage5-n2, wave2-reader, wave2-clock, wave2-py, wave2-py-sup, wave2-js, wave2-js-sup, wave2-bundle-py and wave2-bundle-js carry documented sabotage hooks). The bundles/ shelf stays grammar-reserved: the first production bundle opens it with its landing.


## Project language policy

All project artifacts (code, comments, docs, memory files) are written in English; AI-session chat follows the user's language. See `.agents/memorys/conventions.md` C1.

## License

Dual-licensed **MIT OR Apache-2.0** (SPDX: `MIT OR Apache-2.0`).
See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
Decision record: `.agents/memorys/decisions.md` D1. Contributions require DCO (`git commit -s`).
