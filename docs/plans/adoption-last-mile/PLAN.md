# Adoption last mile - plan of record

> STATUS: PLAN OF RECORD v2, EXECUTED (B1-B6), 2026-12-17. The scope and eight design points for
> this round were adjudicated by the maintainer one by one on 2026-12-17 (the
> ledger is section 1); the same-day re-review added eight amendments in
> section 9. This round covers P0 and P1 gaps from the 2026-12-17 state
> analysis; P2 items are recorded as trigger-gated only and are not executed
> here. Every batch lands with a standing gate leg; the round closes only when
> the full local gate is green on a normal machine.

## 0. Why this round

The kernel, bindings, packaging core, scaffold and O-wave tools are already
present and covered by gates. The remaining adoption blockers are in the last
mile: tools are not delivered with the installable package, script bundles are
outside the hash-manifest install protocol, the install tree and `modukit-host`
do not share a deployment path, update markers have no consumer, user docs and
architecture/status records disagree with the tree, several landed operations
surfaces are not usable without reading source or plans, and Rust/Python/JS
adoption paths are incomplete.

This round fixes those seams without reopening the frozen v1 surface and
without starting any P2 architecture item ahead of its trigger.

## 1. Adjudication ledger (2026-12-17, user-adjudicated one by one)

| # | Decision | Ruling | Consequence |
|---|---|---|---|
| 1 | Round scope | **B** | Cover P0 + P1; P2 is recorded as trigger-gated only |
| 2 | Tools delivery | **A** | Install the CLI/host tools with the CMake package; keep `pixi` tasks as in-repo convenience |
| 3 | Script-bundle protocol | **A** | Script bundles join the same pack / verify / install / update protocol with a hash checklist |
| 4 | Install tree and activation | **A** | `modukit-host` gains an install-root deployment mode and consumes `update.pending`; existing single-manifest and flat deploy-dir modes stay |
| 5 | Documentation truth | **A** | One live-doc truth sweep plus machine checks; archive, decision ledgers and donor docs stay untouched |
| 6 | Ops / observability scope | **A** | Make read-only observation, logging, recording and replay usable for real deployments; do not open live attach/control |
| 7 | Language paths | **B** | Land the Rust author path and the Python/JS external embedding path first; C++/JS wrap examples and full API reference follow later |
| 8 | Plan placement | **A** | New independent round at `docs/plans/adoption-last-mile/PLAN.md`, registered in the plans README active table |

No adjudication was skipped or deferred. Items outside the chosen scope are
listed explicitly in section 4 (P2 triggers) and section 7 (follow-ups).

## 2. Scope and non-goals

### In scope

- P0: installable tools and usable commands, script-bundle pack/verify/install,
  install-root deployment with update activation, and live-doc truth with
  machine checks.
- P1: read-only operational visibility (status, graph, logs, recording,
  replay), a documented ConfigAdmin operator path, Rust author path,
  Python/JS external embedding path, and the tutorials/examples that make the
  landed surfaces learnable and runnable.

### Out of scope for this round

- P2 items in section 4: trust/signing/capability enforcement/quotas, native
  Windows PAL, online attach/control, watch/TUI, DAP/OTLP, retention tiers,
  generic Foxglove configuration/writeback, remote/WebRTC/Zenoh, UI
  compositor/media planes, hard real-time, OTA/registry/fleet, C#/Lua/QuickJS/
  WASM.
- A composite dl + exe host and dl support in `modukit status` / `graph`; the
  current `modukit-host` scope is exe deployment.
- Changing the `runner` manifest rule from an absolute path; the path remains a
  documented site fact and is recorded as a follow-up in section 7.

## 3. Work packages and order

Order: B1 -> B2 -> B3 -> B4 -> B5 -> B6. B1 first aligns the reference truth;
B2 supplies the installable tools used by later proofs; B3 and B4 close the
bundle and deployment lifecycle; B5 turns the landed read-only surfaces into a
usable operator path; B6 completes the language paths. Each batch leaves the
workspace green and can be reverted on its own. B1 and B2 are kept serial to
avoid overlapping docs edits; later batches may overlap only where files do not
collide.

