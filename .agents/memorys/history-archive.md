# ModuKit — History Archive

<!-- BEGIN:memory-index (generated; row count must equal the section count) -->
| ID | Section |
|---|---|
| 2026-12-17 | 2026-12-17 - adoption follow-ups B1-B5 executed |
| 2026-12-17 | 2026-12-17 - adoption last mile B1-B6 executed |
| 2026-12-16 | 2026-12-16 - status.md offload (opencode-v2 governance Batch 3) |
| D119 | 2026-12-14 - D119: the port ledger gets a gate; deny becomes a dependency |
| 2026-12-14 | 2026-12-14 - repo-audit Full #1 and doc-audit Full (offloaded from status.md) |
| D118 | 2026-12-14 - D118: docs/ restructured - rounds of record move into docs/plans |
| D117 | 2026-12-14 - D117: the agent-governance port, round two (roles, teams, shell, five gates) |
| D116 | 2026-12-14 - D116: the exe start door verifies the wire, not a method name |
| D115 | 2026-12-14 - D115: the runtime-context volume landed (five rulings) |
| D114 | 2026-12-14 - D114: call room follows the caller; sup door addresses by id |
| D113 | 2026-12-14 - D113: the embed call door addresses a service by id |
| 2026-12-14 | 2026-12-14 - adoption closeout WP6 EXECUTED (Slices A -> D, adoption proof) |
| 2026-12-11 | 2026-12-11 - adoption closeout WP4 EXECUTED (Q1 -> Q6, scaffolding + doctor) |
| 2026-12-11 | 2026-12-11 - adoption closeout WP3 EXECUTED (P1 -> P4, external consumption) |
| 2026-12-11 | 2026-12-11 - adoption closeout WP2 EXECUTED (W1 -> W6, bundle-pack volume) |
| 2026-12-11 | 2026-12-11 - adoption closeout WP1 EXECUTED (K2 -> K6, kernel-gaps volume) |
| 2026-12-11 | 2026-12-11 - status offload IV (settled 2026-11-23..25 summary) |
| 2026-12-11 | 2026-12-11 - repo-audit Full scan (10 domains, 43 gate legs, external 2B/2C) |
| 2026-11-25 | 2026-11-25 - status offload III (onboarding volume + example sweep + unification rulings) |
| 2026-11-23 | 2026-11-23 - status offload II (preset / territory / plan rows) |
| 2026-11-23 | 2026-11-23 - status offload (settled audit rows) |
| 2026-11-11 | 2026-11-11 - out/ layout hearing #44-47 |
| 2026-11-10 | 2026-11-10 - MediaServo engineering-face hearing #38-43 |
| 2026-11-09 | 2026-11-09 - MediaServo governance-face hearing #34-37 |
| 2026-11-05 | 2026-11-05 - audit fixes, #27-30 landing, lesson batch, hook escalation |
| 2026-11-04 | 2026-11-04 - status offload (host-plan counts, audit detail, completed items) |
| 2026-10-30 | 2026-10-30 - status Phase offload (B2 housekeeping) |
| D108 | 2026-10-27 - parent-push hearing drawn (D108, five-A) |
| 2026-10-27 | 2026-10-27 - lesson-review sweep (plugin-door volume tail) |
| 2026-10-27 | 2026-10-27 - plugin door batch 3: node leg thirteen, wire volume closed |
| 2026-10-23 | 2026-10-23 - plugin door batches 0-2: exemption, ledger+goldens, python leg |
| 2026-10-23 | 2026-10-23 - clock T2 to benchmark volume, one sweep (doc-audit H1 backfill) |
| 2026-10-16 | 2026-10-16 - Stage-2 plan of record drafted (docs/stage-2-plan.md) |
| D74 | 2026-10-16 - Stage-2 kickoff walkthrough, all seven verdicts (D74-D80) |
| 2026-10-16 | 2026-10-16 - S2-M1 landed: ProcessExecutor + supervisor loop |
| 2026-10-16 | 2026-10-16 - S2-M2 + F1 landed: shadow-runner, dual-placement table, first-consumer catch |
| 2026-10-16 | 2026-10-16 - C3 machine-gate birth saga (three traps in one shift) |
| 2026-10-16 | 2026-10-16 - S2-M3a landed: TL frames, SCM_RIGHTS crossing, F2 closed |
| D17 | 2026-10-16 - S2-M3b landed: wire dial closes D17 test-2; bus clause escalated |
| D81 | 2026-10-16 - D81: bus clause transfers to the hearing (adjudication C) |
| 2026-10-18 | 2026-10-18 - S2-M4 landed: vendor-shm / iceoryx2 first entry |
| 2026-10-18 | 2026-10-18 - ETXTBSY flake class eliminated (not just logged) |
| 2026-10-18 | 2026-10-18 - S2-M5a landed: the host loop finds its home; hearing evidence complete |
| D82 | 2026-10-18 - THE FREEZE HEARING: eight rulings, Stage-2 closed (D82-D88) |
| D89 | 2026-10-18 - Stage-3 kickoff walked one by one (K1-K7 -> D89) |
| D84 | 2026-10-18 - D84 gate measured and filed (no execution, maintainer order) |
| 2026-10-18 | 2026-10-18 - profraw litter swept at maintainer word |
| D90 | 2026-10-18 - D90 hook lifted; demo D85 drift paid (same-day follow-through) |
| 2026-10-18 | 2026-10-18 - leftover sweep: demo leg in check.sh, PIT-10 closed |
| D91 | 2026-10-19 - Stage-3 accepted (D91): the quiet closing of a quiet stage |
<!-- END:memory-index -->

## 2026-12-17 - adoption follow-ups B1-B5 executed

- Plan of record v2 (`docs/plans/adoption-followups/PLAN.md`) executed end to
  end: B1 C++/JS wrap examples (`1f4f8e2`), B2 generated per-language API
  reference (`8ecd820`), B3 runner relocation policy (`3e3cf72`), B4 dl-only
  status/graph visibility (`af148ac`), B5 tutorial/book navigation + `book-toc`
  gate + closeout.
- Full `bash scripts/check.sh` green on a normal machine: ok=41 skip=1 fail=0
  (skip is book-check with no built book tree). One transient `demo-ops-bridge`
  failure on the first run passed standalone and on the full rerun. Evidence
  and follow-ups: plan sections 9, 10 and 7.

## 2026-12-17 - adoption last mile B1-B6 executed

- Plan of record v2 (`docs/plans/adoption-last-mile/PLAN.md`) executed end to end:
  B1 docs/checks (`d2b0505`), B2 installed tools (`52621a4`), B3 script lifecycle
  (`fd4ce5b`), B4 install root + activation D125 (`50da82e`), B5 ops/logs/config/
  replay/examples (`47f731e`), B6 Rust scaffold + external hosts (`0ed98ac`),
  gate hygiene (`422d450`).
- Full `bash scripts/check.sh` green on a normal machine: ok=37 skip=1 fail=0
  (the skip is book-check with no built book tree). Evidence and follow-ups:
  plan section 10 and section 7.

## 2026-12-16 - status.md offload (opencode-v2 governance Batch 3)

- Moved verbatim from `status.md` to enforce the < 8000 byte status budget (Batch 3 T3.2).

### Old Phase narrative

Design baseline whitepaper v1.0 (2026-10-09). Architecture adjudicated through 2026-12-14: D1-D124 (D53 reserved; D113 = the embed call door addresses a service by its canonical id; D114 = call room follows the caller's buffer, sup door addresses by id; D115 = runtime-context volume; D116 = the exe start door verifies the wire, not a method name; D117 = agent-governance port round two, roles + teams + shell + five gates; D118 = docs/ carries living docs only, rounds of record in docs/plans; D119 = port-ledger provenance gate + cargo-deny as a declared dependency; D120 = architecture scope clarified, governance runtime + two-layer determinism + ops-first sequencing; D121 = expert-panel correctness pass + trigger discipline, defects-first TDD + hearings gated on creditors; D122 = O sub-plan review: mcap dependency enters (D78 superseded for the O5b recorder), D8 update path is the legal stop -> RESOLVED -> install -> resolve -> start, replay pacing separate from kernel clock domain, restart budget becomes a time-window reset; D123 = O8 MED fixes + restart window tail-add (`[restart] window`, default 1h); D124 = B-lane Foxglove bridge bundle + manifest export/import gate (D83 tail-add, default nothing when present)). Stages 1-3 COMPLETE/ACCEPTED (Stage-3 UI tier stays demoted, D89-K2); Stage-4 INFRA volume ACCEPTED/CLOSED (D95); wave-2 volumes ACCEPTED through D107; wave-3 parent-push ACCEPTED/CLOSED (D108 batches 0-2 + D110 acceptance); VE-parity plan D109: B0-B7 landed, B8 COMPLETE (`ve-parity-plan` rev 17 / `agent-host-parity-plan` rev 9; counts not frozen here - live sources: skill count = `ls -d .agents/skills/*/`, rule count = `.agents/rules/{common,rust}/*.md`, chapter count = `gate-docs`'s own `book:` note; the old 43/20/75 prose drifted and was removed 2026-11-25). Full narrative: `history-archive.md` (2026-11-05 entry). Kernel v0 parked.

### Repo Audit 2026-12-14 #2 and dismissals

- **Full 2026-12-14 #2** (post-D117/D118, `.refinfo/OpenDIADS` as the 2C baseline; `check.sh` green ok=22 skip=2 fail=0 at `31f01b5`): 5 findings - F1 HIGH: AGENTS NOTES claims "no outbound network (curl and webfetch both dead)", measured working (curl 200 + a fetch), the root of F2 (F1+F5 fixed same day); F2 MED (fixed same day): the `cargo-deny` leg skipped on "this offline box cannot install it" - cargo-deny is now a pixi dependency and the leg runs; F3 MED (fixed same day, D119): the port ledger had no ledger<->tree gate - `scripts/check-provenance.py` now binds it three ways; F4 LOW: `.agents/skills/repo-audit/SKILL.md` says "81 rule files", the tree holds 83; F5 LOW (fixed same day): the AGENTS STRUCTURE tree omits `.github/workflows/ci.yml` and `templates/bundle_identity.h.in`. Previous scan closure 3/5; full prior text and the doc-audit record: `history-archive.md` (2026-12-14 offload entry).
- Dismissals (do not re-investigate): browser-testing description (line 10); `demo-twin` (a ctest LABEL, not a leg); CRLF hits (untracked `__pycache__` binaries); 18 scripts without +x (callers use `bash scripts/...`); "24 verbs" in plans/snapshots (append-only); toc source web/graph.md (generated); root node_modules/ + package*.json (gitignored playwright install).

### Earlier settled-row pointers

- Settled rows (2026-11-04 Quick; 11-05 HIGH cleanup; 11-06 P2 #31-33, #31 LANDED, EMBED-02, D65 re-check; hearings #34-37 / #38-43 / #44-47 executed) moved verbatim to `history-archive.md` (2026-11-23 entry).
- Settled 2026-11-23..11-25 summary moved verbatim to `history-archive.md` (offload-IV entry, 2026-12-11).

## 2026-12-14 - D119: the port ledger gets a gate; deny becomes a dependency

- Source: repo-audit Full #2 findings F2 (deny leg skipping on a stale offline
  rationale) and F3 (a 58-row port ledger with no gate).
- Landed: `scripts/check-provenance.py` (three checks, `--self-test`, donor
  precedent `gate-provenance.sh`); `cargo-deny 0.22.3` added to
  `[feature.tools.dependencies]`, so the deny leg now reports `bans ok,
  licenses ok` instead of skipping.
- Drift the new gate caught and that was repaired in the same batch: five
  missing ledger rows (adjudication-walkthrough, ecosystem-scan as the alias
  stub, lesson-review, skill-router, think-before-act) and two destinations
  still pointing at `scripts/` instead of `scripts/agents/`.
- Incident recorded as PIT-52: three failed rewrite passes were a matcher bug
  (wrong table cell + a heredoc backtick), fixed by dumping `repr()` of a row.

## 2026-12-14 - repo-audit Full #1 and doc-audit Full (offloaded from status.md)

- **Full 2026-12-14** (external lanes skipped, `.refinfo/` as evidence; gate-mcp 3/3 green): 3 findings - (a) AGENTS claims `PIT-48` while `pitfalls.md` ends at PIT-49 and `check-numbering.sh` guards only D; (b) AGENTS froze a spelled-out demo-leg count while 19 scripts run in `check.sh` (F2); (c) `templates/` is missing from the STRUCTURE tree. 2 LOW: the repo-audit skill says 81 rule files (actual 82); the "Verify: no unwrap() misuse" block is duplicated in `common/performance.md` + `rust/coding-style.md`. Gates all green (`check.sh` ok=22 skip=2 fail=0); leg census = `bash scripts/check.sh --list`. doc-audit Full 2026-12-14: 4 findings fixed the same day - README now lists all 8 shipped crates, README's frozen verb counts are gone (the ledger is the source), AGENTS Working-code/STRUCTURE gained `-cli` and `-bundle-identity`, module 03 reads eight-state; dismissals: skill-router's partial skill list (intent router by design), whitepaper §2.3 (frozen v1.0 snapshot), module 04 (carries no host-table claim).

## 2026-12-14 - D118: docs/ restructured - rounds of record move into docs/plans

- Source: maintainer directive to consolidate a docs/ root holding 27 `*-plan.md`,
  6 `*-hearing.md` and one dated snapshot beside six living documents; the shape
  to follow is `.refinfo/ms_rtc/docs` (`plans/<slug>/PLAN.md`, `_archive/`, index).
- Landed: `git mv` of 27 rounds and 6 hearings into `docs/plans/<slug>/PLAN.md`
  and `HEARING.md` (33 files); the state-gap snapshot became
  `docs/reference/state-gap-analysis-2026-12-11.md` with an audit row; new
  `docs/plans/README.md` carries the status table (3 active, 24 archived) and the
  old-flat-path map that keeps pre-move memory citations resolvable.
- Reference rewrite: 164 path replacements across 48 tracked files, including
  `book/toc.toml`, `scripts/gen-llms-txt.sh`, `llms.txt`, `scripts/check-bundle-vocab.sh`
  (whose 20-entry plan allowlist collapsed to one `docs/plans/` prefix).
- Incident recorded as PIT-51: sequential substring passes doubled a path in
  four files; the rewrite must be one alternation pass.

## 2026-12-14 - D117: the agent-governance port, round two (roles, teams, shell, five gates)

- Source: maintainer word to benchmark-port `.refinfo/OpenDIADS` agent
  governance without cutting scope, against round one's recorded discard
  "agents/teams role tree (no substrate)".
- Landed as one batch: six role cards under `.agents/agents/` (rust-core,
  contract-keeper, agent-infra, code-reviewer, evidence-critic,
  release-captain; each opens with a `My acceptance:` command);
  three orchestration-intent maps under `.agents/teams/` (routing,
  delivery-review, agent-infrastructure); three shell docs under
  `.agents/shell/` (entry, release, docs-convention).
- Five gates, each with a self-test that plants its own defect:
  `scripts/agents/agent-lint.py`, `scripts/check-ruling-evidence.sh`,
  `scripts/check-doc-recon.sh`, `scripts/check-entry.sh`,
  `scripts/check-license.sh`. All five are check.sh legs; their red replays
  ride `scripts/run-selftests.sh` (21 replays green).
- Discarded with reasons: donor batch/quota gates, the digest and
  commit-shape gates ModuKit already owns, and a `targets.json` role mount.
- Incident recorded as PIT-50: a self-test fixture whose text sat in command
  position launched the real gate from the repo root.

## 2026-12-14 - D116: the exe start door verifies the wire, not a method name

- Source: the open bullets of D114/D115, hit while testing the sup call
  door: the `provider` fixture (answers only `ping`) could not start under
  `exe` placement because the runner's hard-coded `echo` probe gated START.
- Landed: the probe is best-effort and only decides the advertised method
  list; a method-name-agnostic guard (an unknown method must answer the
  author-code channel) remains fatal. Guard test
  `exe_bundle_answering_a_non_echo_method_starts_and_answers` installs the
  `provider` fixture over the sup face and round-trips `ping`. Module 01
  §2 updated; D114/D115 open bullets annotated closed.

## 2026-12-14 - D115: the runtime-context volume landed (five rulings)

- Adjudicated one at a time (B/A/B/A/A) from the C/C++ SDK gap analysis.
- Item 1+2: `HostAbiV4` + `RuntimeContextV1` in `contracts/modukit_bundle.h`
  and `host_v4.rs`; a v4 bundle keeps a kernel-owned context from start to
  stop (log, properties-register, find, id-addressed call with a depth
  bound, config read); registrations release at stop/uninstall; `ConfigAdmin`
  became `Clone` over shared `Arc<Mutex>` state. Guard:
  `v4_context_survives_start_and_releases_at_stop`.
- Item 3: `modukit_event_fd` (26th embed verb) - a socket pair poked once
  per ring emit; the ring gained a platform-neutral `attach_notify` hook.
  Guard: `event_fd_turns_readable_when_the_ring_gains_an_event`.
- Item 4: one-kernel-per-process written as a standing rule with its
  trigger (module 01 §3).
- Item 5: `modukit_host_embed_v1` deleted - and the premise was corrected
  mid-flight: the Python emitter parsed that struct for a ctypes layout
  pin, so the emitter mirror, its test, the goldens and the `embed.rs`
  note were removed in the same slice. Verb-count pins moved 25 -> 26 /
  17 -> 18 deliberately; ledger section F + gate block added.

## 2026-12-14 - D114: call room follows the caller; sup door addresses by id

- Source: the API gap analysis requested after the WP6 review (C/C++ SDK
  against `.refinfo/CppMicroServices/compendium` and standard OSGi).
- Landed: `NativeService::invoke_with_room` (buffer =
  `max(response_cap, input, 64) + 64`), used by `modukit_service_call`;
  `modukit_sup_service_call` uses `acquire_by_service_id`. Two regression
  guards, red first: a 300-byte answer into a 512-byte buffer; a
  later-registered proxy answering by id over a real control socketpair.
- Found while testing, left open: the shadow runner's START handler probes
  the hard-coded method `"echo"` and advertises only it, so a service that
  does not answer `echo` cannot start under `exe` placement.
- Remaining analysis items (bundle runtime context, registration
  properties, host listeners, one-kernel-per-process, the bookkeeping
  table declaration) change the frozen contract and wait for rulings.

## 2026-12-14 - D113: the embed call door addresses a service by id

- Source: code review of the WP6 commit `d30d146` (five-axis review). The
  two-bundle example said a direct consumer call "would answer NOT_FOUND by
  design"; a probe measured -14 with both bundles ACTIVE and a 39-byte answer
  after the provider stopped. Cause: `modukit_service_call` acquired the
  top-ranked `NativeService` and answered NOT_FOUND for every other id.
- Ruling: ONE point walked one by one, B (fix the kernel and document).
- Landed: `Registry::acquire_by_service_id` (additive; `acquire` and it share
  one hold path), `modukit_service_call` uses it; regression guard
  `service_call_addresses_each_live_service_by_id` (red at -14 observed
  first); `demo-two-bundle` asserts the consumer answers by its own id;
  tutorial 08, module 02, the closeout plan and the `embed.rs` design note 7
  read true.
- Same review's optional items (same day): `examples/wrap-py-app/bundle_runtime.py`
  (a byte copy of `bindings/py/bundle_runtime.py`) is deleted - `bundle.py`
  locates the one skin at run time the way the test bundles do;
  `rehearsal-adoption.sh` names an uncommitted tree in its header and final
  line (`DIRTY TREE`, observed on a 20-path dirty tree); the two-bundle host
  escapes paths it writes into TOML; the wrap-c bundle refuses an embedded
  NUL (asserted in `wrap-c-host`, 9 assertions); `demo-wrap-py.sh` renders
  the runner with python instead of sed. O3 (regenerating into
  `bindings/py`) was withdrawn: the file is untracked output and two sibling
  legs share the pattern.

## 2026-12-14 - adoption closeout WP6 EXECUTED (Slices A -> D, adoption proof)

