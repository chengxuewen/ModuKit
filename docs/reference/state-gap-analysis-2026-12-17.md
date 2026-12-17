# ModuKit state and gap analysis - 2026-12-17

> STATUS: dated analysis snapshot, not a plan of record. Measured against the
> tree at `8ca7438` (2026-12-17) and written to drive the adoption-last-mile
> round (`docs/plans/adoption-last-mile/PLAN.md` v2). This supersedes the
> 2026-12-11 snapshot as the current reference analysis; the older file stays
> an append-only historical record.

## 0. One-line position

ModuKit has the kernel, bindings, pack/install core, scaffold and the O-wave
operations tools behind standing gates. The remaining adoption blockers are
at the last mile: the installable package carries the library but not the
tools, script bundles sit outside the hash-manifest install protocol, the
install tree and `modukit-host` do not share a deployment path, update markers
have no consumer, living docs drift from the tree, landed read-only surfaces
are not usable without source, and the Rust / external Python / JS paths are
incomplete.

## 1. Implemented today (evidence)

| Capability | As-built state | Evidence |
|---|---|---|
| Kernel lifecycle / registry / manifest / bus / clock / logger / config | 8-state lifecycle, C+ registry, v1-v4 host tables, config store and events | `crates/modukit-core/src/`, `docs/capability-ledger.md` |
| Placement and install | dl + exe executors, D28 staging/verify/rename, packer | `crates/modukit-core/src/{executor,executor_proc,bundle,pack}.rs` |
| Tools | `modukit` (new/doctor/version/status/graph), `modukit-bundle` (pack/install/update/uninstall/verify), `modukit-host`, `modukit-run`, `modukit-debug-reader` | crate bin targets; `scripts/demo-*.sh` |
| Bindings | generated C++ wrapper, Python ctypes floor, JS napi bridge; wire-native py/js script bundles | `contracts/`, `bindings/`, `crates/modukit-codegen/`, `crates/modukit-js/` |
| Ops / recording | read-only host `--ops=lb/query/dm/header`, mcap recorder, virtual-publisher replay | `crates/modukit-runtime/src/{host,recorder,replay}.rs` |
| Gates | local `scripts/check.sh` leg set; docs, ABI, ledger, agent gates | `bash scripts/check.sh --list` |

## 2. Gaps against the design architecture (prioritized)

### P0 - blocks adoption or makes shipped claims untrustworthy

| # | Gap | Evidence at snapshot |
|---|---|---|
| P0-1 | Installable CMake package ships libraries/headers, not the operator/developer CLI binaries | `cmake/ModuKitPackage.cmake` install rules |
| P0-2 | Script bundles (`modukit new py/js`) are not packed into the hash-manifest protocol; `verify` can report an empty checklist as success; `pack` only knows `kind = "dl"` and auto-picks `.so` | `crates/modukit-bundle/src/main.rs`; `crates/modukit-core/src/pack.rs`; `crates/modukit-core/src/bundle.rs:235-244` |
| P0-3 | `modukit-host` has single-manifest and flat deploy-dir modes only; no install-root mode and no consumer of `update.pending` | `crates/modukit-runtime/src/host.rs`; `bundle.rs:34-36,313-344` |
| P0-4 | Generated C/C++ templates warn and produce an unpacked bundle when `modukit-bundle` is missing; `modukit new` prints placeholder commands | `crates/modukit-cli/templates/{c,cpp}/CMakeLists.txt.in`; `crates/modukit-cli/src/scaffold.rs:283-300` |
| P0-5 | Living documentation disagrees with the tree in multiple places (defect checklist below) | section 3 |

### P1 - landed surfaces are not usable end to end for users

| # | Gap | Evidence at snapshot |
|---|---|---|
| P1-1 | `modukit status` / `graph` accept one manifest, exe-only, human text only; no `--json` / graph export | `crates/modukit-cli/src/ops.rs` |
| P1-2 | Logger writes only the in-memory event ring; no documented host log sink for an operator | `crates/modukit-core/src/logger.rs`; `host.rs` CLI |
| P1-3 | `modukit-host --replay` boots an empty kernel and prints messages; it cannot feed a real deployment | `host.rs:171-243` |
| P1-4 | No operator entry for declared config keys (kernel Rust API only; no CLI/config file load at host boot) | `kernel.rs` config doors; `modukit`/`modukit-host` CLIs |
| P1-5 | Examples and tutorials do not cover config/deploy, ops/logs, record/replay, multi-bundle update, troubleshooting or a composed end-to-end app | `examples/`, `docs/tutorials/`, `docs/features.md` |
| P1-6 | No `modukit new rs` author path; Python/JS host-embedding files are reachable only from the repository (`bindings/`, `target/js`), not from the installed package | `crates/modukit-cli/src/scaffold.rs`; `cmake/ModuKitPackage.cmake` |
| P1-7 | Docs overclock unlanded or bounded surfaces (logs/frames in recordings, retention, live attach, dot export, `modukit build`, replay into live deployment) | `docs/modules/09-recording-and-replay.md`; `docs/modules/10-observability-and-debugging.md`; `docs/architecture.md` |

### P2 - explicitly trigger-gated, not this round

Trust/signing/capability hard-check/quotas plus the H2 install dlopen probe;
native Windows PAL; online attach/live control; watch/TUI, DAP, OTLP/Prometheus,
distributed trace; retention tiers/quota/sharding and generic Foxglove
config/writeback; Stage-5 remote/WebRTC/Zenoh, UI compositor, I420 media,
hard real-time, OTA/registry/fleet, C#/Lua/QuickJS/WASM.