### B1 - Live documentation truth and checks (P0)

**Landing**

- Correct the living docs against the tree: README, tutorials, feature gallery,
  environment guide, module 09/10, architecture status/records, capability
  ledger, current plan status headers/checklists, and the crate metadata that
  still says "six-state".
- Fix the concrete errors found in the gap analysis: wrong tutorial file paths
  and stale line ranges, the stale config-demo sentence, the four-vs-eight C++
  tutorial count, contradictory Windows/macOS statements, the false nightly-CI
  and "all commands are gate legs" claims, missing ops/record/replay/bridge/
  update gallery rows, wrong legacy binding filenames, and the book default
  public/internal split and tutorial ordering.
- Record architecture items honestly by state: `modukit build` (D55) as
  design-not-landed, H3 as fixed while H2 remains open, D111 terminology with
  `bundle` as the unified word, tracker as landed, recorder/replay as landed
  with their real boundaries.
- Extend machine checks for the recurring failure modes: cited file paths and
  file names, feature-gallery `demo` legs resolving to real scripts, and
  capability-ledger field coverage for the v1 host/bundle tables in addition
  to the newer tables. Semantic claims that cannot be machine-checked stay in
  a manual review checklist attached to the batch.
- Keep history append-only: do not rewrite `docs/plans/_archive/`,
  `.agents/memorys/decisions.md` history, donor profiles, or append-only
  entries. Only living docs and current status/checklist fields change.

**Decisive proof and gate**

- The new checks reject a planted stale citation, a missing demo leg, and a
  missing capability-ledger field (RED observed), then pass on the corrected
  tree.
- `check-doc-refs`, `gate-i18n`, `check-promises`, `check-doc-recon`,
  `check-numbering`, and any new check run in `scripts/check.sh --list` and in
  `CONSTRAINTS.md` (generated, not hand-edited).

**Acceptance**

- No known stale claim from the gap analysis remains in living docs.
- A newcomer following README quickstart and tutorial commands does not hit a
  command that only exists in a plan or a raw `pixi` invocation limitation.

**Rollback**

- Docs-only plus additive checks; revert the batch commit. No runtime layout or
  ABI change.

### B2 - Installable tools and usable commands (P0)

**Landing**

- Extend the CMake package with an install component for the operator/developer
  binaries: `modukit`, `modukit-bundle`, `modukit-host`, `modukit-run`, and
  `modukit-debug-reader` (platform executable suffix handled at install time).
- Keep in-repo `pixi` tasks for convenience and add the missing tasks/wrappers
  so repository workflows do not depend on manually finding `target/debug/`.
- Make `modukit new` print exact, copy-ready follow-up commands using the
  actual package prefix/tool location; make the C/C++ templates fail clearly or
  locate the installed packer instead of silently building an unpacked bundle.
- Extend `modukit doctor` to report the tool binaries and explain how to obtain
  or point at the package prefix; do not fail a Python/JS-only user on the
  C/C++ package row without an actionable message.

**Decisive proof and gate**

- A clean install prefix proof uses only the installed prefix (no repository
  scripts or manually built `target/debug` paths): install package, run
  `modukit version` / `doctor`, scaffold C and C++ projects, build and pack
  them with the installed packer, install into a scratch host root, and run the
  generated host. A second proof covers `modukit new py` / `js` host boot.
- Add or extend a standing demo leg; record the `--list` / `CONSTRAINTS.md`
  update. The existing `demo-cli` leg must not rely on private environment
  injection to hide a missing installed tool.

**Acceptance**

- `cmake --install` produces the tools under the prefix and the printed
  quickstart commands work with that prefix on PATH.
- External C/C++ scaffold no longer succeeds silently when packing is
  unavailable.

**Rollback**

- Install rules are additive; pixi tasks are convenience only. Revert the
  batch commit if the tool-install proof cannot be stabilized; no v1 surface
  moves.

