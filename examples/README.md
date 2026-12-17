# examples/ - router only

This directory is a ROUTER, not teaching material: the learning paths live
in the [tutorials](../docs/tutorials/README.md), and the runnable truth
lives in the gate legs they reference. Single-source discipline: nothing
here restates what a chapter or a leg already says.

| Band | What lives here | Run it | Learn it |
|---|---|---|---|
| C++ (composed) | `composed-app/` - coherent v4 native bundle: service + bus + config/timer + ops + record/replay + update | `bash examples/composed-app/run.sh` / `bash scripts/demo-composed.sh` | tutorial 15 |
| Rust | stage demos (`rs/`: `stage1_demo.rs`, `stage2_demo.rs`, `stage5_n2_demo.rs`, `wave2_clock_demo.rs`, `tracker/dm/config/ops_demo.rs`) | `bash scripts/demo-rs-examples.sh`; `pixi run demo stage1` etc. | tutorials 01/03/04 |
| C++ | embed-face hosts (`cpp/host_demo.cc`, `cpp/host_sup_demo.cc`) + progressive series (`cpp/tutorial/`: t1-t8) | `bash scripts/demo-stage4-m1.sh` / `bash scripts/demo-stage4-m2.sh` | tutorials 02/02b/04/05 |
| Python | embed-face hosts (`py/host_demo.py`, `host_sup_demo.py`) | `bash scripts/demo-wave2-py.sh` / `bash scripts/demo-wave2-py-sup.sh` | tutorial 05 |
| JS | embed-face hosts (`js/host_demo.js`, `host_sup_demo.js`, `pin_test.js`) | `bash scripts/demo-wave2-js.sh` / `bash scripts/demo-wave2-js-sup.sh` | tutorial 05 |
| C | embed-face host (`c/host_demo.c`) + fixture at `../test-bundles/c/` | rides `bash scripts/demo-stage4-m1.sh` | tutorials 02/05 |
| C/C++ wrapping | `wrap-c-library/` (cJSON), `wrap-cpp-library/` (cJSON via `ModuKit::cpp`), `wrap-py-app/` (stdlib json), `wrap-js-app/` (built-in JSON), `two-bundle-app/` (provider+consumer), `external-consumer/` | `bash scripts/demo-wrap-c.sh`, `demo-wrap-cpp.sh`, `demo-wrap-py.sh`, `demo-wrap-js.sh`, `demo-two-bundle.sh` | tutorials 07/08 |
| Script bundles | generated/scaffolded projects and fixtures under `../test-bundles/{py,js}` | `bash scripts/demo-script-lifecycle.sh`, `demo-wave2-bundle-py.sh`, `demo-wave2-bundle-js.sh` | tutorial 06 |
| Rust author path | `modukit new rs` scaffold (cdylib handshake + C host example) | `bash scripts/demo-rs-scaffold.sh` | tutorial 16 |
| External host embedding | `external-py/host.py`, `external-js/host.mjs` using only an installed prefix (`<prefix>/bindings/{py,js}`) | `bash scripts/demo-external-hosts.sh` | tutorial 05 |
| Operator | install-root, logs/config, status/graph, record/replay | `bash scripts/demo-install-root.sh`, `demo-ops-status.sh`, `demo-ops-graph.sh`, `demo-ops-record.sh`, `demo-ops-replay.sh`, `demo-ops-logs-config.sh` | tutorials 10-14 |

Navigation: [tutorials](../docs/tutorials/README.md) ·
[feature gallery](../docs/features.md) · [capability ledger](../docs/capability-ledger.md).

`Cargo.toml` here is the rust demo crate (the lane the gate builds); the
other bands ride the cmake graph (`MODUKIT_BUILD_C` / `MODUKIT_BUILD_CPP`).
