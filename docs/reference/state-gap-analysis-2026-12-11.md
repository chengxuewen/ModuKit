# ModuKit state and gap analysis - 2026-12-11

> STATUS: analysis snapshot, not a plan of record. Written for future agent
> sessions and maintainer review. All claims are grounded in files at commit
> `105a168` unless a donor path is named. Refresh protocol is in section 12.

## 0. One-line position

ModuKit is a Rust-core modular bundle host whose only cross-language exit is a
C ABI: one lifecycle/service/bus/clock model covers in-process `dl` bundles and
supervised `exe` bundles, with generated C++/Python/JS faces and wire-native
script bundles. Stages 1-4 are closed; wave-2/wave-3 volumes are accepted; the
v1 surface is frozen (D87). The repo is in a "make the prose true" phase: two
adjudicated plans (kernel-gaps, bundle-pack) are armed but not executed.

## 1. Architecture in one screen

```text
host / app (C, C++, Python ctypes, Node napi)
        |  contracts/modukit_embed.h  (HostEmbedV1, 25 verbs over 2 rungs)
        v
modukit-core: lifecycle / registry / manifest / bus v1+v2 / clock / logger /
              config / executor(dl|exe) / supervisor / proc_wire / observability
   |                                   |
   v                                   v
dl bundle (.so, in-process)      exe bundle (child process, 11 wire kinds,
                                  crash isolation, restart budget, orphan proof)
        ^
modukit-transport: socketpair/memfd + SCM_RIGHTS + vendor-shm (iceoryx2, optional)
modukit-runtime:   modukit-run (shadow runner) + modukit-host (supervisor + read-only ops)
modukit-codegen:   protoc plugin -> Rust skeleton + C ABI shade + goldens
modukit-js:        napi bridge
bindings/{cpp,py,js}: generated faces; test-bundles/{py,js}: wire-native scripts
```

Invariants: the C ABI is the only cross-language door; `dl` and `exe` share verb
semantics; the process wall exposes wire frames, never Rust objects; v1 surfaces
are frozen (D87).

## 2. Implemented today

| Capability | State | Evidence |
|---|---|---|
| Lifecycle | 8 states: Uninstalled, Installed, Resolving, Starting, Active, Stopping, Resolved, Failed | `crates/modukit-core/src/lifecycle.rs:18-45` |
| Install protocol | D28 stage/verify/commit; tampered artifact refused; ABI-lie parks Failed | `crates/modukit-core/src/bundle.rs`; `scripts/demo-stage1.sh` |
| Service registry | `find_services`, RFC1960-subset filter, filtered subscription, ServiceTracker, version ranges, ranking, DM-lite `on_down` | `crates/modukit-core/src/registry.rs:295`; `tracker.rs:36`; `dm.rs` |
| Bus | v1 topics + late-join; v2 mailboxes; parent-to-child push with a bounded outbox | `crates/modukit-core/src/host_v2.rs:102-180`; `scripts/demo-stage5-n2.sh` |
| Clock | v3 schedule/now; step/sim/real drivers; bell rides the bus | `crates/modukit-runtime/src/main.rs:83-124`; `scripts/demo-wave2-clock.sh` |
| Transport | socketpair, memfd, SCM_RIGHTS fd passing, iceoryx2 vendor-shm | `crates/modukit-transport/src/seam.rs:118-177`; `vendor_shm.rs:61-159` |
| Placement | `dl` in-process and `exe` across the process wall; supervisor crash/revive; orphan census | `crates/modukit-runtime/src/host.rs:8-20`; `demo-stage2/m2` |
| Config | `config_live` hot lane and TOML persistence; no demo leg and no `set_config` tests yet | `crates/modukit-core/src/config.rs:2-17` |
| Observability | introspect trio, logger ring, debug reader, `modukit-host --ops=lb/query/dm` | `docs/features.md`; `scripts/demo-wave2-reader.sh` |
| Bindings | C (hand-written), C++ (generated wrapper), Python (generated ctypes), JS (generated napi) | `contracts/modukit_embed.h`; `bindings/{cpp,py,js}` |
| Script bundles | Python/JS children speak the wire; conformance-before-launch | `test-bundles/{py,js}`; `bindings/{py,js}/bundle_runtime.*` |
| Manifest | v0 grammar: id, version, entry, requires (version + on_down), provides, config_live | `docs/modules/05-manifest-and-deployment.md`; `docs/tutorials/fixtures/manifest-sample.toml` |

## 3. Queued or parked

| Item | Content | Status |
|---|---|---|
| kernel-gaps K1-K6 | Missing required dependency parks `Resolved` (not `Failed`); `Wait`/`FailFast` policy; advancement inside the caller stack; provider fixture + two-bundle harness; config path wiring and `set_config` tests; no build-time content addressing; fix nine "six-state" sentences | Adjudicated, NOT STARTED (`docs/plans/_archive/kernel-gaps/PLAN.md`) |
| bundle-pack W1-W6 | Build outputs become complete bundles (manifest + sha256 + resources); descriptor strings generated from build config; one pack core plus thin adapters; install consumes the directory | Adjudicated, NOT STARTED (`docs/plans/_archive/bundle-pack/PLAN.md`) |
| Stage 5 | Remote WebRTC; zero-copy remote carrier (iceoryx2 local landed; remote vendor open) | Not started (`docs/architecture.md` section 12 item 5) |
| Static placement D92 | Single-file delivery, no-dlopen targets | Trigger-gated candidate |
| UI compositor / UI tier | Multi-process UI composition | Demoted behind a demand trigger (D89-K2) |