- Slice A: `examples/wrap-c-library/` vendors cJSON 1.7.18 (MIT; tag, tarball
  sha256 `3aa8068...` and file hashes in its `NOTICE`, root `NOTICE` updated;
  the library's own CMakeLists is NOT vendored). `src/bundle.c` is a thin
  adapter: one service "summarize" that really parses and walks the JSON;
  out-of-tree `find_package(ModuKit)` build + pack adapter; `wrap-c-host`
  asserts the exact library output `{"keys":3,"sum":6}`.
- Slice B: `examples/wrap-py-app/` wraps a pure-stdlib module (`app.py`,
  json normalize/key-count) behind `bundle.py` and a copied runtime skin;
  the manifest ships as `.in` and the leg renders the absolute runner. The
  embed-sup driver (generated ctypes floor) proves both methods over the
  wire.
- Slice C: `examples/two-bundle-app/` reuses the Slice A sources as the
  provider and adds a C consumer whose manifest carries
  `[[requires]] service = wrap-cjson` (wait policy). Order proof: install
  consumer first -> resolve refused, parks RESOLVED -> manual start refused
  -> provider install/start -> consumer ACTIVE on the provider start RETURN
  (WP1 verb-tail). Recorded deviation: the embed `modukit_service_call` door
  addresses the TOP-RANKED proxy only (documented decision), so the consumer's
  registration is proven through `find_services` and the wire call targets the
  top-ranked provider.
- Three legs `demo-wrap-c`, `demo-wrap-py`, `demo-two-bundle`: each builds its
  own package prefix, replayed inline red lever (tampered artifact byte /
  bogus runner / omitted provider), registered in `--list` (43 -> 46 gates),
  check.sh blocks, ctest twins and the per-name census. External levers
  (`DEMO_*_SABOTAGE=1`) observed red.
- Slice D: tutorials 07 (wrap your library) and 08 (compose and rehearse),
  tutorials README rows; `book/toc.toml`'s Tutorials group is
  `glob = "docs/tutorials/*.md"` so no row edit was needed (recorded in
  §14.7). `scripts/rehearsal-adoption.sh` is the non-fast-gate checklist;
  its run on this tree (rev b8a4ab0 + working tree):
  `REHEARSAL PASS (ok=8 skip=0)` - stage1, stage4-m1/m2, wave2-py, demo-cli,
  demo-wrap-c, demo-wrap-py, demo-two-bundle.
- Gates: full check.sh green unsandboxed (`all green ok=22 skip=2 fail=0`),
  workspace clippy/fmt, lane-table (4 exceptions), i18n+vocab, doc-refs (299),
  gate-docs, numbering, promises, agents sync/check. Not claimed: Windows
  runs (naming/scaffold) - no box.

## 2026-12-11 - adoption closeout WP4 EXECUTED (Q1 -> Q6, scaffolding + doctor)

- CLI home settled as §13.1 wrote it: `crates/modukit-cli`, `[[bin]] name =
  "modukit"`, workspace member, lane-table exception row (bin, no lane). Three
  verbs only: `new <c|cpp|py|js> <dir>`, `doctor [--prefix <dir>]`, `version`
  (exit 0 ok / 2 usage / 1 environment or template failure).
- Templates live under `crates/modukit-cli/templates/<band>/` and are embedded
  with `include_str!`, together with the two tracked runtime skins (py/js), so
  the installed binary never reads `bindings/`. C/C++ identity lives ONCE in
  the generated CMake property: `configure_file` renders `bundle_identity.h`
  and a `find_program(modukit-bundle)` POST_BUILD writes the manifest, so the
  descriptor and the packed identity cannot drift. py/js manifests carry the
  absolute interpreter path resolved from PATH at scaffold time (missing one
  fails clearly; `doctor` re-checks).
- Doctor rows: pixi, cargo, rustc >= MSRV 1.88, protoc, cmake, python3 (py
  band), node (js band), package prefix (`--prefix` or first
  `CMAKE_PREFIX_PATH`; the row names which). Read-only, all rows printed,
  exit 1 on any FAIL.
- Leg fifteen `scripts/demo-cli.sh`: builds its own package prefix (configure
  + `modukit-core-static-build` + `modukit-cpp-gen` + `cmake --install`), then
  C and C++ walks (scaffold -> build/pack -> verify/install -> generated host
  PASS) and py/js exe boots (`modukit-host --ops=query` shows the registered
  service). The one lever is the generated service id in `src/bundle.c`:
  corrupted inline every run the host must red at the service_call row;
  `DEMO_CLI_SABOTAGE=1` applies the same corruption to the main C project and
  the whole leg reds (both observed). Registered in `demo.sh` (glob),
  check.sh `--list`/leg/census, the twins list, and `pixi.toml`
  (`pixi run modukit <verb>`).
- Docs: tutorial 01 "The other 60 seconds", tutorial 02 "The one-command
  path", README Quickstart row. Also fixed the pre-existing enforced-vocab
  red in `docs/state-gap-analysis-2026-12-11.md` with four per-line
  `vocab:plugin:allow` markers (donor vocabulary in the snapshot).
- Gates: workspace tests (all binaries green, the 8 new CLI tests included),
  clippy -D warnings, fmt, lane-table (4 exceptions), i18n+vocab, doc-refs
  (292), gate-docs, numbering, cmake-smoke configure, and the full check.sh
  green unsandboxed (ok=20 skip=2); the four memfd/dlopen demo legs red only
  under the audit sandbox (known class). Not claimed: the Windows
  naming/scaffold run (no box).

## 2026-12-11 - adoption closeout WP3 EXECUTED (P1 -> P4, external consumption)

- Package: `cmake/ModuKitPackage.cmake` installs the lane artifacts by their
  ACTUAL path (`POLYORCH_RUST_LIB`) - static C ABI library as `ModuKit::core`,
  cdylib as `ModuKit::embed`, the self-contained `modukit_embed.hpp` as
  `ModuKit::cpp` - plus both contract headers, `ModuKitConfig.cmake`
  (+ `SameMinorVersion` version file) and a relocatable `modukit.pc`.
  Windows rule implemented: the staticlib installs as
  `modukit_core_static.lib` so it cannot collide with the cdylib import lib.
- Two recorded deviations: no `install(EXPORT)` file (the lane artifacts are
  not CMake targets, so the config defines imported targets directly), and
  the message-face headers (`com_modukit_demo.hpp` + protobuf gencode) stay
  build-side - protobuf is not a package dependency.
- Out-of-tree proof: `examples/external-consumer/` (C + C++ in one project)
  configures with ONLY `CMAKE_PREFIX_PATH`, links `ModuKit::core` /
  `ModuKit::cpp`, and walks install -> resolve -> start -> state -> stop ->
  uninstall against the packed `example` bundle; a pkg-config consumer
  compiles the same `main.c` and runs. Full `cmake-smoke` runs all of it
  (install tree + headers-alone compile + consumer census + Windows branch).
- Docs: `docs/env.md` install-the-package section; tutorial 05 gains
  "use ModuKit as a dependency".
- Gates: full cmake-smoke green (cold configure/build/ctest + pack census 10
  dirs + consumer census), configure-only smoke, gate-abi, embed-parity,
  capability-ledger, lane-table, gate-docs/doc-refs (292)/i18n/promises/
  numbering all green. Not claimed: the Windows naming run (no box).

## 2026-12-11 - adoption closeout WP2 EXECUTED (W1 -> W6, bundle-pack volume)

- W1 pack core: `modukit-core::pack` walks a directory, hashes every member
  with the installer's own sha256 module, writes `modukit.toml`
  deterministically (sorted paths, fixed key order, no ambient bytes), then
  re-parses through `Manifest::from_toml_str` + `bundle_files::parse` and
  checks checklist completeness before returning. It never loads the
  artifact - proven by a fake `.so` body packing successfully; `verify()`
  re-hashes the checklist (stale member reddens). Tests: `tests/pack.rs` (6).
- W2 bin: `crates/modukit-bundle` with pack/install/uninstall/verify. install
  copies the dir into `<root>/staging/<name>` and defers to
  `BundleInstaller` (D28); verify runs the checklist then the descriptor
  probe (skip note for cross-built bodies); `modukit-host` now resolves a
  bundle-relative `entry.artifact` against the manifest directory, so both
  the build tree and the install tree boot. Walk test: pack -> install ->
  resolve -> start -> stop -> uninstall on a scratch root.
- W3 identity: `templates/bundle_identity.h.in` + `cmake/ModuKitBundleIdentity.cmake`
  (`configure_file` from the target's MODUKIT_BUNDLE_ID/VERSION) for the 8
  C/C++ fixtures, and `crates/modukit-bundle-identity` (build.rs helper) +
  `[package.metadata.modukit] id` for the 6 rs fixtures; descriptors now use
  the generated constants. `cpp-example`'s bundle id became reverse-DNS-valid
  (`com.example.modukit.cpp-example`) because the old value
  (`com.modukit.demo.DemoService`) is refused by the install grammar; the
  C++/py/js sup demos were updated together.
- W4 adapters: `cmake/ModuKitBundlePack.cmake` attaches POST_BUILD packing to
  cpp-example, cpp-busv2, c-example, t1-hello, t2-echo, t3-bus, t7-compose
  (negatives excluded); `scripts/pack-rs-bundles.sh` packs example, busv2,
  timerv3 from their metadata id. cmake-smoke full run: cold
  configure/build/ctest green + census "10 bundle dirs carry modukit.toml".
- W5: verify gained the checklist pass; m1 asserts manifest presence +
  re-hash + descriptor agreement for all seven cmake bundles; `docs/env.md`
  gained the build-output/install-moves-the-copy section; module 05 §4 names
  the packer's determinism and no-load law.
- W6 rehearsal (`build/logs/wp2-rehearsal.log`): packed build-tree bundle ->
  install -> verify installed copy -> W2 boot walk -> uninstall; install tree
  and data slot both gone. No dl-host CLI exists, so resolve/start/stop is
  the W2 integration test (recorded as the deviation).
- Gates: workspace tests 63 binaries green (minus transport; fdpass + the
  py-sup child are sandbox-only reds), clippy -D warnings, rustfmt check,
  lane-table (13 members, 3 exceptions), ctest census 30 entries,
  demo-stage1/2, m1/m2, stage5-n2, wave2 reader/clock, rs-examples, config.

## 2026-12-11 - adoption closeout WP1 EXECUTED (K2 -> K6, kernel-gaps volume)

- K2 harness: `test-bundles/rs/provider` (cdylib registering
  `com.example.modukit.provider`) registered in the workspace, the cmake lane
  table and the ctest census; `tests/two_bundle.rs` installs provider AND
  consumer in ONE kernel and asserts the consumer is ACTIVE when the
  provider's `start` returns - no manual `dm_drain`. Red observed first
  (`left: Failed / right: Resolved`), then green.
- K1: `DepPolicy` = `Wait` (default) + `FailFast`; the timed form and
  `Fallback` no longer parse (bad-policy Display updated). A missing required
  dependency parks `Resolved`-and-waiting (lifecycle gained
  `RESOLVING -> RESOLVED` and `RESOLVED -> RESOLVING`, both already declared by
  the SDD); the presence edge advances inside the caller's stack; every
  public verb tail drains (install/resolve/start/stop/uninstall, lock released
  first, `dm_depth` bounds nesting); manual `start` while waiting returns
  `DEPENDENCY_MISSING`; `RequiredDep.on_down` became `Option` so every
  required dep is watched (a policy-less dep keeps running on loss).
  `tests/dependency_wait.rs` walks failfast-terminal + the nested chain
  (provider -> mid -> leaf in ONE call).
- K3: modules 02 §2/§4, 03 §1-§3 and 05 §3 now state wait-default, waiting
  `Resolved`, Failed = real failure, and the retired words.
- K4: `ConfigAdmin` persists per bundle at `<root>/<bundle-id>/config.toml`;
  `Kernel::with_clock_and_executor_at_root` names the installer's `data` root
  (default wiring root unchanged); uninstall drops the in-memory value and the
  slot. `tests/config_landing.rs` proves install -> set -> restart-read ->
  uninstall-gone; the `demo-wave2-config` leg (fourteenth demo leg, twin minted)
  walks the same path and its `DEMO_CONFIG_SABOTAGE` lever was observed RED.
- K5: manifest `[config]` ships defaults; the kernel seeds them at install
  (persisted/explicit wins); fixture `tests/fixtures/manifest_with_config.toml`
  round-trips; module 05 §6 carries the proto/manifest split.
- K6: `bundle-pack-plan` §3.9 gap ledger flipped to RESOLVED (H3 stays
  labelled: a bundle still cannot READ its own config).
- Gates run: workspace tests (minus transport; fdpass reds only on the audit
  sandbox), clippy -D warnings, rustfmt check, lane-table, ctest census
  (provider-test #5, twin-demo-wave2-config #21), demo-stage1/2,
  demo-rs-examples, demo-wave2-config green + lever red, gate-docs/doc-refs/
  i18n/promises/numbering/rules/embed-parity/abi/capability-ledger/spec-trace.

## 2026-12-11 - status offload IV (settled 2026-11-23..25 summary)

Moved verbatim from status.md (budget pressure: 7965 bytes). Content:

- Settled 2026-11-23..11-25 (verbatim in `history-archive.md` offload-III entry): onboarding volume EXECUTED (E1-E7; tutorials 8 pages; C band 3x2 matrix; features gallery; rehearsal zero bites), deepening batch, example-volume sweep B1-B6 + B1 LANDED (t-series t1-t8, rs topic examples, py/js [10b]), D111 one-word ruling + bundle-unification-plan rev4 (execution S0-S5 queued), warm self-heal, PIT-44. bundle-unification EXECUTED (D111 one word = bundle; S0-S5 landed; A4 landed late as PIT-49 evidence - outputs in build/presets/<preset>/bundles/<name>/). kernel-gaps-plan rev2 (docs/kernel-gaps-plan.md, second panel folded in): carries R1-R5 + H1-H3 + I1 as K1-K6; QUEUED NOT STARTED. The rev1 "9th state" ruling was RETRACTED on evidence (celix waiting state is on the DM COMPONENT tier; neither donor has a FAILED bundle state): a missing dependency now parks Resolved, Failed narrows to real failures, refusal reuses the existing code, policy = Wait(default)+FailFast with Fallback deleted, advancement stays on the caller stack (verb tails must actually drain - they never did), and a provider fixture + two-bundle harness is part of the volume. bundle-pack-plan rev2 (docs/bundle-pack-plan.md): build outputs become COMPLETE bundles; R1-R4 ALL RESOLVED A (identity in the BUILD CONFIG not the artifact - cross-compilation safe; descriptor strings generated; A-prime = language-agnostic pack core + thin adapters, bloom not colcon; install consumes the dir). Trust root recorded in module 05 (manifest is the root; malice = signature rung). W1-W6 queued. Parked consider cards: STRUCTURE generator, 2D collector, fail-closed template, three-tier config ladder. MCP browser ladder LANDED (D112): local-playwright resolves out of the box via Playwright's own dropped-host fallback (`PLAYWRIGHT_HOST_PLATFORM_OVERRIDE`), record in `out/mcp-browser.json`, `gate-mcp` read-only browser leg, `mcp latest`, `mcp-probe`; PIT-45..48 filed (mechanism-fiction, flag-over-env, shim PATH, false-FAIL harness).

## 2026-12-11 - repo-audit Full scan (10 domains, 43 gate legs, external 2B/2C)

- Gate baseline: `bash scripts/check.sh` on the warm tree = RED (ok=13 skip=2
  fail=6). Attribution: environment (audit sandbox) - `test` and `ctest-stage4`
  both die on the same three fdpass cases (`ftruncate: Permission denied`), all
  5 pass unsandboxed; `demo-wave2-py-sup` same sandbox attribution (passes
  unsandboxed). Auditor-induced - `demo-stage4-m2` and `demo-wave2-js-sup`
  passed on direct rerun (m2 x3, js-sup x1); concurrent audit commands shared
  `build/tmp-scratch` and `build/presets/demo`. Real - `selftests`:
  check-doc-refs self-test "clean copies went RED".
- HIGH 1 - check-doc-refs is cold-clone RED. Warm tree: 3 dead refs, all
  docs/env.md (`build/presets/demo`, `build/cargo-target`,
  `build/presets/demo/`). Detached worktree at HEAD: 10 dead refs (adds
  `.opencode/`, `.serena/cache/`, `PolyOrch/...`, `bindings/py/modukit_embed.py`).
  In the same check.sh run selftests went RED early and GATE-DOCS green later,
  because demo legs had created the runtime dirs in between. Fresh-clone
  `pixi run ci` and pre-commit therefore fail. Candidate: documented skip list
  for generated/runtime/upstream territories in `scripts/check-doc-refs.sh`;
  gate = its self-test + one cold-worktree run.
- HIGH 2 - rule-ref-lint is inert. `ROOT = Path(__file__).resolve().parent.parent`
  lands on `scripts/` (file lives in `scripts/agents/`), so RULES_ROOT becomes
  `scripts/.agents/rules` (absent) and the gate prints "RULE-REF SKIP (no
  .agents/rules)"; ALLOWLIST also points at `scripts/rule-ref-allowlist.txt`
  instead of `scripts/agents/`. The self-test still passes (probe under
  `scripts/out/`). `gate-rules` has been a paper gate. Candidate: fix ROOT to
  repo root, add a real-root red probe; gate = `pixi run gate-rules` prints
  "citations resolve (N local, M allowlisted)".
- 2D inventory: skills 43, mechanical green; 8 non-active (ecosystem-scan +
  review-hardcode deprecated aliases, openspec x5 inoperative, browser-testing
  inoperative) - retirement-review candidate, no duplicate triggers. Rules 20
  mounted; gate-rules inert = coverage hole; repeated template headings
  (Error Handling / Input Validation / References / Runnable Check) are by
  design. Constraints 41 gates match. Config single-source green (gate-agents;
  gate-mcp 3x3; pins codegraph 1.6.0 / playwright 0.82 / serena 2.1.0, all
  installed-and-ok). Scripts clean (`bash -n`, 45 py ast, no orphans, no case
  collisions, CRLF only .bat). MCP browser ladder green (D112).
- Memory sizes (report-only): status 7312/8000 (~92%), decisions 236KB,
  pitfalls 66KB, history 114KB, backlog 13KB. Duplicate normalized title
  "constraintsmustbeexecutable" (memory-ownership report-only; duplication
  ownership is doc-audit, handed off).
- Dismissal log: 1) fdpass/ctest failures - sandbox EPERM, 5/5 green
  unsandboxed; 2) m2/js-sup demo fails - direct rerun PASS, auditor
  concurrency; 3) STRUCTURE tree omits build/ out/ node_modules/ PolyOrch/
  .refinfo/ - generated/upstream territories, documented in docs/env.md;
  4) repeated rule headings - template sections; 5) book toc `web/graph.md`
  "missing" - resolves under book/, 12/12 sources exist; 6) codegraph "1.6.2
  advisory" - local pin=installed=1.6.0, no drift; 7) book-check/cargo-deny
  skips - offline/absent-build conventions.
- External 2B/2C: WebSearch reachable (the "no outbound network" note is
  curl/webfetch-specific). No P1 install. P2: rustacean-skills (npm,
  Apache-2.0, v0.2.0, young/low trust) and wshobson rust-async-patterns -
  both must clear the six-check security gate before any vendoring. Pattern
  cards: three-layer AGENTS.md (have), progressive disclosure (have), narrow
  skill set (partial - retirement review), third-party skill review checklist
  (lack - 3D candidate), cross-agent skill convention (have; single-source
  sync already).
- Gap closure vs Full 2026-11-04: gate-mcp O5 WARN not reproduced (3/3 green);
  codegraph advisory open (pin 1.6.0); CodeBuddy restart visibility open (needs
  an IDE restart); MediaServo gitlink drift open (refinfo-sync needs network).
- 3D candidates: 1) check-doc-refs generated-territory skip list (Landing
  scripts/check-doc-refs.sh; Gate self-test + cold worktree); 2) rule-ref-lint
  ROOT fix (Landing scripts/agents/rule-ref-lint.py; Gate gate-rules red-proof
  on the real root); 3) third-party skill provenance+review row (Landing
  .agents/skills/skill-authoring/SKILL.md; Gate skill-lint); 4) non-active
  skill retirement review (Landing .agents/skills/<name>/ + TRIGGERS.md; Gate
  skill-lint); 5) codegraph pin bump 1.6.0->1.6.2 after probe (Landing
  scripts/agents/mcp-servers.json; Gate mcp status + gate-mcp).

### Adjudication closure - user-adjudicated one by one (2026-12-11)

| # | Decision point | Ruling | Note |
|---|---|---|---|
| 1 | check-doc-refs cold-clone RED | A | documented skip list for generated/runtime/upstream territories + cold-worktree self-test |
| 2 | rule-ref-lint inert | A | fix ROOT/allowlist paths + real-root red self-test; first real run triages historic citations |
| 3 | third-party skill intake | B | machine-enforced origin/source/license frontmatter; 43 skills backfilled once; skill-lint reds when missing |
| 4 | 8 non-active skills | A | P4 stands (mount, never delete); no retirement |
| 5 | codegraph pin | A | bump 1.6.0 -> 1.6.7 after probe (install/status/start/reindex/gate-mcp); rollback on probe failure |

- Status: ARMED, not executed. Execution belongs to the normal PLAN/review flow;
  none of the five rulings has been implemented in this session.