## 3. Live-documentation defect checklist (B1 acceptance list)

| # | Defect | Evidence at snapshot |
|---|---|---|
| D1 | Feature gallery uses non-executable `Run it` cells and is missing update, ops status/graph, logging sink, record/replay and bridge rows; "nightly" claim is false | `docs/features.md:5,12-64`; `.github/workflows/ci.yml` is a standby mirror |
| D2 | Feature gallery points at `bindings/{py,js}/plugin_runtime.*`; actual skins are `bundle_runtime.*` | `docs/features.md:47`; `bindings/{py,js}/` | <!-- vocab:plugin:allow D111 defect citation -->
| D3 | Tutorials claim every command runs nightly and every command is a standing gate leg | `docs/tutorials/README.md:3-6`; `docs/tutorials/01-first-run.md:65-70` |
| D4 | Tutorial 02 cites nonexistent `test-bundles/cpp/cpp-example/src/bundle.cc` | `docs/tutorials/02-first-bundle.md:51,70` |
| D5 | Tutorials README says the C++ series has four projects; the series has eight steps | `docs/tutorials/README.md:37-38`; `docs/tutorials/02b-cpp-tutorial-series.md:9-20` |
| D6 | Tutorials cite stale `file:line` ranges that drift from source | `docs/tutorials/{01..08}-*.md`; `docs/tutorials/README.md:5-6` |
| D7 | Tutorial 03 says the config demo leg has not shipped; `demo-wave2-config` is a standing leg | `docs/tutorials/03-the-bus.md:92-99`; `scripts/check.sh` |
| D8 | Tutorials platform note claims Windows support without naming the native kernel block; macOS phrasing differs from `docs/env.md` | `docs/tutorials/README.md:16-20`; `docs/env.md:86-92` |
| D9 | Module 09 header says replay is design-only while replay shipped; its body claims logs/counters land in recordings and replay is indistinguishable from live, neither true today | `docs/modules/09-recording-and-replay.md:3,26-45,70-84` |
| D10 | Module 10 presents file/stdio sinks and dot export as if shipped; current logger only writes the ring and `graph` has no export format | `docs/modules/10-observability-and-debugging.md:82-94,121-132` |
| D11 | Architecture records D55 `modukit build` as if landed; H3 says namespace guard is open while the fixed guard shipped; H2 remains open; D111 row says `bundle` retires from vocabulary instead of `plugin` | `docs/architecture.md:156-161,169,350`; `scripts/demo-wave2-bundle-py.sh` H3 guard proof | <!-- vocab:plugin:allow D111 defect citation -->
| D12 | Kernel crate metadata still says "six-state machine" | `crates/modukit-core/Cargo.toml:6` |
| D13 | Capability ledger lacks explicit HostAbiV1 rows (`user`) and the ledger gate checks only v2/v3/v4 host tables | `docs/capability-ledger.md` section B; `scripts/check-capability-ledger.sh` |
| D14 | `docs/plans/README.md` marks delivered rounds as planned/no-execution (`opencode-v2-governance`) and drifts from plan headers | `docs/plans/README.md:14-18`; `docs/plans/opencode-v2-governance/PLAN.md` |
| D15 | `status.md` carries two different verification results without dates reconciling them | `.agents/memorys/status.md` Verification table |
| D16 | `docs/env.md` freezes historical skill/rule counts in prose (they drift) | `docs/env.md:198-203` |
| D17 | Book default includes internal plan chapters and tutorials are globbed alphabetically including the README as a chapter | `book/toc.toml:4,39-41`; `scripts/book-build.py:137-152` |
| D18 | `docs/features.md` claims module/tracker/ops coverage rows unevenly; service-event/filter/tracker rows lack executable proof links | `docs/features.md:24-30` |
| D19 | `docs/reference/README.md` does not list this 2026-12-17 analysis and does not mark 2026-12-11 as the prior snapshot | `docs/reference/README.md:47` |
| D20 | Tutorials cite `examples/rs/ops_demo.rs` and other paths without a machine check for cited file names/snippets | `docs/tutorials/01-first-run.md:110`; no citation checker |

## 4. Gap by user path (plain language)

1. **Newcomer**: README quickstart works in-repo, but the installed package
   does not deliver the tools, and several tutorial claims are false or stale
   (D1-D8, D17).
2. **C/C++ author**: scaffold builds a bundle, but packing silently degrades to
   unpacked when the packer is not found; there is no Rust author template at
   all (P0-2/P0-4/P1-6).
3. **Python/JS bundle author**: can run a script bundle directly, but cannot
   pack/verify/install/update it through the D28 lifecycle and cannot rely on
   an installed toolchain prefix for host embedding (P0-2/P1-6).
4. **Operator**: can boot a deployment with `modukit-host`, but cannot select
   the installed active version, apply an update, retrieve logs as a file,
   configure a declared key, or feed a recording into the running deployment
   (P0-3/P1-1..P1-4).
5. **Maintainer / reviewer**: architecture and capability records overclaim
   several surfaces; the ledger gap gate covers only newer host tables
   (P0-5/P1-7, D9-D19).

## 5. What this analysis feeds

The maintainer adjudicated eight scope/design points and eight re-review
amendments on 2026-12-17; both ledgers live in
`docs/plans/adoption-last-mile/PLAN.md` sections 1 and 9. Batches B1-B6 execute
the P0 and P1 items in order; P2 stays trigger-gated. Acceptance of B1 is the
defect checklist in section 3, item by item.