## 4. Gaps against the repo's own claims

1. **README capability table mixes roadmap with as-built.** The table claims
   `update`, "remote transport", Lua/QuickJS/WASM sandbox, UI composition and
   WebRTC streaming. There is no `modukit_update` symbol in
   `contracts/modukit_embed.h`; `Cargo.toml` has no `mlua`, `quickjs`, `boa`,
   `wasmtime` or `webrtc` dependency. The accurate paragraph is the
   "Development status" block in `README.md`.
2. **State count drift.** The enum has eight states, while the repo's own prose
   still says "six-state" in nine places (enumerated in
   `docs/plans/_archive/kernel-gaps/PLAN.md` section 1.3). No gate sees this today.
3. **Config admin is half-landed.** The store exists, but the kernel install
   root is not wired (`docs/plans/_archive/kernel-gaps/PLAN.md` H1) and `set_config` has zero
   tests; the feature gallery already admits "no demo leg yet".
4. **Dependency semantics diverge from donors.** A missing required dependency
   parks `Failed` today; CppMS and Celix both express "not ACTIVE" instead, and
   Celix's DM default is suspend/wait. R1 is the correction.
5. **Build-to-deploy is not closed.** The build tree holds a bare artifact, not
   an installable bundle; packaging is the bundle-pack volume.
6. **No external CMake consumption.** `cmake/ModuKit*.cmake` is an internal
   graph; there is no `install(EXPORT)` or `find_package(ModuKit)`.
7. **No scaffolding, shell or TUI.** `modukit.sh` is a pure passthrough; there
   is no `new`/`init`/`doctor`/`version` task and no ratatui/crossterm
   dependency. Ops is read-only (`modukit-host --ops`).
8. **No update verb, no remote services, no bundle registry or signing.**
   Signature is the future malice rung recorded in module 05.

## 5. Donor comparison

| Dimension | ModuKit | CppMicroServices 3.8.13 | Apache Celix 3.0.0 | CTK |
|---|---|---|---|---|
| Language face | C ABI + C++/Py/JS bindings | C++ only | C / C++14 | C++/Qt |
| Bundle unit | `.so` (dl) or child process (exe), TOML manifest | shared library with embedded metadata | zip bundle (manifest + so) | plugin with MANIFEST.MF-style metadata |
| Lifecycle | 8 states + Failed edge | 6 states | 7 bundle states + DM component states | plugin state machine <!-- vocab:plugin:allow snapshot: donor column --> |
| Service registry | yes; filters/version/tracker | yes; LDAP + three service-hook families | yes; DM is the mature surface | yes (OSGi-style) |
| Declarative dependencies | DM-lite (`on_down`); waiting semantics queued | Declarative Services (compendium) | Dependency Manager (most mature) | Require-Plugin <!-- vocab:plugin:allow snapshot: CTK term --> |
| Config admin | yes (S3-2, unverified) | ConfigurationAdmin | not found in this clone's `bundles/` | no |
| Event / log | bus + logger ring | EventAdmin + LogService | event_admin + logging | Qt logging |
| Remote services | none (Stage 5 WebRTC not started) | explicitly none (architecture appendix) | yes: RSA + DFI/SHM v2 + etcd/zeroconf discovery | none |
| Shell / TUI / web | none; read-only ops + debug reader | none | shell + shell_tui + shell_wui + http_admin | Qt desktop app |
| Build integration | internal CMake graph, no export | `find_package` + CMake macros | `find_package` + `add_celix_bundle/container` + Conan | SuperBuild |
| Isolation | process wall + crash/restart + orphan proof (differentiator) | in-process | in-process (remote for distribution) | in-process |
| Polyglot script bundles | yes, Python/JS speak the wire (differentiator) | no | no | no |
| Maturity | 2026, pre-1.0, v1 frozen | 14+ years, production | Apache project, 3.0 | long-lived medical toolkit |

Donor evidence: `.refinfo/CppMicroServices/README.rst`,
`compendium/{ConfigurationAdmin,DeclarativeServices,LogService,EM}`,
`framework/include/cppmicroservices/{LDAPFilter,ServiceFindHook,ServiceTracker}.h`;
`.refinfo/celix/README.md`, `bundles/{shell,remote_services,event_admin,logging,http_admin}`,
`CMakeLists.txt` version block; `.refinfo/CTK/README.md`,
`Libs/PluginFramework`, `CMake/ctkFunctionGeneratePluginManifest.cmake`. <!-- vocab:plugin:allow snapshot: donor paths -->

Read: ModuKit leads on isolation, polyglot reach, deterministic clock and
observability; it trails on dependency-management maturity, remote services,
operator UI, packaging/distribution and ecosystem age.