- Verified for #5: npm latest = 1.6.7 on 2026-12-11 (the status "1.6.2
  advisory" was itself stale).

### Adjudication execution (2026-12-11, same day)

- 1 landed. check-doc-refs gained a named generated/runtime/upstream skip list
  (`build/`, `.opencode/`, `.serena/cache/`, `PolyOrch/`,
  `bindings/py/modukit_embed.py`) plus a self-test round that plants a
  skipped-territory path. Red observed first (territory not skipped), then
  green on the warm tree and in a detached HEAD worktree (266 candidates,
  0 dead).
- 2 landed. rule-ref-lint ROOT -> `parents[2]`, allowlist default ->
  `scripts/agents/rule-ref-allowlist.txt`, a missing rules root is now a FAIL
  instead of a silent SKIP, and the self-test asserts the default root
  resolves. Red observed first (`scripts/.agents/rules`); the first real run
  was green (168 local, 12 allowlisted, 0 unresolved).
- 5 landed. codegraph pin 1.6.0 -> 1.6.7; `mcp setup` / `mcp status` /
  `mcp index` / `gate-mcp` all green (codegraph probe ok), rollback not
  needed. The O5 WARN was reproduced (pixi not on the GUI-inherited PATH) and
  stays non-strict.
- 3 landed. skill-lint now requires `origin: local|vendored`, and vendored
  skills must carry `source:` + `license:`; the self-test gained a
  vendored-without-source probe. 43 skills backfilled once: 5 local, 38
  vendored (2 ECC, 5 openspec, 31 VisiaEngine). skill-authoring documents the
  intake step and the six-check security gate. agents sync/check plus
  gate-skills, gate-rules, gate-i18n, numbering all green.
- Analysis snapshot: `docs/state-gap-analysis-2026-12-11.md` records the
  as-built surface, self-claim gaps, CppMS/Celix/CTK comparison, onboarding and
  incremental-refactor playbooks, and priorities; `llms.txt` indexes it and
  status.md carries the review pointer.