### B3 - Script-bundle pack / verify / install / update (P0)

**Landing**

- Extend the packer to support script/exe bundles: manifest kind and runner
  fields, arbitrary artifact names, and the same `[[files]]` hash/size
  checklist as native bundles. Preserve the existing default behavior for
  `dl` bundles that do not pass a kind.
- Make the scaffolded Python/JS project shape compatible with the packer, and
  make `modukit-bundle verify` reject an artifact that is absent from the hash
  checklist instead of reporting an empty checklist as success.
- Wire script bundles through `install`, `update`, and `uninstall` through the
  existing installer; document that the runner path remains a site fact and
  that moving interpreters requires updating the manifest (and `modukit doctor`
  checking it).

**Decisive proof and gate**

- A standing leg creates `modukit new py` and `modukit new js` projects, packs
  them, verifies them, tampers one member to prove RED, installs them into a
  scratch root, boots them, stages an update, and uninstalls them. A missing
  artifact and an unlisted artifact both produce distinct typed failures before
  the install root is touched.

**Acceptance**

- The generated Python/JS projects complete the same pack -> verify -> install
  -> run -> update -> uninstall lifecycle as native bundles.
- `verify` can no longer return success for an artifact not covered by a hash
  manifest.

**Rollback**

- Packer/checklist additions are additive to the manifest grammar; existing dl
  pack/install tests remain the regression floor. Revert the batch commit and
  keep script bundles on the old direct-run path if needed.

### B4 - Install-root deployment and update activation (P0)

**Landing**

- Add an install-root mode to `modukit-host` for exe deployment, while keeping
  single-manifest and flat deploy-directory modes. Boot resolves installed
  manifests under `<host-root>/bundles/<id>/<version>/` and chooses the active
  version deterministically.
- Consume `update.pending` on the next boot: validate the target version,
  select it deterministically, record the active version for subsequent boots,
  and define clear refusal behavior for a missing/corrupt target (no silent
  fallback to an older version when the marker is present but invalid).
- Keep the ownership boundary explicit: host shutdown stops bundles and does
  not delete the disk install tree; disk and data removal stay with
  `modukit-bundle uninstall`. Align the generated C/C++ host documentation and
  assertions with this boundary, and document that the embedded C/C++ host
  performs in-memory uninstall unless it invokes the disk installer.
- Keep the existing D28 install layout; do not introduce a new archive form or
  composite executor in this batch.

**Decisive proof and gate**

- A standing black-box leg installs v1, starts the host from the install root,
  verifies the active version, stages v2 with `modukit-bundle update`, stops
  and restarts the host, verifies v2 is active (and only the intended version
  is selected), then runs `modukit-bundle uninstall` and verifies the install
  and data trees are gone. An invalid/missing pending target is a distinct RED
  path.
- Add the leg to `scripts/check.sh --list` and `CONSTRAINTS.md`.

**Acceptance**

- `install -> host --root start -> update -> restart -> active v2 -> uninstall`
  works without manually editing manifests or copying directories.
- `modukit-host` exit leaves the install tree intact; `modukit-bundle uninstall`
  removes it; docs state the same rule in both places.

**Rollback**

- `--root` mode is additive and leaves existing host modes untouched. Revert
  the batch commit if activation semantics cannot meet the black-box proof;
  the D28 layout and old flat deploy path remain valid.

### B5 - Read-only operations, logging, recording/replay, docs and examples (P1)

**Landing**

- Extend `modukit status` / `graph` to read multiple manifests and the install
  root for the supported exe deployment path, and add documented machine
  outputs (`--json`, plus graph export such as dot/mermaid) while preserving
  the human-readable default. Keep filesystem writes out of these read-only
  commands.
- Add a documented read-only log retrieval path for a booted host (a
  host-owned log sink such as a file or stdio, configured explicitly) so the
  logger ring is inspectable without custom embed code. Do not add an attach
  channel or mutating command.