## 6. Examples, tutorials, multilingual coverage

- Examples: Rust 8 demos; C++ 2 hosts plus a 4-project progressive tutorial
  series; C one-file host plus a fixture; Python and JS two hosts each plus a
  script bundle. All ride `pixi run demo <leg>` and the standing gate.
- Tutorials: seven chapters plus an index (first run; first bundle; C++ series;
  bus; exe wall; embed from your language; script bundles). Commands are gate
  legs, not copy-paste fiction.
- Gaps: no "wrap an existing library as a bundle" tutorial; no
  build-to-package-to-deploy tutorial (feature not landed); no two-bundle
  application walkthrough (the R5 harness will enable one); examples are
  echo-level, not a real pipeline; Python is process-only by design and the
  tutorials do not say why.

## 7. CLI and TUI assessment

- `modukit.sh` / `modukit.bat` are pure passthroughs; task truth is `pixi.toml`
  (36 tasks). No scaffolding, no packaging command, no doctor.
- Runtime binaries: `modukit-run` (`--fd`, `--clock`, `--bus`), `modukit-host`
  (`<manifest> --ops=lb|query|dm`), `modukit-debug-reader`.
- No TUI and no interactive shell. Celix ships `shell_tui`; this is the clearest
  operator-experience gap.
- Top three tooling gaps for a beginner: scaffolding, packaging/install, and a
  doctor/version command.

## 8. Novice path (C / C++ / Python) that works today

1. `./bootstrap.sh`, then `pixi run demo stage1`; read tutorial 01.
2. C bundle: one `.c` exporting `modukit_bundle_abi_v1`, plus a three-field
   manifest (`id`, `version`, `[entry] kind="dl" artifact=...`); copy
   `test-bundles/c/c-example/src/hello.c`.
3. C++ bundle: the `bindings/cpp` shelf; tutorials 02b t1-t4 are the
   progressive path.
4. Host embed: C calls the ABI directly; C++ uses the generated wrapper;
   Python uses the generated ctypes floor; JS uses the napi bridge (tutorial 05).
5. Python teams: either embed the kernel from Python, or ship an existing
   package as a script bundle across the process wall (tutorial 06).
6. Declare dependencies with `requires`/version/`on_down`; use `find_services`;
   inspect with `--ops` and the debug reader.

Walls to state honestly: no scaffold, no one-command packaging, no
`find_package(ModuKit)`, and the docs state-count is wrong until R5 lands.

## 9. Incremental refactor playbook for an existing project

1. Wrap, do not rewrite: build a thin `.so` bundle that links the existing
   library and registers one service; manifest `kind="dl"`.
2. Cut one seam: expose one driver/plugin point as a service; keep the host as <!-- vocab:plugin:allow snapshot: generic seam wording -->
   the app, or move the new piece across the process wall (`exe`) for isolation.
3. Python/JS first: leave existing packages intact; add a small entry file that
   imports them and speaks the wire.
4. Declare dependencies; once the R5 two-bundle harness exists, encode the key
   collaborations as tests.
5. When bundle-pack lands, treat build outputs as installable bundles and
   deploy by directory copy.
6. Last, replace the host main loop with the embed face or the supervisor.

Current constraints: consume ModuKit as a subdirectory/submodule or link the
static library manually; missing dependencies park `Failed` until R1; no update
verb; no remote services.

## 10. Priorities

- P0 (adoption blockers): bundle-pack W1-W6; external CMake package
  (`install(EXPORT)` + `find_package`); `modukit new` scaffolding; fix the nine
  "six-state" sentences.
- P1 (semantic debt): kernel-gaps R1-R5 + H1-H3 + I1; a config-admin demo leg;
  either implement `update` or remove the README claim.
- P2 (donor parity): read-only shell/TUI over `--ops`; remote services
  (Stage 5); bundle registry and signing; a real-pipeline example.

## 11. Verification caveats

- The 2026-12-11 full `scripts/check.sh` run was executed inside an audit
  sandbox: `test` and `ctest-stage4` reddened only on fdpass
  (`ftruncate: Permission denied`; 5/5 green unsandboxed), and two demo legs
  reddened under concurrent audit commands. Those are environment artifacts,
  not repo defects.
- Two real gate defects found by the audit were fixed the same day:
  `check-doc-refs.sh` cold-clone state dependence (commit `5c13be5`) and the
  inert `rule-ref-lint.py` root path (same commit). Skill provenance
  enforcement and the codegraph 1.6.7 pin landed in `105a168`.

## 12. Refresh protocol

1. Run `bash scripts/check.sh` on a normal (non-sandboxed) machine; record
   `ok/skip/fail`.
2. Run `pixi run mcp status` and `bash scripts/check-doc-refs.sh`.
3. Re-read `docs/plans/_archive/kernel-gaps/PLAN.md`, `docs/plans/_archive/bundle-pack/PLAN.md` and
   `docs/architecture.md` section 12; move rows between sections 2, 3 and 4.
4. Re-check donor versions under `.refinfo/` before comparing.
5. Update the date, commit hash and the STATUS line; keep the document English
   (C1). Do not turn it into a plan of record.