- Agent-governance port from `.refinfo/OpenDIADS` @3143a58 (Apache-2.0), 2026-12-11:
  7 skills adopted (mechanism-porting, decision-lenses, reuse-first,
  parallel-subagent-delivery, plan-brief, writing-plans, executing-plans; the
  superpowers-derived trio keeps its MIT upstream note), each with
  origin/source/license frontmatter + a TRIGGERS row. Rules adopted: the five
  always-on constraints (`constraints.md`, which is mounted - its old "not
  mounted" header was wrong) and the role-admission rule (`agents.md`).
  Discarded with reasons: `.agents/agents` + `.agents/teams` (no role/team
  substrate; repo-audit's deliberate-absence rule), `common/platform.md`
  (OpenDIADS product matrix, not ModuKit), brainstorming (adjudicated B:
  trimmed port landed - discovery + approach choice + design-approval gate
  kept; long dialogue scripts, UI mockup rounds and a separate DESIGN.md
  dropped). NOTICE carries the OpenDIADS + superpowers attribution. Gates
  green: skill-lint 51/0, agents check, gate-skills/rules/i18n, numbering,
  doc-refs, promises.
- Adoption closeout plan: expert panel (four lenses) found H1-H3 and M1-M3, all
  folded into the plan (WP6 depends on WP1; the config demo leg rides WP1; WP3
  public package defined; six-state file list named; doctor checks and platform
  scope written). Seven decision points were user-adjudicated one by one on
  2026-12-11, all A: umbrella ledger; CMake export + pkg-config; a new
  `modukit` bin; remove the update claim; hand-edit the nine six-state
  sentences; wrap a C library as the first proof; close the program at WP6.
  Re-panel (three lenses) found M1-M4 and L1-L5 (Python second proof missing,
  stale risk row, band-specific DoD, new risks, header/unknown notes), all
  folded into DRAFT v2; per-WP implementation detail remains.
- WP5 detail written (plan section 9): the nine repo-owned six-state places
  named file:line; README capability split mapped row by row (shipped vs
  partial vs roadmap); the update claim removed from README plus a design-only
  line in module 03; the gallery row fixed; gates, rollback and acceptance
  checklist listed. Plan is DRAFT v3; WP1-WP6 detail pending.
- WP1 detail written (plan section 10): K2 two-bundle harness first, then K1 wait
  semantics (Resolved, Wait/FailFast, verb-tail drain), K3 docs, K4 config
  landing plus a new config demo leg with a sabotage lever, K5 manifest
  defaults, K6 ledger flip. Boundaries: R5's prose half belongs to WP5 §9.1;
  H3 stays out and labelled; I1 forbids build-time content addressing. Gates,
  rollback and acceptance checklist listed. Plan is DRAFT v4.
- WP2 detail written (plan section 11): W1 pack core (never loads; fake-artifact
  test), W2 pack/install bin, W3 generated identity, W4 cmake/cargo adapters,
  W5 verify + layout/trust docs + m1 assertion, W6 cold-tree rehearsal. WP1 and
  WP2 share installer files, so WP1 runs first; script/exe bundles stay out;
  rollback and acceptance listed. Plan is DRAFT v5.
- WP2 re-panel (three lenses) found M1-M4/L1-L5: W2 must reuse the installer,
  W4's targets/negative fixtures unstated, the census leg cannot sit in the
  configure-only fast gate, W6's cold-tree order was wrong, verify's skip path
  had no test, and paths/counts were imprecise. All folded into DRAFT v6.
- WP3 detail written (plan section 12): public package defined (ModuKit::core /
  ::embed / ::cpp, install tree, Windows static rename), mechanics (lane
  artifact path, generated-header install, pkg-config, SameMinorVersion),
  out-of-tree consumer slices P1-P4, acceptance/rollback/risks. Plan is v7.
- WP4 detail written (plan section 13): CLI home settled (new crate
  `crates/modukit-cli`, bin `modukit`, embedded templates); per-band templates
  (C/C++ manifests come from the packer, Python/JS manifests carry absolute
  runners); doctor checks; a demo leg with a sabotage lever; slices Q1-Q6,
  rollback, acceptance and risks. Plan is v8.
- WP6 detail written (plan section 14): wrap an existing C library (candidate
  cJSON/utf8proc/miniz, license + pin in NOTICE), Python script second proof,
  two-bundle order proof (Resolved -> ACTIVE, manual start refused), tutorials
  07/08 + book/toc updates, and a clean-clone rehearsal script (evidence, not a
  gate). Per-WP detail is complete; final re-panel next. Plan is v9.
- Final panel (three lenses) found H1 (the Python/JS template runtime skins must
  be embedded in the CLI, or `new` fails outside the repo), M1-M3 (rs test
  fixtures excluded from packing, ConfigAdmin row ownership, new legs must
  update --list/CONSTRAINTS), and L1-L3; all folded into v10. The plan is
  promoted to PLAN OF RECORD (2026-12-11); execution starts at WP5, then WP1.
- WP5 EXECUTED (2026-12-11): the nine repo-owned six-state places changed to
  eight (tutorial 01, modules 00, features, architecture x2, lifecycle test,
  lifecycle.rs, lib.rs, stage1_demo); README capabilities split into "Shipped
  today" vs "Roadmap (not shipped)" with partial notes; `update` removed from
  the README lifecycle row and module 03 section 9 marked design-only. The
  acceptance grep prints nothing; gate-i18n, doc-refs, check-promises and
  numbering are green.

## 2026-11-25 - status offload III (onboarding volume + example sweep + unification rulings)

- Moved verbatim from status.md (budget pressure: 7732 bytes): the Repo Audit
  settled-rows paragraph covering 2026-11-23..11-25. Active remainders, Open
  Items, and the unification pointer stay condensed in status.md.
- 2026-11-23 settled (verbatim): MediaServo scan f589e8f4 + four adopt cards
  landed (leak gate leg 41, TMPDIR pins, shadcn trio, ignore locality);
  preset official hidden-base shape + territory move to build/presets;
  plugin-management-plan rev7 COMPLETE (A1-A6 all A; S1-S4 ALL LANDED -
  filter/find_services 25 verbs, Modified+filtered subscribe, ServiceTracker,
  version ranges, DM-lite on_down active, ConfigAdmin hot lane+persistence,
  modukit-host --ops read-only face; trigger-gated remainders in plan §8).
  module-status headers on all 11 non-index module pages (6683734).
- 2026-11-24 onboarding volume: plan rev5 (docs/onboarding-plan.md,
  43c008a..6916505; A1-A6 ALL RESOLVED, A1 B-expanded = full 3x2 host+plugin
  matrix C/C++/Py in v1; two panels folded in; E2 Route A rides the m1 leg;
  fenced-command automation trigger-gated). E1 LANDED (8d44c8b/8554794/
  fe43b64/cf362cc: counts, SKIP copy, platform note, demo router). E2 LANDED
  (6735296+8f9f976: C fixture band + C host demo riding m1; 3x2 matrix
  complete; stamp self-heal). E3 LANDED (0803b07: tutorials 01-04 + index,
  doc-refs tutorials round 5-red self-test, book Tutorials group). E4 LANDED
  (1906543: chapters 05-06 language bands, manifest sample, binding pointers).
  E5 LANDED (c286a52: README Quickstart, llms.txt lines, 00-overview routes,
  examples/README router). E6 LANDED (77306ab: features gallery wired into
  doc-refs/book/llms; ConfigAdmin no-leg marker). E7 LANDED (6ac53d2:
  rehearsal green - 13 legs + both levers, bootstrap idempotent, zero bites;
  plan rev6 EXECUTED).
- 2026-11-24/25 deepening + example sweep: deepening batch landed (6512776
  full C walk + cpp v2-door twin; 2a048f1+0fca942 rs scratch territory;
  c55f61f tutorial code narratives 03-06). Example-volume sweep adjudicated
  (c9f21d6, B1-B6 all A) and B1 LANDED (081c2e3 rs topic examples
  tracker/dm/config/ops on the merged demo-rs-examples leg; 6d66cb3 cpp t7
  composition + t8 walk + t3 subscribe-contract fix; ef9052f py/js [10b]
  consumer scenes); matrix archived docs/reference/framework-gap-matrix.md;
  B2-B6 doc closures landed (bd3e722: 02b eight-step + symbol anchors +
  not-yet block; 01 ops section).
- 2026-11-25 bundle-unification: D111 one-word ruling (the managed unit is
  bundle; plugin retires from user-facing vocabulary; two panels, sunk costs
  excluded). Plan rev1-rev4 (docs/bundle-unification-plan.md): A1-A6 all A
  (clean-break ABI, full structural renames, append-only history + bridge
  notes, bundles/<name>/ outputs, OSGi-style tagline, gate-i18n guard
  activated S5); rev4 panel-reviewed (S1 = the enumerated consumer closure
  with pre-flight dry-run; M1-M4 all A; new S2.5 owns .agents; survey
  corrected ~2900 hits/290 files). Warm self-heal landed (e8f3bb8:
  warm-lanes.sh). Session lessons PIT-44 filed (sunk-cost scoping).

## 2026-11-23 - status offload II (preset / territory / plan rows)

- Moved verbatim from status.md (budget pressure: 7913 bytes): the MediaServo
  scan row, scan follow-up row, preset-overhaul row, territory-move row, and
  plugin-management-plan row. Active remainders + parked consider cards stay
  condensed in status.md.
- 2026-11-23 MediaServo scan @ f589e8f4 (refinfo FAIL drift stands; 210-commit delta over the 9d22cba baseline): donor findings = mcp dual-list drift, /home/ literal in scripts/agents/mcp-servers.json, 3 naming outliers. Pattern cards 8: adopt = tracked-intersect-ignored leak gate, shadcn execution trio, smoke hardening trio (TMPDIR pin, dual-face env control, bootstrap assertions), localized .gitignore discipline; consider = STRUCTURE generator (P2, ship with the donor's Full#2 fixes), 2D collector script, fail-closed pure-function template, three-tier config ladder; hold = per-recipient roster trimming (no consumer). Ported-echo: donor landed aggregation batch-2 (dispatcher chain into scripts/agents/), 10+ agent test files, FOLDER hierarchy plan; abs-path gate / selftests runner / e2e naming unchanged. Dismissal log: "ModuKit has no leak gate" corrected - credential guard (b6ab6fb) is name-form complementary, the tracked-intersect-ignored check is still missing and stays the P1 adopt.
- 2026-11-23 scan follow-up (directed continuation, all four adopt cards landed same day): leak gate `scripts/check-leaks.sh` as check.sh leg 41 (injected self-test: planted force-add red, clean green); demo TMPDIR pins x5 into out/tmp-scratch (five legs re-PASS); shadcn execution trio + ignore-locality section appended to development-workflow.md. Consider cards stay parked in the table above for the next round.
- 2026-11-23 preset overhaul (maintainer ruling, supersedes the #47 slimming; same tree template): official hidden-base shape - `_base`/`_pixi`/`_system` + 2 routes x 3 types (`default`/`debug`/`release`/`system`/`system-debug`/`system-release`), one tree per preset, `RelWithDebInfo` fills the long-empty build-type vacuum; `MODUKIT_BUILD_CPP` option owns the C++ faces; pixi tasks and `.vscode` moved to `--preset` (the dead out/build IDE path died with it); gate tree renamed `stage4`->`demo`, script-private, out of the menu. A post-mv cache-path hiccup in demo-stage4-m1 self-healed on first reconfigure (retry PASS); full ci green after.
- 2026-11-23 territory move (maintainer ruling, third in the chain): CMake trees out/presets -> build/presets (family-verbatim with MediaServo), scratch/ctest logs follow, shared cargo cache -> build/cargo-target, /out/ rule retired. Two latent gaps surfaced cold and closed the same day: single-target demo builds leaned on warm .a artifacts (no ninja producer edge - the legs now warm the modukit-core-build mediator first; true-cold m1/m2 PASS observed), and runtime-created territory dirs (book/scratch) were quoted as doc pointers (unquoted now; cmake-smoke mkdirs its own scratch). ci all green after (ok=16 skip=2 fail=0).
- 2026-11-23 plugin-management-plan rev2 (docs/plugin-management-plan.md): 3-framework gap audit, A1-A6 all A, S1-S4 ready; update/D4/RSA trigger-gated.

## 2026-11-23 - status offload (settled audit rows)

- Moved verbatim from status.md (budget pressure: 7679 bytes): the
  2026-11-04 Quick row, 11-05 HIGH-cleanup row, 11-06 P2 #31-33 row,
  #31-LANDED row, EMBED-02 row, D65 re-check row, and the three completed
  Open Items (#34-37, #38-43, #44-47 executions). Active remainders stay
  in status.md.
- 2026-11-04 Quick: 36 gates green, 42 skills, 42 CodeBuddy skill links, 20 generated rules, book 75. Count drift fixed; `verify-codebuddy-host.py` 59 checks / 0 findings. Remaining LOW: codegraph 1.6.2 advisory, gate-mcp O5 WARN, CodeBuddy IDE restart visibility pending.
- 2026-11-05 HIGH cleanup (repo-audit trio closed): llms.txt joined the doc-refs scan set (136 candidates, planted dead link reddened); book-check wired as check.sh leg 5b (37 legs, tamper-red observed); thirteen ctest twins minted under label demo-twin - census asserts the names in the fast gate, `ctest -L demo-twin` runs them (sabotage-lever red + clean green observed); census regex widened for ctest's padded numbering.
- 2026-11-06 P2 adjudications #31-33 (walked one by one, A/A/A; #31 corrected to EXCLUDE remote_control_host_computer as a downstream donor, not upstream): donor-sync script to port with per-donor SHA evidence; gate tiering declined (the serial status quo IS the tiering); wire-changelog pairing declined (decisions.md is the changelog; an incident-triggered fallback leg recorded). ve-parity rev 17.
- 2026-11-06 #31 LANDED: `scripts/sync-refinfo.sh` (8 tracked donors, self-test clean-SYNC/dirty-FAIL/HELD observed, live run 7 SYNC / 1 FAIL / 4 HELD); pixi task `refinfo-sync`; repo-audit Relay section wired.
- 2026-11-06 EMBED-02 landed (doc-audit open item closed): the FFI panic wall is a traced SDD clause with its guard test in embed_codec (spec-trace 6 pairs aligned; clause-without-test RED observed mid-batch).
- 2026-11-06 D65 anchor re-check landed (last doc-audit open item): drift measured (:20 -> :18 at donor HEAD 2f88608), append-only note added to the Reference line per D71 precedent; documentation-and-adrs gained the Reference-anchor-drift section so the discipline is written down, not folklore.
- [x] MediaServo governance-face hearing #34-37 ruled 2026-11-09 (ve-parity-plan §2.7); gate-i18n self-test leg landed in check.sh same day (backlog P6 DONE); skip-credential / CHANGELOG / P-mode deferrals stay trigger-armed
- [x] MediaServo engineering-face hearing #38-43 ruled 2026-11-10 (ve-parity-plan §2.8, donor pinned 9d22cba) and executed same day (agents-engineering-plan B1-B6; backlog P12-P16 all DONE): scripts/agents/ aggregation complete (21 files), dispatcher tests in gate-agents (10), abs-path gate + selftests runner legs in check.sh (--list 40), IDE folder grouping machine-verified; e2e naming discarded
- [x] out/ layout hearing #44-47 ruled 2026-11-11 (ve-parity-plan §2.9) and executed same day (out-layout-plan S1-S4, backlog P17 DONE): 13 orphans purged + out/presets yard + scratch convention + preset slimming; two move regressions (twins race, neg-floor probe) caught by the full gate and fixed; cmake/ four-file structure and IDE grouping explicitly not touched

## 2026-11-11 - out/ layout hearing #44-47

- Maintainer-called cmake/target/preset review against `.refinfo/MediaServo`
  @ 9d22cba; diagnosis: cmake/ files clean (donor's eight include five
  non-goal faces), the mess is out/ (21 entries, 13 git-ignored debris) and
  the preset table (three axes, three zero-reference presets).
- Four rulings walked one by one: #44 purge 13 (zero-ref grep per entry),
  #45 out/presets/${presetName} yard with references retargeted, #46 light
  scratch/ prefix convention (no forced auto-clean - failure scenes are a
  feature), #47 drop release/debug/ci-strict (second grep incl. workflows:
  CI runs pixi run ci, never a preset). Explicitly not touched: cmake/
  four-file structure, IDE grouping (#42 landed), PolyOrch shim.

## 2026-11-10 - MediaServo engineering-face hearing #38-43

- repo-audit 2C pass over `.refinfo/MediaServo` @ 9d22cba (agent governance /
  cmake targets / scripts+CLI; elegance-only lens per maintainer), then a
  six-item adjudication walk: #38 leaf aggregation B (batch one = 14 leaf
  scripts into scripts/agents/, batch two waits on the main-chain test),
  #39 test_agents_cli B, #40 check-no-abs-paths B (variant transplant around
  OUR threat: /home/ + /Users/ literals under win-64), #41 selftests runner
  leg B (measurement killed the "wire a few" middle), #42 CMake IDE grouping
  A (full port incl. IDE_ROOT prefix; PolyOrch FOLDER channel was already
  ours to consume), #43 e2e naming C (our demo-{track}-{name} already wins).
- Two premise corrections during the walk: the agent-layer py tests were NOT
  missing (mcp-links carries 8 behavior tests since B1) and PolyOrch already
  ships the FOLDER channel end to end (ModuKit consumed zero of it).
- EXECUTION (agents-engineering-plan B1-B6, all six batches same day, backed
  by the panel-reviewed plan): selftests runner leg, dispatcher behavior
  tests, both aggregation stages, the abs-path hygiene gate, and the IDE
  grouping switch. Gate count 38 -> 40; unittest face 8 -> 10;
  scripts/agents/ holds 21 files; File API shows 39 foldered targets.
  Lessons: backlog edits never drift the digest (pointer rows only);
  .codebuddy snapshots need symlinks=True; join-segment path literals evade
  slash-pattern sed - grep for BOTH shapes; gates that name forbidden
  literals belong in their own allowlist.

## 2026-11-09 - MediaServo governance-face hearing #34-37

- Whole-surface `.refinfo/MediaServo` analysis (agent governance / MCP / skills /
  memory / rules / scripts / pixi / CLI / CMake / IDE adapters), then a
  one-by-one adjudication walk: #34 skip-credential B (trigger-armed), #35
  self-test coverage B (risk-based; gate-i18n first, backlog P6), #36 CHANGELOG
  C (armed at first release, #33-consistent), #37 P-mode dual-context C (armed
  at first embedding; the child-citation half was already ours, D67).
- Premise corrections caught during the walk: digest windows (D47) and child
  citations (D67) were already in-tree and left the roster; the plan change log
  gained the missing revision 17 line alongside revision 18.

## 2026-11-05 - audit fixes, #27-30 landing, lesson batch, hook escalation

- Full doc-audit (single-thread sequential track, adjudication-walkthrough): 17
  findings (3 HIGH / 10 MEDIUM / 4 LOW), all fixed per option A, 0 won't-fix.
- External-practice-scan adjudications #27-30 LANDED: derived commit-shape
  baseline (`--self-test`), line-level `c1:allow` markers replace the skills
  skip, `lsp-code-analysis` skill added (43 skills), team modes converged into
  `expert-panel-review`; gate-mcp routing-lock fix with regression test.
- Lesson batch: PIT-37 minted (pre-commit covers agents-layer gates only; a
  gate-docs red shipped in the #28 first commit, amended same session);
  PIT-12 strike 4.
- Pre-commit escalation: the check-doc-refs leg runs inside the hook after
  agents check; C0 proofs clean-green / planted-dead-ref-red; coverage edge
  (five instruction-scope files, backtick paths) recorded in PIT-37.
- Status offload (size check at 7959/8000 bytes): ten Repo Audit rows moved
  verbatim below; `status.md` keeps only the 11-04 Quick row and an
  active-remainder summary line.

Offloaded rows (verbatim from `status.md`, 2026-11-05):

- 2026-11-04 Full doc-audit: README/AGENTS/architecture/VE-plan synced for wave-3 D110, plugin-door D107 acceptance, B8 completion, and adjudications #1-#26.
- 2026-11-05 External practice scan (MediaServo + remote_control_host_computer): P1 candidates = english-only script+allowlist, lsp impact skill, upstream-derivation fix in commit-shape leg, expert-panel team-mode convergence; P2 = refinfo sync script, gate tiering, wire-changelog pairing; rejected = Gerrit Change-Id, second skills-targets file, Chinese working ledgers. Adjudicated A/A/A/A as plan #27-30 (ve-parity rev 16); implementation not started.
- 2026-11-04 repo-audit Full (quick-runs 1, escalated): 10 domains / 24 deep checks; 36 gates green on isolated rerun, but the first run was RED and its log was discarded, so a flaky leg is unproven. HIGH: `gate-mcp.py:127` UnboundLocalError on routing-lock failure (red proof observed); `SECURITY.md:24` claims an advisories gate absent from `deny.toml`; `AGENTS.md` STRUCTURE tree omits bindings/py and bindings/js; `llms.txt` is generated with no owner; TRIGGERS matrix lacks reverse coverage; book-check is called by no gate; 10/13 demos have no ctest twin.
- 2026-11-04 repo-audit Full external/practice: no egress, all 4 web lanes skipped, all external claims memory-grade/unpinned, all install candidates REJECT by Sanity Gate; 11 pattern cards, P1 adopt = tiered QA ladder, skip census plus per-gate evidence retention, docs/modules status header, `.gitattributes` fence, Cargo.lock freshness, typos/credential-filename gates. Next scan re-checks the HIGH list first; quick-run counter resets to 0.
- 2026-11-05 doc-audit full (adjudication-walkthrough, user-adjudicated one by one): 17 findings (3 HIGH / 10 MEDIUM / 4 LOW; two merged into one row), all 17 fixed per option A, 0 won't-fix; 14 files touched, agents sync run, ci all green after. Open: FFI panic SDD clause, D65 Reference inside decisions.md stays append-only (the check-doc-refs link blind spot closed same day).
- 2026-11-05 batch #27-30 LANDED: derived commit-shape baseline with `--self-test`; line-level `c1:allow` markers replace the skills directory skip (red proofs observed); `lsp-code-analysis` added (43 skills); team modes converged into `expert-panel-review`.
- 2026-11-05 fix: gate-mcp.py routing-lock UnboundLocalError (repo-audit HIGH) - counter init moved before the lock loop; C0 fail-path reproof is a clean RED exit 1 with no traceback; regression test added to scripts/tests/test_agent_config.py (8 tests OK); gate-agents and pixi-run gate-mcp green.
- 2026-11-05 lesson batch: PIT-37 minted (pre-commit covers agents-layer gates only; a gate-docs red shipped in the #28 first commit, amended same session); PIT-12 strike 4 (terminator plus trailing `; cmd` on one line).
- 2026-11-05 link pass: doc-refs gained a markdown-link extractor (PIT-37 syntax edge closed); self-test backtick-red/link-red/clean-green; 119 candidates 0 dead.
- 2026-11-05 flaky re-check: warm x2 all green, ctest-stage4 9/9 each, logs kept (out/flaky-run1/2.log); the 11-04 discarded-log flaky is unreproduced; PIT-32 cold-window trait stands.

## 2026-11-04 - status offload (host-plan counts, audit detail, completed items)

- Moved the pre-offload completed `Open Items` list out of `status.md`. Current
  status now keeps only active open threads and pointers.
- Current host facts at offload: VE-parity B8 COMPLETE; `agent-host-parity-plan`
  revision 9; live counts 42 skills, 20 CodeBuddy rules, 42 CodeBuddy skill links,
  75 book chapters; 36-leg `pixi run ci` green (123.10 s).
- The 2026-11-04 Quick repo-audit detail, including fixed MEDIUM count drift and
  `verify-codebuddy-host.py` 59 checks / 0 findings, is preserved here.

Moved verbatim from `status.md` (completed history):

- D108 ACCEPTED/CLOSED 2026-11-03 as D110: batches 0-2 landed; acceptance battery,
  verdict sheet, frozen surface, and coverage are green; residuals trigger-gated
- PolyOrch submodule live since M1; pin chain 3cbc155..f8f85db (seven standalone
  bumps), policy = follow dev-modukit tip; C2 bless cycles: first 2026-10-16,
  second 2026-10-23 (dev-into-main at f8f85db)
- Stage-2 COMPLETE 2026-10-18: M1-M5 + freeze hearing (D82-D88); v1 STABLE per
  D87, v2 PLANNED, dictionary 19 names, hint() paid, coverage debt calendared
  (D84); Stage-3 scoping opens on maintainer word; push decision open
- Stage-3 COMPLETE 2026-10-19: K1-K7 (D89), freeze hearing (D82-D88), debt paid +
  hook lifted (D90), lanes closed, acceptance D91; UI tier stays demoted per K2;
  push decision remains maintainer-owned
- Stage-4 volume ACCEPTED 2026-10-21 (D95): M1-M3 + coverage boundary run + §12
  applied + wave-2 door landed; push tail + K7 remain maintainer calls
- Wave-2 v2 bus: HEARING (D96 six-by-A) + N1 door + N2 crossing both LANDED
  2026-10-21 (five demo legs, wall transparent in the start window): docs/stage-5-plan.md
- Clock lanes LANDED (T1+T2 2026-10-22, D99); debug-reader face LANDED + check.sh
  leg + core debt cleared (D97/D98). PYTHON VOLUME ACCEPTED 2026-10-23 (D101;
  boundary green via pinned recipe). JS VOLUME LANDED 2026-10-23 ACCEPTED
  (D102/D103; eleven-leg green; js region bin-like-exempt, proofs node-side).
  Benchmark volume ACCEPTED (D105); plugin-door volume ACCEPTED (D107). Live-attach armed.
- rules/common dangling-refs family CLOSED 2026-10-19 (M3S-1 sweep; doc-liveness
  leg in check.sh; unmounted pool kept per G10)
- Cargo workspace landed 2026-10-15 (M2; kernel filled from M3 on)
- License decided — MIT OR Apache-2.0 dual (D1, 2026-10-09); texts at repo root;
  workspace metadata = Stage-1 trigger
- doc-audit re-scoped to ModuKit canon (commit 2aa7663); first full run
  2026-10-10: 18 findings, all user-adjudicated
- PORT_NOW bundle FULLY retired 2026-10-19 (seed + D-record + doc-liveness all in gates)
- Benchmark volume ACCEPTED (D105) after a fresh boundary green + same-day
  doc-audit sweep.

## 2026-10-30 - status Phase offload (B2 housekeeping)

- The Phase paragraph below was moved verbatim from status.md to keep it under
  the 8,000-byte cap. status.md now carries a summary pointing here.

> Design baseline whitepaper v1.0 (2026-10-09). Architecture adjudicated through 2026-10-29: D1-D109 (D53 reserved) in `docs/architecture.md` + `docs/modules/00-11`, all walked one by one; queue EMPTY, remainder trigger-gated. **STAGE-1 COMPLETE 2026-10-16**: M1-M8 + M8.5 lanes + M8.6 shelves all landed (shelves per rulings F+B) - evidence per-milestone in `docs/stage-1-plan.md`. C2 + PIN POLICY live in conventions.md (pin `f8f85db`; IDE pixi-cmake via .vscode, PIT-7). **STAGE-2 ACCEPTED AND CLOSED 2026-10-18**; **STAGE-3 ACCEPTED 2026-10-19 (D91)**: plan `docs/stage-2-plan.md` (Momus OKAY; kickoff A1-A7 -> D74-D81; M1-M5 landed incl. wire dial, vendor-shm, modukit-host, dual demo); freeze hearing 8 rulings -> D82-D88: **v1 surfaces STABLE (D87)**, v2 verbs PLANNED (D82); amendment policy live (D83). **STAGE-3 CLOSED 2026-10-19 (D91)**; **STAGE-4 INFRA volume: C/C++ bindings M1+M2 CLOSED 2026-10-20, ruled in as D93; volume ACCEPTED AND CLOSED 2026-10-21 (D95)** — plan `docs/stage-4-plan.md`; wave-2 OPENED 2026-10-21 (D94, rulings A/A/A): **M3 door LANDED same day** (fidelity now gated); §12 APPLIED at D95. Wave-2 since: v2 bus LANDED (D96 N1+N2) + debug-reader face LANDED (D97) + closeout LANDED (D98) + CLOCK HEARING DRAWN (D99 six rulings; T1 door + T2 crossing LANDED 2026-10-22) + PYTHON VOLUME ACCEPTED (D100/D101; boundary all >= 80) + JS VOLUME ACCEPTED (D102/D103) + BENCHMARK VOLUME ACCEPTED (D104/D105; debts plan §7) + PLUGIN-DOOR VOLUME ACCEPTED (D107) + WAVE-3 PARENT-PUSH HEARING DRAWN (D108 2026-10-27: five-A; plan next) + VE-PARITY PLAN DRAWN (D109 2026-10-29: 16 adjudications; B0-B8). Kernel v0 parked.

## 2026-10-27 - parent-push hearing drawn (D108, five-A)

- Five adjudications walked one by one: bus-level publish hook (single
  doorway), bell-only pump + TIMER_V2 delivery gate retired (D99 R5-A
  delivery clause superseded; cap keeps DIAL; wire untouched), non-blocking
  shed-and-count, publish's own qos code, HOST PUSH on legs 12+13 with
  MODUKIT_HOST_PUSH_OFF single-point lever + three unit tests.
- Fact base verified against the tree: in-process and host publishes fill
  proxy Receiver queues with no drain (the gap is wider than "host only").

## 2026-10-27 - lesson-review sweep (plugin-door volume tail)

- PIT-32 (fdpass dead-lane cold-window flake family, first capture worked)
  + edit-safety #30 (capture-first discipline) + C3 catch tally 9. Momus OKAY
  row landed; D107 trail fully closed.

## 2026-10-27 - plugin door batch 3: node leg thirteen, wire volume closed

- Batch 3 (node door): bindings/js/plugin_runtime.mjs - hand-written ESM twin
  of the python skin (node 22 stdlib only: net.Socket({fd:0}) full duplex,
  Buffer framing with BigInt u64, all 11 kinds, child-pushed REGISTER,
  DIAL -> DUE(-2) clean refusal, EOF = cooperative exit 0, no console.log).
- Fixtures test-plugins/js/js_echo.mjs (echo/caps/seen + one bus topic,
  MODUKIT_JS_SEED) + js_liar.mjs (status=-1, stays ACTIVE) - behaviorally
  identical twins of the py fixtures so the leg assertions mirror line-for-line.
- Leg thirteen scripts/demo-wave2-plugin-js.sh: the python leg's five-stage
  mirror (RUNNER banner -> conformance 14 goldens + 2 hostile through the ESM
  codecs -> lifecycle FIDELITY/BUS ROUNDTRIP/DIAL -27/STOP/liar/NEXT ECHO ->
  /proc orphan census -> inline sabotage lever DEMO_PLUGIN_JS_SABOTAGE=1
  red-proved). Orchestrator battery: leg green, external lever red with zero
  PASS lines, node --check x3 clean, python leg re-run green, py lever re-red.
- Ledger E table: all 32 skin cells flipped armed->generated (both columns,
  prose updated to past tense); no bindings/js ignore rule existed so no
  .gitignore change (check-ignore proven invisible=trackable). TWELVE->THIRTEEN
  prose sweep: README legs sentence + gallery row, AGENTS x3 (structure line,
  brace list, command header), status verification row, stage-5 lane row,
  check.sh header + new leg block. Plan §6 rows recorded with planted-red notes.
- ctest-stage4 capture hardening (from batch 2) carried: --output-on-failure +
  LastTest archive on reds.

## 2026-10-23 - plugin door batches 0-2: exemption, ledger+goldens, python leg
- Batch 0 (A1): the install door exempts runner-bearing non-.so entries from the
  dlopen probe (envelope + grammar stay; identity defers to the spawn-time HELLO
  strict cross-check); proc_wire gains ack_payload; script_door.rs carries the
  script-install / tampered-member / HELLO-lie planted reds.
- Batch 1: contracts/modukit_wire.h (11 kinds, 3 FWD ops, 2 HELLO cap bits, the
  EXTENSIBILITY posture) + contracts/golden/wire-v1 (14 frames + index) + the
  wire-parity fast leg + the capability-ledger E-table (16 rows).
- Batch 2 (python door): bindings/py/plugin_runtime.py - hand-written, 3.8 floor,
  stdlib, all 11 kinds; REGISTER pushed BEFORE the START ack (the runner's
  choreography in code wins over the plan's inverted prose); fixtures py_echo
  (echo/caps/seen + bus topic org.modukit.demo.wire-echo, start-window
  seed/self-echo roundtrip - the embed face has NO bus verbs on the sup rung, so
  the driver seeds through the spawn env) and py_liar (typed -1 twice, stays
  ACTIVE); leg twelve scripts/demo-wave2-plugin-py.sh (conformance 14+2 before
  any launch, FIDELITY + BUS ROUNDTRIP + DIAL clean refusal -27 + liar -25 +
  cooperative STOP, /proc census, DEMO_PLUGIN_PY_SABOTAGE=1 red-proved inline
  every green run); gitignore carve-out bindings/py/* + !plugin_runtime.py,
  proven both ways by check-ignore; the wall is transparent in the START window
  only (stage-5-plan section 3 law, honored not hidden).
- status.md valve: the "M1-M8.6 milestone gates" verification row retired here
  (its evidence lives in docs/stage-1-plan.md's evidence rows).

## 2026-10-23 - clock T2 to benchmark volume, one sweep (doc-audit H1 backfill)
- Clock T2 crossing LANDED 2026-10-22 (bell demo crosses the wall; the T1 door
  commit is also 10-22 - dates unified at today's doc-audit, sub-ruling a).
- PYTHON volume: hearing D100 (A,A,A,A) -> plan -> M0-M2 -> closeout -> ACCEPTED
  D101; coverage-boundary.sh minted as the single-source metric (awk false-green +
  guardrail red both observed); pins: boundary all >= 80 with the pinned recipe.
- JS volume: hearing D102 (A,A,A,A; napi probe GREEN day one) -> M1 bridge+facade
  (tenth leg) -> M2 sup rung + tri-language fidelity (eleventh leg) -> ACCEPTED
  D103 with the js region ruled bin-like metric-EXEMPT (row prints, vote skipped).
- BENCHMARK volume (D104): MediaServo three-analyst survey -> hearing E/B/B/A walked
  one by one -> plan Momus OKAY + three caliber calls A/A/A -> batch 1 THE WALL
  (CTEST-keyword ctest minting, supplier-private reads retired, census leg upgraded)
  -> batch 2 (version floor 0.7.1, four --self-test reconcilers, lane-table gate,
  working clippy deny, rustfmt/toolchain pins; PIT-30 warm-cache false-green minted)
  -> batch 3 (RUNNER-origin census, thin bootstrap wrappers both platforms,
  CMakePresets, deny.toml licenses+bans leg; PIT-31 minted and CORRECTED same day -
  the "vanishing edits" were the js leg legitimately re-emitting a DO-NOT-EDIT file;
  root cure at the emitter template, edit-safety #29).
- Acceptance QA (maintainer): test-plugins rs/cpp shelf asymmetry found -> ruled A ->
  rs fixture band landed (members/deps/lane fields/docs follow; census 9 byte-held).
- Full doc-audit (5 dims, 4-member team): 45 raw -> 26 merged -> swept in today's
  commits; sub-rulings: git-date authority, bat hooks added, C1 +bindings/ with the
  plant-and-observe red, whitepaper §2.3/§8 by D83 tail-adds.
- VOLUME ACCEPTED (D105) same day: fresh coverage-boundary green at the acceptance
  edge (codegen 86.44 / core 84.41 / transport 88.29; js printed, vote skipped).


> Full chronological History log, moved out of `status.md` on 2026-10-14 (the per-turn-loaded file must stay small). Append NEW entries at the TOP of this file; status.md keeps only a pointer. Live state lives in status.md Phase/Open Items.

- 2026-10-23 (PYTHON volume ACCEPTED, D101): the wave-2 door D93 left armed as "cheapest broad-audience consumer" closed in one day-cycle - hearing four rulings A/A/A/A (D100, walked one by one, plain-language redrew twice and lessoned PIT-26 recurrence 4), plan grilled twice (blockers: my own wrong enum-count/scene-range/over-length subject), M0-M2 delegated with two worker-signal failures (abort + unreadable transcript -> tree-audit takeover, PIT-29) - floor generated from the frozen header, step-0 protobuf fork measured RED and taken honestly, nine-leg gate green, byte-fidelity pinned to the cpp constant. The acceptance leg itself exposed and fixed two false-green mechanisms: the fresh coverage-boundary.sh awk-port empty-table PASS (guard added, synthetic red observed) and a missing -r in a C1 probe caught before commit. Transport 79.11 -> 88.29 by honest branch tests (no floor touch), sentinels EINTR-hardened cfg(test)-only. C2's second bless cycle landed mid-volume (dev-into-main, pin f8f85db). Remaining armed: live-attach depth, JS dual-face; push + K7 still maintainer-owned.

- 2026-10-21 (debug-reader door D97 + lesson batch 5): the wave-2 debug-reader door walked one-by-one (A,A,A,A,B: priority-only round / smallest-door criterion / debug reader selected / reader-only boundary / one runtime bin), the plan doc (docs/wave-2-debug-reader-plan.md) cleared Momus review OKAY pre-implementation, and the MINIMAL FACE LANDED same day: `modukit-debug-reader` bin + 4 integration tests incl the sabotage red path, zero ABI/wire/contract change (three commits b8f9150 / d74a582 / a42eccb; full check.sh green before them; ahead 6 at landing time). D97 minted, gate widened red->green the standard ritual. Lesson batch 5: PIT-25 (a malformed range replace with an `end` anchor but no `pos` SHIPS A SUCCESS VERDICT while inserting and leaving the consumed region alive - three damaged files this session) + edit-safety rule 28 (verify BOTH directions after every removal). Self-correction on record: the session's own stage-5 armed-list edit carried the regen nit as live while stage-4 §6 had closed it - the contradiction was found by this review and fixed in the same batch.

- 2026-10-21 (wave-2 N2 LANDED, the crossing): 51m58s one shot - the wall went transparent per D96 with EXACTLY two talkers (MSG_FORWARD 10 / MSG_DELIVER 11; sub/unsub ride FORWARD op codes) and the HELLO capability as an optional u32 LE tail (WIRE_VERSION stays 1; the proto ledger got the ruled Hello message at next-free tag 5 - the lane resolved the brief's wording collision by landing BOTH the wire mechanism and the ledger record, disclosed as assumption 1, not a silent pick). One-bus-one-fan-out held structurally: parent fan-out reuses the SAME in-process path (self-echo, retained snapshot on first interest per child x topic, no double-land); child shadow queues reuse host_v2 grammar verbatim (-11/-14/-19/-26, need-report, drops). Frozen discipline kept AGAIN: proc_wire 166/0, executor_proc 64/0, host_v2 60/0, bus 48/0, supervisor 8/0 - zero deletions, orchestrator numstat-audited file by file (the two mechanical caps:0 test lines included); runner main.rs +38/-7 pre-declared non-frozen. Orchestrator re-measured: 239/51 redirected, five demo legs green incl the new demo-stage5-n2 whose sabotage RED was seen in the lead's own eyes, ctest 9/9 fresh tree, zero strays. Honest limit NAMED (plan section 3): mailbox authority = the start window (01 section 3 rule 2 inherited), so post-start bus APIs and live child-to-child overlap are a future agenda the moment a consumer needs them - fan-out already serves all interested children and is parent-side unit-pinned. Deviation on record: the lane ran full check.sh once at start (proto smoke) against instructions - harmless, disclosed. Wave-2 board: door + crossing CLOSED; armed: timer hearing / Python / debug CLI / JS fold / regen nit.

- 2026-10-21 (wave-2 N1 LANDED, the v2 door): lane bg_203ada1f, 24m27s, one shot - HostAbiV2 as the second credential per D96: abi.rs gained 111 lines and ZERO deletions, kernel.rs 14/0, executor.rs 39/0, plugin.h 52/0 - the v1 prefix is byte-identical by construction (size/user/register_service first, four mailbox slots after), the orchestrator's frozen audit deleted-line-counted it to zero and re-ran every gate: 231/50 tests redirected, check.sh all green, all four v1 demo legs PASS, liar-major-99 still parks FAILED. The door negotiates by declared major inside the frozen BundleAbiV1 descriptor (descriptor unchanged - ruling 2's second table is host-side only); the C++ face arrived via a new codegen pluginface emitter (header-parsed Host view, bus forwarders behind a size-guard) - golden by banner recipe, regen idempotent. Four reds planted on the way (v2 trio rename, version pin, ledger row, the fixture's own -105 slip caught by its own suite before landing). Honest assumption recorded: emit/cabi proto skeletons have no host-table surface, so the Rust wrapper landed as abi.rs safe methods - the generated face is the C++ shade. N2 (the crossing: two wire talkers + HELLO capability proto + child shadow queue + dual-suite) stays NOT OPEN on go order.

- 2026-10-21 (v2 bus hearing HELD, D96): the door D82 left as direction got its signatures drawn six-by-A on maintainer word - scope split honest (pub/sub+wire this hearing, timer its own named agenda), HostAbiV2 as a SECOND credential so v1 stays byte-identical forever (D83's own sentence executed verbatim, no reinterpretation precedent), two new talkers on the existing pipe with a HELLO capability field (WIRE_VERSION stays 1 - the K7 public claim holds), mailbox grammar mirrored from the host face (zero reverse function pointers; doorbell demoted to D63 sugar), and a TRANSPARENT wall (self-echo, retained snapshot, per-box drops) verified by one assertion suite run wall-in and wall-out (dual_placement grammar). Record lives in docs/stage-5-plan.md (seeded today, now the hearing's own file); lanes N1 door / N2 crossing spec'd NOT open. Walk note for the ledger: the plain-speech correction needed a second application (PIT-21 recurrence addendum) - item 2 got re-presented human-first; register now defaults plain from item one. Four mints today (D93-D96 family: D93/D94/D95/D96) - the gate widening red->green ritual held every time.

- 2026-10-21 (Stage-4 volume ACCEPTED, D95): four-point DoD closed the volume same-day it grew its last door - (1) goals evidenced (M1/M2 external gate review dispositioned + M3 re-measured by the orchestrator: 226/47 redirected, fresh ctest 9/9, FIDELITY + BOTH sabotage hooks red-proved by lead's own eyes); (2) freeze audit: whole-volume diff touches zero D87-frozen files - the volume is 100% tail-add shape; (3) coverage boundary run (the debt D79 owns at every acceptance): line metric core 82.39 / transport 80.78 / codegen 85.14 - the 80-line held with the embed family honestly inside the denominator (core's honest drift from 85.8 is new surface, not hidden regression); (4) docs closed via the APPLIED §7 amendment: §12 items 4/5 re-scoped and renumbered (banner retired to record), README roadmap/dev-status synced (Stage 4 box ticked, Stage 5 = WebRTC with the ecosystem fold-in noted), 00-overview §4 items 6/7 carry the numbering qualifier, K7 draft's §12 ref moved, plan header §12-N citations rewritten, JS dual-face row landed in §6. D94/D95 index rows + D1-D95 claims synced everywhere; status re-unloaded (7737) before growing. Wave-2 §6 armed, NOT open: Python / v2 verb hearing / debug CLI / regen-tool nit - each needs its own maintainer word. Push and K7 remain the maintainer's two physical actions; acceptance does not gate them (stage-3 precedent kept).

- 2026-10-21 (gate escalations landed): the two classes this session burned on got their machines - (1) check.sh gained the ctest-stage4 leg: incremental rebuild of the dedicated tree THEN full ctest, so a warm stale tree can no longer fabricate a false 9/9 (PIT-17's CRITICAL); first-red planted properly (probe binary chmod 000 -> leg FAIL + gate RED + exit 1; restore -> green) - and its FIRST plant was itself a lesson: sabotaging the wrong artifact (before the rebuild step existed to me) looked green and had to be re-verified at the test-definition level. (2) conventions C3 got its machine version: scripts/hooks/commit-msg installed via core.hooksPath (bootstrap.sh line added); two bad messages blocked (93-char subject / non-bullet body), good message green, and the landing commits themselves dogfood it. Self-dug during the probe cleanup: reset --hard HEAD~1 wiped an uncommitted check.sh edit (redo round; bullet added to edit-safety Git Recovery - probe commits get MIXED resets).

- 2026-10-21 (Stage-4 M3 LANDED, the service-call door): wave-2 opened and its first candidate closed the SAME DAY on maintainer word - three rulings walked A/A/A in plain speech (PIT-21 landing earned by that register): door-only scope, one verb modukit_sup_service_call mirroring the dl face contract (embed.h 23->24, D83 tail-add, ABI major stays 1), fidelity stage inside the existing m2 demo (no new script, no new leg per W3). The mechanism is the reuse the ruling demanded: acquire::<ProxyService> on the supervisor kernel's registry - the same parent-side door dual_placement proves on the rs side, no second dispatch path. The FIDELITY stanza makes a real design point: the parent now WAITS the fidelity marker before the kill, which is what makes post-READY words observable at all - and the first thing it observed was a lie: the M2 demo's dial-REFUSAL assertion sat on a never-observed dead branch (old parent killed at READY before those lines; runner boots Step), corrected in-place to the typed-turn truth (PIT-22 minted from the finding). DEMO_STAGE4_M3_SABOTAGE planted red once (evidence kept at /tmp/m3-sabotage-red.log; the M2 hook re-verified red beside it); orchestrator re-measured everything: 226 tests / 47 suites from redirected file, fresh-tree ctest 9/9, check.sh all green (24-verb parity, ledger 24/40, doc-refs 59/0), zero strays. Lane note on record: regen-golden.sh never passes --embed_header (pre-existing gap, registered in plan section 6). Commits: code + ledger pair, ahead grew with them (push stays maintainer word).

- 2026-10-20 (Stage-4 M2 CLOSED, exe rung): the C++ stack now supervises children - seven sup_* verbs tail-added to HostEmbedV1 over a second ambient Supervisor (two rungs, two registries, wall asserted from both faces), and host_sup_demo proves ORPHAN-PROOF under a C++-authored host (SIGKILL -> runner self-reap census; sabotage red observed with the survivor pid named). M2a ran inline after the delegation channel died twice more (session-abort signature; provider deaths total 7 today). Three first-contact landmines of the second language family, all root-caused with socketpair repros and temp probes (each fixed at the shared source, not patched around): RTLD_NODELETE on the dlopen door (probe-drop + reload re-ran C++ static initializers -> protobuf descriptor-pool SIGABRT), to_snake wire naming single-sourced into the cpp emitter (it said "Echo" where cabi+runner said "echo"), and the runner self-check guard de-shrined (empty-probe + pass-on-Ok: byte-equality echo was the raw-bytes twin's law pretending to be universal; typed replies are legitimately non-empty; fidelity belongs to the parent-side proxy round-trip - CORRECTED by the gate review: that sentence overclaimed; the rs family IS gated there (dual_placement) but cpp x exe has NO byte-fidelity gate (no service-call door on the sup face) - recorded as plan §6 candidate). The same review caught the first "ctest 9/9" measured on a stale build tree (fresh = 8/9: the wire sweep had missed probe.cc "Echo" - now fixed, second-pass sweep single-sourced the rust skeleton too); post-fix fresh ctest is 9/9 measured clean. Ledger/parity/goldens moved with the tail-add as designed. 225 tests, check.sh green; all pushed 2026-10-20.

- 2026-10-19 (Stage-4 M1 CLOSED, same-process rung): six-lane build-out in one day despite five provider channel deaths (librarian plan-trace-only x2, rps x3) - all absorbed by the PIT-14 rule (verdict from tree + own gates; session-resume retries; zero work lost). Landed: probe (protoc C++ + fdset byte-equal) -> embed.h/plugin.h contract originals + three-way parity legs -> C++ emitters both faces (goldens) -> cpp fixtures + bindings/cpp Visia-grammar shelf + live two-arm probe -> HostEmbedV1 Rust impl (16 verbs, process-global kernel, catch_unwind at every FFI edge, codec split) -> host_demo full v1 word list + demo-stage4-m1 gate leg (sabotage RED observed) -> capability ledger + gate. Cargo.toml first structural change (crate-type staticlib - C ABI exit reaching a C++ exe; judged in-policy, recorded in commit+plan). History-repair catch of the day: TWO older entries had swallowed headers (replace-without-anchor-rejoin, 2026-10-19 write-back batch) - the assert verified the anchor existed, never that it came back; fixed + entry-continuity grep added to the habit. Gaps on record: registry acquire-by-id absent, bus size-probe pending-pop, single global kernel. ctest 8/8, 219 tests, check.sh all green, 8 unpushed commits.
- 2026-10-19 (M3S-6 holdings lane): the last "adjudicated but unlanded" pair on the books - stage-2 §9 frictions 1-2 - landed on maintainer sanction. Manifest::dl_internal (D83 tail-add; equivalence test pins field-for-field match to a minimal TOML parse) + DlopenExecutor::probe_self_report/SelfReport (guards MOVED verbatim into shared open_validated - load keeps kind-check+box; runner's placeholder-manifest throwaway at the probe site deleted; install-site manifest deliberately untouched because team/version differ from dl_internal scope). Deliberately NOT done: double-dlopen elimination (hearing-grade shape surgery), bundle.rs probe re-plumb, test-helper conversions (TOML witnesses stay). Agent 9m run + full orchestrator re-verify: 198 tests (45 suites), clippy -D clean, fmt clean, both demo gates PASS, files all under cap. Commits a77b712 + 2ff7c97. Second agent-delivery truncation this box (cut mid-work-stream at the return channel) - tree truth + own gates decided, not the report.

- 2026-10-19 (D92 / static-placement brainstorm): maintainer brainstorm on build-time plugins (no artifact shelf, everything linked at build) -> prior-art survey -> six adjudications walked one by one, all ruled (see D92). Evidence honesty: two librarian background runs died model-side (planning trace only, zero tool calls); box has no egress (curl + webfetch both dead) - survey landed with confidence tiers, local .refinfo/CppMicroServices pinned three claims to primary (static_bundles.rst "no API differences"; Bundle.cpp:148 Uninstall has no static special case; BundlePrivate.cpp:727 manifest parsed at runtime from embedded resource). Roadmap gained item 6 (candidate, not a stage); numbering gate widened to D1-D92 with observed red/green before minting. Zero code touched; the 5 pending commits and the K7 note remain maintainer calls.

- 2026-10-16 (M8.6): demo shelf - maintainer's second layout finding; stage1_demo moved from modukit-core's pocket into workspace member examples/ (package modukit-examples; rs band per VisiaEngine grammar; lane retargeted to FOLDER examples/rs, C1 scan scope gained examples/, repo_root depth fixed; first-red captured on the old path; graph 7 edges + ctest 6/6 unchanged).

- 2026-10-16 (PIT-7 / CMP0174): maintainer's VSCode configure explosion traced to PolyOrch's six un-guarded cmake_policy(SET CMP0174) calls (policy born in cmake 3.31; the declared 3.25 embed floor was a lie no suite exercised) + ambient-tool drift (IDE ran /usr/bin/cmake 3.30 while every scripted gate used pixi's 4.4). Fixed on dev-modukit, control-proven: 4.4 suite identical 74/5/29 (5 fails pre-existing at tip on this env), 3.30 improves 27/56 -> 35/48; maintainer push + main-merge + pin bump pending per C2. Host: .vscode/settings.json pins IDE to the pixi cmake + out/build (its .gitignore whitelist fixed: dir-exclusion vs /*-exclusion); user repro command now configures AND builds green on 3.30.7. PIT-7 recorded; edit-safety annotated (fragment-replace trap hit this session's own status.md twice).

- 2026-10-16 (M8.5): lane wiring landed - D66 fulfilled after the maintainer's zero-target finding; W0 shelf split (first-red: cross-shelf relative paths broke), W1 pixi translation live (configure prints route+cargo), W2-W4 five crate lanes + example lane + 6 ctest bridges on the graph; codemodel proves the 5 FOLDER shelves exactly (aggregate FOLDER-less per T-H10); run button inherits shell cargo (mise-shim red documented, ctest immune via CARGO injection); file-API query lands next-configure (noted); ctest 6/6 + clean-cycle green; drifts logged: codegen = 2 handles, plugins/ still grammar-only.

- 2026-10-16 (M8 + Stage-1 close): acceptance landed - end-to-end demo as a real gate (public APIs only, full chain from cdylib build to negatives incl. tampered-refuses-pre-root + ABI-mismatch FAILED with D27 record), falsifiability proven via fake-cargo probe; coverage 78.6% vs 60% D50 soft gate MET through a dedicated pixi cov env (own solve-group; cargo-llvm-cov from conda-forge, no cargo-install, workspace deps untouched); §10 In-list mapped 1:1, GAP-1 (named dual-placement contract suite) ruled satisfied-by-structure - exe half ships with Stage-2's ProcessExecutor; STAGE-1 COMPLETE: M1-M8 all landed on master, 108 tests, first-red evidence per milestone.

- 2026-10-16 (M7): bundle install protocol landed - hand-written SHA-256 (NIST vectors caught a real K[26] constant typo), D28 staging->verify-all-hashes->inode-dedupe(444)->atomic-rename, strict D7 cross-check via the untouched DlopenExecutor (missing self-report = fail), shared reverse-DNS grammar (publish hot path free), fdset-equality seam keeping dump() frozen; 108 tests, 6 first-reds; ambiguities into the plan row (integrity codes ride CONTRACT_VIOLATION until a D51 hearing; provides-summary cross-check waits for a descriptor that carries one; zip = D28 CLI trigger).

- 2026-10-15/16 (stage-1 build-out M2-M6 + governance): C2 corrected per maintainer (ModuKit lands on master; branch discipline = PolyOrch upstream dev-modukit -> main -> test; PIN POLICY later same day: gitlink follows dev-modukit tip, kept fresh - three bumps landed a246861/a620933 as first exercises, ff-only, dirty=0). C3 commit-shape rule adopted (subject <=60, ' - ' body bullets <=100; negative proof bit even the rule's own first attempt - missing blank line + wrapped bullets caught by its own gate; 24-commit local history reworded via filter-branch msg-filter with tree-hash-identical proof + zero-MISS dry run). M5 landed (topic bus D10 with kernel-owned QoS + drop-oldest ring receivers; std-only modukit-transport D11/D14: Dummy/Socketpair contract suite, memfd shim, PoolStub EPOCH_EXPIRED two-stage views; vendor-lock test; 60->88 with M6). M6 landed (clock/events/logger/edge-ledger/counters/introspect-trio/testhost; timers POST never call; testhost step-clock zero-sleeps; acceptance RED-fixture = bad plugin FAILED + zero ModuleLoaded; 8 floors-of-evidence first-reds x6; 8 ambiguities adjudicated in plan row - ledger=projection not call-table, fdset-equality rides M7/M8). fast-model family balance deaths again at audit-team time (fallback chain recovered). check.sh ran RED once mid-flight while M6 agent worked the tree (PIT-14 near-miss: orchestrator ran full gates over a half-written tree - rule going forward: agent in flight = C1/skill-lint class only, full gates at acceptance).

- 2026-10-15 (audit): doc-audit FULL round 3 (team mode, 4 premium members + lead inline dimension-5; clean closure). Merged findings 0 CRIT / 3 HIGH / 5 MED / 8 LOW, all user-approved as batch, fixed in 5 thematic commits (fac3d1c..c6af6b2). Headlines: card-11 dead link (lead self-inflicted, repaired + table integrity re-probed), doc-audit SKILL's own stale scope/claims (00-10, superpowers floats, gate.sh-only scripts, 4-member example), register strikes (A6 -> D63, §5 fork -> D25, metadata-first -> D63 were still listed pending across status/backlog/00-overview), index fold-in IDs D63-D73 across modules rows, dated audit notes on profile-snapshot drift (iceoryx2 'unadjudicated fork', accessbase gate.sh open-item), PIT-11 provenance qualification, check.sh wrapper-intent comment, D53 tombstone correction, D69 on-host/off-host qualifier (the 'ANY placement vs D15 tail-arm' wording collision found by decision-validator). F16 (probe 'empty set' wording) verified NO LIVE TARGET - the line had already left status.md; naive re-run legitimately returns modukit-dj (whitepaper:55 name-collision warning, initial commit, git log -S proved). Gates green before AND after (check.sh all green, skill-lint 12/0/0, C1, numbering, size). Tree clean, local ahead 14, unpushed.
- 2026-10-15 (adjudication): two walkthrough batches, 7 items, user-adjudicated one by one. PolyOrch batch (votes A/A/A/A, D64-D67): immediate-policy adoption as build-orchestration layer (physical gitlink submodule on maintainer call), mise/pixi environment split (mirrors D57 deploy-side), full-shape VisiaEngine root assembly (five-part, embed floor 3.25, zero-intrusion keeps crates pure Cargo), gitlink-single-authority pinning + naming-grammar adoption + two-surface FFI refusal; profile docs/reference/polyorch.md written (measured root 5b5ad89 + consumer wiring 3cbc155). Media-server base batch (votes A/A''/C/C/C/C/B, D68-D73): control-plane P1 posture (industry 7:1 against frames crossing plugin ABIs; Janus/OBS costed counter-examples), frame clause D69 promoted from modules/01 rules 3/7 + 07 §3 (pool+descriptor channel only; GStreamer refcounted-handle shape absorbed as pool handles, raw-pointer arguments refused), node factories ride plugin contracts with ephemeral work-unit registration (registry refusal line stands), parallel_ok coexistence stays inert with doorbell wording, capability-vocab audit passed (device entrances ride resources{} + soft words, iron rule intact), integration posture parallel-not-wired (intent declared, library-first direction when kernel API stabilizes); doctrine card docs/modules/11-media-server-base.md (thin, pointers only). fast-model family balance deaths x3 chains recovered via fallback + one Aborted; VisiaEngine build/codegen sub-questions answered inline in sandbox.
- 2026-10-14 (later): maintainer approved fix batches + stale-task cleanup. H1: this History block moved verbatim from status.md (47924 -> 4144 bytes, 51 bullets; new size-discipline check added to status Verification, red 47924 / green 4144 both observed). H2: rust rules fmt contradiction fixed in BOTH coding-style + hooks (per-file rustfmt --edition 2024; workspace cargo fmt forbidden per edit-safety #12). Phantoms: ecosystem-scan items 7/8/14/15 re-scoped (SKILL.md registry via skill-lint + status/backlog pointer sync replace the nonexistent AGENTS SKILL DIRECTORY + context-engineering routing refs); doc-audit D1-D61 hardcount replaced by live probe command. Plus skill-router phantom section re-scoped during residual-pointer scan (context-engineering routing table absent in this repo; passive matching happens via skill frontmatter + SKILL.md registry). LOW: edit-safety #10 duplicate Blocking line removed; content-auditor's git-workflow.md dead-link finding DISPROVED at verification (file absent repo-wide) and dropped - finding-level false positive, honest note per verification-before-claims. Plugins: opencode.json now ponytail@5.2.0, oh-my-openagent@5.1.33, superpowers pinned @v7.0.0 (tag existence verified via refs API); context-mode left at 1.0.169 (1.19.0 figure unverified for this package line). All pending restart = backlog R. P1: vendored ECC rust-patterns (13500 B) + rust-testing (11798 B) via SHA-pinned raw fetch @b92f181b3b74, byte-verified frontmatter + CJK-clean; registered in SKILL.md (10 -> 12 skills); See-skill rust pointer now live; ECC repo-trust flagged star-growth anomalous but files gate-passed. Residual (trigger-gated, not applied): rule-pack runnable-command real execution (needs crates/), per-turn instruction budget ~10-15k tokens (Stage-1 review), jscpd + addyosmani cherry-picks (Stage-1), eval harness (Stage-2), S2 global apiKey rotation (user-side).
- 2026-10-14: ecosystem-scan FULL rerun (team mode: 4 premium members + lead synthesis; backlog P5 closed; closure sweep clean, force:true needed post-approvals - PIT-3 tail). Installed system: NO BLOCK, 4 WARN - (S2 top) user-global ~/.config/opencode/opencode.jsonc carries plaintext apiKey mode 0664 + http no-TLS gateway (machine-level, repo clean; fix = env-interpolation + chmod 600 + rotate, user action); codegraph installer .sh curl-pipe-sh at main + .bat irm-iex (binary pinned v1.6.2, installer ref floating); arxiv MCP uvx unpinned; superpowers floating git-ref measured moved 6.4.2 -> 7.0.0 silently under us. External: Rust FFI/C-ABI skill gap RE-CONFIRMED unfilled (ours to write); affaan-m/ECC finally reachable and profiled (278.8k stars MIT active; rust-patterns + rust-testing top live vendor candidates; star-growth flagged anomalous); addyosmani/agent-skills (106.4k MIT) x3 cherry-picks = Stage-1 trigger; jscpd (0 deps) = Stage-1 check.sh addition; skill-behavior-eval 3-source convergence = Stage-2 rewrite-to-adapt; boltffi = watch lane (fits D63 emitter-template framing); no MCPs for zenoh/iceoryx2/Foxglove/ROS (DIY confirmed); doc-audit-tools dead niche. Lead ran the 6-item gate inline (auditor idle through 2 delivered nudges - mailbox wake unreliable): all 5 candidate bodies fetched clean, zero danger patterns, frontmatter OK. Local HIGH x2: status.md History = 91% of file (~10.4k tokens/turn) violating its own size-discipline header - archive proposed; rust coding-style ALWAYS-cargo-fmt line contradicts edit-safety #12 (latent until Stage-1). MED: plugin updates available (ponytail 5.2.0, omo 5.1.33, context-mode plugin 1.19.0), doc-audit SKILL hardcount D1-D61 stale (fix = dynamic probe), ecosystem-scan items 7/15 reference nonexistent routing tables (PolyOrch-era phantoms), rule-pack checks non-runnable (vacuous without crates/), per-turn instruction budget ~10-15k tokens. LOW: git-workflow dead link x1, duplicate-passage clusters x4, edit-safety #10 duplicated line. No fixes applied - maintainer adjudication pending (execution gate).

- 2026-10-13 (continued 3): queue-zero brainstorm closed (two adjudications walked one by one, votes C / B; second re-walked after maintainer challenge): D62 fallback semantics = error-carrying stub (ServiceRef stays callable while dep absent, every call returns D27 SERVICE_UNAVAILABLE record, never blocks never fabricates; stale-cache and default-mapping demoted to consumer-side patterns per D46 routes-not-interprets + D16 honest-absence family; absence counted in D21 so degradation alarms; required+fallback still fails boot resolve; closes the 02 open item, corrects 03 'serves stale' line); D63 bindings three-tier doctrine (A6 ratified REFINED after the iceoryx2 usability challenge - generated floor with hand-written substitutes forbidden, ergonomics fixed only in emitter templates, thin per-language sugar allowed above the floor under floor-only/semantics-free/fixture-tested rules; per-language lag becomes 'sugar arrives late' never 'floor lies'; plus metadata-first ratified - .proto truth, C ABI generated projection, D13 direction made explicit, uniffi polarity challenge closed). Architecture §11 queue line rewritten (4 settled items removed, 2 remainder named trigger-gated); modules/04 gained section 6 + polarity note line; 00-overview section 4 items 4/5 marked ratified. Repo-profile evidence underpinning the re-walk: iceoryx2.md:71,82,83,106 (cbindgen floor, ffi-macros tames the footgun, python/cxx lag, cxx = sugar above floor). High-water D63, fresh D64 probe.

- 2026-10-13 (continued 2): doc-audit FULL round 2 (team mode, 4 members, five dimensions; 20 findings merged from 7+7+7+6 with dedup: 1 CRIT / 2 HIGH / 4 MED / 13 LOW / 1 INFO; all maintainer-adjudicated one by one, batch fix): F1 CRIT D50 phantom realized at last - scripts/check.sh created (five checks, skip-when-absent) + staged-coverage law across testing/code-review/development-workflow/rules-README + gate.sh->check.sh citations in edit-safety + inline secret grep; D50 record rescoped honestly (M7 family partially retired - ~/.claude and See-skill subfamilies stay open; the failed 10-12 batch commit had swallowed the artifacts, audit F1 restored only records). F2 HIGH high-water rot CURED BY REMOVAL (maintainer vote): README/AGENTS x4/modules-00/ref-README/reference-00 counts de-numeralized per the AGENTS git-line precedent 'volatile counts deliberately not recorded'; status.md Phase/Open Items keep accurate D1-D61 counts. F3 D55 index row added + D53 RESERVED footnote under architecture section 11. F4-F7 MED: 05 section 8 deploy row gains [net] listen + [ros2] fields, section 9 bridge-reads-table clause; modules-00 rows 05/07/09/10 synced (D51 misattribution fixed, D56-D61 landings listed); reference roster counts de-numeralized; edit-safety port-provenance header added (14 PolyOrch-era PIT citations registered as pointers to the reference checkout, audience line fixed PolyOrch->ModuKit). F8-F19 LOW batch: anchors retargeted (D52 to section 11 row; D16/D17 06 section 3->4 after D42 renumber), 05 6.6 recipe clause (D58 landing point), architecture date + four section-13 subjects, DeepSeek row Celix copy-paste cells removed x2, stale C9/C4-C6 citations in lesson-memory/edit-safety/think-before-act/lesson-review, pitfalls 'no entries' line + path prefix, conventions seed line rescoped, status History reordered (D55 line back to chronology) + D53/D54 line added, maintainer-calls line reads 'among others'. F20 INFO no-action (audesys frozen tense, profile-freeze convention). Gates after fix: check.sh all green, numbering D1-D61 clean, contiguity OK, dead links 0, C1 OK. Registry: SKILL.md doc-audit description untouched (skill-lint sync holds).

- 2026-10-13 (continued): Foxglove interop brainstorm closed (four rulings walked one by one, votes A / A / A / C, plus two no-contest boundaries, single record D61 - four faces of one bridge): (a) recording unchanged - D16 recorder ours over the neutral mcap crate, foxglove-sdk never enters the recording path, our three-part self-describing header cannot be carried by the SDK log format, Studio stays consumer-never-producer (industry: ros2 bag record/Autoware/gstreamer all keep own recorders over open containers); (b) live plane - foxglove-ws bridge plugin embeds the foxglove-sdk (MIT Rust) WebSocket server, app connects unchanged ws://host:port with all stock panels lit, shape pre-fabricated by D11/D35 (manifest-gated net-listen + export allowlist, copy boundary, ring audit), chained zenoh-ros2dds->foxglove-bridge rejected (double DDS tax + ROS-only + resurrects D25 worldview tax; SDK server IS the mainstream non-ROS path per Foxglove docs); (c) writeback - publish/service-call/parameters cross as ordinary clients through existing gates (D10+D26 / D4+D9 / D37 four-gate), no debug exemption (D44 no-second-channel), undeclared bridge = read-only by construction (ROS2/K8s/DB-GUI industry consensus: tools hold identities, writes go through the front door); (d) mapping - per-bridge type-mapping tables per D11 verbatim, dictionary-pack promotion (modukit-types-foxglove, D45 form) pinned at second bridge/ecosystem before the third copy (OTel extract-after-duplication sequence), central pack now rejected as YAGNI (D52 freeze would apply); (e) sdk residence (no-contest) - foxglove-sdk only inside bridge plugins, never the host link domain (D60 mirrored; host-side WS server would bypass D26 net-listen = audit blindness); (f) upload (no-contest) - Foxlet/Data Platform are site-side deployments (data-exfiltration = ops decision, Grafana/Loki never-self-built law), recorded mcap is an ordinary file outside D30's window. External facts fetched same day: Foxglove docs (components table, SDK stream+log, Foxglove WebSocket = custom-stack path, feature matrix publish/service/parameters); github fetches timed out (network), docs-site over reports. modules/07 bridge entry, 09 upload line, 10 consumer row, architecture 8 + index synced. High-water D61, fresh D62 probe.

- 2026-10-13: ROS 2 interop brainstorm closed (six adjudications walked one by one, votes A / A+C-dual-track / A / C / A / A; sixth = archive shape): D56 net-listen grammar extension (port ranges + multicast joins for DDS discovery 7400-7600 / 239.255.0.1, no new word, vocabulary stays 13; Docker -p ranges / K8s endPort cross-check; coarse per-middleware words rejected as audit porridge + floodgate); D57 pixi/conda environments (D55 class four -> vendor/, pixi.lock = the pin satisfying D33 by construction; activation = static injection default - single prefix makes it feasible - plus env_mode=activate-script opt-in escape, wrapper in the plugin process, ring-audited; host NEVER executes bundle-borne shell, permanent exclusion with container-boundary isomorphism); D58 build recipe delegation (modukit.toml [build] recipe strings, ecosystem knowledge lives in D23 templates, the framework executes strings it does not understand); D59 ROS site settings (deploy-TOML [ros2]: ROS_DOMAIN_ID/RMW_IMPLEMENTATION/ROS_LOCALHOST_ONLY = site facts, host_id logic applied to the network domain, one host one domain host-guaranteed, bundles carry no runtime values); D60 lifecycle note + discipline (stop_timeout 3s recommended rclcpp override - suggestion not mechanism, D34 untouched; ROS knowledge lives in templates/recipes/declarations, host middleware-illiterate by construction). External facts fetched same day: RoboStack linux/macos/windows distro matrix (Jazzy/Kilted/Lyrical), pixi-pack env/+activate.sh relocation without conda at target, rmw_zenoh Tier-1 packages + router-gossip discovery (multicast off by default). modules/05 gained 9 (+2.2 grammar note), 07 interop cross-ref, architecture 8 + index synced. High-water D60, fresh D61 probe. Librarian subagent died 3x (account balance); recovered via direct fetch (files over reports).

- 2026-10-12 (continued 14): build/packaging brainstorm closed (D55, direct vote): build endpoint = deploy-ready bundle (`modukit build` split from D23 wagon as first-class: detect builder -> compile -> assemble standard layout -> $ORIGIN RPATH -> dependency collection -> content-addressed dedup >1MB into .modukit/objects + hardlinks -> hash manifest -> installs via D28); dependency privatization four classes (private in / OS whitelist / per-bundle lib/ with RPATH / vendor/ venv-node_modules), no version ranges; framework = packager never builder; setup.bash env-chaining deliberately absent. High-water D55, fresh D56 probe.

- 2026-10-12 (continued 13+): Node/Web integration brainstorm closed (D54, vote C: net-listen/net-connect/workdir capability words - D26 vocabulary 10->13, napi-rs clarified binding-not-embedding, workdir boundary fixed/uninstall removes; commits b1d79a1/2dad023) + D53 RESERVED tombstone (audit-F1 numbering gap closed mechanically). High-water D54, fresh D55 probe.

- 2026-10-12 (continued 13): doc-audit FULL (team mode, five dimensions; findings 10, merged from 5 auditors + lead verification; all maintainer-adjudicated item by item): F1 CRIT five-topic phantom re-filed as D48-D52 (votes had happened; batch commit had failed; records restored verbatim + D42->api attribution fixed to D52 + status history line corrected); F2 stale high-water counts synced (AGENTS x3, README D2-D5 line, status Phase/Open Items -> D1-D52); F3 doc-audit skill re-scope block rewritten (architecture/modules DO exist; memory enumeration refreshed); F4 D41 entry vendor-leftover lines rewritten to port wording; F5 = F1 attribution fix; F6 modules/03 duplicate section 6 renumbered (Update path -> 9); F7 Celix index rows repaired (README 4th cell + 00-overview 5-column fill); F8 Open Items P2-P5 line synced with backlog truth; F9 backlog Pending table blockquote moved above header; F10 minor batch (conventions trailing line, README roadmap pointer, 07 table cell, 08 count, last-pushed-hash marker). Gates: skill-lint 10/0/0, C1 OK fail-closed, dead links 0, D-contiguity D1-D52, verification row raised to D1-D52/flag D53+. three named items (adjudications 48-50, votes C/C/C): D45 companion type packs (modukit-types-vision/motion as plain proto packages, opt-in, kernel never embeds - dictionary not grammar), D46 job-progress discipline (one latest-value topic per JobToken in org.modukit.job.*, kernel routes not interprets), D47 failover pairs (hot standby free today via D4 ranking, cold standby named trigger-gated from stock parts, general condition-startup DSL rejected per D38). modules 02/03 + architecture/index synced. High-water D47, fresh D48 probe. (D44, direct vote B): runtime control panel as ledger-native service (start/stop/restart/reap - hand-cranked twins of D3/D34 automations; pause-publish storm-triggered; gates D37 identity + D26 org.modukit.control + D35 ring audit; no second control channel); monitor ladder (year-1 `modukit status` + ctl, TUI `modukit watch` ratatui at the D32 bell, web bays at D39); monitors are pure readers of existing ledgers (dl n/a shown honestly); monitor obeys host lifecycle (oxmgr lesson inverted). modules/03 gained section 8, 10 §4 ladder; architecture/index synced. High-water D44, fresh D45 probe. (D42/D43, votes C/C): point-tags = topic usage discipline (TagEnvelope in modukit-api, voluntary, uniform rendering; run-value downlinks = publishes through D26/D37; config vs run-values two lanes never merge; deadbands publisher-side; central TagServer rejected), observation = D39 bays + `modukit history get` CLI tool over mcap (no resident history in host), tag breakpoints = debugger domain (D17), interlocks = watchdog plugins not rule engines (D38), single-tag trace first step + full chains trigger-gated. modules/06 gained section 3 (renumbered), architecture/index synced; verification-line regex rewritten whole-line (third occurrence of the [x-9][0-9] range-includes-high-water bug class). High-water D43, fresh D44 probe. (five-topic menu walked one by one, votes C/C/C/C/C: protocol-docs automation, recording storage tiers, CI/test gates + scripts/check.sh, kernel error-code dictionary, SDK three-crate layout - BATCH COMMIT FAILED, records lost; re-filed same day as D48-D52 per audit ruling, phantom D41-D45 numbers in this line corrected; the DSL bridge PORT correction of that batch did land as the real D41). High-water D41, fresh D42 probe. (D40): platform extension points = pre-registered platform service interfaces (host as ordinary consumer, no second channel; side-effect deps as services; key-value blackboard rejected); STOPPING drain semantics (refuse new / finish old / stop_timeout bound - Java/gRPC/K8s/Rust converged answer); start-approval hook named trigger-gated; manifest team label (audit/accounting aggregation, NO permission semantics); org-level platform mode never self-built. OSGi verdict recorded: lacks are deliberate rejections or filed triggers; supersets (placements/tiers/contracts/determinism) are what OSGi cannot do. modules 02/03/05 + architecture/index synced. High-water D40, fresh D41 probe. (D39): unified seven-section blueprint (plugins/communication/services/debugging/logs/audit/settings) designed as the D37 hearing exhibit - IDE skeleton + cockpit bays, shell Svelte 5, bays separate-page, three-protocol data law (introspect/EventStream/ConfigService), multi-host switcher, trigger ladder (D32 bell / remote-debugging / ops team / Loki / compliance export); zero year-1 work. modules/05 §6.5; architecture/index synced. High-water D39, fresh D40 probe. landed (docs/reference/) and study adoptions (D38): config dump layer-annotated, id-addressed overlay patches, structured validation errors, minimal as named profile, settings-UI into cfg-web hearing, generated config catalogs (D23 candidate); cautionary: config never mounts code. High-water D38, fresh D39 probe. - configuration management (D37): layout (runtime/deploy/overlay tree, precedence, directory-as-instance-boundary), effect atomic unit = startup of what it describes (no file watching), multi-version rules (missing->default/stale->warn/type->fail, migration = author's), hot-lane ConfigService design (set gates + atomic snapshot swap + async overlay write-back, file stays single truth), thin RBAC (bridge-declared identity, role-x-prefix, no accounts, ABAC trigger-gated, ~200 lines self-build no framework), web admin stance (read = D32 tabs, write = files+git only, full admin = standalone hearing; AccessBase: no submodule/no hosted plugin/audit-format adopted/external-authority mode = future candidate), stack (Svelte 5 forms, Monaco+react-flow IDE cabin, Grafana/Loki never self-built, separate-page coexistence, React collapse allowed). modules/05 gained 6.1-6.4; architecture/00-overview synced. High-water D37, fresh D38 probe. - host identity and boundaries (D36): deploy-level host_id (default hostname, carrier-collision warning forcing explicit ids), contract names untouched (D9/D13), cross-host addressing = host_id/name door-plate composition, resolution local-first + cross-host explicit; ROS-style runtime renaming rejected (contract softness counter-example; DDS Domain/K8s namespace/systemd @-instances = mainstream identity-in-deploy-config confirmation); communication boundaries = name discipline zero machinery (component prefixes, unqualified fleet-wide names, app-prefix clusters), deliberate violation = malice handled by D26/D2 gates. modules 02/05/06 + architecture + index synced. High-water D36, fresh D37 probe. - boundary terms (D35): gate/audit split (checks at own gates, decisions on the ring, callback into lower tier passes its gate; unified policy engine rejected), ModuKit has no gateway (cross-world = bridge plugins, external entry = bridge plugins, central policy = more bridges never kernel), cluster identity (per-machine sovereignty, carrier-transparent cross-machine calls, fleet orchestration belongs to the orchestrator via manifest + idempotent install; no logical multi-machine host). modules 01/02/07 + architecture + index synced. High-water D35, fresh D36 probe. - lifecycle audit closures (D34): stop_timeout (default 2s; expiry per placement: exe SIGKILL / wasm cancel / dl mark-and-move-on); host lifecycle in three statements (boot DAG cold start / graceful shutdown reverse order + budgets + total cap + unclean exit code / self-healing = OS with exit-code vocabulary + crash testament); plus seven patches: capability freeze at install, duplicate-id rejection, reverse-order shutdown explicit, rate limits year-1 observe-only (storm trigger), same-machine multi-host via zenoh loopback, service-level access control named (multi-vendor trigger), hot-update state handover explicitly undefined (cold-state D8). modules 02/03/05/06/07 + architecture + index synced. High-water D34, fresh D35 probe. - language strategy (D33): three layers with one dividing line (who authors the artifact): handwritten languages on their own engines in exe-runners (Lua/JS/TS/Py, no ordering, skeleton at second runner, TS = dev-time only); graph/generated languages all lower to the bridged AUDESYS hal-ir VM (five IEC frontends measured, scan cycle = D20 step clock, VM Rust so wasm-tier eligible - the only DSL path into untrusted); blueprints = generalized FBD frontends on the same IR (script downgrade = editor export option); never self-built engines/VMs/LabVIEW scheduler. Opened from the polyglot brainstorm; corrected twice in discussion (AUDESYS asset discovery, maintainer authorship-line challenge). - dependency graph tool (D32): three views over the D18 ledgers (declared/observed/diff, diff default), year-1 minimal analyzer bin, full subcommand on the Stage-2 CLI wagon; live animated view trigger-gated (plugins > 20 or second team) with fixed bell-day shape (browser page as ordinary EventStream client, Foxglove probe first, cytoscape.js single-file fallback, never framework-embedded/wasm/hand-rolled layout). modules/10 §6 amended, architecture/00-overview synced. Opened from the rqt_graph brainstorm. - resource tree (D31): directory-as-route (`resources/` tree IS the route table, single window prefix, no .qrc alias layer), verification checklist in the manifest `[resources]` section (same D7 envelope, tool-fillable via toml_edit-preserving scan; separate .idx and central-directory-as-index rejected), manifest format = TOML (INI/JSON/YAML rejected with deployment-floor rationale). modules/05 §5 + §8 amended; high-water D31, fresh D32 probe with regex fixed to D(3[1-9]|[4-9][0-9]|[0-9]{3,}). - resources (D30): bundle members (D28) with manifest declaration + D7 cross-check; ResourceService window for exe/wasm/untrusted/archive readers, fd fast lane for trusted in-process dl only (exe excluded: isolation semantics + irrevocable fds + D22 accounting bypass); wasm-pack resource containers evaluated and rejected (four taxes, zero industry adoption); compression = packaging-CLI parameter (same trigger as archive format); pool behind the window gate = implementation note on measured latency. modules/05 gained section 5 (6-8 renumbered), architecture/00-overview synced. High-water D30, fresh D31 probe. Opened from the resource-file brainstorm; i18n fallback chains and scoped exe fd passes left as triggers. - configuration (D29): schema in the plugin's own .proto, values in deploy-TOML verified by the D7 cross-check, change = restart by default (D8); `config_live` declared keys opt into change events, hot-lane spec trigger-gated on first such plugin; full OSGi Config Admin push-everything and blank-defer rejected. modules/05 gained section 5 (section 6 renumbered to 7), 06 noted reserved system names, architecture/00-overview synced. High-water D29, fresh D30 probe. Opened from the OSGi/CTK/CppMS brainstorm; lazy activation + version ranges left trigger-gated, system-event naming note folded into 06. — bundle distribution (D28): logical install unit + staging/cross-check/atomic-rename protocol, directory and archive both accepted on one pipeline, verification ladder (hash now / signature at untrusted trigger / repository at OTA trigger) each with an owner; archive format and rollback explicitly deferred with owners. modules/05 §4 rewritten + architecture/index synced. High-water D28, fresh D30 probe. The adjudication queue is now EMPTY — remainder are trigger-gated, not discussion-gated.

- 2026-10-10 (continued 23): twenty-third adjudication — error model (D27): two code spaces (kernel enum in runtime.proto, first ledger-native vocabulary; author-owned service enums under sentinel rule), one shared record {code,domain,source,message,kv,hint}; hints feed D3/D6 policies, codes become D21 count dimensions; string-only, universal-table and gRPC-codex options rejected. modules 04/08 + architecture/index synced. High-water D27, fresh D29 probe. Queue left: bundle distribution only.

- 2026-10-10 (continued 22): twenty-second adjudication — capability vocabulary (D26): org.modukit.* hard-checked initial 8 words each mapped to an adjudicated mechanism, list lives in the ledger; com.vendor.* soft self-registration consumed by export/quota/trust policies; autodetection and closed-list rejected. modules/05 §3 + architecture/index synced. High-water D26, fresh D28 probe.

- 2026-10-10 (continued 21): post-DX-walk pool question walked (21 + house-rule 21.5) — D25: iceoryx2 as first Stage-2 pool backend with exact-pinned stable tag and three fallback triggers; self-built ring demoted to trigger-gated option; slots-house-porters-only rule ratified (worldview vendors bridge-only, FastDDS included); vendor vocabulary quarantined in the adapter. modules/07 + reference §2 sheet + architecture/index synced. High-water D25, fresh D27 probe. Rulings renumbered: remaining queue = capability vocabulary, error model, bundle distribution.

- 2026-10-10 (continued 20): twentieth adjudication closed the DX walk — testhost (D24): public test-support face = in-process host + dummy transport + step clock + fold-checker + fixture feed, three-piece surface discipline, true-process e2e stays Stage-2. modules 08/10 + architecture/index synced. High-water D24, fresh D26 probe. DX theme (adjudications 14-20) closed: 7 decisions D18-D24.

- 2026-10-10 (continued 19): nineteenth adjudication — scaffolding (D23): example/bad fixtures gain template standing (changes = compatibility-weighted doc acts; CI keeps them fresh), modukit new generator = Stage-2 CLI subcommand, ledger-driven, dialect-forbidden; B-before-C order rule recorded. modules/08 §9 + architecture/index synced. High-water D23, fresh D25 probe.

- 2026-10-10 (continued 18): eighteenth adjudication — resource books (D22): exe-only supervisor sampling + wait4 accounting, Snapshot fields + ResourceTick events, dl = n/a by design, cgroup/rlimit enforcement to P2 trigger, eBPF attribution rejected. modules 10 + architecture/index synced. High-water D22, fresh D24 probe.

- 2026-10-10 (continued 17): seventeenth adjudication — gate counters (D21): edge latency accumulators + topic rate/high-water as atomic adds at the D13/D18 doorways; reads via Snapshot + CountersTick ring events; in-kernel quantiles and direct OTel adoption rejected (P2 subscriber lane). modules 02/09/10 + architecture/index synced. High-water D21, fresh D23 probe.

- 2026-10-10 (continued 16): sixteenth adjudication — unified clock + timers-as-jobs (D20): now()/timer(deadline->JobToken) across real|sim|step; kernel timers ride it; replay gains dial authority; hot paths use capture_ts; LD_PRELOAD-hijack and test-mock-clock rejected. modules 02/03/09 + architecture/index synced. High-water D20, fresh D22 probe.

- 2026-10-10 (continued 15): fifteenth adjudication — logger (D19): kernel Logger service + LogEvent on the shared monotonic ring; sinks = subscribers; OTLP demoted to future subscriber (P2); B-vs-C dissection recorded (async smuggling / no plugin C ABI / no bus-seq). modules 09/10 (+ D18 numbering-order slip fixed) + architecture/index synced. High-water D19, fresh D21 probe.

- 2026-10-10 (continued 14): DX gap walk opened (items 14-20 proposed from the tooling matrix). Fourteenth adjudication — edge ledger + analysis (D18): live (caller,service,method) counts recorded at the generated stub doorway + declared ledger => callers/uses/impact/orphans/diff as pure walks; undeclared use warn-by-default, reject as policy knob (B chosen over B+); tracing deferred to counters/OTel. modules 02/05/10 + architecture/index synced. High-water D18, fresh D20 probe.

- 2026-10-10 (continued 13): final adjudication of the communication arc — D17 observability & debugging: introspect trio as read-only services + ModuleLoaded event (year 1), churn/replay/ledger-equality acceptance tests, DAP via off-the-shelf adapters for native dl/exe (scripts at Stage-5 via runner hook), Foxglove Studio as D16 adoption target, tool constitution (no bespoke protocol, no nested UI framework, no back doors). New modules/10; 09/architecture/index synced. High-water D17, fresh D19 probe. Walkthrough totals: 16 decisions D2-D17, theme closed.

- 2026-10-10 (continued 12): twelfth adjudication — recording & replay (D16): recorder = ordinary export-gated subscriber (deep kernel probe rejected), three-part self-describing header (fdset+manifest+ABI stamps), gap-stats-as-honest-absence, dual-encoding archive/quality separation (MediaServo lesson), replay via virtual publisher (content deterministic, timing not; realtime|burst|step clocks; burst feeds contract suite), mcap-first container w/ own-format fallback; new modules/09; 06/architecture/index synced. High-water D16, fresh D18 probe.

- 2026-10-10 (continued 11): walkthrough finale landed — D15 cargo oneof (local-ticket / off-host-tail arms, bridge ticket-to-tail, three-sheet definition law, pixels never in .proto) + docs/modules/08-end-to-end-walkthrough.md (151-line video-frame worked example); modules 04/05/07 + architecture §11/§13 + index synced. High-water D15, fresh D17 probe.

- 2026-10-10 (continued 10): round-15 consolidation adopted — D14 descriptor access protocol + carrier-transparent API charter (self-sufficient slot/epoch/layout tokens, attach-once UDS transfer, typed liveness with EPOCH_EXPIRED, two-stage meta/data retrieval, carrier=deployment-not-type). modules 07 gained §3-§4 (renumbered ≤§7), 04 view row + fuse rule, 05 carrier note, architecture §10/§11 + index synced. High-water D14, fresh D16 probe.

- 2026-10-10 (continued 9): maintainer challenged the authoring direction (diagram review) — D13 adopted: hand-written .proto is the single contract door; protoc plugin emits Rust skeleton/C ABI/fdset (exporter risk retired; fdset becomes protoc-native; whitepaper §3.2 literal via same-source C generation). D12’s multi-entry door clause revised; modules 04/05/06 + architecture synced; high-water D13, fresh D15 probe.

- 2026-10-10 (continued 8): Arrow Flight profiled to docs/reference/arrow-flight.md (104 lines) from same-day arrow-rs checkout (dfef34e6, 60.0.0+214, 19.7k LoC, 132 tests) + upstream Flight.proto. Findings: D12 sidecar rule confirmed at spec level (FlightData body deliberately at tag 1000 = numbering-as-architecture); Ticket/PollFlightInfo/DoExchange map onto D4 handles / D6 job tokens / D10 stream channels; gRPC substrate re-rejected (D6/D11); Flight SQL classed as product-layer not kernel debt; encoder "one-copy" honesty noted vs zero-copy marketing. README + 00-overview remote-round matrix updated.

- 2026-10-10 (continued 7): eleventh adjudication landed after the longest interrogation (B/A/D/E variants, Python-barrier, proto-vs-Arrow layers, Flight sidecar technique, video-frame lane) — contract registry = derived sidecar .proto + fdset, three registry rules, two-lane payloads, multi-entry doctrine, AUDESYS 14-type whitelist inherited, Flight gRPC substrate explicitly rejected. D12 recorded; modules 04/06/07 + architecture + index synced. User-supplied corroborating material folded in (transcoder libs logged as unverified bridge-side tools). High-water D12, fresh D14 probe. §2 decision-sheet composition amendment (iceoryx2 local pool / zenoh remote carrier wording) held pending maintainer word.

- 2026-10-10 (continued 6): AUDESYS profiled to docs/reference/audesys.md (170 lines) — provenance: same-maintainer SISTER project (gitee origin verified), Apache-2.0, 24 crates/~36.5k LoC/826 tests. Findings cross-check the open adjudications: their D10/D11/D12/D17 decisions = Signal/StreamChannel/RPC trichotomy (converges with our D10), rmw-shaped three-pole middleware trait trio w/ zenoh-scaffold backend (contrast for our D11 seam + dummy-drift flag), cycle-boundary hot-swap prepare/commit/rollback (pattern twin of D8), closed 14-type protocol (strengthens pending adjudication 11 C-protobuf), hand-written-JSON ipc.rs as the cautionary debt, 297-line supervisor (adjudication-1 cost proof), 32 napi exports (JS product-face-2 precedent). README + 00-overview matrices updated.

- 2026-10-10 (continued 5): communication theme opened and two more adjudications landed — topic bus as the second object kind of the unified handle table (D10) and transport architecture: narrow seam + per-plane slots + bridge-not-heart-swap (D11, rmw worldview-tax analyzed). New modules 06/07; architecture/04/05/index/reference-§2 synced; high-water D11, fresh D13 probe.

- 2026-10-10 (continued 4): eighth adjudication closed the walkthrough — service identity (D9): canonical reverse-DNS + SERVICE_ID consts + bundle-scoped aliases as sugar; modules 02/04/05 amended. Walkthrough total: 8 decisions D2-D9; numbering regex simplified (flags any two-digit D, fresh D10 probe observed red/green).

- 2026-10-10 (continued 3): seventh adjudication — update semantics (D8): stop-based year-1 (dl activate-on-boot / exe swap-in-restart), `parallel_ok` declared escape hatch inert until Stage-2 routing; closes whitepaper §4.1 update vs state-machine gap found in self-audit. Modules 02/03/05 + architecture amended; high-water D8, fresh probe (planted `## D9:` -> red, removed -> green).

- 2026-10-10 (continued 2): sixth adjudication — manifest residence (option D: three tiers deploy-TOML / self-report descriptor / stage-5 binary verification; mandatory cross-check + liar fixture; TOML-only, boot DAG from files alone). D7 recorded; modules 04/05 + architecture + index amended; header-first-vs-metadata-first queue item narrowed. High-water D7, fresh probe.

- 2026-10-10 (continued): fifth adjudication walked after the docs landed — async model (synchronous boundary + job tokens + event completion; actor messaging demoted to exe-transport mechanics; uniffi async-withdrawal as costed precedent). D6 recorded; modules 02/03/04 + architecture + index amended same round (assistant pre-written "Async-first" line withdrawn by adjudication). Numbering high-water extended to D6 with fresh red/green probe (planted `## D8:` -> red, removed -> green).

- 2026-10-10: architecture brainstorm (architectural path): four adjudications walked one-by-one (placement hybrid+shadow-runner; availability B tier; service model C+ with six invariants; solo+AI thin Stage-1 cut). Architecture docs landed at `docs/architecture.md` + `docs/modules/01-05` (MediaServo-style structure per maintainer redirect away from the spec path) with whitepaper delta table; D2-D5 recorded. Task store threw internal_error during walkthrough (PIT-3 recurrence). Numbering invariant in Verification extended (allow D1-D5, flag D6+) with fresh red/green proof.

- 2026-10-09: agent/config scaffolding ported from PolyOrch (plan A). PolyOrch-era memory (status / conventions / decisions / pitfalls) reset to templates; `.gitignore` PolyOrch-specific entries dropped (`PolyOrch` ignore line kept for the local reference checkout); rules tree and skills otherwise kept as-is.

- 2026-10-09: whitepaper v1.0 landed as `docs/whitepaper.md` (user-provided, kept verbatim); root `README.md` generated from it; status Project/Phase/Modules filled.
- 2026-10-09: C1 recorded (all artifacts English; chat follows the user). README.md and docs/whitepaper.md regenerated in English (whitepaper content unchanged); functional-CJK exceptions in `.agents/skills/**` documented and excluded from the C1 scan.
- 2026-10-09: /init-deep generated `AGENTS.md` (root) + `.agents/AGENTS.md` hierarchy; C1 gate scope extended to cover both; two toothless ported references in rules/common recorded as open item.
- 2026-10-09: root `SKILL.md` skills registry added (pattern ported from `.refinfo/MediaServo/SKILL.md`, English per C1; content reflects ModuKit's actual 10 project skills — MediaServo-only entries like openspec-propose/explore/test-harness deliberately absent and noted). C1 gate scope extended to SKILL.md in both gate copies.
- 2026-10-09: plugin audit — superpowers/ponytail/context-mode already latest; upgraded oh-my-openagent 4.19.4 -> 5.1.27 in opencode.json (5.x fixes unbounded auto-continuation and opaque child-task errors observed this session). Pending: session restart to load; omo.jsonc schema recheck after restart.
- 2026-10-09: design doc `docs/codegraph-bootstrap.md` written + reviewed inline (3 perspectives, time-boxed; parallel team mode cancelled by user). Verdict: POSIX .sh stays the only repo launcher; the v1 .cjs cross-platform proposal was WITHDRAWN (win32 launcher is a codegraph.cmd shim, install.ps1:145; opencode guarantees neither node nor sh on native win32). Windows path = WSL or per-user global-config .ps1 twin, trigger-gated. Implementation triggers recorded in doc section 8.
- 2026-10-09: win32 discussion overturned doc v2's global-config remedy (R-6: project config overrides global, user caught it); implemented `.opencode/init-mcp-codegraph.bat` twin (cmd+powershell, pinned v1.6.2, CRLF-verified; install.ps1 has no CODEGRAPH_BIN_DIR, shim fixed at <INSTALL_DIR>\current\bin\codegraph.cmd). WSL now optional, not required. Doc at REVIEWED v3; first real-hardware run pending.
- 2026-10-09: LSP root-cause cleanup (user-approved): replaced 3 custom `lsp` wrapper entries with product built-ins `"lsp": true` (panel error was node-v10 ESM crash in init-lsp-wrap.mjs on every .md open via the self-invented remark entry); deleted dead `init-lsp-wrap.mjs` (`init-mcp-openspace.mjs` was already absent at cleanup time — recorded honestly); rust LSP trigger = Stage 1 rustup component; remark dropped (not built-in; CLI-first per opencode best practices). Bootstrap doc section 2 gained the MCP-vs-LSP asymmetry note.
- 2026-10-09: mise installed user-level (2026.10.7), `mise.toml` pins node 22.23.3 (file pins major "22"; 22.23.3 = resolved version then — system node v10 untouched; shims beat it via ~/.bashrc activation). Fixes OMO's bundled `lsp` MCP (-32000 was lsp-tools-mcp needing node>=20, unrelated to our own local-codegraph). C1 gate scope extended to mise.toml in both copies. Pending: restart opencode from an activated shell to light the lsp row; Stage-1 rust-analyzer trigger unchanged.
- 2026-10-09: bootstrap twins added (option C, user-approved): `bootstrap.sh` (live-verified idempotent on this box) + `bootstrap.bat` (GitHub-zip mise, .NET User-PATH API — no winget id gamble, no setx 1024 truncation; unverified until first real win run). mise itself deliberately NOT auto-installed per opencode session (PATH prerequisite, no config hook; silent rc-edit plugin rejected as invasive). README gained the Development status section; AGENTS.md structure/where-to-look/commands + both C1 gate copies synced.

- 2026-10-09: docs/reference series delivered (user-specified location; earlier docs/reference/visiaengine mis-scope pulled and superseded): 8 external-project profiles + 00-overview decision matrix, 1,280 lines total, C1 green. Method: 4-lane research team (auto-closed) -> hyperplan tribunal (5 adversarial lenses adjudicated a 30-item VisiaEngine port-candidate list; closed early on user pivot; verdicts distilled into visiaengine.md §8 + cross-cutting rules) -> 7-member profile team (fast-model balance deaths recovered via auto-retry + premium-channel substitutes; see PIT-2). Key outputs: Stage-2 fork converges on composition (iceoryx2 local plane + zenoh carrier, decision sheet 00-overview §2, NOT yet a D-entry); I420 confirmed as own design term (smuggled-residue suspicion withdrawn); A6 hand-written-bindings REJECT wording drafted for ratification. Task store proved unwritable mid-run (PIT-3) — files are truth.

- 2026-10-09: remote-round profiles added (user pivot beyond .refinfo): 9 GitHub projects profiled from blobless clones under ~/.cache/modukit-research/ (rutis, zellij, CLAP, uniffi-rs, wasmtime+Extism survey, ipc-channel, smithay, sysplugin-existence-audit, webrtc-rust-state audit) + whitepaper-citation audit (7 named-but-unvendored refs: 1 strong rutis, 1 toy vnrit, 1 misfire rustbridge, 4 unresolvable). docs/reference/ now 20 files (17 profiles + audits + index + 00-overview), all C1-verified; README + 00-overview carry both rounds, Stage-2 fork sheet gained a third option (typed control plane via ipc-channel shape) and Stage-4 decision axis (sans-I/O dual vs libwebrtc-FFI vs vendor; getstream-rtc = naming+category error). Team modukit-ref-remote survived a premium-family Bad Gateway storm via 5 recovery substitutes reusing on-disk clones (PIT-2 recovery recipe held: files over reports, never trust member completion notices); all teams closed and deleted. New maintainer canon questions queued (00-overview §4): header-first vs metadata-first contract (uniffi finding), whitepaper reference corrections list, Stage-4 engine tiering.

- 2026-10-09: license decided (user "landed" approval) — D1 recorded: MIT OR Apache-2.0 dual; LICENSE-MIT + LICENSE-APACHE at root (Apache text from family-standard full text, 202 lines verified); README License section + status open item closed; both C1 gate copies extended to scan the license files; DCO required from first external contribution (relicensing-space protection). Cargo workspace `license` metadata = recorded Stage-1 trigger.

- 2026-10-09: ecosystem-scan (Full, first run): 15-item local audit + 2-way external scan. Landed same session — R1 AGENTS.md C1 gate copy drift fixed (was missing crates/ dynamic scope); R2 openspec-* x3 flagged inoperative (CLI absent); R4 G10 executed (ts/python/web/golang/cpp rule files unmounted: instructions 26->16; 7 never-mounted dirs (csharp/dart/java/kotlin/perl/php/swift) initially deleted then RESTORED 35/35 per maintainer veto — rule files stay on disk, mount-only slimming); plugins pinned (ponytail@5.1.0, context-mode@1.0.169, omo 5.1.27->5.1.28; superpowers git-ref left floating by design); PIT-4 recorded. External verdicts: ADR-MCP class dead, rust-analyzer-MCP dup with built-in LSP, serena/playwright-MCP no-value-at-stage, npm spdx/osv trio provenance smell — all REJECT; github-MCP / arxiv-MCP / skill-lint+evals pattern = conditional P2 pending; Rust FFI/C-ABI skill = community gap (nothing to adopt, will be ours to write). Uncovered honestly: affaan-m/everything-claude-code timed out x3, not profiled.

- 2026-10-09: A bundle committed (`2909081`, landed 2026-10-10 09:17). Backlog planning doc added at `.agents/memorys/backlog.md` (opencode-plugin/config/skill/MCP track only; Stage-1 is a separate track resumable on explicit instruction; rules-asset "mount, never delete" ruling recorded). B landed same session: `scripts/agents/skill-lint.py` (7 checks over .agents/skills + registry sync), C0 negative-proved via /tmp fixture (3 FAIL, exit 1) then repo green (10 skills, 0 fail); C1 gate scope extended to scripts/ in both copies; skill-lint registered in AGENTS.md COMMANDS.

- 2026-10-09: D1 landed (user invoked /doc-audit right after plan doc): doc-audit SKILL.md re-scoped to ModuKit canon — 18 anchor replacements (decision/consistency/agent/gap/phase dimensions re-targeted to whitepaper + docs/reference series + gate copies; PolyOrch xmake/C2-C6/D2-D29 targets removed; skill-lint wired as the mechanical first pass). Rescope process itself surfaced+fixed two stale claims in AGENTS.md (NOTES "License TBD" post-D1; header "Commit: none yet" post-commits) — exactly the finding-class dimension 4 hunts. C1 + skill-lint green on all edits.

- 2026-10-10: doc-audit FULL first run (4 fresh-eyes background auditors): 18 findings (0 CRIT / 5 HIGH / 9 MEDIUM / 4 LOW), ALL user-adjudicated one-by-one (A×16 / B×2). Fix batch landed across 16 files per the adjudication table (H1 git-pointer line, H2 five-place doc-audit sync, H3 backlog D->P rename with retro-mapping note, H5 codegraph live-state lines, M1 replaced the always-green ERE check with a falsifiable ported-numbering invariant, M2 six license-TBD annotations, M3 §4.3 EXECUTED, M4 child-AGENTS line-by-line sweep incl. measured file count, M5 five-part template normalization + PIT-4/PIT-5 completion, M6 awk quoting+guard, M7 dangling-refs family registered, M8 STRUCTURE +4 entries, M9 PORT_NOW as §4 item 8, L1 eight, L2 empty docs/modules rmdir'd, L3 edit-safety second #11 -> #25, L4 date/pin annotations). C0 instant payoff: M1's own negative proof caught a SAME-SESSION regression (I re-wrote `\|` in the new ERE — planted fixture stayed green, fixed to `|`, then red->green observed). Gates: C1 OK, skill-lint 10/0/0, gate copies identical.

- 2026-10-10: backlog P2-P4 executed (user issued an explicit "get to work" on the three). P3/P4 done: uv pinned via mise.toml (installed 0.12.24; bootstrap twins auto-cover), arxiv-mcp-server smoke-tested cold (uvx exit 0), config `arxiv` enabled; openspec-* trio ruled KEEP per mount-never-delete doctrine (vetoable). P2 half: github-mcp-server v2.0.2 Linux x86_64 installed to ~/.local/bin with sha256 verification against official checksums; `github` config entry present with enabled:false + {env:GITHUB_PAT} interpolation — activation needs a user-created fine-grained read-only PAT, then flip to true. Both new MCPs load at the R restart. C1 OK, opencode.json valid.

## 2026-10-16 - Stage-2 plan of record drafted (docs/stage-2-plan.md)
- Maintainer opened the §10 Out spine (ProcessExecutor / shadow-runner / cross-
  process bus / iceoryx2 first entry); plan anchors architecture.md §12 item 2,
  quotes §10 lists, milestones S2-M0..M5 + optional M6a/b, every gate falsifiable.
- Scope honesty: D25 (iceoryx2-first) is EXECUTION not re-debate; Zenoh cross-host
  stays trigger-gated per D11 (first cross-machine link).
- Call sheet A1-A7 for kickoff adjudication: clock-over-wire (extends D20),
  declined external-consumer round as freeze-hearing input (D5), vendor-lock
  amendment for the crates.io ban (A3), freeze-hearing scope (D51/M5, integrity/
  M7, hint/M8 deferrals), D16/D17 lane in-vs-defer (canon schedules both - defer
  = supersession), coverage 80% hard-gate switch (D50), and A7: parallel_ok
  routing contradiction (D8/§11/modules-03 schedule it with THIS stage; my draft
  had excluded it citing D71's different-scenario wording).
- Momus review verdict OKAY (1 MAJOR + 5 MINOR): MAJOR = the parallel_ok
  misquotation -> A7 row; MINORs = watchdog/ASIL attribution (belongs to D3
  trigger + §10 Out, not modules/01 §7), restart-policy cite (D3 not D4), runner
  bin naming vs card `modukit-run <plugin.so> --fd=N`, MemfdLane->MemfdBlob drift,
  "mcat" typo, M0 omissions (numbering-gate widen for first D74, push-decision
  OPEN per Stage-1 precedent). All fixed in-draft before landing.
- Execution gate CLOSED: nothing of Stage-2 runs until maintainer go; next step
  is the A1-A7 walkthrough (adjudication-walkthrough protocol) at kickoff.

## 2026-10-16 - Stage-2 kickoff walkthrough, all seven verdicts (D74-D80)
- adjudication-walkthrough protocol run one-at-a-time on the plan call sheet;
  maintainer asked for plainer language twice mid-walk (fixed in-flight, kept).
- A1 clock: supervisor owns the cross-process dial (D74) - rejected Real-clock
  relaxation and field-reserved-but-unbuilt. A2: runner = first non-kernel
  consumer, dual run pays D5's declined round (D75).
- A3 vendor boundary: maintainer amended the draft - switch renamed to the
  neutral `vendor-shm`, factory confined to one module + one pinned dep line,
  equivalence suite as the machine proof the abstraction is not captive (D76).
- A4 hearing: door-by-door freeze, three IOUs + ABI bump policy as agenda (D77).
- A5: recorder + CLI both superseded out of Stage-2 (D78) - honest deferral beat
  half-built side lanes; no mcap entry. A6: 80% hard gate at S2-M5 workspace-wide
  with an anti-gaming clause (D79). A7: Momus-caught parallel_ok contradiction
  resolved by supersession + typed deferral replacing the silent-ignore (D80).
- write-back: D74-D80 minted in decisions.md; architecture §11 +7 rows; plan
  verdict block + milestone re-anchors; numbering gate widened to D1-D80 with
  negative proof observed (planted D81 -> red, removed -> green); pin re-check
  fresh (5945f2a == origin tip). Execution gate stays CLOSED until go.
- honesty footnote: the FIRST gate-proof attempt was invalid (regex held in a
  shell variable split on its embedded space -> grep got junk args; fake green
  AND fake red both observed before scrutiny caught it). Re-run with the command
  typed directly: real green -> planted D81 red -> removed green. PIT-19 class,
  caught by eyeballing the error lines the broken run emitted.

## 2026-10-16 - S2-M1 landed: ProcessExecutor + supervisor loop
- maintainer go after kickoff; one deep-low agent (rust skills), 1h07m;
  orchestrator independently re-verified BEFORE commit: 116 passed (108+8),
  clippy all-targets -D warnings, check.sh green, STAGE1-DEMO PASS regression.
- design accepted as built: kernel stays synchronous, Supervisor poll/revive
  external (host loop = M2/M3); fd-0 stdin control channel per 01 §1
  socketpair/stdio (arbitrary-fd/SCM_RIGHTS deferred to M3 by plan); placement
  gate moved from kernel into each executor load (kernel placement-agnostic).
- E3 crash code rides CONTRACT_VIOLATION -> IOU-4 added to the D77 hearing
  agenda (S2-M5 row).
- process hygiene landed with the milestone: /proc/self/fd before/after probe
  caught a real parent-socket leak (reap now take()-closes the control half);
  zero-zombie scan with bounded retry for the shared-process race (documented).
- self-caught en route: continuation-line C3 body bullets (amended single-line);
  two python anchor drifts after the adjudication rewrite were caught by the
  count==1 asserts BEFORE any write - no half-state shipped, completed on the
  third pass with anchors copied verbatim from grep output.

## 2026-10-16 - S2-M2 + F1 landed: shadow-runner, dual-placement table, first-consumer catch
- modukit-runtime/modukit-run (card name; embedded-Kernel host design - zero
  duplicated ABI machinery); 7-row dual-run table on the untouched fixture;
  runner bin committed a3205be, F1 fix separate (correct bugfix hygiene).
- F1 = the D75 round's first payoff: the non-kernel consumer caught the parent
  silently holding the injected child-end fd (Command lifetime, not kernel
  weirdness - probe4 isolated builder-lifetime as the mechanism; block-scoped
  spawn, std-only, no unsafe). Silent pre-HELLO death now = immediate EOF ->
  ProcessCrashed; the sub-second bound doubles as the deterministic
  retention probe (count probes missed it: fd numbers recycle).
- F2 (kernel-side echo parity) stays M3 by design; runner self-check gates the
  START ack meanwhile (shortcut comment in place).
- friction log 7 items -> plan section 9 (hearing material).
- process notes: one C3 subject catch (72 -> 58, amended pre-push); agent
  disclosed a prior-turn git-diff slip against the zero-git rule (read-only,
  logged honestly).

## 2026-10-16 - C3 machine-gate birth saga (three traps in one shift)
- commit-shape leg landed in check.sh (pending range origin/master..HEAD);
  eight pending commits reworded via filter-branch (msg-only, trees
  identical by construction; refs/original cleaned after).
- trap 1: quoted regex in a shell variable split on its embedded space -
  first negative proof ran against junk args (fake red AND fake green).
- trap 2: mawk has no {n,m} intervals - regex leg flagged every legit
  bullet (false flood); predicates moved to length+substr (isbullet).
- trap 3: the author's own messages carried continuation lines twice; the
  new leg caught its own creator live - first real reds were self-caught.
- five pushed legacy subjects stay outside scope by policy (immutable).
- C0 for the leg: planted SUBJ-VIOL(63) + BODY-VIOL red observed, pending
  range silent green, check.sh green including the leg. PIT-8 the class.

## 2026-10-16 - S2-M3a landed: TL frames, SCM_RIGHTS crossing, F2 closed
- 41m agent run; independent verify 127/0 + surface match (15 files); zero
  ESCALATE (04 §2 / 07 §3 cross-read before building matched the proxy shape).
- behaviour red taught the real semantics: SCM_RIGHTS passes the WHOLE open
  file description incl offset - receiver positions from the meta token.
- F2 closure evidence: dual_placement acquires ProxyService kernel-side;
  echo + unknown-method rejections byte-equal dl-vs-exe.
- ops: 293 stale test-scratch dirs had /tmp at 100% (the "flaky copy" was
  ENOSPC); scratch patterns now cleaned; mk-* dirs only ever mine.
- M3b (bus/QoS/dial/D80/host-loop) dispatched immediately after.

## 2026-10-16 - S2-M3b landed: wire dial closes D17 test-2; bus clause escalated
- 1h16m continuation run; independent verify 133/0 (headline step_replay test
  pins the transcript [(0.5s,[]),(1.5s,[alpha@1]),(4s,[beta@2])] BEFORE the
  byte-equality assert - and that assert caught a real fired_at ordering bug,
  proving non-vacuity).
- D74 verdict landed: MSG_DIAL/MSG_DUE, supervisor-driven dial, Real-domain
  typed refusal (ClockDialRefused), named DIAL_TIMEOUT kill guard; runner
  clock default flipped Real->Step (A1 test/replay track) with --clock=real
  production opt-out; one existing hygiene test switched to Supervisor::step.
- D80 landed: RoutingDeferred at the co-host swap door; undeclared paths
  byte-identical to the old InvalidTransition.
- THE CATCH of the milestone: the cross-process bus clause could not be
  honestly built - ABI v1 gives plugins exactly one door (register_service);
  no bus verbs, no acquire, not even in-process (the bus was always a
  kernel-side face). Agent refused the machinery-to-machinery self-talk
  bridge (D79 anti-gaming class) and escalated with quotes: the clause
  waits for the D77 hearing as IOU-5 (ABI-v2 bus/clock verbs vs runner-
  bridge SDK posture; either needs a bus-speaking fixture). D10 trigger
  stays unexercised - recorded honestly in the plan row.
- D74 also surfaced friction #9: plugins lack clock verbs; the runner
  schedules replay markers itself (shortcut on-site).

## 2026-10-16 - D81: bus clause transfers to the hearing (adjudication C)
- maintainer ruled the single-option walkthrough: neither ABI-v2 pulled
  forward nor the self-talk bridge; clause rides the S2-M5 agenda as IOU-5
  with friction items 8-9 as evidence; D10 trigger recorded unexercised.
- numbering gate widened to D1-D81 (second widening same day; negative
  proof observed red->green both times); §11 index +D81 row.
- M4 (A3-ready: vendor-shm boundary adjudicated) awaits its own go.

## 2026-10-18 - S2-M4 landed: vendor-shm / iceoryx2 first entry
- 16m run; independent verify: default 134/0 (41 suites), vendor lane
  19/0, clippy green BOTH feature shapes, check.sh fast-gate untouched
  (D50), confinement grep = 3 files only (module, Cargo.toml, the gate).
- vendor_lock amended honestly: frozen-19 baseline UNION lock-graph
  closure of iceoryx2 only; +4th proof that no workspace member's
  transitive closure reaches the vendor (core std-only, mechanically).
- measured vendor cold wall 17.8s / warm 0.25s; task `pixi run vendor-test`.
- pre-existing flake to know: modukit-core hung_peer timing test failed
  once under first full-parallel load, green isolated and in every
  re-run since - logged, not masked (M5 acceptance re-runs it many times).
- orchestrator counting lesson x2: concurrent cargo interleaves and
  corrupts terminal lines - totals must be parsed from a redirected
  file, never a pipe through a busy tty.

## 2026-10-18 - ETXTBSY flake class eliminated (not just logged)
- the hung_peer "timing flake" and the crash_injection failure share one
  root: full-parallel runs caught exec racing a half-copied standin file
  (Text file busy). Standin builds now stage (.new/.tmp) and land via
  rename; the complete-marker checks the LAST stem. Defense hardened in
  both builder copies. Workspace x2 full-parallel 134/0, demo PASS.
- new orchestrator habit proven: amend commits get verified by building
  the COMMITTED tree in a throwaway worktree (caught the base-definition
  ordering bug that the working tree alone would have hidden).

## 2026-10-18 - S2-M5a landed: the host loop finds its home; hearing evidence complete
- 57m run; NO new constructor needed (Supervisor::with_clock already wires
  the pair) - the E1 feared seam did not exist.
- ONE deviation, escalated not swallowed: bundle cross_check probe now
  rides kind=Dl whatever the bundle declares (probe door = dlopen read,
  no code runs; mirrors the runner internal_manifest posture). Existing
  bundle tests untouched and green. Hearing decides native exe admission
  vs InstalledBundle-level runner field (IOU-6 candidate).
- ORPHAN-PROOF is the milestone's new evidence class: SIGKILL the host,
  the runner grandchild dies on its own (control EOF), /proc census = 0.
  The process tree's crash-blast-radius promise now has a live demo.
- falsifiability: DEMO_STAGE2_SABOTAGE=1 -> STAGE2-DEMO FAIL exit 1,
  observed and kept documented (single named read point in the demo).
- coverage (D79 hearing input, no chasing): TOTAL 71.76 vs 80 hard;
  core 78.42 / codegen 73.19 (M8 debt stands) / transport 80.78 /
  runtime bins 0 pct (instrumentation boundary, M8 fixture precedent).
- ops: sab-run first read showed exit 0 - pipe-tail echo artifact;
  true exit is 1 (PIT-17 class, caught by re-running with captured rc).

## 2026-10-18 - THE FREEZE HEARING: eight rulings, Stage-2 closed (D82-D88)
- walked one by one, plain-language on demand (two re-renders mid-walk).
1 v2 DIRECTION admitted (bus/clock verbs, shapes not drawn) - D82.
2 amendment policy: tail-add by record, break/semantic-edit by hearing - D83.
3 coverage split: bins = ruler boundary (M8 precedent), core+codegen debt
  calendared to the Stage-3 kickoff gate, second-delay hook - D84.
4 dictionary 14->19: supervision domain tags 23-27; INTEGRITY_FAILED at the
  bundle tier; 7b/c/e folded in (five true names, one execution) - D85.
5 hint() paid + probe posture promoted to rule (reads-as-dl,
  verifies-at-HELLO); native exe admission refused per the new policy - D86.
6 THE GAVEL: v1 STABLE (host table, wire v1, install protocol, supervisor
  verbs, proxy face, dictionary-as-amended); v2 PLANNED signage - D87.
7 7a dictionary-origin=kernel, 7d friction 1-2 = testimony received - D85/D86.
8 Stage-2 ACCEPTED against all five DoD points - D88.
- execution same-day: proto supervision domain + fdset + goldens recast,
  error remap, INTEGRITY_FAILED split, hint() shipped, tests assert true
  codes; 134/0, check.sh green, both demos PASS. Red/green proof for the
  widened numbering gate observed (planted D89 red, removed green).
- self-caught x3 en route: goldens caught the enum growth by design (recast
  per its own instruction), produced-set needed samples for new variants,
  pipe-tail exit-code artifact again (checked rc directly).

## 2026-10-18 - Stage-3 kickoff walked one by one (K1-K7 -> D89)
- protocol-corrected start: orchestrator first listed all seven in one
  message (anti-pattern), user invoked the walkthrough skill, restart
  one-at-a-time with plain-language re-renders on demand (x3).
- verdicts: K1 serial gate (A), K2 UI out (A), K3 Zenoh gated (A), K4 v2
  signatures stay planned (A), K5 minimal truth-set (A), K6 pin unchanged
  (A), K7 = C - the D73 trigger resolved as the middle path: inform the
  fact, defer the hearing proposal, proposal trigger stays armed.
- the recurring principle, now three rulings deep: work with no creditor
  does not enter the stage.
- numbering gate widened D1-D89 (red/green observed: planted D90 red,
  removed green); D89 consolidated one entry for the seven (K1-K6 are
  confirmations of existing doctrine; only K7 carries new information).

## 2026-10-18 - D84 gate measured and filed (no execution, maintainer order)
- summary-only run: TOTAL 71.70% (stable vs M5a 71.76, jitter 0.06).
- per-crate split run aborted mid-run by the ETXTBSY-family flake
  (process_executor.rs:251, standin copy busy under llvm-cov load);
  maintainer ordered measure-and-file ONLY - nothing executed, nothing
  fixed. Debt-crate numbers quoted from the M5a table (78.42 / 73.19).
- verdict per D84: both debt crates miss; hook ARMED; gate NOT cleared.
- M3S-G row carries the observation verbatim; the flake stays untouched.

## 2026-10-18 - profraw litter swept at maintainer word
- 61 files (root + crates/*, all default_<ts>_<pid>_<seq>.profraw from
  instrumented runs) deleted; .gitignore gained the *.profraw rule so
  spawned-child and uninstrumented-exit litter can never be staged.
- root cause pointer stays in the debt-lane report (LLVM_PROFILE_FILE
  not exported to test-spawned children; proper redirect = hearing
  candidate if the litter regrows at scale).

## 2026-10-18 - D90 hook lifted; demo D85 drift paid (same-day follow-through)
- maintainer ruled 1+2: hook LIFT (D90 minted; numbering gate widened
  D1-D90 with red/green proof) and the demo fix as the first unfrozen
  work.
- demo fix honesty note: the first attempt assumed both stage1 negatives
  were version-lies; the live demo corrected it - bad-plugin lies about
  its ABI (both doors ABI_MISMATCH); only stage2's manifest-version lie
  is a true IDENTITY_MISMATCH. Reality over memory, again.
- end state: both demos PASS, 192/0, check.sh green. The check.sh
  gate-coverage gap (demos not in the gate) stays an open hearing item.

## 2026-10-18 - leftover sweep: demo leg in check.sh, PIT-10 closed
- check.sh gained the demo leg (ok/FAIL per demo PASS-line gate,
  skip-when-absent per D50) - the D85 drift hid two days because demos
  were in no gate; red/green proof observed (sabotaged PASS line ->
  exit 1 with FAIL row; restored -> all green).
- PIT-10 CLOSED: unique dirs (done with the debt lane) + the cov env
  redirect (LLVM_PROFILE_FILE via pixi activation env). Clean-sweep
  run: zero fresh litter, zero ETXTBSY, three post-fix cov runs exit 0.
  The writer class is fully accounted for; the historical shared-path
  site never recurred.
- both items landed without touching any frozen surface.

## 2026-10-19 - Stage-3 accepted (D91): the quiet closing of a quiet stage
- final gate fired: coverage re-verified post-lanes (core 85.80 / codegen
  85.24 / transport 80.78; runtime boundary 0% per D84a), check.sh all
  green, pin fresh; zero ETXTBSY under the instrumented final run = the
  spawn-door retry's last word.
- the stage's shape, in one line per lane: hearing rulings minted (D82-D88
  were the previous day's close-out), gate-first honored (K1 order kept -
  debt paid before anything else), docs brought to as-built, gallery added,
  flake proven-to-death and absorbed at the door, doc-liveness leg caught
  a real (reserved-shelf) citation on day one and got prose, not a waiver.
- numbering gate widened D1-D91 (red/green observed); UI tier stays behind
  its named trigger (K2); Stage-4 remains remote WebRTC with untouched
  engine-tiering question; push decision: maintainer, as ever.

- 2026-10-20 (Stage-4 M1 CLOSED