- Align recording/replay with real deployments: `modukit-host --record` works
  on a booted deployment, and `--replay` can feed a deployed manifest/root
  (not only an empty verification kernel) with the documented
  `realtime|burst|step` pacing. Correct module 09 / feature docs so they do
  not claim logs, lifecycle events, counters, retention tiers, or
  indistinguishable live replay unless actually implemented; recorder scope is
  the explicit allowlist unless a follow-up decision widens it.
- Add the missing documented ConfigAdmin operator path: a documented way for a
  host operator to write declared config keys, observe the config event, and
  persist them in the install data slot (using the existing kernel config
  semantics; script-bundle config limitations stay explicit).
- Update examples and tutorials for the landed surfaces: a progressive set
  covering concepts/glossary, configuration and deployment, status/graph/ops
  and logs, recording/replay, multi-bundle deploy and update, and
  troubleshooting/error codes. Add one coherent composed example that exercises
  service + bus + config/timer + ops + record/replay + update using supported
  bands; update `examples/README.md` and `docs/features.md` as the single
  navigation points.
- Make the short docs corrections owned by this batch line up with B1: tutorial
  line citations use symbol anchors where practical.

**Decisive proof and gate**

- Standing legs cover: status JSON and graph export on a real fixture;
  documented log retrieval; record and replay against a booted deployment with
  consumer-visible bytes/order; config write + event + persistence; and the
  composed example commands quoted by the tutorial. The docs gates prove the
  tutorial paths and feature rows resolve.
- Explicit negative proof: a `dl` manifest asked of `status`/`graph` still gets
  the documented refusal (not a fabricated result), and a replay without a
  deployment target fails clearly.

**Acceptance**

- An operator can inspect a deployment, retrieve its logs, record and replay
  data with real bundles, and change a declared config key through documented
  commands.
- No doc claims live attach/control or unlanded CLI commands; P2 trigger table
  carries those items.

**Rollback**

- New flags and output formats are additive; revert the batch commit on
  failure. Keep module 09/10 boundary text honest if replay-against-deployment
  slips to a later revision.

### B6 - Rust author path and Python/JS external embedding (P1)

**Landing**

- Add `modukit new rs` with a self-contained Rust bundle template (cdylib
  handshake, manifest/packer-compatible flow, host example) and a Rust author
  tutorial chapter covering build, pack, install, run and failure/sabotage
  proof. Add the band to the CLI help, doctor, docs and gate leg.
- Make the generated Python and JS host bindings obtainable from the installed
  package or via a documented generator step from the installed package:
  install the generated Python floor and JS facade/native bridge outputs in the
  package (or a dedicated install component), and add out-of-tree examples
  proving a Python host and a JS host can install/resolve/start/call/stop using
  only the installed prefix plus the generated face. Document codegen/version
  expectations; do not create PyPI/npm distribution packages in this round.
- Update the language support matrix so readers can distinguish: full native
  paths, in-repo host demos, script bundle doors, and follow-up items.

**Decisive proof and gate**

- A Rust scaffold leg builds a project in a clean scratch dir and runs it
  through pack/install/boot with a sabotage lever proving RED.
- Out-of-tree Python/JS host examples build/run against the install prefix
  without importing from the repository; the generated files are covered by
  the package or generator gate.

**Acceptance**

- A Rust user can start from the CLI and complete the bundle lifecycle; a
  Python/JS host embedder has a documented, tested path outside this repository.
- The remaining language gaps (C++ library wrap, JS library wrap, full API
  reference) are explicitly listed as follow-ups, not implied shipped.

**Rollback**

- The `rs` template and package-install component are additive; revert the
  batch commit and keep the existing bands if a template/package proof is not
  stable. No v1 ABI change.

## 4. P2 trigger table (recorded, not executed in this round)

| Item | Current status | Trigger / owner | This round |
|---|---|---|---|
| Trust/signing/capability hard-check/quotas + install-probe fix | Doctrine only; H3 namespace guard fixed; H2 install dlopen probe remains open | First untrusted-tier bundle; H-untrusted one-piece hearing | Not executed; keep docs honest and preserve trigger wording |
| Native Windows PAL | Kernel/runtime/transport Unix-hardwired; facts recorded in `docs/env.md` | First real Windows creditor; H-windows | Docs corrected in B1; no PAL code |
| Online attach / live control (start/stop/restart/reap) | O2 closed as boot-and-read only; live control deferred | Real operator creditor + D44/D17/D35/D26 hearing | Not executed; B5 stays read-only |
| watch/TUI, DAP, OTLP/Prometheus, distributed trace | Design/roadmap; no implementation | Named operator/fleet creditor | Not executed |
| Retention tiers/quota/sharding, event/log recording, generic Foxglove config/writeback | Recorder/replay basics only; docs corrected in B5 | Real retention/ops need; separate change | Not executed; retention and writeback stay declared |
| Stage-5 remote/WebRTC/Zenoh, UI compositor, I420/media, hard real-time, OTA/registry/fleet, C#/Lua/QuickJS/WASM | Roadmap/trigger-gated | Named architecture creditors | Not executed |

## 5. Round acceptance and verification

1. Every batch has a standing leg in `scripts/check.sh --list` and its generated
   `CONSTRAINTS.md` entry; new self-tests are observed RED once before being
   trusted.
2. A clean Linux/WSL checkout can follow README quickstart, install the package,
   scaffold and run all four currently supported bands (plus Rust after B6),
   and complete install/update/uninstall without manually building or finding
   tools.
3. `modukit-bundle verify` fails on unlisted/tampered artifacts; the install
   root and `modukit-host --root` round-trip is black-box proven.
4. Read-only operations accept the documented deployment inputs and refuse
   unsupported placements explicitly; no online control channel is introduced.
5. Live-doc checks pass and no known stale claims remain; internal archive and
   decision history untouched.
6. Full `bash scripts/check.sh` is green on a normal machine, with the run's
   `ok/skip/fail` counts recorded in the batch ledger.

## 6. Risks and rollback

- **Scope creep into P2**: every batch names its trigger boundary; a proposed
  P2 change sends back to a hearing/plan revision rather than entering a
  batch.
- **Overlapping docs and tool edits**: B1 and B2 are serial; later batches
  touch only their own docs sections and re-run docs gates.
- **Manifest/install compatibility**: B3/B4 preserve the D28 layout and old
  modes; new behavior is additive and covered by tamper/negative tests.
- **Python/JS packaging environment variance**: B6 installs generated faces
  with documented version/prefix expectations and proves outside-repo use;
  platform-specific package managers stay a later decision.
- **Rollback**: each batch is a separate commit or revertible slice; no frozen
  v1 ABI/layout moves. Reverting B5/B6 leaves B1-B4 acceptance intact.

## 7. Open items and follow-ups (explicit)

- C++ existing-library wrap tutorial/example, JS library wrap example, and a
  complete per-language API reference (left out by Adjudication 7 choice B).
- Script-bundle runner relocation/relative-path policy (Adjudication 3 chose
  the current absolute-path site-fact rule; relocation is not changed here).
- Composite dl + exe host and `dl` support in `modukit status` / `graph`.
- Live attach/control, debugger attach, retention/quota/sharding, generic
  Foxglove bridge configuration/writeback, and all P2 items in section 4.
- Maintainer review of `docs/architecture.md` and the 2026-12-11 state-gap
  snapshot; B1 refreshes the living text but does not expand architecture
  scope.

## 8. Change log

- 2026-12-17 v1: round created from the gap analysis; eight adjudications
  walked one by one (B, A, A, A, A, A, B, A) and written back into section 1.
- 2026-12-17 v2: re-review folded; eight review adjudications walked one by one
  (A, A, A, A, A, B, C, A) and written back into section 9.
- 2026-12-17 executed: B1-B6 landed (`d2b0505`, `52621a4`, `fd4ce5b`, `50da82e`,
  `47f731e`, `0ed98ac`, `422d450`); full `bash scripts/check.sh` green
  (ok=37 skip=1 fail=0); execution ledger in section 10.

## 9. Revision v2 (2026-12-17) - re-review adjudications

> The plan v1 re-review findings were adjudicated by the maintainer one by one
> on 2026-12-17. This section records the rulings and amends the execution
> details of v1; sections 1-8 remain the historical v1 record. All eight review
> adjudications were answered; none was skipped.

### 9.1 Review adjudication ledger

| # | Decision | Ruling | Consequence |
|---|---|---|---|
| 1 | Gap-analysis placement | **A** | Add `docs/reference/state-gap-analysis-2026-12-17.md` as the B1 evidence baseline; register it in the reference roster; B1 acceptance cites it line by line |
| 2 | ConfigAdmin operator entry | **A** | Persisted config plus boot-time load through an offline CLI path; no live channel and no HostEmbedV1 ABI expansion |
| 3 | Update activation state model | **A** | Keep `update.pending`, add atomic per-bundle `active` state; promote only after a successful start and never silently fall back on corruption |
| 4 | Host log retrieval | **A** | Explicit host-owned log file sink (optional stderr); no rotation in this round; no attach channel |
| 5 | Replay against real deployment | **A** | Replay starts the real deployment and injects recorded messages into the live bus after bundles are active; no isolated replay bus |
| 6 | Script-bundle pack interface | **B** | Pack accepts an existing manifest as entry metadata and adds the hash checklist; legacy `--id --version` mode stays for native build adapters |
| 7 | Citation drift guard | **C** | Tutorials use file + symbol/function + verifiable snippet anchors; a checker validates path, symbol and normalized snippet |
| 8 | Composed example band | **A** | Full composed example uses the C++ native band; Python/JS get capability-matched smaller examples with explicit limits |

### 9.2 Amendments by batch

#### B1 - Live documentation truth and checks

- **First slice (Adjudication 1):** create
  `docs/reference/state-gap-analysis-2026-12-17.md` from the re-review
  evidence (dated snapshot, not a plan), add it to the reference roster, and
  make the v1 defect list the B1 checklist. Mark the 2026-12-11 snapshot as the
  older dated snapshot in the roster without rewriting its content.
- **Explicit living status files:** include `docs/plans/README.md` stale rows,
  the old verification row in `.agents/memorys/status.md`, stale plan headers
  and unchecked acceptance checklists, and the capability-ledger missing
  `HostAbiV1` row in the sweep. Do not rewrite archives, decision history or
  donor profiles.
- **Feature-gallery format:** normalize every `Run it` cell to a real
  executable command form (`demo <leg>` or an explicit CLI/bash command) or
  mark it as explanatory text; extend the check to validate every executable
  row, not only rows starting with `demo`.
- **Citation rule (Adjudication 7 C):** tutorials use the source file path plus
  a symbol/function name and a verifiable quoted snippet; exact `file:line`
  numbers are auxiliary only when paired with a symbol/snippet or generated
  table. Add a self-tested checker that verifies the path exists, the symbol is
  present, and the quoted snippet appears in the source after whitespace
  normalization; a planted bad path or bad snippet must be RED. Convert the
  existing stale tutorial citations in this batch.

#### B2 - Installable tools and usable commands

- The CMake `tools` component installs the binaries from the already-built
  workspace lanes; no hidden cargo build is run during install. Document the
  artifact source, RPATH/system-library handling, and the installed location
  of `modukit-run` and its use in exe manifests.
- If a C/C++ template cannot find `modukit-bundle` (on PATH, via configured
  prefix, or `MODUKIT_BUNDLE_CLI`), configuration/build must fail with an
  actionable error instead of printing a warning and producing an unpacked
  bundle.
- The clean-prefix proof runs on Linux/WSL first; Windows install naming and
  native kernel behavior remain unverified and stay in the P2/platform risk
  boundary.

#### B3 - Script-bundle pack / verify / install / update

- **Pack interface (Adjudication 6 B):** add a manifest-input mode, e.g.
  `modukit-bundle pack <dir> --manifest <path>`, which reads `id`, `version`,
  `entry.kind`, `entry.runner` and `entry.artifact` from the manifest, keeps
  those fields, and re-emits a deterministic manifest with the complete
  `[[files]]` hash/size checklist. Mixing manifest mode with identity/entry
  override flags is a usage error; legacy `pack <dir> --id ... --version ...
  [--artifact ...]` remains the `dl` build-adapter mode.
- The deterministic rewrite owns the manifest output; template comments are
  not preserved by pack (document this in the template/workflow text).
  Scaffold Python/JS projects print the exact manifest-mode pack command.
- Tests cover both the legacy `dl` flag mode and the new exe/manifest mode:
  pack, verify, tamper RED, install, boot, update and uninstall, plus missing
  and unlisted artifact failures.

#### B4 - Install-root deployment and update activation

- **State model (Adjudication 3 A):** per bundle keep `update.pending` as the
  validated next-start candidate and add a per-bundle `active` version record.
  Both are written by temporary file plus atomic rename. First install (or a
  single installed version with no `active` file) establishes the initial
  active selection; subsequent updates write `update.pending`.
- On host boot, validate the pending target (version directory, manifest,
  artifact presence/identity) before starting it. Start the target; only after
  a successful start promote it to `active`, then remove or idempotently clear
  `update.pending` (a crash between promotion and clear re-runs the same safe
  promotion). If the pending target is missing, corrupt or fails to start, do
  not silently fall back to an older version; report the refusal and retain
  the old `active` record for diagnosis/rollback.
- Define and test multi-version selection (explicit active wins; no active
  only with a single version), a rollback pointer switch, and removal of both
  marker files by `modukit-bundle uninstall`. Keep the D28 path layout; update
  modules 03/05 with the marker contract and, if the marker is treated as a
  layout contract, add the decision-ledger entry in the landing batch.
- Black-box proof expands accordingly: normal upgrade, corrupt/missing pending,
  missing/corrupt active, failed start keeps old active, idempotent restart
  after promotion-crash window, rollback switch, and uninstall cleanup.

#### B5 - Read-only operations, logging, recording/replay, config, docs and examples

- **Log sink (Adjudication 4 A):** add an explicit host log file setting
  (`--log-file <path>` and/or deploy setting) with optional stderr output.
  Validate path writability at boot, write structured records (level, seq,
  time, component, message), flush reliably on shutdown, and document that
  rotation is external (logrotate/systemd/journald). No attach channel and no
  in-host rotation in this round. Negative test: unwritable path fails clearly.
- **Replay (Adjudication 5 A):** `modukit-host <manifest|--root>
  --replay=<file> [--pacing=realtime|burst|step]` boots the target deployment
  normally, waits for its bundles to become ACTIVE (with an explicit rule for
  subscription establishment), then injects recorded messages in recorded
  order into the live bus. A recorded topic with no live consumer is reported
  as a replay gap/failure, never silently dropped. Bundle-originated publishes
  and side effects are normal bus behavior and must be documented; `step`
  pacing advances the kernel clock by recorded deltas; replay exits cleanly.
- **ConfigAdmin (Adjudication 2 A):** add an offline config path under
  `modukit` (for example `modukit config set|get|list --root <host-root>
  <bundle-id> <key> [value]`) that validates `config_live`, stores overrides in
  the install data slot, and rejects undeclared keys. Precedence is manifest
  `[config]` defaults < persisted overrides; `modukit-host --root` loads the
  persisted values at boot through the existing kernel config door and emits
  the normal config event. Test write, event, restart persistence, undeclared
  key refusal, and uninstall cleanup; keep script-bundle config limits explicit.
- **Composed example (Adjudication 8 A):** the full composed example uses the
  C++ native band for service + bus + config + timer + ops + record/replay +
  update. Python/JS get smaller examples matching their current script-door
  capabilities; tutorials state the difference rather than implying all bands
  support the full feature set.

#### B6 - Rust author path and Python/JS external embedding

- The Rust template uses the same manifest/packer flow established in B3 and
  must document whether it uses the manifest-input mode or the legacy pack
  flags.
- Python/JS external embedding is proven on Linux/WSL in this round; document
  the Node ABI/platform assumption of the JS native bridge and mark Windows/
  macOS unverified. No PyPI or npm distribution packages are created here.

### 9.3 Verification adjustments

- B1's checker self-tests must include planted bad path, bad symbol/snippet,
  missing executable gallery command, and missing capability-ledger field.
- B4's activation tests must cover the crash-window and corrupt-marker cases,
  not only the happy-path version switch.
- B5's config, log, replay and composed-example legs must be black-box commands
  quoted by the tutorials; semantic docs checks re-run after B5/B6.

### 9.4 Open items after v2

The follow-ups in section 7 remain open. No new P2 item entered scope.
The ConfigAdmin shape is now settled as offline persisted config plus boot
load; live/hot external config changes remain an online-control question for a
future hearing.

## 10. Execution ledger (2026-12-17)

All six batches landed in order, each as its own commit; section 9's v2
amendments governed the implementation.

| Batch | Commit | Landing evidence |
|---|---|---|
| B1 live docs + checks | `d2b0505` | `docs/reference/state-gap-analysis-2026-12-17.md`; tutorials converted to path+symbol+snippet anchors (`scripts/check-tutorial-citations.py` self-test); executable feature gallery (`scripts/check-feature-gallery.py`); v1 host/bundle ledger coverage; bare-filename refs check |
| B2 installable tools | `52621a4` | five `modukit-*-bin` CMake lanes + `tools` install component; missing packer is configure error; `doctor` tool rows; printed commands use detected prefix; `demo-cli` runs from installed prefix and proves missing-packer refusal |
| B3 script lifecycle | `fd4ce5b` | `pack --manifest` deterministic exe/script mode preserving config/requires/provides; `verify` rejects unlisted artifact; `demo-script-lifecycle` covers py/js pack/verify/tamper/install/boot/update/uninstall + missing/unlisted typed failures |
| B4 install root + update | `50da82e` | `active`/`update.pending` atomic markers (D125); `modukit-host --root` selection/validation/post-start promotion/refusals; `demo-install-root` covers upgrade, crash window, rollback, corrupt/missing markers, failed start, uninstall cleanup; generated host boundary docs aligned |
| B5 ops/logs/config/replay/examples | `47f731e` | `status/graph` multi/root/JSON/dot/mermaid + dl refusal; host `--log-file`/`--log-stderr`; `modukit config set/get/list` + boot config event/persistence; replay into booted deployment with missing-target/gap failures; C++ composed example (`examples/composed-app`, `demo-composed`); tutorials 09-15; v4 table context-user fix; config topic grammar |
| B6 Rust author + external hosts | `0ed98ac` | `modukit new rs` template + host + sabotage leg `demo-rs-scaffold`; package installs `bindings/{py,js}` generated faces and JS bridge; out-of-tree `examples/external-{py,js}` proven by `demo-external-hosts`; language support matrix; tutorial 16 |
| gate hygiene | `422d450` | clippy clean; replay demo start timeout hardening |

**Final verification (normal machine, 2026-12-17):**
`bash scripts/check.sh` -> `check.sh: all green (ok=37 skip=1 fail=0)`; the
single skip is `book-check` (no built book tree). Additional focused runs:
`pixi run cargo clippy --workspace -- -D warnings` green; `cargo test
-p modukit-core --lib` green; `scripts/check.sh --list` carries 78 gates and
`CONSTRAINTS.md` regenerated via `agents sync`.

**Open items carried forward:** section 7 follow-ups remain explicit and
outside this round; P2 trigger table (section 4) stays unexecuted.
